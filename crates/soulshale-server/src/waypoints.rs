//! The locator bar of a world (`ServerWaypointManager`, `WaypointTransmitter`): every player
//! transmits a waypoint the other players of the world receive as a block position, a chunk or,
//! when really far, an azimuth. Sneaking, invisibility and heads (the `waypoint_transmit_range`
//! modifiers) hide a player; spectators receive all. Mobs given a `waypoint_transmit_range`
//! above 0 transmit too ([`Entities::waypoint_mobs`]); only players receive.
//!
//! Vanilla updates the connections whenever a player moves; here they are updated once per
//! tick for the players that moved or changed, with the same connections and packets.

#![allow(
    clippy::cast_possible_truncation,
    reason = "Vanilla's numeric casts: `as` truncates, saturates and rounds like Java's primitive conversions"
)]

use std::sync::{Arc, OnceLock};

use soulshale_base::hash::{FxHashMap, FxHashSet};
use soulshale_base::{BlockPos, ChunkPos, Vec3};
use soulshale_config::GameMode;
use soulshale_data::entity::ids::PLAYER;
use soulshale_game::effect::attribute::Attribute;
use soulshale_game::effect::attribute_map;
use soulshale_game::entities::Entities;
use soulshale_game::item::EquipmentSlot;
use soulshale_game::player::ChunkView;
use soulshale_game::player::sink::PacketSink;
use soulshale_protocol::packets::play::clientbound::{Waypoint, WaypointOperation, WaypointTarget};
use soulshale_protocol::types::{Identifier, Uuid};
use soulshale_world::entity::{EntityId, Pose};

use soulshale_protocol::compress::Codec;
use soulshale_protocol::frame::encode_frame;
use soulshale_protocol::tap::{BatchMark, PacketTap, Stage, Verdict};
use soulshale_protocol::{Direction, Packet, SharedPacket, State};

use crate::compute::Compute;
use crate::global::Global;

/// `WaypointTransmitter.REALLY_FAR_DISTANCE`.
const REALLY_FAR: f64 = 332.0;
/// `AttributeModifier.Operation.ADD_MULTIPLIED_TOTAL`.
const ADD_MULTIPLIED_TOTAL: u8 = 2;
/// `TeamColor.BLACK` on the locator bar (`Waypoint.Icon.cloneAndAssignStyle`).
const BLACK: i32 = -13_619_152;
/// `TeamColor.rgb` by colour id.
const TEAM_RGB: [i32; 16] = [
    0x00_0000, 0x00_00AA, 0x00_AA00, 0x00_AAAA, 0xAA_0000, 0xAA_00AA, 0xFF_AA00, 0xAA_AAAA,
    0x55_5555, 0x55_55FF, 0x55_FF55, 0x55_FFFF, 0xFF_5555, 0xFF_55FF, 0xFF_FF55, 0xFF_FFFF,
];

/// `Waypoint.Icon` after `cloneAndAssignStyle`.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Icon {
    style: Option<String>,
    color: Option<i32>,
}

/// What the locator bar needs of a player or transmitting mob this tick.
struct Snapshot {
    uuid: u128,
    /// The player's connection; `None` for a mob (it only transmits).
    sink: Option<Arc<dyn PacketSink>>,
    /// A mob that was still in its first tick when it began to transmit (`firstTick`: no
    /// connection is made) and has not moved since: it connects once it moves or a receiver
    /// changes.
    unmoved_first_tick: bool,
    pos: Vec3,
    block: BlockPos,
    chunk: ChunkPos,
    view: Option<ChunkView>,
    /// `isTransmittingWaypoint`: `waypoint_transmit_range` > 0.
    transmit_range: f64,
    receive_range: f64,
    spectator: bool,
    /// A vanished player (`/soulshale vanish`) transmits only to players who see it.
    vanish: soulshale_game::player::chunks::Vanish,
    /// The vehicles it rides, innermost first (`hasIndirectPassenger`).
    vehicles: Vec<EntityId>,
    icon: Icon,
    /// The icon `/waypoint modify` gave it (`locatorBarIcon`, without the team colour): a
    /// change untracks and tracks it again (`mutateIcon`).
    own: Icon,
    /// A player's [`soulshale_game::scoreboard::Scoreboard::team_changes`]: a change remakes its
    /// connections (`remakeConnections`); 0 for a mob, whose connections keep their icon.
    team_changes: u32,
    /// A mob whose `waypoint_transmit_range` was updated (`trackWaypoint` again).
    retrack: bool,
}

impl Snapshot {
    fn transmitting(&self) -> bool {
        self.transmit_range > 0.0
    }

    /// Whether anything a connection depends on changed since `before`. The chunk view is not
    /// one of them: Vanilla evaluates a pair when its source or its receiver moves (or an
    /// attribute or a team changes), never because a view moved.
    fn changed(&self, before: &Snapshot) -> bool {
        self.pos != before.pos
            || self.transmit_range.to_bits() != before.transmit_range.to_bits()
            || self.spectator != before.spectator
            || self.vehicles != before.vehicles
            || self.icon != before.icon
            || self.own != before.own
            || self.team_changes != before.team_changes
            || self.retrack
    }

    /// Whether its connections are made anew this tick (`remakeConnections`, `trackWaypoint`).
    fn remade(&self, before: &Snapshot) -> bool {
        self.retrack || self.team_changes != before.team_changes
    }

    /// Keeps the position of `before` if nothing but the position changed
    /// (`performance.crowd.waypoint-interval` between two position updates).
    fn hold_position(&mut self, before: &Snapshot) {
        if self.view == before.view
            && self.transmit_range.to_bits() == before.transmit_range.to_bits()
            && self.spectator == before.spectator
            && self.vehicles == before.vehicles
            && self.icon == before.icon
            && self.own == before.own
            && self.team_changes == before.team_changes
            && !self.retrack
        {
            self.pos = before.pos;
            self.block = before.block;
            self.chunk = before.chunk;
        }
    }

    fn sees_chunk(&self, chunk: ChunkPos) -> bool {
        self.view.is_some_and(|v| v.contains(chunk, false))
    }
}

/// One `WaypointTransmitter.Connection`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Connection {
    Azimuth(f32),
    Block(BlockPos),
    Chunk(ChunkPos),
}

