//! Survival in a world: weather and game time, the players' survival tick, their moves, death
//! and respawn, lightning, and the delivery of what the survival logic sends to other players.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    reason = "Vanilla's numeric casts: `as` truncates, saturates and rounds like Java's primitive conversions"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use soulshale_base::hash::FxHashMap;
use soulshale_base::random::LegacyRandom;
use soulshale_base::{BlockPos, ChunkPos, Vec3};
use soulshale_chunk::HeightmapKind;
use soulshale_data::block::BlockState;
use soulshale_game::block::weather::Climate;
use soulshale_game::entities::Entities;
use soulshale_game::level::block_entity::BlockEntity;
use soulshale_game::portal::PortalKind;
use soulshale_game::survival::Effect;
use soulshale_game::survival::blocks::BlockAccess;
use soulshale_game::survival::player::{self, Env, TickResult};
use soulshale_game::survival::rules::{Difficulty, GameRules, Rule};
use soulshale_game::survival::weather::{LevelWeather, WeatherPacket};
use soulshale_protocol::SharedPacket;
use soulshale_protocol::compress::Codec;
use soulshale_protocol::frame::encode_frame;

use soulshale_protocol::packets::play::clientbound::{
    ChangeDifficulty, ClockUpdate, GameEvent, RemoveEntities, SetTime,
};
use soulshale_protocol::tap::BatchMark;
use soulshale_protocol::text::Component;
use soulshale_protocol::types::VarIntList;
use soulshale_world::chunks::Chunks;
use soulshale_world::entity::EntityId;

use crate::compute::Compute;
use crate::global::Global;
use crate::level::LevelState;

mod deliver;
#[allow(
    unused_imports,
    reason = "re-exports the split-off items to the sibling modules"
)]
pub use deliver::*;

/// Block access of a world's loaded chunks.
pub(crate) struct WorldBlocks<'a>(pub(crate) &'a Chunks);

impl BlockAccess for WorldBlocks<'_> {
    #[inline]
    fn block_state(&self, pos: BlockPos) -> Option<BlockState> {
        self.0.block(pos).map(BlockState)
    }

    #[inline]
    fn stamp(&self) -> Option<u64> {
        Some(self.0.change_epoch())
    }

    fn block_states_in(&self, min: BlockPos, max: BlockPos, f: &mut dyn FnMut(Option<BlockState>)) {
        self.0.blocks_in(min, max, |state| f(state.map(BlockState)));
    }
}

/// Walks worked out ahead on the tick phase threads, of both kinds ([`inside_ahead`] here and
/// the pressure plates' in [`crate::world::ServerWorld::players_inside_blocks`]); a part adds
/// its own players' walks once, after its last player.
static WALKS_WORKED_OUT: AtomicU64 = AtomicU64::new(0);

/// Adds the walks one part worked out ahead.
pub(crate) fn note_walks_worked_out(walks: u64) {
    WALKS_WORKED_OUT.fetch_add(walks, Ordering::Relaxed);
}

/// How many walks have been worked out ahead on the tick phase threads since the last read.
///
/// The counter is process-wide and never reset; take the difference between two reads. What
/// the players' ticks made of them is in [`soulshale_game::survival::inside::walk_ahead_stats`].
pub fn walks_worked_out() -> u64 {
    WALKS_WORKED_OUT.load(Ordering::Relaxed)
}

/// The players' walks through the blocks of their tick (`applyEffectsFromBlocks`) worked out
/// ahead into `out` (by partition and player row), in parallel against the blocks as they are now; each
/// player's tick takes its walk only for the same way while the blocks are unchanged.
fn inside_ahead(
    compute: &Compute,
    entities: &soulshale_game::entities::Entities,
    blocks: &WorldBlocks<'_>,
    facts: &soulshale_game::survival::blocks::BlockFacts,
    out: &mut Vec<Vec<soulshale_game::survival::blocks::InsideAhead>>,
) {
    let store = &entities.store;
    out.resize_with(entities.parts().len(), Vec::new);
    for (p, out) in entities.parts().iter().zip(out.iter_mut()) {
        let (ids, rows) = p.players.rows();
        out.resize_with(rows.len(), Default::default);
        inside_ahead_part(compute, store, blocks, facts, ids, rows, out);
    }
}

/// [`inside_ahead`] of the players of one partition.
fn inside_ahead_part(
    compute: &Compute,
    store: &soulshale_world::entity::EntityStore,
    blocks: &WorldBlocks<'_>,
    facts: &soulshale_game::survival::blocks::BlockFacts,
    ids: &[EntityId],
    rows: &[soulshale_game::player::PlayerData],
    out: &mut [soulshale_game::survival::blocks::InsideAhead],
) {
    compute.parts(out, crate::players::ahead_part(), |offset, part| {
        // Summed here and added once per part: a part that touched a shared atomic per player
        // would measure its own contention.
        let mut walked = 0u64;
        for (out, (id, player)) in part
            .iter_mut()
            .zip(ids[offset..].iter().zip(&rows[offset..]))
        {
            out.clear();
            let Some(e) = store.get(*id) else {
                continue;
            };
            walked += u64::from(soulshale_game::survival::blocks::inside_blocks_ahead(
                blocks,
                facts,
                e.dims(),
                player.survival.fall_distance > 2.5,
                &player.connection.movement.path,
                e.pos(),
                out,
            ));
        }
        note_walks_worked_out(walked);
    });
}

/// What the players' tick asks of the world's portals.
#[derive(Debug, Default)]
pub(crate) struct PortalRequests {
    /// Players that go through a portal now: the portal and the block it entered.
    pub(crate) travels: Vec<(EntityId, PortalKind, BlockPos)>,
    /// Gateways that took a player this tick and start their cooldown.
    pub(crate) gateways: Vec<BlockPos>,
}

