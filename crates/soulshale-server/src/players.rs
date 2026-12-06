//! Players in a world: joining, their packets, chunk sending, entity updates and leaving. The
//! network layer hands over connections; the handlers themselves live in
//! `soulshale_game::player`.

#![allow(
    clippy::cast_possible_truncation,
    reason = "Vanilla's numeric casts: `as` truncates, saturates and rounds like Java's primitive conversions"
)]

use soulshale_game::entities::PERSISTENT_DATA;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use soulshale_base::slot_map::SlotKey;
use soulshale_base::{BlockPos, ChunkPos, Vec3};
use soulshale_config::GameMode;
use soulshale_game::entities::Entities;
use soulshale_game::level::Level;
use soulshale_game::player::chat::ChatInbox;
use soulshale_game::player::encode::encode_update;
use soulshale_game::player::join::{self, LevelInfo};
use soulshale_game::player::play::Actor;

use soulshale_game::player::{Body, ChunkSource, ClientInformation, GameProfile, PacketSink};
use soulshale_game::survival::player::Survival;
use soulshale_protocol::compress::Codec;
use soulshale_protocol::frame::encode_frame;
use soulshale_protocol::tap::{BatchMark, PacketTap, Stage, Verdict};
use soulshale_protocol::text::Component;
use soulshale_protocol::{Direction, SharedPacket, State};
use soulshale_storage::player_data::{self, PlayerDataStore};
use soulshale_world::chunks::Chunks;
use soulshale_world::entity::{EntityFlags, EntityId, EntityRef, Pose};
use soulshale_world::tracking::{EntityTracker, TrackerOutput};

use crate::blocks::LevelEffects;
use crate::chunk_packets::ChunkPackets;
use crate::compute::Compute;
use crate::global::Global;
pub(crate) use crate::net_sink::NetSink;

mod arrival;
mod connection_tick;
mod menus;
mod orbs;
mod protection;
pub(crate) use arrival::SpawnAt;
pub(crate) use menus::drop_menus_on_leave;

mod joining;
mod tick;

/// Packets handled per player and tick; the rest waits for the next tick (SEC-16).
const PACKETS_PER_TICK: usize = 128;
/// Ticks between latency updates of the tab list (Vanilla's `PlayerList.tick`).
const LATENCY_UPDATE_TICKS: u64 = 600;
/// Fewer players are handled on one thread: working out their collisions and walks ahead
/// would cost more than it saves.
const AHEAD_MIN_PLAYERS: usize = 16;
/// Players per part of the work done ahead.
const AHEAD_PART: usize = 8;

/// The players per part of the work done ahead: [`AHEAD_PART`], or what
/// `SOULSHALE_AHEAD_PART` says for measurement. An unset, unparsable or zero value keeps the
/// compiled-in constant.
///
/// With `players` players a part holds `players / parts` of them, so a larger value means
/// fewer, larger parts: the way to tell what a part costs by itself from what the threads
/// cost. [`Compute::parts`] never splits finer than one part per `min_part` items, so the
/// value cannot make a part hold fewer players than it already does.
pub(crate) fn ahead_part() -> usize {
    static OVERRIDE: OnceLock<Option<usize>> = OnceLock::new();
    OVERRIDE
        .get_or_init(|| {
            std::env::var("SOULSHALE_AHEAD_PART")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .filter(|v| *v > 0)
        })
        .unwrap_or(AHEAD_PART)
}

/// Whether the per-player work of a phase is worked out ahead in parallel for `players`
/// players: with several tick phase threads and enough players.
///
/// `SOULSHALE_AHEAD_MIN_PLAYERS` raises the bound for measurement; it never lowers it below
/// the compiled-in one, and an unset or unparsable value keeps the compiled-in constant.
///
/// `SOULSHALE_AHEAD_FORCE=1` makes the work run ahead even with a single tick phase thread,
/// which the compiled-in rule never does. That is for measurement only: it is the one way to
/// see what the same code costs on one thread, and without it the single-thread side of a
/// comparison would be a different code path altogether. The outcome is the same either way
/// (a part with one thread runs inline), so it changes no behaviour but which code runs where.
pub(crate) fn works_ahead(compute: &Compute, players: usize) -> bool {
    static OVERRIDE: OnceLock<Option<usize>> = OnceLock::new();
    static FORCE: OnceLock<bool> = OnceLock::new();
    let min = OVERRIDE
        .get_or_init(|| {
            std::env::var("SOULSHALE_AHEAD_MIN_PLAYERS")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
        })
        .unwrap_or(AHEAD_MIN_PLAYERS)
        .max(AHEAD_MIN_PLAYERS);
    let force = *FORCE
        .get_or_init(|| std::env::var("SOULSHALE_AHEAD_FORCE").is_ok_and(|v| v == "1"));
    force || (compute.phase_threads() > 1 && players >= min)
}