/// The locator bar state of one world. Players have slots; per pair of receiver and source
/// only the kind of connection is kept (2 bits): the icon and the block or chunk a connection
/// last sent are the source's of the last tick, since every connection of a source that
/// changed is updated in the same tick. Only azimuths (players more than 332 blocks apart)
/// keep their own angle.
#[derive(Default)]
pub(crate) struct Waypoints {
    /// Slot by player.
    slot_of: FxHashMap<EntityId, u32>,
    /// The players by slot as of the last tick.
    players: Vec<Option<(EntityId, Snapshot)>>,
    free: Vec<u32>,
    /// Per receiver slot: the connections to each source slot, 2 bits each ([`Kind`]).
    kinds: Vec<Vec<u64>>,
    /// Per receiver slot: the last angle of its azimuth connections by source slot.
    angles: Vec<FxHashMap<u32, f32>>,
    /// Per receiver slot: the icon of its connections to mobs whose icon changed since the
    /// connection was made (a team change keeps a mob's connections as they are), by source
    /// slot.
    icons: Vec<FxHashMap<u32, Icon>>,
    /// Per receiver slot: the chunk view its chunk connections were last judged under, `None`
    /// where that is not known. A chunk connection breaks as soon as the receiver sees the
    /// source's chunk of the last tick, which a view that moved since the judgment flips
    /// without anything else changing; [`Fast`] may skip a chunk connection by its kind alone
    /// only while the view is still the one it was judged under.
    judged: Vec<Option<Option<ChunkView>>>,
    /// Per receiver slot: the source slots whose chunk connection was kept while the source's
    /// chunk moved into the receiver's view, as masks over slots in the layout of
    /// [`Waypoints::kinds`]. `Connection.isBroken` compares with the source's chunk of the last
    /// tick, so such a connection breaks at its next judgment whatever the view does; it is
    /// judged even where [`Fast`] would skip it.
    pending: Vec<Vec<u64>>,
    /// Ticks between two position updates of a player (`performance.crowd.waypoint-interval`;
    /// 0 and 1 = every tick).
    pub(crate) interval: u8,
}

/// The kind of a connection in [`Waypoints::kinds`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum Kind {
    None = 0,
    Azimuth = 1,
    Block = 2,
    Chunk = 3,
}

fn kind_at(row: &[u64], slot: u32) -> Kind {
    let bits = row
        .get(slot as usize / 32)
        .map_or(0, |w| (w >> (slot % 32 * 2)) & 3);
    match bits {
        1 => Kind::Azimuth,
        2 => Kind::Block,
        3 => Kind::Chunk,
        _ => Kind::None,
    }
}

fn set_kind(row: &mut Vec<u64>, slot: u32, kind: Kind) {
    let word = slot as usize / 32;
    if row.len() <= word {
        if kind == Kind::None {
            return;
        }
        row.resize(word + 1, 0);
    }
    let shift = slot % 32 * 2;
    row[word] = (row[word] & !(3 << shift)) | (u64::from(kind as u8) << shift);
}

/// The packets of one source that are the same for every receiver, encoded on first use.
#[derive(Default)]
struct SourceFrames {
    untrack: OnceLock<Vec<u8>>,
    track_block: OnceLock<Vec<u8>>,
    track_chunk: OnceLock<Vec<u8>>,
    update_block: OnceLock<Vec<u8>>,
    update_chunk: OnceLock<Vec<u8>>,
}

/// The frame in `cell`, made by `make` on first use.
fn cached(cell: &OnceLock<Vec<u8>>, make: impl FnOnce() -> Vec<u8>) -> &[u8] {
    cell.get_or_init(make)
}

/// How this tick's packets are framed and tapped.
struct Framing<'a> {
    threshold: Option<usize>,
    tap: &'a PacketTap,
    tapped: bool,
}

impl Framing<'_> {
    /// The frame of `packet` after the broadcast stage of the packet listeners (empty when a
    /// listener drops it).
    fn frame(&self, packet: &Waypoint, codec: &mut Codec) -> Vec<u8> {
        let shared = SharedPacket::of(packet);
        let shared = if self.tapped {
            match self.tap.shared(State::Play, &shared) {
                Verdict::Pass => shared,
                Verdict::Drop => return Vec::new(),
                Verdict::Replace(other) => other,
            }
        } else {
            shared
        };
        let mut out = Vec::new();
        if encode_frame(shared.body(), self.threshold, codec, &mut out).is_err() {
            out.clear();
        }
        out
    }
}

/// `WaypointTransmitter.doesSourceIgnoreReceiver` on the columns of a pair whose distance is
/// `d`, read once for the pair.
fn ignores_at(source: &Source, receiver: &Snapshot, d: f64) -> bool {
    if source.flags & F_VANISHED != 0 && !receiver.vanish.sees {
        return true;
    }
    if receiver.spectator {
        return false;
    }
    if source.flags & F_SPECTATOR != 0 || receiver.vehicles.contains(&source.id) {
        return true;
    }
    d >= source.transmit_range.min(receiver.receive_range)
}

/// Whether an existing connection of `kind` to `source`, the source being unchanged, needs
/// nothing this tick: it is not broken (`Connection.isBroken`) and sends no update. A chunk
/// connection is also broken when the receiver sees the source's chunk of the last tick, which
/// a receiver whose view moved since the connection was judged flips without anything else
/// changing; an azimuth is always updated.
fn keeps(kind: Kind, source: &Source, receiver: &Snapshot) -> bool {
    kind != Kind::Azimuth
        && (kind == Kind::None) == source.ignores(receiver)
        && (kind != Kind::Chunk || !receiver.sees_chunk(source.prev_chunk))
}