/// The survival state of one world.
#[derive(Debug)]
pub(crate) struct WorldSurvival {
    pub(crate) weather: LevelWeather,
    /// `canHaveWeather` ([`crate::dimensions::Dimensions::can_have_weather`]).
    can_have_weather: bool,
    /// The overworld advances the game time.
    ticks_time: bool,
    pub(crate) effects: Vec<Effect>,
    /// Game events of the delivered effects, posted by the world (`ServerWorld`) to its
    /// listeners.
    pub(crate) game_events: Vec<PendingGameEvent>,
    weather_out: Vec<WeatherPacket>,
    /// The world's biomes for `isRainingAt`, shared with the level.
    climate: Option<Arc<Climate>>,
    pub(crate) min_y: i32,
    /// Paper's void damage of the world (a copy of the level's, set with it).
    pub(crate) void_damage: soulshale_game::level::VoidDamage,
    /// `logicalHeight` of the dimension type.
    pub(crate) logical_height: i32,
    /// Tracking range of players in blocks.
    player_range: i32,
    /// Player rows by chunk, rebuilt when effects are delivered.
    grid: FxHashMap<ChunkPos, Vec<u32>>,
    /// The players by row while effects are delivered.
    receivers: Vec<Receiver>,
    scratch: Vec<EntityId>,
    /// The players of a tick (reused).
    ticking: Vec<EntityId>,
    /// The players' walks through the blocks of their tick, worked out ahead on the tick
    /// phase threads (by partition and player row; empty with one thread).
    inside_ahead: Vec<Vec<soulshale_game::survival::blocks::InsideAhead>>,
    /// The delivered packets per receiver.
    outgoing: Outgoing,
    /// The compute pool for the parallel delivery to crowds (set by the world's tick).
    pub(crate) compute: Option<Compute>,
    /// What holds a player's place while plugins see the world from its tick (kept while
    /// plugins listen to damage events).
    lend_spares: Option<player::LendSpares>,
}

/// Receivers from which effects are delivered in parallel parts (fewer: on the tick thread).
const PARALLEL_RECEIVERS: usize = 256;
/// Pairs (effect, receiver) from which a delivery runs in parallel parts: below, splitting
/// costs more than it saves.
const PARALLEL_PAIRS: usize = 128 * 1024;
/// Receivers per part of a parallel delivery at least.
const RECEIVERS_PER_PART: usize = 128;

/// Whom a packet effect of a parallel delivery reaches (see [`WorldSurvival::deliver`]).
#[derive(Clone, Copy, Debug)]
enum Reach {
    /// The players tracking `entity` at `pos` (in `chunk`), and its own row if given.
    Tracking {
        entity: EntityId,
        pos: Vec3,
        chunk: ChunkPos,
        own_row: Option<u32>,
        /// `entity` is a vanished player: only receivers that see vanished players.
        hidden: bool,
    },
    /// The players within `range` of `pos` but `except`.
    Nearby {
        pos: Vec3,
        range: f64,
        except: Option<EntityId>,
        /// `except` is a vanished player (what it causes): only receivers that see vanished
        /// players.
        hidden: bool,
    },
    /// The player in `row`.
    Row(u32),
}

/// A player as a receiver of delivered effects.
#[derive(Clone, Copy, Debug)]
struct Receiver {
    /// Its view (`entity` is the player).
    view: soulshale_world::tracking::Viewer,
    /// Its position; `None` if it has no entity.
    pos: Option<Vec3>,
    /// It sees vanished players.
    sees: bool,
}

/// The packets of one delivery, queued per receiver as one batch: each packet is framed
/// (and compressed) once and its frame copied to the batches of its receivers, so a crowd
/// costs one queue entry per receiver instead of one per packet and receiver.
#[derive(Debug, Default)]
struct Outgoing {
    threshold: Option<usize>,
    codec: Codec,
    /// The frame of the packet being delivered (empty: it could not be framed).
    frame: Vec<u8>,
    /// Frames by player row.
    batches: Vec<Vec<u8>>,
    /// The frames of a parallel delivery.
    arena: Vec<u8>,
    /// Rows with frames, in the order they got their first one.
    rows: Vec<u32>,
}

impl Outgoing {
    /// Starts a delivery to the players of `entities`.
    fn begin(&mut self, entities: &Entities) {
        self.threshold = entities
            .all_players()
            .next()
            .and_then(|(_, player)| player.connection.sink.frame_threshold());
        if self.batches.len() < entities.player_count() {
            self.batches.resize_with(entities.player_count(), Vec::new);
        }
    }

    /// Frames the packet that the next [`Outgoing::send`] calls deliver.
    fn packet(&mut self, packet: &SharedPacket) {
        self.frame.clear();
        if encode_frame(
            packet.body(),
            self.threshold,
            &mut self.codec,
            &mut self.frame,
        )
        .is_err()
        {
            self.frame.clear();
        }
    }

    /// Queues the current packet for the player `id`.
    fn send(&mut self, entities: &Entities, id: EntityId, packet: &Arc<SharedPacket>) {
        if let Some(row) = entities.player_index(id) {
            self.send_row(entities, row, packet);
        }
    }

    /// Queues the current packet for the player in `row`.
    fn send_row(&mut self, entities: &Entities, row: u32, packet: &Arc<SharedPacket>) {
        match self.batches.get_mut(row as usize) {
            Some(batch) if !self.frame.is_empty() => {
                if batch.is_empty() {
                    self.rows.push(row);
                }
                batch.extend_from_slice(&self.frame);
            }
            _ => {
                // Not framed: queue it on its own after what is batched for the player.
                self.flush_row(entities, row);
                if let Some(player) = entities.player_at_index(row) {
                    player.connection.sink.send_shared(packet);
                }
            }
        }
    }