/// Viewers per fan-out job at least: fewer are sent on the world thread.
const FAN_OUT_VIEWERS_PER_JOB: usize = 64;
/// Pairs (message, viewer) per fan-out job at least: fewer are copied on the world thread.
const FAN_OUT_PAIRS_PER_JOB: usize = 64 * 1024;

// Measurement of the two stages of the work done ahead (`Connection::take_ahead`), apart from
// `part_nanos` (which sums the whole part body). A part adds its own totals once, after its
// last player, so the counters cost a part nothing while it runs.
static AHEAD_TAKE_NANOS: AtomicU64 = AtomicU64::new(0);
static AHEAD_COLLIDE_NANOS: AtomicU64 = AtomicU64::new(0);
static AHEAD_PACKETS: AtomicU64 = AtomicU64::new(0);
static AHEAD_WORKED_OUT: AtomicU64 = AtomicU64::new(0);
static AHEAD_PLAYERS: AtomicU64 = AtomicU64::new(0);
static AHEAD_EMPTY_PLAYERS: AtomicU64 = AtomicU64::new(0);
static AHEAD_MAX_TAKE_NANOS: AtomicU64 = AtomicU64::new(0);
static AHEAD_MAX_COLLIDE_NANOS: AtomicU64 = AtomicU64::new(0);

/// What one part of the work done ahead spent, summed over its players.
///
/// A part keeps one of these on its own stack and hands it over once when it is done: nothing
/// shared is written while the part runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AheadPartCost {
    /// Nanoseconds moving the players' packets out of their inbound queues.
    pub take_nanos: u64,
    /// Nanoseconds working out the collisions of those packets' moves.
    pub collide_nanos: u64,
    /// Packets taken.
    pub packets: u64,
    /// Collisions worked out ahead (the handling takes them while the blocks are unchanged).
    pub worked_out: u64,
    /// Players the part worked on.
    pub players: u64,
    /// Of those, the ones whose queue was empty.
    pub empty_players: u64,
    /// The longest `take_nanos` of one player.
    pub max_take_nanos: u64,
    /// The longest `collide_nanos` of one player.
    pub max_collide_nanos: u64,
}

impl AheadPartCost {
    /// Adds what one more player spent.
    pub(crate) fn add(&mut self, spent: soulshale_game::player::AheadCost, worked_out: u64) {
        self.take_nanos += spent.take_nanos;
        self.collide_nanos += spent.collide_nanos;
        self.packets += spent.packets as u64;
        self.worked_out += worked_out;
        self.players += 1;
        self.empty_players += u64::from(spent.packets == 0);
        self.max_take_nanos = self.max_take_nanos.max(spent.take_nanos);
        self.max_collide_nanos = self.max_collide_nanos.max(spent.collide_nanos);
    }
}

/// Adds what one part of the work done ahead spent to the counters [`ahead_cost_stats`] reads.
pub(crate) fn note_ahead_cost(part: AheadPartCost) {
    AHEAD_TAKE_NANOS.fetch_add(part.take_nanos, Ordering::Relaxed);
    AHEAD_COLLIDE_NANOS.fetch_add(part.collide_nanos, Ordering::Relaxed);
    AHEAD_PACKETS.fetch_add(part.packets, Ordering::Relaxed);
    AHEAD_WORKED_OUT.fetch_add(part.worked_out, Ordering::Relaxed);
    AHEAD_PLAYERS.fetch_add(part.players, Ordering::Relaxed);
    AHEAD_EMPTY_PLAYERS.fetch_add(part.empty_players, Ordering::Relaxed);
    AHEAD_MAX_TAKE_NANOS.fetch_max(part.max_take_nanos, Ordering::Relaxed);
    AHEAD_MAX_COLLIDE_NANOS.fetch_max(part.max_collide_nanos, Ordering::Relaxed);
}