/// The distance between two positions.
fn distance(a: Vec3, b: Vec3) -> f64 {
    let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// The azimuth of a source seen from a receiver (`EntityAzimuthConnection`).
fn azimuth_at(source: Vec3, receiver: Vec3) -> f32 {
    // `receiver.position().subtract(source.position()).rotateClockwise90()`.
    let (x, z) = (-(receiver.z - source.z), receiver.x - source.x);
    z.atan2(x) as f32
}

fn manhattan(a: BlockPos, b: BlockPos) -> i64 {
    let d = |a: i32, b: i32| (i64::from(a) - i64::from(b)).abs();
    d(a.x, b.x) + d(a.y, b.y) + d(a.z, b.z)
}

fn chessboard(a: ChunkPos, b: ChunkPos) -> i64 {
    let d = |a: i32, b: i32| (i64::from(a) - i64::from(b)).abs();
    d(a.x, b.x).max(d(a.z, b.z))
}

fn packet(
    op: WaypointOperation,
    uuid: u128,
    icon: Option<&Icon>,
    c: Option<Connection>,
) -> Waypoint {
    let style = icon
        .and_then(|i| i.style.as_deref())
        .and_then(|s| Identifier::new(s).ok());
    Waypoint {
        operation: op,
        id: Ok(Uuid(uuid)),
        style: style.unwrap_or_else(|| Identifier::vanilla("default")),
        color: icon.and_then(|i| i.color),
        target: match c {
            None => WaypointTarget::Empty,
            Some(Connection::Block(p)) => WaypointTarget::Position {
                x: p.x,
                y: p.y,
                z: p.z,
            },
            Some(Connection::Chunk(p)) => WaypointTarget::Chunk { x: p.x, z: p.z },
            Some(Connection::Azimuth(a)) => WaypointTarget::Azimuth(a),
        },
    }
}

fn untrack(sink: Option<&Arc<dyn PacketSink>>, uuid: u128) {
    if let Some(sink) = sink {
        sink.send(&packet(WaypointOperation::Untrack, uuid, None, None));
    }
}

/// `waypoint_transmit_range` of a player: the default with the modifiers of its equipment
/// (heads, carved pumpkins), sneaking and its effects (invisibility).
fn transmit_range(player: &soulshale_game::player::PlayerData, crouching: bool) -> f64 {
    let attribute = Attribute::WAYPOINT_TRANSMIT_RANGE;
    let mut modifiers = Vec::new();
    for slot in [
        EquipmentSlot::MainHand,
        EquipmentSlot::OffHand,
        EquipmentSlot::Feet,
        EquipmentSlot::Legs,
        EquipmentSlot::Chest,
        EquipmentSlot::Head,
    ] {
        soulshale_game::item::attribute_modifiers(
            player.inventory.equipment(slot),
            slot,
            attribute.name(),
            &mut modifiers,
        );
    }
    if crouching {
        // `ServerPlayer.WAYPOINT_TRANSMIT_RANGE_CROUCH_MODIFIER`.
        modifiers.push((ADD_MULTIPLIED_TOTAL, -1.0));
    }
    // The base value a command or plugin set and the effects' and commands' modifiers.
    let own = &player.survival.effects.modifiers;
    let base = own
        .base(attribute)
        .unwrap_or_else(|| attribute.base_of(PLAYER));
    modifiers.extend(own.of(attribute).map(|m| (m.operation as u8, m.amount)));
    let (min, max) = (0.0, attribute.sanitize(f64::MAX));
    soulshale_game::item::attribute_value(base, &modifiers, min, max)
}

/// What a pair reads of its source, by slot: the columns every pair compares, and what changed
/// since the last tick, worked out once for all of the source's receivers. A pair's own state
/// is the connection kind in [`Waypoints::kinds`] and, for azimuths, the angle; everything a
/// pair derives from the source's two snapshots lives here.
#[derive(Clone, Copy)]
struct Source {
    id: EntityId,
    pos: Vec3,
    block: BlockPos,
    chunk: ChunkPos,
    /// The chunk of the last tick: `Connection.isBroken` of a chunk connection asks whether
    /// the receiver sees it, and a chunk that moved by 1 is not broken by the move itself.
    prev_chunk: ChunkPos,
    transmit_range: f64,
    flags: u16,
}

/// [`Source::flags`]: `isTransmittingWaypoint`.
const F_TRANSMITTING: u16 = 1 << 0;
/// `doesSourceIgnoreReceiver`: the source is a spectator.
const F_SPECTATOR: u16 = 1 << 1;
/// `doesSourceIgnoreReceiver`: the source is vanished.
const F_VANISHED: u16 = 1 << 2;
/// The slot held a source last tick, so the pair has a connection to compare with.
const F_HAS_BEFORE: u16 = 1 << 3;
/// `mutateIcon`: the source's own icon changed.
const F_OWN_CHANGED: u16 = 1 << 4;
/// `remakeConnections` / `trackWaypoint`: its connections are made anew.
const F_REMADE: u16 = 1 << 5;
/// A connection's icon is not the source's icon any more.
const F_ICON_CHANGED: u16 = 1 << 6;
/// `Connection.isBroken` of a block connection: the block moved by more than 1.
const F_BLOCK_JUMPED: u16 = 1 << 7;
/// A block connection sends an update: the block moved at all.
const F_BLOCK_MOVED: u16 = 1 << 8;
/// `Connection.isBroken` of a chunk connection: the chunk moved by more than 1.
const F_CHUNK_JUMPED: u16 = 1 << 9;
/// A chunk connection sends an update: the chunk moved at all.
const F_CHUNK_MOVED: u16 = 1 << 10;

impl Source {
    fn new(id: EntityId, now: &Snapshot, before: Option<&Snapshot>) -> Source {
        let mut flags = 0;
        if now.transmitting() {
            flags |= F_TRANSMITTING;
        }
        if now.spectator {
            flags |= F_SPECTATOR;
        }
        if now.vanish.vanished {
            flags |= F_VANISHED;
        }
        let mut prev_chunk = now.chunk;
        if let Some(last) = before {
            flags |= F_HAS_BEFORE;
            prev_chunk = last.chunk;
            if last.own != now.own {
                flags |= F_OWN_CHANGED;
            }
            if now.remade(last) {
                flags |= F_REMADE;
            }
            if last.icon != now.icon {
                flags |= F_ICON_CHANGED;
            }
            let block = manhattan(last.block, now.block);
            let chunk = chessboard(last.chunk, now.chunk);
            if block > 0 {
                flags |= F_BLOCK_MOVED;
            }
            if block > 1 {
                flags |= F_BLOCK_JUMPED;
            }
            if chunk > 0 {
                flags |= F_CHUNK_MOVED;
            }
            if chunk > 1 {
                flags |= F_CHUNK_JUMPED;
            }
        }
        Source {
            id,
            pos: now.pos,
            block: now.block,
            chunk: now.chunk,
            prev_chunk,
            transmit_range: now.transmit_range,
            flags,
        }
    }

    /// [`ignores_at`] (with `isTransmittingWaypoint`) on the columns: the same comparisons.
    fn ignores(&self, receiver: &Snapshot) -> bool {
        if self.transmit_range <= 0.0 {
            return true;
        }
        if receiver.spectator {
            return false;
        }
        if self.flags & F_SPECTATOR != 0 || receiver.vehicles.contains(&self.id) {
            return true;
        }
        let (dx, dy, dz) = (
            self.pos.x - receiver.pos.x,
            self.pos.y - receiver.pos.y,
            self.pos.z - receiver.pos.z,
        );
        (dx * dx + dy * dy + dz * dz).sqrt() >= self.transmit_range.min(receiver.receive_range)
    }
}

/// The high bit of every 2-bit entry of a [`Waypoints::kinds`] word; the slot masks of a tick
/// use these positions.
const HI: u64 = 0xAAAA_AAAA_AAAA_AAAA;
/// The low bit of every 2-bit entry.
const LO: u64 = 0x5555_5555_5555_5555;
/// The least transmit range of a source whose pairs [`Fast`] may skip.
const FAST_RANGE: f64 = 4096.0;

/// The sources whose pairs a receiver may skip by their connection kind alone, as masks over
/// slots (bit `2 * slot + 1` of word `slot / 32`). A source is *fast* when, apart from its
/// position, nothing a pair reads of it changed (same block, chunk, icon, game mode and
/// transmit range) and it is either not transmitting or not a spectator with a transmit range
/// of at least [`FAST_RANGE`]. Where every fast source is surely within range of a receiver
/// (see [`Fast::covers`]), none of their pairs starts or stops being ignored, so a block or
/// chunk connection to it sends nothing and stays: only azimuths and missing connections to
/// transmitting sources are updated. The work then follows the packets sent.
struct Fast {
    /// Fast sources that changed (moved) this tick.
    changed: Vec<u64>,
    /// Fast sources that did not change.
    unchanged: Vec<u64>,
    /// The other sources that changed.
    slow_changed: Vec<u64>,
    /// The other sources that did not change.
    slow_unchanged: Vec<u64>,
    /// Fast sources that transmit.
    transmitting: Vec<u64>,
    /// The box around the transmitting fast sources and their least transmit range.
    bounds: Option<(Vec3, Vec3, f64)>,
}

impl Fast {
    fn new(
        now: &[Option<(EntityId, Snapshot)>],
        before: &[Option<(EntityId, Snapshot)>],
        changed: &[bool],
    ) -> Fast {
        let words = now.len().div_ceil(32);
        let mut fast = Fast {
            changed: vec![0; words],
            unchanged: vec![0; words],
            slow_changed: vec![0; words],
            slow_unchanged: vec![0; words],
            transmitting: vec![0; words],
            bounds: None,
        };
        for (slot, entry) in now.iter().enumerate() {
            let Some((_, s)) = entry else {
                continue;
            };
            let (word, bit) = (slot / 32, 1u64 << (slot % 32 * 2 + 1));
            let same = before
                .get(slot)
                .and_then(Option::as_ref)
                .is_some_and(|(_, b)| {
                    b.uuid == s.uuid
                        && b.block == s.block
                        && b.chunk == s.chunk
                        && b.spectator == s.spectator
                        && b.transmit_range.to_bits() == s.transmit_range.to_bits()
                        && b.icon == s.icon
                        && b.own == s.own
                        && b.team_changes == s.team_changes
                        && !s.retrack
                });
            let eligible =
                same && (!s.transmitting() || (!s.spectator && s.transmit_range >= FAST_RANGE));
            let mask = match (eligible, changed[slot]) {
                (true, true) => &mut fast.changed,
                (true, false) => &mut fast.unchanged,
                (false, true) => &mut fast.slow_changed,
                (false, false) => &mut fast.slow_unchanged,
            };
            mask[word] |= bit;
            if eligible && s.transmitting() {
                fast.transmitting[word] |= bit;
                let (lo, hi, range) = fast.bounds.get_or_insert((s.pos, s.pos, s.transmit_range));
                *lo = Vec3::new(lo.x.min(s.pos.x), lo.y.min(s.pos.y), lo.z.min(s.pos.z));
                *hi = Vec3::new(hi.x.max(s.pos.x), hi.y.max(s.pos.y), hi.z.max(s.pos.z));
                *range = range.min(s.transmit_range);
            }
        }
        fast
    }

    /// Whether no fast source is ignored by `receiver`: it is no spectator, rides nothing and
    /// the farthest corner of the box is (with a margin for rounding) within both ranges.
    fn covers(&self, receiver: &Snapshot) -> bool {
        let Some((lo, hi, range)) = self.bounds else {
            return true;
        };
        if receiver.spectator || !receiver.vehicles.is_empty() {
            return false;
        }
        let p = receiver.pos;
        let (dx, dy, dz) = (
            (p.x - lo.x).abs().max((p.x - hi.x).abs()),
            (p.y - lo.y).abs().max((p.y - hi.y).abs()),
            (p.z - lo.z).abs().max((p.z - hi.z).abs()),
        );
        (dx * dx + dy * dy + dz * dz).sqrt() + 1.0 < range.min(receiver.receive_range)
    }
}

/// Receivers per part of the parallel pair updates.
const RECEIVERS_PER_PART: usize = 64;

/// The connections of one receiver: their kinds, azimuth angles and kept icons.
struct Row<'a> {
    kinds: &'a mut Vec<u64>,
    angles: &'a mut FxHashMap<u32, f32>,
    icons: &'a mut FxHashMap<u32, Icon>,
    judged: &'a mut Option<Option<ChunkView>>,
    pending: &'a mut Vec<u64>,
}