    fn flush_row(&mut self, entities: &Entities, row: u32) {
        let Some(batch) = self.batches.get_mut(row as usize) else {
            return;
        };
        if batch.is_empty() {
            return;
        }
        let frames = std::mem::take(batch);
        if let Some(player) = entities.player_at_index(row) {
            player
                .connection
                .sink
                .send_batch(frames, self.threshold, BatchMark::UNKNOWN);
        }
        self.rows.retain(|&r| r != row);
    }

    /// Queues the batches: before anything else is sent to the players and at the end.
    fn flush(&mut self, entities: &Entities) {
        for row in self.rows.drain(..) {
            let Some(batch) = self.batches.get_mut(row as usize) else {
                continue;
            };
            let frames = std::mem::take(batch);
            if let Some(player) = entities.player_at_index(row) {
                player
                    .connection
                    .sink
                    .send_batch(frames, self.threshold, BatchMark::UNKNOWN);
            }
        }
    }
}

/// `Level.isRainingAt` without the sky light test (the heightmap test covers it outside of
/// caves and under transparent blocks).
pub(crate) fn raining_at(
    chunks: &Chunks,
    climate: Option<&Climate>,
    weather: &LevelWeather,
    pos: BlockPos,
) -> bool {
    if !weather.is_raining() {
        return false;
    }
    let Some(chunk) = chunks.chunk(pos.chunk()) else {
        return false;
    };
    let Some(heights) = chunk.chunk.heightmaps().get(HeightmapKind::MotionBlocking) else {
        return false;
    };
    let top = heights.get((pos.x & 15) as u32, (pos.z & 15) as u32) as i32 + chunk.chunk.min_y();
    if top > pos.y {
        return false;
    }
    let Some(climate) = climate else {
        return true;
    };
    let biome = climate
        .manager
        .get_biome(pos.x, pos.y, pos.z, &mut |qx: i32, qy: i32, qz: i32| {
            noise_biome(chunks, qx, qy, qz)
        });
    let data = climate.biomes.get(biome);
    data.has_precipitation && data.warm_enough_to_rain(pos.x, pos.y, pos.z, climate.sea_level)
}

/// `getNoiseBiome` of the loaded chunks; the quart height is clamped to the chunk.
fn noise_biome(chunks: &Chunks, qx: i32, qy: i32, qz: i32) -> u16 {
    let Some(chunk) = chunks.chunk(ChunkPos::new(qx >> 2, qz >> 2)) else {
        return 0;
    };
    let sections = chunk.chunk.biome_sections();
    let min_quart = chunk.chunk.min_section() * 4;
    let count = i32::try_from(sections.len()).unwrap_or(0);
    let qy = qy.clamp(min_quart, min_quart + count * 4 - 1);
    let index = usize::try_from((qy - min_quart) >> 2).unwrap_or(0);
    sections.get(index).map_or(0, |s| {
        s.biome((qx & 3) as u32, (qy & 3) as u32, (qz & 3) as u32)
    })
}

fn chunk_of(pos: Vec3) -> ChunkPos {
    ChunkPos::new(
        soulshale_base::math::floor(pos.x) >> 4,
        soulshale_base::math::floor(pos.z) >> 4,
    )
}

/// `Difficulty` of `server.properties`.
pub(crate) fn difficulty(d: soulshale_config::Difficulty) -> Difficulty {
    match d {
        soulshale_config::Difficulty::Peaceful => Difficulty::Peaceful,
        soulshale_config::Difficulty::Easy => Difficulty::Easy,
        soulshale_config::Difficulty::Normal => Difficulty::Normal,
        soulshale_config::Difficulty::Hard => Difficulty::Hard,
    }
}

/// `ClientboundChangeDifficultyPacket`.
pub(crate) fn change_difficulty(level: &LevelState) -> ChangeDifficulty {
    ChangeDifficulty {
        difficulty: level.difficulty().id(),
        locked: level.difficulty_locked(),
    }
}

/// The current `set_time` with all clocks (`createFullSyncPacket`).
pub(crate) fn full_time_sync(level: &LevelState) -> SetTime {
    let advance = level.rules().bool(Rule::ADVANCE_TIME);
    level.clocks().full_sync(level.game_time(), advance)
}

/// The `set_time` after `clock` changed.
pub(crate) fn clock_update(level: &LevelState, clock: usize) -> SetTime {
    let advance = level.rules().bool(Rule::ADVANCE_TIME);
    level
        .clocks()
        .update_packet(clock, level.game_time(), advance)
}

/// `forceGameTimeSynchronization`: the game time without clocks.
pub(crate) fn game_time_sync(level: &LevelState) -> SetTime {
    SetTime {
        game_time: level.game_time(),
        clocks: Vec::<ClockUpdate>::new(),
    }
}

/// The entities between the steps of a player's tick (`env.lend` is set while players tick).
#[allow(clippy::expect_used, reason = "`env.lend` is set while players tick")]
fn lent<R>(env: &mut Env<'_>, f: impl FnOnce(&mut Entities, &mut Env<'_>) -> R) -> R {
    let lend = env.lend.take().expect("the players' world is lent");
    let r = f(lend.entities(), env);
    env.lend = Some(lend);
    r
}