/// What the two stages of the work done ahead cost since the last read.
///
/// The sums are per process and never reset; take the difference between two reads. The two
/// longest ones are the largest single player since the process started and cannot be told
/// apart by a difference, so a run that wants its own maximum needs a process of its own.
pub fn ahead_cost_stats() -> AheadPartCost {
    AheadPartCost {
        take_nanos: AHEAD_TAKE_NANOS.load(Ordering::Relaxed),
        collide_nanos: AHEAD_COLLIDE_NANOS.load(Ordering::Relaxed),
        packets: AHEAD_PACKETS.load(Ordering::Relaxed),
        worked_out: AHEAD_WORKED_OUT.load(Ordering::Relaxed),
        players: AHEAD_PLAYERS.load(Ordering::Relaxed),
        empty_players: AHEAD_EMPTY_PLAYERS.load(Ordering::Relaxed),
        max_take_nanos: AHEAD_MAX_TAKE_NANOS.load(Ordering::Relaxed),
        max_collide_nanos: AHEAD_MAX_COLLIDE_NANOS.load(Ordering::Relaxed),
    }
}

// Measurement of the two stages of a fan-out, apart from `part_nanos` (which sums both).
static FILL_NANOS: AtomicU64 = AtomicU64::new(0);
static FILL_PARTS: AtomicU64 = AtomicU64::new(0);
static FILL_BYTES: AtomicU64 = AtomicU64::new(0);
static SEND_NANOS: AtomicU64 = AtomicU64::new(0);
static SEND_PARTS: AtomicU64 = AtomicU64::new(0);
static SEND_CALLS: AtomicU64 = AtomicU64::new(0);

/// What the two stages of [`FanOut::run`] did since the last read, as
/// `(fill nanos, fill parts, fill bytes, send nanos, send parts, send_batch calls)`.
///
/// The stages are not the same work: every fill job leaves a batch of its own per viewer, so
/// the send stage queues `jobs` batches per viewer where one job queued one. Reading both
/// shows how much of a fan-out's thread time is that multiplication.
pub fn fan_out_stats() -> (u64, u64, u64, u64, u64, u64) {
    (
        FILL_NANOS.load(Ordering::Relaxed),
        FILL_PARTS.load(Ordering::Relaxed),
        FILL_BYTES.load(Ordering::Relaxed),
        SEND_NANOS.load(Ordering::Relaxed),
        SEND_PARTS.load(Ordering::Relaxed),
        SEND_CALLS.load(Ordering::Relaxed),
    )
}

/// One job's batches and their sizes for a range of viewer slots.
type BatchPart<'a> = (&'a mut [Vec<u8>], &'a mut [usize]);

/// Encode once, one batch per viewer: the tracker's messages are encoded once into frames in
/// an arena (adjacent messages with the same viewers merged into one run), then jobs over
/// ranges of runs with about the same number of (run, viewer) pairs append each run to the
/// batches of its viewers, one batch per job and viewer, in parallel on the compute pool.
/// Each viewer's batches are queued in job order, so it gets its packets in message order.
/// The appends only touch the ends of the viewers' batches, which stay in cache.
#[derive(Debug, Default)]
pub(crate) struct FanOut {
    /// Frames of this tick, built once for the viewers' compression threshold.
    arena: Vec<u8>,
    codec: Codec,
    /// Runs: arena range and the index of the message whose viewers receive it.
    runs: Vec<(u32, u32, u32)>,
    /// Generation and viewer slot by entity index (generation 0 = no viewer): one load per
    /// viewer of a message.
    slot_of: Vec<(u32, u32)>,
    /// Batches per job, by viewer slot.
    batches: Vec<Vec<Vec<u8>>>,
    /// Size of each batch at the last tick, by job and viewer slot: its capacity this tick.
    last_sizes: Vec<Vec<usize>>,
}