/// The bit of `slot` in the masks of [`Waypoints::kinds`] and [`Waypoints::pending`].
fn slot_bit(slot: u32) -> (usize, u64) {
    ((slot / 32) as usize, 1u64 << (slot % 32 * 2 + 1))
}

/// Sets or clears `slot` in `masks`, growing it as needed.
fn set_mask(masks: &mut Vec<u64>, slot: u32, on: bool) {
    let (word, bit) = slot_bit(slot);
    if masks.len() <= word {
        if !on {
            return;
        }
        masks.resize(word + 1, 0);
    }
    if on {
        masks[word] |= bit;
    } else {
        masks[word] &= !bit;
    }
}

/// What the pair updates of one tick read.
struct PairCtx<'a> {
    /// The players by slot now.
    now: &'a [Option<(EntityId, Snapshot)>],
    /// The players by slot as of the last tick.
    before: &'a [Option<(EntityId, Snapshot)>],
    changed: &'a [bool],
    /// The slots of the players that changed, ascending.
    changed_slots: &'a [u32],
    sources: &'a [Option<Source>],
    fast: &'a Fast,
    frames: &'a [SourceFrames],
    framing: Framing<'a>,
}

impl Waypoints {
    /// The tick's update: the players that left get their connections removed, then the
    /// connections of the players that moved or changed are made, updated or broken. Each
    /// receiver gets its packets as one batch, built in parallel over the receivers. With an
    /// [`Self::interval`] above 1 (crowd mode), a player's position counts only every
    /// `interval` ticks.
    ///
    /// Vanilla evaluates a pair in `Entity`'s position setter, so a tick has two of these:
    /// `pre` before this tick's entity tracking (the moves of the commands and the server,
    /// which read the chunk views of the last tracking pass) and the call after the players'
    /// ticks (which reads this tick's). The packets of the first go out before the tracking
    /// packets.
    pub(crate) fn tick(
        &mut self,
        entities: &mut Entities,
        global: &Global,
        compute: &Compute,
        tap: &PacketTap,
        tick: u64,
        pre: bool,
    ) {
        let interval = self.interval;
        let retrack = std::mem::take(&mut entities.waypoint_retrack);
        let enabled = global
            .level
            .rules()
            .bool(soulshale_game::survival::rules::Rule::LOCATOR_BAR);
        if !enabled {
            // `breakAllConnections`.
            for (receiver, row) in self.players.iter().zip(&self.kinds) {
                let Some((_, receiver)) = receiver else {
                    continue;
                };
                for (slot, entry) in (0u32..).zip(&self.players) {
                    if let Some((_, source)) = entry
                        && kind_at(row, slot) != Kind::None
                    {
                        untrack(receiver.sink.as_ref(), source.uuid);
                    }
                }
            }
            *self = Waypoints::default();
            return;
        }
        prune_mobs(entities);
        let entities = &*entities;
        let mut now_list = snapshots(entities, global);
        mob_snapshots(entities, global, &retrack, &mut now_list);
        // `removePlayer`: the leaving player's own connections and those to it break.
        let present: FxHashSet<EntityId> = now_list.iter().map(|(id, _)| *id).collect();
        let gone: Vec<u32> = self
            .players
            .iter()
            .enumerate()
            .filter_map(|(slot, p)| {
                p.as_ref()
                    .filter(|(id, _)| !present.contains(id))
                    .map(|_| u32::try_from(slot).unwrap_or(u32::MAX))
            })
            .collect();
        for &g in &gone {
            self.forget(g);
        }

        // Slots for the players of this tick; who changed.
        let mut now: Vec<Option<(EntityId, Snapshot)>> = Vec::new();
        now.resize_with(self.players.len(), || None);
        for (id, snap) in now_list.drain(..) {
            let slot = match self.slot_of.get(&id) {
                Some(&slot) => slot,
                None => {
                    let slot = self
                        .free
                        .pop()
                        .unwrap_or_else(|| u32::try_from(self.players.len()).unwrap_or(u32::MAX));
                    self.slot_of.insert(id, slot);
                    slot
                }
            };
            let i = slot as usize;
            if self.players.len() <= i {
                self.players.resize_with(i + 1, || None);
                self.kinds.resize_with(i + 1, Vec::new);
                self.angles.resize_with(i + 1, FxHashMap::default);
                self.icons.resize_with(i + 1, FxHashMap::default);
                self.judged.resize_with(i + 1, || None);
                self.pending.resize_with(i + 1, Vec::new);
            }
            if now.len() <= i {
                now.resize_with(i + 1, || None);
            }
            now[i] = Some((id, snap));
        }
        if interval > 1 {
            for (slot, (now, before)) in (0u64..).zip(now.iter_mut().zip(&self.players)) {
                if let (Some((_, now)), Some((_, before))) = (now, before)
                    && !(tick + slot).is_multiple_of(u64::from(interval))
                {
                    now.hold_position(before);
                }
            }
        }
        if pre {
            // `ChunkMap.tick` has not run since the move, so every receiver still has the chunk
            // view of the last tracking pass: `Entity.setPos` reads `getChunkTrackingView` as
            // it is. A view that a server-side move updated at once (`World::move_player`) is
            // not the one Vanilla judges by.
            for (now, before) in now.iter_mut().zip(&self.players) {
                if let (Some((_, now)), Some((_, before))) = (now, before) {
                    now.view = before.view;
                }
            }
        }
        let changed: Vec<bool> = now
            .iter()
            .zip(&self.players)
            .map(|(now, before)| match (now, before) {
                (Some((_, now)), Some((_, before))) => now.changed(before),
                (Some((_, now)), None) => !now.unmoved_first_tick,
                _ => false,
            })
            .collect();
        let changed_slots: Vec<u32> = (0u32..)
            .zip(&changed)
            .filter(|(_, c)| **c)
            .map(|(slot, _)| slot)
            .collect();
        if changed_slots.is_empty() {
            self.players = now;
            return;
        }

        let threshold = entities
            .all_players()
            .next()
            .and_then(|(_, player)| player.connection.sink.frame_threshold());
        let tapped = tap.active(Direction::Clientbound);
        let mut mark = tap.batch_mark();
        if tapped
            && tap.listens(Stage::Receiver)
            && tap.wants_at(Stage::Receiver, State::Play, Waypoint::ID)
        {
            mark = BatchMark::UNKNOWN;
        }
        let mut frames = Vec::new();
        frames.resize_with(now.len(), SourceFrames::default);
        let sources: Vec<Option<Source>> = now
            .iter()
            .enumerate()
            .map(|(slot, entry)| {
                entry.as_ref().map(|(id, s)| {
                    Source::new(
                        *id,
                        s,
                        self.players
                            .get(slot)
                            .and_then(Option::as_ref)
                            .map(|(_, b)| b),
                    )
                })
            })
            .collect();
        let fast = Fast::new(&now, &self.players, &changed);
        let ctx = PairCtx {
            now: &now,
            before: &self.players,
            changed: &changed,
            changed_slots: &changed_slots,
            sources: &sources,
            fast: &fast,
            frames: &frames,
            framing: Framing {
                threshold,
                tap,
                tapped,
            },
        };
        let mut rows: Vec<(u32, Row<'_>)> = (0u32..)
            .zip(
                self.kinds.iter_mut().zip(
                    self.angles.iter_mut().zip(
                        self.icons
                            .iter_mut()
                            .zip(self.judged.iter_mut().zip(self.pending.iter_mut())),
                    ),
                ),
            )
            .filter(|(slot, _)| {
                now.get(*slot as usize)
                    .and_then(Option::as_ref)
                    .is_some_and(|(_, s)| s.sink.is_some())
            })
            .map(|(slot, (kinds, (angles, (icons, (judged, pending)))))| {
                (
                    slot,
                    Row {
                        kinds,
                        angles,
                        icons,
                        judged,
                        pending,
                    },
                )
            })
            .collect();
        compute.parts(&mut rows, RECEIVERS_PER_PART, |_, part| {
            let mut codec = Codec::default();
            let mut batch = Vec::new();
            // Receivers in a crowd get batches of similar size: each starts with the capacity
            // of the last one instead of growing from empty.
            for (receiver, row) in part.iter_mut() {
                ctx.receiver(*receiver, row, &mut codec, &mut batch);
                if !batch.is_empty()
                    && let Some((_, r)) = &ctx.now[*receiver as usize]
                    && let Some(sink) = &r.sink
                {
                    let size = batch.len();
                    sink.send_batch(
                        std::mem::replace(&mut batch, Vec::with_capacity(size)),
                        threshold,
                        mark,
                    );
                }
            }
        });
        drop(rows);
        self.players = now;
    }

    /// Drops the player or mob in `slot`: untracks its connections both ways and frees the slot.
    fn forget(&mut self, slot: u32) {
        let Some((id, gone)) = self.players.get_mut(slot as usize).and_then(Option::take) else {
            return;
        };
        self.slot_of.remove(&id);
        for (source, entry) in (0u32..).zip(&self.players) {
            if let Some((_, other)) = entry {
                if kind_at(&self.kinds[slot as usize], source) != Kind::None {
                    untrack(gone.sink.as_ref(), other.uuid);
                }
                if let Some(row) = self.kinds.get_mut(source as usize) {
                    if kind_at(row, slot) != Kind::None {
                        untrack(other.sink.as_ref(), gone.uuid);
                    }
                    set_kind(row, slot, Kind::None);
                }
                if let Some(angles) = self.angles.get_mut(source as usize) {
                    angles.remove(&slot);
                }
                if let Some(icons) = self.icons.get_mut(source as usize) {
                    icons.remove(&slot);
                }
                if let Some(pending) = self.pending.get_mut(source as usize) {
                    set_mask(pending, slot, false);
                }
            }
        }
        self.kinds[slot as usize].clear();
        self.angles[slot as usize].clear();
        self.icons[slot as usize].clear();
        self.judged[slot as usize] = None;
        self.pending[slot as usize].clear();
        self.free.push(slot);
    }
}

impl PairCtx<'_> {
    /// `updateConnection` / `createConnection` of one receiver with every source it has to
    /// look at: all if it changed, else the sources that changed. Its packets go into `batch`.
    fn receiver(&self, r: u32, row: &mut Row<'_>, codec: &mut Codec, batch: &mut Vec<u8>) {
        let Some((_, receiver)) = &self.now[r as usize] else {
            return;
        };
        let Some((_, before)) = self.before.get(r as usize).and_then(Option::as_ref) else {
            for s in 0..u32::try_from(self.now.len()).unwrap_or(u32::MAX) {
                if s != r {
                    self.pair(receiver, s, row, codec, batch);
                }
            }
            *row.judged = Some(receiver.view);
            return;
        };
        let moved_only = before.view == receiver.view
            && before.spectator == receiver.spectator
            && before.vehicles == receiver.vehicles
            && before.receive_range.to_bits() == receiver.receive_range.to_bits();
        let unchanged = !self.changed[r as usize];
        // [`Fast`] skips a chunk connection by its kind alone, which is only right while the
        // view is the one the row's chunk connections were judged under.
        let judged = row.judged.is_some_and(|v| v == receiver.view);
        if judged && (unchanged || moved_only) && self.fast.covers(receiver) {
            self.receiver_fast(r, receiver, unchanged, row, codec, batch);
            return;
        }
        if unchanged {
            // A partial judgment: the sources that did not change keep what they had, so the
            // row stays judged under this view and stops being under any other.
            for &s in self.changed_slots {
                if s != r {
                    self.pair(receiver, s, row, codec, batch);
                }
            }
            if !judged {
                *row.judged = None;
            }
            return;
        }
        // A receiver that only moved changes its pairs with unchanged sources only where the
        // source starts or stops being ignored (a distance threshold) and in azimuths: the
        // other pairs are skipped after a check on the compact source columns.
        for (s, source) in (0u32..).zip(self.sources) {
            let Some(source) = source.filter(|_| s != r) else {
                continue;
            };
            if moved_only && !self.changed[s as usize] {
                let kind = kind_at(row.kinds, s);
                if keeps(kind, &source, receiver) {
                    continue;
                }
            }
            self.pair(receiver, s, row, codec, batch);
        }
        *row.judged = Some(receiver.view);
    }