impl WorldSurvival {
    pub(crate) fn new(
        dimension: &str,
        can_have_weather: bool,
        level: &LevelState,
        (min_y, _height): (i32, u32),
        logical_height: i32,
        player_range: i32,
        climate: Option<Climate>,
    ) -> WorldSurvival {
        let overworld = dimension == "minecraft:overworld";
        WorldSurvival {
            weather: if can_have_weather {
                LevelWeather::prepare(&level.weather())
            } else {
                LevelWeather::default()
            },
            can_have_weather,
            ticks_time: overworld,
            effects: Vec::new(),
            game_events: Vec::new(),
            weather_out: Vec::new(),
            climate: climate.map(Arc::new),
            min_y,
            void_damage: soulshale_game::level::VoidDamage::default(),
            logical_height,
            player_range: player_range.max(0),
            grid: FxHashMap::default(),
            receivers: Vec::new(),
            scratch: Vec::new(),
            ticking: Vec::new(),
            inside_ahead: Vec::new(),
            outgoing: Outgoing::default(),
            compute: None,
            lend_spares: None,
        }
    }

    /// The world's biomes, shared with the level.
    pub(crate) fn climate(&self) -> Option<&Arc<Climate>> {
        self.climate.as_ref()
    }

    /// The weather packets for a player entering this world.
    pub(crate) fn join_weather(&self) -> Vec<GameEvent> {
        self.weather.join_packets()
    }

    /// `advanceWeatherCycle` and `tickTime`, at the start of the world tick when it runs.
    /// Every world that can have weather advances the server's shared timers with its own
    /// level random (in Vanilla's level order when the dimensions tick one after another).
    pub(crate) fn tick_level(
        &mut self,
        world: &mut soulshale_game::level::Level,
        global: &Global,
        dimension: &str,
    ) {
        let (entities, _, random) = world.entity_parts();
        let level = &global.level;
        let advance = level.rules().bool(Rule::ADVANCE_WEATHER);
        self.weather_out.clear();
        if self.can_have_weather {
            if advance && global.plugins.wants(soulshale_abi::event::WEATHER_CHANGE) {
                weather_change_event(global, dimension, random);
                let mut data = level.weather();
                self.weather
                    .advance(Some(&mut data), false, random, &mut self.weather_out);
            } else {
                let mut data = level.weather();
                self.weather
                    .advance(Some(&mut data), advance, random, &mut self.weather_out);
            }
        } else {
            self.weather
                .advance(None, advance, random, &mut self.weather_out);
        }
        let own_weather = if self.weather_out.is_empty() {
            None
        } else {
            global.players.own_weather_players()
        };
        for packet in self.weather_out.drain(..) {
            match packet {
                WeatherPacket::World(event) => {
                    let shared = SharedPacket::of(&event);
                    for (id, p) in entities.all_players() {
                        if let Some(own) = &own_weather
                            && entities
                                .store
                                .get(id)
                                .is_some_and(|e| own.contains(&crate::player_list::Uuid(e.uuid())))
                        {
                            continue;
                        }
                        p.connection.sink.send_shared(&shared);
                    }
                }
                WeatherPacket::All(event) => global.players.broadcast_weather(&event),
            }
        }
        if self.ticks_time {
            level
                .game_time
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// The survival `Env` over this world's state; `random` is the level random
    /// ([`soulshale_game::level::Level::lend_random`] while the level is borrowed).
    #[allow(clippy::too_many_arguments, reason = "split borrows of world state")]
    pub(crate) fn env<'a>(
        &'a mut self,
        random: &'a mut LegacyRandom,
        level: &'a LevelState,
        rules: &'a GameRules,
        blocks: &'a dyn BlockAccess,
        raining_at: &'a dyn Fn(BlockPos) -> bool,
        dimension: &'a str,
        enter_gateway: &'a mut dyn FnMut(BlockPos) -> bool,
        hooks: &'a dyn soulshale_game::hooks::GameHooks,
        display_name: &'a dyn Fn(&str, u128) -> Component,
        entity_team: &'a dyn Fn(&str) -> Option<soulshale_game::scoreboard::TeamFacts>,
    ) -> Env<'a> {
        Env {
            types: &level.damage_types,
            facts: &level.block_facts,
            blocks,
            rules,
            difficulty: level.difficulty(),
            game_time: level.game_time(),
            min_y: self.min_y,
            logical_height: self.logical_height,
            dimension,
            raining_at,
            border: None,
            void_damage: self.void_damage,
            enter_gateway,
            random,
            out: &mut self.effects,
            hooks,
            hook_world: soulshale_game::hooks::HookWorld::NONE,
            display_name,
            entity_team,
            inside_ahead: &[],
            lend: None,
        }
    }

    /// The accepted moves of every player: jump exhaustion, fall damage and movement
    /// exhaustion (`handleMovePlayer`).
    pub(crate) fn moves(
        &mut self,
        world: &mut soulshale_game::level::Level,
        global: &Global,
        dimension: &str,
    ) {
        let level = &global.level;
        let rules = level.rules().clone();
        let mut random = world.lend_random();
        // The entities are lent to the moves: the plugins' damage events (fall damage) see
        // the world.
        let mut ents = std::mem::take(&mut world.entities);
        let mut ids = std::mem::take(&mut self.ticking);
        ids.clear();
        ids.extend(
            ents.all_players()
                .filter(|(_, d)| !d.connection.movement.moves.is_empty())
                .map(|(id, _)| id),
        );
        let mut gone = false;
        {
            let world: &soulshale_game::level::Level = world;
            let chunks = &world.chunks;
            let blocks = WorldBlocks(chunks);
            let (weather, climate) = (self.weather, self.climate.clone());
            let raining = |pos| raining_at(chunks, climate.as_deref(), &weather, pos);
            let mut no_gateway = |_| false;
            let hooks = crate::plugins::Hooks::of(global, dimension);
            let names = |name: &str, uuid| crate::scoreboard::display_name(global, name, uuid);
            let teams = |holder: &str| crate::scoreboard::entity_team(global, holder);
            let mut spares = self.lend_spares.take();
            let mut lend = player::PlayerLend::new(world, &mut ents, &hooks, &mut spares);
            {
                let mut env = self.env(
                    &mut random,
                    level,
                    &rules,
                    &blocks,
                    &raining,
                    dimension,
                    &mut no_gateway,
                    &hooks,
                    &names,
                    &teams,
                );
                env.lend = Some(&mut lend);
                for &id in &ids {
                    gone |= player::with_player(&mut env, id, player::apply_moves).is_none();
                }
            }
            self.lend_spares = spares;
        }
        if gone {
            let (store, parts) = ents.split_parts();
            for (id, data) in parts.iter_mut().flat_map(|p| p.players.iter_mut()) {
                if !store.contains(id) {
                    data.connection.movement.moves.clear();
                }
            }
        }
        self.ticking = ids;
        world.entities = ents;
        world.restore_random(random);
        self.deliver(world, global);
    }