impl FanOut {
    fn run(
        &mut self,
        entities: &Entities,
        updates: &TrackerOutput,
        compute: &Compute,
        tap: &PacketTap,
    ) {
        let messages = updates.messages();
        if messages.is_empty() {
            return;
        }
        let threshold = entities
            .all_players()
            .next()
            .and_then(|(_, player)| player.connection.sink.frame_threshold());

        // Viewer slots: the players of this world with their sinks.
        let sinks: Vec<&Arc<dyn PacketSink>> = entities
            .all_players()
            .map(|(_, player)| &player.connection.sink)
            .collect();
        let viewers_n = sinks.len();
        self.slot_of.fill((0, u32::MAX));
        for (slot, (id, _)) in entities.all_players().enumerate() {
            let index = id.raw().index() as usize;
            if self.slot_of.len() <= index {
                self.slot_of.resize(index + 1, (0, u32::MAX));
            }
            self.slot_of[index] = (
                id.raw().generation(),
                u32::try_from(slot).unwrap_or(u32::MAX),
            );
        }
        let slot_of = &self.slot_of;
        let slot = |viewer: &EntityId| -> usize {
            match slot_of.get(viewer.raw().index() as usize) {
                Some(&(generation, s)) if generation == viewer.raw().generation() => s as usize,
                _ => usize::MAX,
            }
        };

        // Packet listeners: the broadcast stage runs here, once per encoded packet; the
        // viewers' writers run the stage per receiver on their batches.
        let tapped = tap.active(Direction::Clientbound);
        // Whether a writer has to look into the batches for packet types with a listener per
        // receiver: only if this tick's packets hold one (#169).
        let receivers = tapped && tap.listens(Stage::Receiver);
        let mut mark = tap.batch_mark();

        // Encode once into runs.
        self.arena.clear();
        self.runs.clear();
        let mut pairs = 0usize;
        let mut last: Option<&[EntityId]> = None;
        for (index, message) in messages.iter().enumerate() {
            let Some(packets) = encode_update(message, entities) else {
                continue;
            };
            let start = self.arena.len();
            for packet in &packets {
                let replaced;
                let packet = if tapped {
                    match tap.shared(State::Play, packet) {
                        Verdict::Pass => packet,
                        Verdict::Drop => continue,
                        Verdict::Replace(other) => {
                            replaced = other;
                            &replaced
                        }
                    }
                } else {
                    packet
                };
                if receivers
                    && mark != BatchMark::UNKNOWN
                    && packet
                        .id()
                        .is_none_or(|id| tap.wants_at(Stage::Receiver, State::Play, id))
                {
                    mark = BatchMark::UNKNOWN;
                }
                let before = self.arena.len();
                if encode_frame(packet.body(), threshold, &mut self.codec, &mut self.arena).is_err()
                {
                    self.arena.truncate(before);
                }
            }
            let end = self.arena.len();
            let (Ok(start32), Ok(end32), Ok(index32)) = (
                u32::try_from(start),
                u32::try_from(end),
                u32::try_from(index),
            ) else {
                break;
            };
            let viewers = updates.viewers_of(message);
            // `PosRot` + `HeadRot` and the like share one viewer list: one copy per viewer.
            if let (Some(prev), Some(run)) = (last, self.runs.last_mut())
                && std::ptr::eq(prev, viewers)
                && run.1 == start32
            {
                run.1 = end32;
                continue;
            }
            self.runs.push((start32, end32, index32));
            pairs += viewers.len();
            last = Some(viewers);
        }
        if pairs == 0 || viewers_n == 0 {
            return;
        }
        let runs = &self.runs;
        let arena = &self.arena;
        let viewers_of = |run: &(u32, u32, u32)| {
            messages
                .get(run.2 as usize)
                .map_or(&[][..], |message| updates.viewers_of(message))
        };

        // Jobs over ranges of runs with about the same number of pairs.
        let workers = compute.phase_threads();
        let jobs = workers.min(pairs.div_ceil(FAN_OUT_PAIRS_PER_JOB)).max(1);
        let per_job = pairs.div_ceil(jobs);
        let mut ranges = Vec::with_capacity(jobs);
        let (mut first, mut acc) = (0, 0);
        for (i, run) in runs.iter().enumerate() {
            acc += viewers_of(run).len();
            if acc >= per_job {
                ranges.push(first..i + 1);
                first = i + 1;
                acc = 0;
            }
        }
        if first < runs.len() {
            ranges.push(first..runs.len());
        }
        let jobs = ranges.len();
        self.batches
            .resize_with(jobs.max(self.batches.len()), Vec::new);
        self.last_sizes
            .resize_with(jobs.max(self.last_sizes.len()), Vec::new);
        for (batches, sizes) in self.batches.iter_mut().zip(&mut self.last_sizes) {
            batches.resize_with(viewers_n, Vec::new);
            sizes.resize(viewers_n, 0);
        }
        let fill = |range: std::ops::Range<usize>, batches: &mut [Vec<u8>], sizes: &[usize]| {
            let mut copied = 0usize;
            for run in &runs[range] {
                let bytes = &arena[run.0 as usize..run.1 as usize];
                for viewer in viewers_of(run) {
                    let s = slot(viewer);
                    if let Some(batch) = batches.get_mut(s) {
                        if batch.capacity() == 0 {
                            let hint = sizes.get(s).copied().unwrap_or(0);
                            batch.reserve(hint + hint / 4);
                        }
                        batch.extend_from_slice(bytes);
                        copied += bytes.len();
                    }
                }
            }
            copied
        };
        let counted_fill = |range: std::ops::Range<usize>,
                            batches: &mut [Vec<u8>],
                            sizes: &[usize]| {
            let copied = crate::compute::timed_into(&FILL_NANOS, || fill(range, batches, sizes));
            FILL_PARTS.fetch_add(1, Ordering::Relaxed);
            FILL_BYTES.fetch_add(copied as u64, Ordering::Relaxed);
        };
        let per_job = self
            .batches
            .iter_mut()
            .zip(&self.last_sizes)
            .zip(ranges.iter().cloned());
        if jobs == 1 {
            for ((batches, sizes), range) in per_job {
                // Counted like a spawned part: `part_nanos` must show the same work with and
                // without helper threads.
                crate::compute::timed_part(|| counted_fill(range, batches, sizes));
            }
        } else {
            compute.scope(|scope| {
                let counted_fill = &counted_fill;
                for ((batches, sizes), range) in per_job {
                    scope.spawn(move || counted_fill(range, batches, sizes));
                }
            });
        }

        // Queue each viewer's batches in job order, in parallel over ranges of viewers.
        let send_jobs = workers
            .min(viewers_n.div_ceil(FAN_OUT_VIEWERS_PER_JOB))
            .max(1);
        let per_range = viewers_n.div_ceil(send_jobs);
        let mut parts: Vec<Vec<BatchPart<'_>>> =
            (0..send_jobs).map(|_| Vec::with_capacity(jobs)).collect();
        for (batches, sizes) in self
            .batches
            .iter_mut()
            .zip(self.last_sizes.iter_mut())
            .take(jobs)
        {
            let chunks = batches[..viewers_n]
                .chunks_mut(per_range)
                .zip(sizes[..viewers_n].chunks_mut(per_range));
            for (part, chunk) in parts.iter_mut().zip(chunks) {
                part.push(chunk);
            }
        }
        let send = |first: usize, mut part: Vec<BatchPart<'_>>| {
            let len = part.first().map_or(0, |(batches, _)| batches.len());
            let mut calls = 0u64;
            for i in 0..len {
                let Some(sink) = sinks.get(first + i) else {
                    continue;
                };
                for (batches, sizes) in &mut part {
                    let batch = std::mem::take(&mut batches[i]);
                    sizes[i] = batch.len();
                    if !batch.is_empty() {
                        sink.send_batch(batch, threshold, mark);
                        calls += 1;
                    }
                }
            }
            calls
        };
        let counted_send = |first: usize, part: Vec<BatchPart<'_>>| {
            let calls = crate::compute::timed_into(&SEND_NANOS, || send(first, part));
            SEND_PARTS.fetch_add(1, Ordering::Relaxed);
            SEND_CALLS.fetch_add(calls, Ordering::Relaxed);
        };
        if send_jobs == 1 {
            for part in parts {
                crate::compute::timed_part(|| counted_send(0, part));
            }
            return;
        }
        compute.scope(|scope| {
            let counted_send = &counted_send;
            for (index, part) in parts.into_iter().enumerate() {
                scope.spawn(move || counted_send(index * per_range, part));
            }
        });
    }
}