    /// [`Self::receiver`] for a receiver that is unchanged or only moved and that
    /// [`Fast::covers`]: block and chunk connections to fast sources are skipped by their kind.
    fn receiver_fast(
        &self,
        r: u32,
        receiver: &Snapshot,
        unchanged: bool,
        row: &mut Row<'_>,
        codec: &mut Codec,
        batch: &mut Vec<u8>,
    ) {
        let fast = self.fast;
        for (w, word) in (0u32..).zip(0..fast.changed.len()) {
            let k = row.kinds.get(word).copied().unwrap_or(0);
            let lo_up = (k & LO) << 1;
            let azimuth = lo_up & !k & HI;
            let none = !(k | lo_up) & HI;
            let (fast_sources, checked) = if unchanged {
                (fast.changed[word], 0)
            } else {
                (
                    fast.changed[word] | fast.unchanged[word],
                    fast.slow_unchanged[word],
                )
            };
            // A pending connection breaks at its next judgment, and only a pair that is
            // judged at all (its receiver or its source moved) is.
            let due = if unchanged {
                fast.changed[word] | fast.slow_changed[word]
            } else {
                !0
            };
            let mut todo = fast.slow_changed[word]
                | checked
                | (row.pending.get(word).copied().unwrap_or(0) & due)
                | (fast_sources & (azimuth | (none & fast.transmitting[word])));
            while todo != 0 {
                let bit = todo.trailing_zeros();
                todo &= todo - 1;
                let s = w * 32 + bit / 2;
                if s == r {
                    continue;
                }
                if checked & (1 << bit) != 0
                    && let Some(source) = self.sources[s as usize]
                {
                    let kind = kind_at(row.kinds, s);
                    if keeps(kind, &source, receiver) {
                        continue;
                    }
                }
                self.pair(receiver, s, row, codec, batch);
            }
        }
    }