    /// `ServerPlayer.tick`'s `wardenSpawnTracker.tick()` of every player, in the entity tick
    /// before the block entities.
    pub(crate) fn tick_warden_spawn_trackers(entities: &mut Entities) {
        for (_, data) in entities.all_players_mut() {
            soulshale_game::block::sculk_shrieker::tick_player_tracker(data);
        }
    }

    /// The entity tick of players (`ServerPlayer.tick`).
    pub(crate) fn tick_entities(&mut self, entities: &mut Entities) {
        for (_, data) in entities.all_players_mut() {
            player::tick_entity(data);
        }
    }

    /// `ServerPlayer.doTick` of every player, in the connection tick. Players whose death
    /// animation ended or whose end credits started disappear for the others; players going
    /// through portals and the gateways they entered go to `portals`.
    pub(crate) fn do_tick(
        &mut self,
        level: &mut soulshale_game::level::Level,
        cx: &mut soulshale_game::mob::MobContext,
        global: &Global,
        dimension: &str,
        portals: &mut PortalRequests,
    ) {
        self.tick_players(level, cx, global, dimension, portals, None);
    }

    /// The rest of the tick of the player `id`, which a portal just brought to this world
    /// (`player::tick_after_portal`).
    pub(crate) fn finish_portal_tick(
        &mut self,
        level: &mut soulshale_game::level::Level,
        cx: &mut soulshale_game::mob::MobContext,
        global: &Global,
        dimension: &str,
        id: EntityId,
    ) {
        self.tick_players(
            level,
            cx,
            global,
            dimension,
            &mut PortalRequests::default(),
            Some(id),
        );
    }

    /// [`Self::do_tick`], or with `arrived` only the rest of that player's tick.
    fn tick_players(
        &mut self,
        world_mut: &mut soulshale_game::level::Level,
        cx: &mut soulshale_game::mob::MobContext,
        global: &Global,
        dimension: &str,
        portals: &mut PortalRequests,
        arrived: Option<EntityId>,
    ) {
        let level = &global.level;
        let rules = level.rules().clone();
        // The players' `pushEntities` and `touch` see the level without its entities, as the
        // mob ticks do.
        let mut ents = std::mem::take(&mut world_mut.entities);
        let mut random = world_mut.lend_random();
        let entities = &mut ents;
        let world: &soulshale_game::level::Level = world_mut;
        let (chunks, block_entities) = (&world.chunks, &world.block_entities);
        let blocks = WorldBlocks(chunks);
        let (weather, climate) = (self.weather, self.climate.clone());
        let raining = |pos| raining_at(chunks, climate.as_deref(), &weather, pos);
        let mut removed = std::mem::take(&mut self.scratch);
        let mut ids = std::mem::take(&mut self.ticking);
        let mut ahead = std::mem::take(&mut self.inside_ahead);
        if arrived.is_none()
            && let Some(compute) = self
                .compute
                .as_ref()
                .filter(|c| crate::players::works_ahead(c, entities.player_count()))
        {
            inside_ahead(compute, entities, &blocks, &level.block_facts, &mut ahead);
        } else if !ahead.is_empty() {
            ahead = Vec::new();
        }
        {
            let hooks = crate::plugins::Hooks::of(global, dimension);
            let names = |name: &str, uuid| crate::scoreboard::display_name(global, name, uuid);
            let teams = |holder: &str| crate::scoreboard::entity_team(global, holder);
            // `EndGatewayBlock.entityInside`: a gateway takes a player unless it cools down,
            // then starts its cooldown (applied after the tick, seen at once by the others).
            let gateways = &mut portals.gateways;
            let mut enter_gateway = |pos: BlockPos| {
                let ready = matches!(
                    block_entities.get(pos),
                    Some(BlockEntity::EndGateway(gateway)) if !gateway.is_cooling_down()
                ) && !gateways.contains(&pos);
                if ready {
                    gateways.push(pos);
                }
                ready
            };
            ids.clear();
            ids.extend(
                entities
                    .all_players()
                    .map(|(id, _)| id)
                    .filter(|&id| arrived.is_none_or(|a| a == id)),
            );
            // The plugins' damage and death events of a ticking player see the world.
            let mut spares = self.lend_spares.take();
            let mut lend = player::PlayerLend::new(world, entities, &hooks, &mut spares);
            {
                let mut env = self.env(
                    &mut random,
                    level,
                    &rules,
                    &blocks,
                    &raining,
                    dimension,
                    &mut enter_gateway,
                    &hooks,
                    &names,
                    &teams,
                );
                env.border = Some(&world.border);
                env.inside_ahead = &ahead;
                env.lend = Some(&mut lend);
                let mut solids = Vec::new();
                for &id in &ids {
                    // The base tick with the effects.
                    let base = player::with_player(&mut env, id, |entity, data, env| {
                        if arrived.is_some() {
                            std::ops::ControlFlow::Continue(player::base_tick_after_portal(
                                entity, data, env,
                            ))
                        } else {
                            player::do_tick_base(entity, data, env)
                        }
                    });
                    let Some(base) = base else {
                        continue;
                    };
                    let result = match base {
                        std::ops::ControlFlow::Break(result) => result,
                        std::ops::ControlFlow::Continue(result) => {
                            // `updatingUsingItem`, then `aiStep` and the rest of the tick.
                            lent(&mut env, |entities, env| {
                                soulshale_game::player::using::tick(entities, env, id);
                                player::client_travel::server_step_solids(
                                    entities,
                                    id,
                                    &mut solids,
                                );
                            });
                            let Some(result) =
                                player::with_player(&mut env, id, |entity, data, env| {
                                    player::do_tick_ai(entity, data, env, result, &solids)
                                })
                            else {
                                continue;
                            };
                            // `pushEntities` and `touch` at the end of the player's `aiStep`;
                            // the world picks up items, arrows and orbs in the connection
                            // tick.
                            lent(&mut env, |entities, env| {
                                soulshale_game::mob::living::player_ai_step_end(
                                    world,
                                    entities,
                                    env,
                                    cx,
                                    id,
                                    |_, _| {},
                                );
                            });
                            let Some(result) =
                                player::with_player(&mut env, id, |entity, data, env| {
                                    tick_end(entity, data, env, result)
                                })
                            else {
                                continue;
                            };
                            result
                        }
                    };
                    // A death protection used in the tick teleports (`teleport_randomly`).
                    lent(&mut env, |entities, env| {
                        soulshale_game::player::chorus::apply_pending_teleports(entities, env, id);
                    });
                    match result {
                        TickResult::Remove | TickResult::Credits => removed.push(id),
                        TickResult::Portal(kind, entry) => portals.travels.push((id, kind, entry)),
                        TickResult::Alive => {}
                    }
                }
            }
            self.lend_spares = spares;
        }
        self.ticking = ids;
        self.inside_ahead = ahead;
        for id in removed.drain(..) {
            // `remove(KILLED)`: the entity leaves the others' view; the player itself stays
            // until it respawns.
            if let Some(entity) = entities.store.get(id) {
                self.effects.push(Effect::Tracking {
                    entity: id,
                    with_self: false,
                    packet: SharedPacket::of(&RemoveEntities {
                        ids: VarIntList(vec![entity.network_id().0]),
                    }),
                });
            }
        }
        self.scratch = removed;
        world_mut.entities = ents;
        world_mut.restore_random(random);
        crate::scoreboard::update_criteria(global, &mut world_mut.entities);
        self.deliver(world_mut, global);
    }