/// A player on the way into a world.
pub(crate) struct Arrival {
    pub(crate) uuid: u128,
    pub(crate) profile: GameProfile,
    pub(crate) client: ClientInformation,
    pub(crate) game_mode: GameMode,
    pub(crate) sink: Arc<dyn PacketSink>,
    pub(crate) inbound: soulshale_protocol::InboundReceiver,
    pub(crate) memory_connection: bool,
    /// A virtual connection (test bot, Bedrock player): no chat session, chat is unsigned.
    pub(crate) virtual_connection: bool,
    pub(crate) saved: Option<player_data::PlayerData>,
    /// The statistics file.
    pub(crate) stats: Option<String>,
    /// The advancements file.
    pub(crate) advancements: Option<String>,
    pub(crate) address: String,
    pub(crate) inbox: Arc<Mutex<ChatInbox>>,
    /// Transferred from another server: no `server_data` at join.
    pub(crate) transferred: bool,
    /// Protocol, brand and packet counts of a network connection.
    pub(crate) details: Option<Arc<soulshale_net::ClientDetails>>,
    /// Where a plugin puts a new player (`PLAYER_SPAWN_LOCATION`).
    pub(crate) spawn_at: Option<SpawnAt>,
}

impl Arrival {
    /// A player the previous server process handed over (`restart.keep-players`): how long
    /// the restart took for it. It joins without a join message.
    pub(crate) fn resumed(&self) -> Option<std::time::Duration> {
        self.details.as_ref().and_then(|d| d.resumed())
    }
}