    /// The untrack packet of a source into `batch`.
    fn untrack(&self, frames: &SourceFrames, uuid: u128, codec: &mut Codec, batch: &mut Vec<u8>) {
        batch.extend_from_slice(cached(&frames.untrack, || {
            self.framing
                .frame(&packet(WaypointOperation::Untrack, uuid, None, None), codec)
        }));
    }

    /// `ServerWaypointManager.updateConnection` / `createConnection` for one pair. Everything
    /// the pair derives from the source's two snapshots is read from [`Source`], worked out
    /// once per tick for all of the source's receivers; only the packets that carry an icon or
    /// a UUID go back to the snapshot.
    fn pair(
        &self,
        receiver: &Snapshot,
        s: u32,
        row: &mut Row<'_>,
        codec: &mut Codec,
        batch: &mut Vec<u8>,
    ) {
        // Judged now, whatever it was.
        set_mask(row.pending, s, false);
        let Some(source) = self.sources[s as usize] else {
            return;
        };
        let frames = &self.frames[s as usize];
        let mut kind = kind_at(row.kinds, s);
        // An existing connection was made or updated last tick with the source as it was.
        if kind != Kind::None
            && (source.flags & F_TRANSMITTING == 0 || source.flags & F_OWN_CHANGED != 0)
        {
            // `untrackWaypoint` (also first in `mutateIcon`).
            set_kind(row.kinds, s, Kind::None);
            if !row.angles.is_empty() {
                row.angles.remove(&s);
            }
            if !row.icons.is_empty() {
                row.icons.remove(&s);
            }
            let Some((_, now)) = &self.now[s as usize] else {
                return;
            };
            self.untrack(frames, now.uuid, codec, batch);
            kind = Kind::None;
        }
        if source.flags & F_TRANSMITTING == 0 {
            return;
        }
        // The distance of the pair, read once: every check below compares it with a threshold.
        let d = distance(source.pos, receiver.pos);
        let ignored = ignores_at(&source, receiver, d);
        if kind != Kind::None && source.flags & F_HAS_BEFORE != 0 {
            // `Connection.isBroken`: a block connection compares with the source's block of
            // the last tick and a chunk connection with its chunk of the last tick, which a
            // move of 1 leaves in place (`prev_chunk`).
            let broken = match kind {
                Kind::Azimuth => ignored || receiver.sees_chunk(source.chunk) || d <= REALLY_FAR,
                Kind::Block => source.flags & F_BLOCK_JUMPED != 0 || ignored,
                _ => {
                    source.flags & F_CHUNK_JUMPED != 0
                        || ignored
                        || receiver.sees_chunk(source.prev_chunk)
                }
            };
            if source.flags & F_REMADE == 0 && !broken {
                // A connection keeps the icon it was made with: a mob's team change does not
                // remake it. With nothing kept and no icon change there is nothing to keep.
                let kept = if row.icons.is_empty() && source.flags & F_ICON_CHANGED == 0 {
                    None
                } else {
                    let Some((_, now)) = &self.now[s as usize] else {
                        return;
                    };
                    let last = self
                        .before
                        .get(s as usize)
                        .and_then(Option::as_ref)
                        .map(|(_, b)| b);
                    if let Some(last) = last {
                        if last.icon != now.icon && !row.icons.contains_key(&s) {
                            row.icons.insert(s, last.icon.clone());
                        }
                        if row.icons.get(&s) == Some(&now.icon) {
                            row.icons.remove(&s);
                        }
                    }
                    row.icons.get(&s)
                };
                match kind {
                    Kind::Azimuth => {
                        let last = row.angles.get(&s).copied().unwrap_or(0.0);
                        let now = azimuth_at(source.pos, receiver.pos);
                        if (now - last).abs() > 0.008_726_646 {
                            row.angles.insert(s, now);
                            let Some((_, src)) = &self.now[s as usize] else {
                                return;
                            };
                            let icon = kept.unwrap_or(&src.icon);
                            let p = packet(
                                WaypointOperation::Update,
                                src.uuid,
                                Some(icon),
                                Some(Connection::Azimuth(now)),
                            );
                            batch.extend_from_slice(&self.framing.frame(&p, codec));
                        }
                    }
                    Kind::Block => {
                        if source.flags & F_BLOCK_MOVED != 0 {
                            if let Some(icon) = kept {
                                let Some((_, src)) = &self.now[s as usize] else {
                                    return;
                                };
                                let p = packet(
                                    WaypointOperation::Update,
                                    src.uuid,
                                    Some(icon),
                                    Some(Connection::Block(source.block)),
                                );
                                batch.extend_from_slice(&self.framing.frame(&p, codec));
                            } else {
                                batch.extend_from_slice(cached(&frames.update_block, || {
                                    let Some((_, src)) = &self.now[s as usize] else {
                                        return Vec::new();
                                    };
                                    let p = packet(
                                        WaypointOperation::Update,
                                        src.uuid,
                                        Some(&src.icon),
                                        Some(Connection::Block(source.block)),
                                    );
                                    self.framing.frame(&p, codec)
                                }));
                            }
                        }
                    }
                    _ => {
                        // `isBroken` compares with the source's chunk of the last tick, so a
                        // chunk that moved into the receiver's view breaks the connection only
                        // at its next judgment: it has to be judged then even where [`Fast`]
                        // would skip it.
                        if receiver.sees_chunk(source.chunk) {
                            set_mask(row.pending, s, true);
                        }
                        if source.flags & F_CHUNK_MOVED != 0 {
                            if let Some(icon) = kept {
                                let Some((_, src)) = &self.now[s as usize] else {
                                    return;
                                };
                                let p = packet(
                                    WaypointOperation::Update,
                                    src.uuid,
                                    Some(icon),
                                    Some(Connection::Chunk(source.chunk)),
                                );
                                batch.extend_from_slice(&self.framing.frame(&p, codec));
                            } else {
                                batch.extend_from_slice(cached(&frames.update_chunk, || {
                                    let Some((_, src)) = &self.now[s as usize] else {
                                        return Vec::new();
                                    };
                                    let p = packet(
                                        WaypointOperation::Update,
                                        src.uuid,
                                        Some(&src.icon),
                                        Some(Connection::Chunk(source.chunk)),
                                    );
                                    self.framing.frame(&p, codec)
                                }));
                            }
                        }
                    }
                }
                return;
            }
        }
        if !row.icons.is_empty() {
            row.icons.remove(&s);
        }
        // `LivingEntity.makeWaypointConnectionWith`.
        let made = if ignored {
            None
        } else if d > REALLY_FAR {
            Some(Connection::Azimuth(azimuth_at(source.pos, receiver.pos)))
        } else if !receiver.sees_chunk(source.chunk) {
            Some(Connection::Chunk(source.chunk))
        } else {
            Some(Connection::Block(source.block))
        };
        let Some((_, src)) = &self.now[s as usize] else {
            return;
        };
        match made {
            Some(c) => {
                let track = |c| {
                    packet(
                        WaypointOperation::Track,
                        src.uuid,
                        Some(&src.icon),
                        Some(c),
                    )
                };
                match c {
                    Connection::Azimuth(angle) => {
                        set_kind(row.kinds, s, Kind::Azimuth);
                        row.angles.insert(s, angle);
                        batch.extend_from_slice(&self.framing.frame(&track(c), codec));
                    }
                    Connection::Block(_) => {
                        set_kind(row.kinds, s, Kind::Block);
                        if !row.angles.is_empty() {
                            row.angles.remove(&s);
                        }
                        batch.extend_from_slice(cached(&frames.track_block, || {
                            self.framing.frame(&track(c), codec)
                        }));
                    }
                    Connection::Chunk(_) => {
                        set_kind(row.kinds, s, Kind::Chunk);
                        if !row.angles.is_empty() {
                            row.angles.remove(&s);
                        }
                        batch.extend_from_slice(cached(&frames.track_chunk, || {
                            self.framing.frame(&track(c), codec)
                        }));
                    }
                }
            }
            None => {
                if kind != Kind::None {
                    set_kind(row.kinds, s, Kind::None);
                    if !row.angles.is_empty() {
                        row.angles.remove(&s);
                    }
                    self.untrack(frames, src.uuid, codec, batch);
                }
            }
        }
    }
}