    /// Kills a player (`/kill`) and delivers the effects at once; `random` is the level
    /// random.
    pub(crate) fn kill(
        entities: &mut Entities,
        chunks: Option<&Chunks>,
        random: &mut LegacyRandom,
        global: &Global,
        dimension: &str,
        id: EntityId,
        events: &mut Vec<PendingGameEvent>,
    ) -> bool {
        Self::on_player(
            entities,
            chunks,
            random,
            global,
            dimension,
            id,
            events,
            // `/kill`: `hurtServer(genericKill, Float.MAX_VALUE)`.
            |uuid| {
                let source = soulshale_game::survival::damage::DamageSource::of(
                    global.level.damage_types.generic_kill,
                );
                player::PlayerHurt::new(
                    uuid,
                    source,
                    f32::MAX,
                    (None, None),
                    soulshale_game::survival::combat::SourceNames::default(),
                )
            },
        )
    }

    /// A plugin's `setHealth(0)` of a player: `die(generic)` at once, without a hurt.
    pub(crate) fn die(
        entities: &mut Entities,
        chunks: Option<&Chunks>,
        random: &mut LegacyRandom,
        global: &Global,
        dimension: &str,
        id: EntityId,
        events: &mut Vec<PendingGameEvent>,
    ) -> bool {
        let generic = global.level.damage_types.generic;
        let source = soulshale_game::survival::damage::DamageSource::of(generic);
        if let Some(p) = entities.player_mut(id) {
            if p.survival.is_dead_or_dying() {
                return false;
            }
            p.survival.health = 0.0;
        }
        Self::on_player(
            entities,
            chunks,
            random,
            global,
            dimension,
            id,
            events,
            |uuid| player::PlayerHurt::die(uuid, source),
        )
    }

    /// Hurts a player (`/damage`, `hurtServer`) and delivers the effects at once.
    #[allow(clippy::too_many_arguments, reason = "split borrows of world state")]
    pub(crate) fn hurt(
        entities: &mut Entities,
        chunks: Option<&Chunks>,
        random: &mut LegacyRandom,
        global: &Global,
        dimension: &str,
        id: EntityId,
        source: soulshale_game::survival::damage::DamageSource,
        amount: f32,
        events: &mut Vec<PendingGameEvent>,
    ) -> bool {
        // The causing and direct entities for the plugins' damage and death events.
        let attackers = if global.plugins.wants(soulshale_abi::event::ENTITY_DAMAGE)
            || global.plugins.wants(soulshale_abi::event::PLAYER_DEATH)
        {
            let uuid_of =
                |id: Option<EntityId>| id.and_then(|i| entities.store.get(i)).map(|e| e.uuid());
            (uuid_of(source.cause), uuid_of(source.direct))
        } else {
            (None, None)
        };
        Self::on_player(
            entities,
            chunks,
            random,
            global,
            dimension,
            id,
            events,
            |uuid| {
                player::PlayerHurt::new(
                    uuid,
                    source,
                    amount,
                    attackers,
                    soulshale_game::survival::combat::SourceNames::default(),
                )
            },
        )
    }