/// "<name> joined the game" with the player's display name.
pub(crate) fn joined_message(
    global: &crate::global::Global,
    name: &str,
    uuid: u128,
) -> soulshale_protocol::text::Component {
    soulshale_game::player::join::joined_message(crate::scoreboard::display_name(
        global, name, uuid,
    ))
}

/// The players' side of a world.
pub(crate) struct WorldPlayers {
    pub(crate) level: LevelInfo,
    /// A plugin's own spawn of the default world's Nether or End (Paper's level overrides);
    /// the server's respawn data stays untouched.
    pub(crate) own_spawn: Option<soulshale_storage::level_dat::Spawn>,
    store: PlayerDataStore,
    view_distance: i32,
    leaving: Vec<(EntityId, Option<Box<Component>>)>,
    /// Players that left this tick; their tab list entries go after the entity removal.
    left: Vec<u128>,
    /// Players with chat or command requests this tick.
    chatting: Vec<EntityId>,
    /// Dead players that asked to respawn this tick.
    respawns: Vec<EntityId>,
    /// `debug.session-recording` (overworld only).
    pub(crate) recording: crate::session_recording::SessionRecording,
    /// The locator bar.
    waypoints: crate::waypoints::Waypoints,
    /// The attribute updates of equipment changes, sent with the next tick's entity tracking
    /// (`ServerEntity.sendDirtyEntityData`).
    dirty_attributes: Vec<(
        EntityId,
        soulshale_protocol::packets::play::clientbound::UpdateAttributes,
    )>,
    /// The collisions of the players' moves, worked out ahead on the tick phase threads (by
    /// player row; empty while the packets are handled on one thread).
    moves_ahead: Vec<soulshale_game::player::movement::MovesAhead>,
    /// The structure lookups of the advancement checks, kept from tick to tick.
    structures: crate::progress::StructureCaches,
}

fn chunk_of(pos: Vec3) -> ChunkPos {
    ChunkPos::new(
        soulshale_base::math::floor(pos.x) >> 4,
        soulshale_base::math::floor(pos.z) >> 4,
    )
}

impl WorldPlayers {
    pub(crate) fn new(level: LevelInfo, store: PlayerDataStore) -> WorldPlayers {
        WorldPlayers {
            view_distance: level.view_distance,
            level,
            own_spawn: None,
            store,
            leaving: Vec::new(),
            left: Vec::new(),
            chatting: Vec::new(),
            respawns: Vec::new(),
            dirty_attributes: Vec::new(),
            moves_ahead: Vec::new(),
            structures: crate::progress::StructureCaches::default(),
            recording: crate::session_recording::SessionRecording::default(),
            waypoints: crate::waypoints::Waypoints::default(),
        }
    }

    /// Ticks between two position updates on the locator bar
    /// (`performance.crowd.waypoint-interval`).
    pub(crate) fn set_waypoint_interval(&mut self, interval: u8) {
        self.waypoints.interval = interval;
    }

    /// The players that asked to respawn since the last call.
    pub(crate) fn take_respawns(&mut self) -> Vec<EntityId> {
        std::mem::take(&mut self.respawns)
    }

    /// The world's view distance in chunks.
    pub(crate) fn view_distance(&self) -> i32 {
        self.view_distance
    }

    /// Changes the world's view distance; every player's view follows in the next tick.
    pub(crate) fn set_view_distance(&mut self, distance: i32) {
        self.view_distance = distance;
    }

    /// Spawn protection of this world for the game's `Level::may_interact`: its square and
    /// the operators among the world's players.
    pub(crate) fn level_spawn_protection(
        &self,
        global: &Global,
        level: &Level,
    ) -> soulshale_game::level::SpawnProtection {
        let p = self.spawn_protection(global, level);
        if !p.active {
            return soulshale_game::level::SpawnProtection::default();
        }
        let operators = level
            .entities
            .all_players()
            .map(|(id, _)| id)
            .filter(|&id| {
                level
                    .entities
                    .store
                    .get(id)
                    .is_some_and(|e| crate::commands::permission_level(global, e.uuid()) > 0)
            })
            .collect();
        soulshale_game::level::SpawnProtection {
            area: Some((p.x, p.z, p.radius)),
            operators,
        }
    }