/// The players of the world as the locator bar sees them.
fn snapshots(entities: &Entities, global: &Global) -> Vec<(EntityId, Snapshot)> {
    let icons = global.systems.waypoints().clone();
    let board = global.systems.scoreboard();
    let receive = Attribute::WAYPOINT_RECEIVE_RANGE.base_of(PLAYER);
    let mut out = Vec::with_capacity(entities.player_count());
    for (id, player) in entities.all_players() {
        let Some(entity) = entities.store.get(id) else {
            continue;
        };
        let pos = entity.pos();
        let block = soulshale_game::player::play::block_pos_of(pos);
        let mut vehicles = Vec::new();
        let mut at = id;
        while let Some(v) = entities.vehicle_of(at) {
            if vehicles.contains(&v) {
                break;
            }
            vehicles.push(v);
            at = v;
        }
        let uuid = entity.uuid();
        let own = icons.get(&uuid);
        // `cloneAndAssignStyle`: the icon's colour, else the team's.
        let color = own.and_then(|i| i.color).or_else(|| {
            let color = board.team_of(&player.profile.name)?.color?;
            Some(if color == 0 {
                BLACK
            } else {
                TEAM_RGB.get(usize::from(color)).copied()?
            })
        });
        out.push((
            id,
            Snapshot {
                uuid,
                sink: Some(Arc::clone(&player.connection.sink)),
                unmoved_first_tick: false,
                pos,
                block,
                chunk: ChunkPos::new(block.x >> 4, block.z >> 4),
                view: player.connection.chunks.view(),
                transmit_range: transmit_range(player, entity.pose() == Pose::Crouching),
                receive_range: receive,
                spectator: player.game_mode == GameMode::Spectator,
                vanish: player.connection.chunks.vanish,
                vehicles,
                icon: Icon {
                    style: own.and_then(|i| i.style.clone()),
                    color,
                },
                own: Icon {
                    style: own.and_then(|i| i.style.clone()),
                    color: own.and_then(|i| i.color),
                },
                team_changes: board.team_changes(&player.profile.name),
                retrack: false,
            },
        ));
    }
    out
}