    /// Runs `f` on the entities of a level with a survival environment and a mob context
    /// outside the tick (commands acting on any entity); delivers the effects, applies the
    /// world changes that need only the level and removes the discarded entities.
    pub(crate) fn with_entities<R>(
        level: &mut soulshale_game::level::Level,
        global: &Global,
        dimension: &str,
        f: impl FnOnce(
            &soulshale_game::level::Level,
            &mut Entities,
            &mut Env<'_>,
            &mut soulshale_game::mob::MobContext,
        ) -> R,
    ) -> R {
        let state = &global.level;
        let rules = state.rules().clone();
        // The level random, as in the world's tick (`level.random` of Vanilla).
        let mut random = level.lend_random();
        let mut out = Vec::new();
        let mut cx = soulshale_game::mob::MobContext::default();
        let mut ents = std::mem::take(&mut level.entities);
        let r = {
            let level: &soulshale_game::level::Level = level;
            let blocks = WorldBlocks(&level.chunks);
            let raining = |_| false;
            let mut no_gateway = |_| false;
            let hooks = crate::plugins::Hooks::of(global, dimension);
            let names = |name: &str, uuid| crate::scoreboard::display_name(global, name, uuid);
            let teams = |holder: &str| crate::scoreboard::entity_team(global, holder);
            let mut env = Env {
                hooks: &hooks,
                // The entities are lent to `f`: plugins read only the level's blocks here
                // (a command's dismount: the exit event and the teleport).
                hook_world: soulshale_game::hooks::HookWorld {
                    level: Some(level),
                    entities: None,
                    player: None,
                    attributes: None,
                },
                display_name: &names,
                entity_team: &teams,
                types: &state.damage_types,
                facts: &state.block_facts,
                blocks: &blocks,
                rules: &rules,
                // The level's own (the server's, kept in sync every tick).
                difficulty: level.settings.difficulty,
                game_time: state.game_time(),
                min_y: level.min_y(),
                logical_height: global.dimensions.logical_height_of(dimension),
                dimension,
                raining_at: &raining,
                border: None,
                void_damage: level.settings.void_damage,
                enter_gateway: &mut no_gateway,
                random: &mut random,
                out: &mut out,
                inside_ahead: &[],
                lend: None,
            };
            f(level, &mut ents, &mut env, &mut cx)
        };
        level.entities = ents;
        level.restore_random(random);
        for action in std::mem::take(&mut cx.actions) {
            use soulshale_game::mob::WorldAction;
            match action {
                // The entities an explosion hurts take the damage in the world's next tick.
                WorldAction::Explode(e) => e.run(level, &rules),
                WorldAction::Level(action) => action.apply(level),
                other => {
                    other.apply_to_level(level);
                }
            }
        }
        for id in std::mem::take(&mut cx.discarded) {
            level.entities.despawn(id);
        }
        // The End fight is the world's: it takes these before its next tick.
        level.output().dragon_events.append(&mut cx.dragon_events);
        let mut random = level.lend_random();
        level.with_spawn_world(|entities, level, network_ids| {
            deliver_simple(&out, entities, level, network_ids, &mut random, global);
        });
        level.restore_random(random);
        for effect in &out {
            if let Effect::GameEvent {
                event,
                pos,
                context,
            } = effect
            {
                level.game_event(*event, *pos, *context);
            }
        }
        r
    }

    /// Hurts a player with a survival environment outside the tick (commands) and delivers
    /// its effects at once; its game events go to `events` for the caller to post. The
    /// plugins' damage and death events see the world's entities.
    #[allow(clippy::too_many_arguments, reason = "split borrows of world state")]
    fn on_player(
        entities: &mut Entities,
        chunks: Option<&Chunks>,
        random: &mut LegacyRandom,
        global: &Global,
        dimension: &str,
        id: EntityId,
        events: &mut Vec<PendingGameEvent>,
        hurt: impl FnOnce(u128) -> player::PlayerHurt,
    ) -> bool {
        struct NoBlocks;
        impl BlockAccess for NoBlocks {
            fn block_state(&self, _: BlockPos) -> Option<BlockState> {
                None
            }
        }
        let level = &global.level;
        let rules = level.rules().clone();
        let mut out = Vec::new();
        let no_blocks = NoBlocks;
        let world_blocks = chunks.map(WorldBlocks);
        let blocks: &dyn BlockAccess = match &world_blocks {
            Some(b) => b,
            None => &no_blocks,
        };
        let raining = |_| false;
        let mut no_gateway = |_| false;
        let hooks = crate::plugins::Hooks::of(global, dimension);
        let names = |name: &str, uuid| crate::scoreboard::display_name(global, name, uuid);
        let teams = |holder: &str| crate::scoreboard::entity_team(global, holder);
        let mut env = Env {
            hooks: &hooks,
            hook_world: soulshale_game::hooks::HookWorld::NONE,
            display_name: &names,
            entity_team: &teams,
            types: &level.damage_types,
            facts: &level.block_facts,
            blocks,
            rules: &rules,
            difficulty: level.difficulty(),
            game_time: level.game_time(),
            min_y: 0,
            logical_height: global.dimensions.logical_height_of(dimension),
            dimension,
            raining_at: &raining,
            border: None,
            void_damage: soulshale_game::level::VoidDamage::default(),
            enter_gateway: &mut no_gateway,
            random,
            out: &mut out,
            inside_ahead: &[],
            lend: None,
        };
        let Some(uuid) = entities.store.get(id).map(|e| e.uuid()) else {
            return false;
        };
        let mut hurt = hurt(uuid);
        let done = loop {
            let Some((mut entity, data)) = entities.player_entity_mut(id) else {
                return false;
            };
            if let Some(done) = hurt.step(&mut entity, data, &mut env, None) {
                break done;
            }
            hurt.ask(
                env.hooks,
                env.types,
                soulshale_game::hooks::HookWorld::entities(entities),
            );
        };
        deliver_simple(&out, entities, None, &global.network_ids, random, global);
        collect_game_events(&out, events);
        done
    }
}