    /// The player part of the entity tick (`ServerPlayer.tick`).
    pub(crate) fn tick_entities(&mut self, entities: &mut Entities) {
        for (_, player) in entities.all_players_mut() {
            player.connection.movement.tick_client_load_timeout();
        }
        crate::spectator::tick(entities);
    }

    /// `ChunkMap.tick`: one chunk batch per player ([`ChunkPackets::send`]).
    pub(crate) fn send_chunks(
        entities: &mut Entities,
        packets: &mut ChunkPackets,
        (chunks, block_entities): (&Chunks, &soulshale_game::level::BlockEntities),
        compute: &Compute,
    ) {
        let mut players: Vec<(_, &dyn PacketSink)> = entities
            .all_players_mut()
            .map(|(_, player)| {
                let connection = &mut player.connection;
                (&mut connection.chunks, connection.sink.as_ref())
            })
            .collect();
        packets.send(&mut players, chunks, block_entities, compute);
    }

    /// Writes what was queued for a player just placed (it may be placed between ticks). With
    /// `fast_fill` (`performance.chunks.fast-view-fill`) its first chunk batch goes out with it,
    /// not with the world's next tick; also `min-chunks-per-tick` and `player-max-send-rate`.
    pub(crate) fn send_first_chunks(
        entities: &mut Entities,
        player: EntityId,
        source: &dyn ChunkSource,
        rules: &soulshale_config::ChunkRules,
    ) {
        if let Some(player) = entities.player_mut(player) {
            let connection = &mut player.connection;
            connection.chunks.set_pacing(rules);
            if rules.fast_view_fill {
                connection
                    .chunks
                    .send_next_chunks(source, connection.sink.as_ref());
            }
            connection.sink.flush();
        }
    }

    /// Whether `chunk` is in view of `player` but not sent yet.
    pub(crate) fn chunk_pending(entities: &Entities, player: EntityId, chunk: ChunkPos) -> bool {
        entities
            .player(player)
            .is_some_and(|p| p.connection.chunks.is_pending(chunk))
    }

    /// Sends the tracker's updates: each encoded once, then copied into one batch per viewer
    /// and tick, which is queued as a single entry ([`FanOut`]).
    /// The attribute updates of the last tick's equipment changes to the players and those
    /// tracking them.
    pub(crate) fn send_dirty_attributes(
        &mut self,
        entities: &Entities,
        tracker: &dyn soulshale_world::tracking::EntityTracker,
    ) {
        for (id, packet) in self.dirty_attributes.drain(..) {
            let packet = SharedPacket::of(&packet);
            if let Some(p) = entities.player(id) {
                p.connection.sink.send_shared(&packet);
            }
            for viewer in tracker.seen_by(id) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
        }
    }

    pub(crate) fn send_entity_updates(
        entities: &Entities,
        updates: &TrackerOutput,
        compute: &Compute,
        fan_out: &mut FanOut,
        tap: &PacketTap,
    ) {
        fan_out.run(entities, updates, compute, tap);
    }
}

/// The keys of a player data file that only exist for some live states: dropped before the
/// live state is written, so a stale value never stays.
const LIVE_KEYS: [&str; 17] = [
    "Tags",
    "equipment",
    PERSISTENT_DATA,
    "previousPlayerGameType",
    "LastDeathLocation",
    "active_effects",
    "respawn",
    "entered_nether_pos",
    "RootVehicle",
    "sleeping_pos",
    "TicksFrozen",
    "current_explosion_impact_pos",
    "last_explosion_impact_pos",
    "last_hurt_by_mob",
    "ticks_since_last_hurt_by_mob",
    "last_hurt_by_player",
    "last_hurt_by_player_memory_time",
];

/// What the block and item handling of a tick needs from the world.
pub(crate) struct WorldBlocks<'a> {
    pub(crate) effects: &'a mut LevelEffects,
    pub(crate) tracker: &'a dyn EntityTracker,
}

/// `isUnderSpawnProtection` of one world for one tick.
#[derive(Clone, Copy, Debug)]
struct SpawnProtection {
    /// Overworld, a radius above 0 and at least one operator.
    active: bool,
    x: i32,
    z: i32,
    radius: i32,
}

impl SpawnProtection {
    /// Whether a non-operator may not change the block at `pos`.
    fn protects(self, pos: BlockPos, op: bool) -> bool {
        if !self.active || op {
            return false;
        }
        let dx = pos.x.saturating_sub(self.x).saturating_abs();
        let dz = pos.z.saturating_sub(self.z).saturating_abs();
        dx.max(dz) <= self.radius
    }
}