/// Drops the mobs that are gone or no longer transmit from [`Entities::waypoint_mobs`] (a
/// change of their `waypoint_transmit_range` adds them again). Nothing to do without any.
fn prune_mobs(entities: &mut Entities) {
    if entities.waypoint_mobs.is_empty() {
        return;
    }
    let silent: Vec<EntityId> = entities
        .waypoint_mobs
        .iter()
        .copied()
        .filter(|&id| mob_transmit_range(entities, id).is_none_or(|r| r <= 0.0))
        .collect();
    for id in silent {
        entities.waypoint_mobs.remove(&id);
    }
}

/// `waypoint_transmit_range` of a mob; `None` if it is no mob of this world.
fn mob_transmit_range(entities: &Entities, id: EntityId) -> Option<f64> {
    entities.mob(id)?;
    attribute_map::value(entities, id, Attribute::WAYPOINT_TRANSMIT_RANGE).ok()
}

/// The transmitting mobs of the world as the locator bar sees them (`LivingEntity` as
/// `WaypointTransmitter`), after the players.
fn mob_snapshots(
    entities: &Entities,
    global: &Global,
    retrack: &FxHashSet<EntityId>,
    out: &mut Vec<(EntityId, Snapshot)>,
) {
    if entities.waypoint_mobs.is_empty() {
        return;
    }
    let icons = global.systems.waypoints().clone();
    let board = global.systems.scoreboard();
    let mut ids: Vec<EntityId> = entities.waypoint_mobs.iter().copied().collect();
    ids.sort_unstable();
    for id in ids {
        let (Some(entity), Some(mob), Some(range)) = (
            entities.store.get(id),
            entities.mob(id),
            mob_transmit_range(entities, id),
        ) else {
            continue;
        };
        let pos = entity.pos();
        let block = soulshale_game::player::play::block_pos_of(pos);
        let uuid = entity.uuid();
        let own = icons.get(&uuid);
        // `cloneAndAssignStyle`: the icon's colour, else the team's (by the mob's UUID).
        let color = own.and_then(|i| i.color).or_else(|| {
            let color = board.team_of(&Uuid(uuid).to_string())?.color?;
            Some(if color == 0 {
                BLACK
            } else {
                TEAM_RGB.get(usize::from(color)).copied()?
            })
        });
        out.push((
            id,
            Snapshot {
                uuid,
                sink: None,
                unmoved_first_tick: mob.tick_count <= 1 && pos == entity.old_pos(),
                pos,
                block,
                chunk: ChunkPos::new(block.x >> 4, block.z >> 4),
                view: None,
                transmit_range: range,
                receive_range: 0.0,
                spectator: false,
                vanish: soulshale_game::player::chunks::Vanish::default(),
                vehicles: Vec::new(),
                icon: Icon {
                    style: own.and_then(|i| i.style.clone()),
                    color,
                },
                own: Icon {
                    style: own.and_then(|i| i.style.clone()),
                    color: own.and_then(|i| i.color),
                },
                team_changes: 0,
                retrack: retrack.contains(&id),
            },
        ));
    }
}