/// A game event for the world to post: the event, its position and context.
pub(crate) type PendingGameEvent = (
    u16,
    Vec3,
    soulshale_game::level::game_event::GameEventContext,
);

/// The [`Effect::GameEvent`]s of `effects`, for the world to post.
/// `player::do_tick_end` with Bukkit's `EntityPoseChangeEvent` when the player's pose changed.
fn tick_end(
    entity: &mut soulshale_world::entity::EntityMut<'_>,
    data: &mut soulshale_game::player::PlayerData,
    env: &mut Env<'_>,
    result: TickResult,
) -> TickResult {
    let before = entity.as_ref().pose();
    let result = player::do_tick_end(entity, data, env, result);
    let pose = entity.as_ref().pose();
    if pose != before {
        let uuid = entity.as_ref().uuid();
        soulshale_game::gameplay_actions::player_pose_changed(
            env.hooks,
            env.hook_world,
            uuid,
            pose,
        );
    }
    result
}

fn collect_game_events(effects: &[Effect], out: &mut Vec<PendingGameEvent>) {
    for effect in effects {
        if let Effect::GameEvent {
            event,
            pos,
            context,
        } = effect
        {
            out.push((*event, *pos, *context));
        }
    }
}

/// [`Effect::To`] for a player that left the world: it reaches the player in its new world
/// (the boss bars' removal once they notice it is gone).
fn send_departed(
    entities: &Entities,
    global: &Global,
    player: EntityId,
    packet: &Arc<SharedPacket>,
) {
    if let Some(uuid) = entities.departed_uuid(player)
        && let Some((sink, _)) = global.players.connection(crate::player_list::Uuid(uuid))
    {
        sink.send_shared(packet);
    }
}

/// Sends `packet` to every player of the server (`broadcastAll`).
pub(crate) fn broadcast_all<P: soulshale_protocol::Packet>(global: &Global, packet: &P) {
    global.players.broadcast(packet, None);
}

/// Sends a clock packet to all players, with their own time to those that have one.
pub(crate) fn broadcast_time(global: &Global, packet: &SetTime) {
    global
        .players
        .broadcast_time(packet, |world| global.dimensions.default_clock(world));
}

/// The clock packet for a player in `world`, with its own time if it has one.
pub(crate) fn time_for(global: &Global, uuid: u128, world: crate::world::WorldId) -> SetTime {
    let packet = full_time_sync(&global.level);
    match global.players.own_view(crate::player_list::Uuid(uuid)) {
        Some((Some(time), _)) => time.apply(&packet, global.dimensions.default_clock(world)),
        _ => packet,
    }
}

/// The weather packets of a player entering a world with `world` (the world's own), or its
/// own weather.
pub(crate) fn weather_for(global: &Global, uuid: u128, world: Vec<GameEvent>) -> Vec<GameEvent> {
    match global.players.own_view(crate::player_list::Uuid(uuid)) {
        Some((_, Some(downfall))) => own_weather_packets(downfall),
        _ => world,
    }
}

/// The weather a player with its own weather sees (CraftBukkit's `setPlayerWeather`, without
/// the fade): rain or clear at once, no thunder.
pub(crate) fn own_weather_packets(downfall: bool) -> Vec<GameEvent> {
    use soulshale_game::survival::weather::event;
    let ev = |event, param| GameEvent { event, param };
    vec![
        if downfall {
            ev(event::START_RAINING, 0.0)
        } else {
            ev(event::STOP_RAINING, 0.0)
        },
        ev(event::RAIN_LEVEL_CHANGE, if downfall { 1.0 } else { 0.0 }),
        ev(event::THUNDER_LEVEL_CHANGE, 0.0),
    ]
}

/// The `weather` code of a world's weather for plugins (thunder needs rain).
pub(crate) fn weather_code(raining: bool, thundering: bool) -> u32 {
    use soulshale_abi::weather;
    match (raining, thundering) {
        (false, _) => weather::CLEAR,
        (true, false) => weather::RAIN,
        (true, true) => weather::THUNDER,
    }
}

/// The thunder flag before and now for `WEATHER_CHANGE` (`weather_thunder`).
pub(crate) fn thunder_bits(before: bool, now: bool) -> u32 {
    use soulshale_abi::v2::events::weather_thunder;
    (if before { weather_thunder::BEFORE } else { 0 })
        | (if now { weather_thunder::NOW } else { 0 })
}

/// The weather timers of `advanceWeatherCycle` with `WEATHER_CHANGE` (Bukkit's
/// `WeatherChangeEvent` and `ThunderChangeEvent`): when the rain or thunder flips, plugins
/// may cancel it and the old weather stays. The timers are not locked while handlers run.
fn weather_change_event(global: &Global, dimension: &str, random: &mut LegacyRandom) {
    let (old, new) = {
        let mut data = global.level.weather();
        let old = (data.raining, data.thundering);
        data.advance(random);
        (old, (data.raining, data.thundering))
    };
    let (old_code, new_code) = (weather_code(old.0, old.1), weather_code(new.0, new.1));
    if old_code == new_code {
        return;
    }
    let mut ev = soulshale_game::hooks::Event {
        cause: new_code,
        extra: i64::from(old_code),
        flags: thunder_bits(old.1, new.1),
        ..soulshale_game::hooks::Event::new(soulshale_abi::event::WEATHER_CHANGE)
    };
    crate::plugins::Hooks::of(global, dimension).event(&mut ev);
    if ev.cancelled {
        let mut data = global.level.weather();
        data.raining = old.0;
        data.thundering = old.1;
    }
}

mod drops;

#[cfg(test)]
mod tests;