/// The acting player for the block and item handlers.
fn actor_of(
    entity: &EntityRef<'_>,
    game_mode: GameMode,
    survival: &Survival,
    inventory: &soulshale_game::inventory::PlayerInventory,
    global: &Global,
    chunks: &Chunks,
) -> Actor {
    let permission_level = crate::commands::permission_level(global, entity.uuid());
    player_actor(
        entity,
        game_mode,
        survival,
        inventory,
        permission_level,
        chunks,
    )
}

/// The player as the packet handlers see it: eye height of its pose, eyes in water, mining
/// speed effects. The scenario harness builds its packet-level players' actor with it too.
pub fn player_actor(
    entity: &EntityRef<'_>,
    game_mode: GameMode,
    survival: &Survival,
    inventory: &soulshale_game::inventory::PlayerInventory,
    permission_level: u8,
    chunks: &Chunks,
) -> Actor {
    let effects = &survival.effects;
    let pose = entity.pose();
    // `Player.getDefaultDimensions(pose).eyeHeight()`.
    // Eye heights are floats in Vanilla (`EntityDimensions.eyeHeight`).
    let eye_height = f64::from(match pose {
        Pose::Crouching => 1.27f32,
        Pose::Swimming | Pose::FallFlying | Pose::SpinAttack => 0.4,
        Pose::Sleeping | Pose::Dying => 0.2,
        _ => 1.62,
    });
    let pos = entity.pos();
    // `Entity.updateFluidOnEyes`: the water at `getEyeY() - 0.11111111F` reaches above it
    // (`FluidState.getHeight`: a full block below water).
    let eye_y = pos.y + eye_height - f64::from(0.111_111_11_f32);
    let eye = BlockPos::new(
        soulshale_base::math::floor(pos.x),
        soulshale_base::math::floor(eye_y),
        soulshale_base::math::floor(pos.z),
    );
    let fluid_at = |p: BlockPos| {
        chunks
            .block(p)
            .map_or(soulshale_data::fluid::FluidState::EMPTY, |s| {
                soulshale_data::block::BlockState(s).fluid_state()
            })
    };
    let water =
        |f: soulshale_data::fluid::FluidState| !f.is_empty() && matches!(f.info().fluid, 1 | 2);
    let fluid = fluid_at(eye);
    let eyes_in_water = water(fluid) && {
        let height = if water(fluid_at(BlockPos::new(eye.x, eye.y + 1, eye.z))) {
            1.0
        } else {
            fluid.info().own_height
        };
        f64::from(eye.y) + f64::from(height) > eye_y
    };
    let flags = entity.flags();
    Actor {
        entity: Some(entity.id()),
        network_id: entity.network_id().0,
        uuid: entity.uuid(),
        pos,
        eye_height,
        y_rot: entity.rot().y_rot,
        x_rot: entity.rot().x_rot,
        on_ground: flags.contains(EntityFlags::ON_GROUND),
        sneaking: flags.contains(EntityFlags::CROUCHING),
        game_mode,
        abilities: survival.abilities,
        permission_level,
        eyes_in_water,
        dig_speed: effects
            .has_dig_speed()
            .then(|| effects.dig_speed_amplification()),
        mining_fatigue: effects.amplifier(soulshale_game::effect::MobEffect::MINING_FATIGUE),
        respawn_here: None,
        leads_mobs: false,
        ranges: soulshale_game::player::play::interaction_ranges(inventory, game_mode),
        own_mining: soulshale_game::player::play::own_mining(&effects.modifiers),
        luck: effects.attribute(soulshale_game::effect::attribute::Attribute::LUCK, 0.0) as f32,
        dead: survival.is_dead_or_dying(),
        vanished: false,
    }
}

fn body_of(entities: &Entities, id: EntityId) -> Body {
    match entities.store.get(id) {
        Some(e) => Body {
            pos: e.pos(),
            velocity: e.velocity(),
            y_rot: e.rot().y_rot,
            x_rot: e.rot().x_rot,
            on_ground: e.flags().contains(EntityFlags::ON_GROUND),
            horizontal_collision: false,
            fall_flying: false,
        },
        None => Body {
            pos: Vec3::ZERO,
            velocity: Vec3::ZERO,
            y_rot: 0.0,
            x_rot: 0.0,
            on_ground: false,
            horizontal_collision: false,
            fall_flying: false,
        },
    }
}

mod game_mode;
mod pearls;

pub(crate) use game_mode::{game_mode_by_id, game_mode_id};

#[cfg(test)]
mod gate_tests;
