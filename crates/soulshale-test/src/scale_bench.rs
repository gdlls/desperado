//! Server-scale benchmark: a crowd of packet-driven players and a field of mobs on a flat
//! world, with the tick phases on 0..k helper threads ([`crate::phase_threads::PhaseThreads`]).
//!
//! `mob_bench` measures the entity tick alone (no players, no network, no packets). This one
//! runs the real server tick with players who send a move every tick and read their
//! clientbound streams back, so it covers what `mob_bench` leaves out: the players' packets,
//! their collisions and block walks, the entity tracker, chunk sending and the packet flush.
//!
//! Background jobs (chunk generation, lighting, saving, compression) stay inline in every
//! mode, so this measures the *tick phases* only, not the whole server pipeline. The harness's
//! chunk settle before each tick ([`crate::server_world::ServerWorld::step_timed`]) is timed
//! apart and is not part of the reported tick time.
//!
//! The players' lanes lie beside the mob field, not on it: the mobs are inside the players'
//! view distance, so the tracker, the fan-out and the players' collisions all see them.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "benchmark layout arithmetic: the scenario sizes come from the environment and \
              are far below the ranges these casts could lose"
)]

use soulshale_base::{BlockPos, Vec3};
use soulshale_protocol::packets::play::serverbound::{
    AcceptTeleportation, ClientTickEnd, MoveFlags, MovePlayerPos,
};
use soulshale_protocol::sets::ServerboundPlay;

use crate::procstat::{ALLOC, AllocSnapshot, ProcessSnapshot};
use crate::scenario::{EntitySpec, Scenario};
use crate::server_world::ServerWorld;
use crate::world::ScenarioWorld;

/// Lanes per row of players (one block apart in Z).
const LANES: usize = 16;
/// Blocks between the rows' starts in X.
const ROW: i32 = 12;
/// The surface of the flat world (the top of the grass at y -61).
const GROUND: f64 = -60.0;
/// Blocks a player moves per tick.
const SPEED: f64 = 0.15;
/// Blocks between the mob field's mobs.
const MOB_GAP: i32 = 3;
/// Blocks between the players' lanes and the mob field.
const FIELD_MARGIN: i32 = 4;
/// Blocks of head-room past the players' farthest walk and the field's edge.
const EDGE: i32 = 8;

/// What a run measures.
#[derive(Clone, Debug)]
pub struct Config {
    /// Players (packet-driven clients), at least 1.
    pub players: usize,
    /// Mobs in the field.
    pub mobs: usize,
    /// Mob kinds, round robin (`minecraft:` is added when missing).
    pub mob_kinds: Vec<String>,
    /// Ticks measured after the warm-up.
    pub ticks: u32,
    /// Ticks before the measurement starts.
    pub warmup: u32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            players: 32,
            mobs: 1000,
            mob_kinds: vec![
                "zombie".to_owned(),
                "villager".to_owned(),
                "cow".to_owned(),
                "sheep".to_owned(),
            ],
            ticks: 200,
            warmup: 20,
        }
    }
}

/// Where the crowd and the field are, derived from the [`Config`].
#[derive(Clone, Copy, Debug)]
struct Layout {
    /// The field's first block in Z.
    field_z: i32,
    size_x: i32,
    size_z: i32,
}

impl Layout {
    fn new(cfg: &Config) -> Self {
        let lanes = cfg.players.min(LANES) as i32;
        let rows = cfg.players.div_ceil(LANES) as i32;
        let mob_side = (cfg.mobs as f64).sqrt().ceil() as i32;
        let field_z = lanes + FIELD_MARGIN;
        let walk = (f64::from((cfg.warmup + cfg.ticks).div_ceil(2)) * SPEED).ceil() as i32;
        let players_x = 1 + (rows - 1).max(0) * ROW + walk + EDGE;
        let field_x = mob_side * MOB_GAP + EDGE;
        Layout {
            field_z,
            size_x: players_x.max(field_x),
            size_z: field_z + mob_side * MOB_GAP + EDGE,
        }
    }

    /// The region the scenario generates and keeps ticking.
    fn region(&self) -> String {
        format!("[[0, -64, -4], [{}, -50, {}]]", self.size_x, self.size_z)
    }
}

/// One run's measurements.
#[derive(Clone, Debug)]
pub struct Run {
    pub helpers: usize,
    /// The server tick's milliseconds, one per measured tick.
    pub times: Vec<f64>,
    /// The harness's chunk settle before each measured tick, in milliseconds.
    pub settle: Vec<f64>,
    /// Packets the clients received over the measured ticks, and their bytes.
    pub packets: usize,
    pub bytes: usize,
    /// The packets by clientbound name: how many and how many bytes.
    pub packet_types: Vec<(String, usize, usize)>,
    /// The observed entity state at the end of the run.
    pub state: u64,
    /// What the measured ticks allocated, burned and held.
    pub resources: Resources,
}

/// What a run's measured ticks allocated, burned and held, measured around the server tick
/// alone: the harness's own packets, bookkeeping and chunk settle are outside the window.
///
/// The allocation counters are only fed by a binary that installs
/// [`crate::procstat::CountingAlloc`] as its global allocator; without one they stay zero.
#[derive(Clone, Copy, Debug, Default)]
pub struct Resources {
    /// Measured ticks.
    pub ticks: usize,
    /// Allocation calls inside the ticks.
    pub allocs: u64,
    /// Deallocation calls inside the ticks.
    pub deallocs: u64,
    /// Reallocation calls inside the ticks.
    pub reallocs: u64,
    /// Bytes the ticks asked for.
    pub bytes: u64,
    /// The process's highest live allocation so far, in bytes (since the process started, so it
    /// covers the world build and the warm-up too).
    pub peak_live: u64,
    /// Kernel CPU time of every thread inside the ticks, in 100 ns units.
    pub kernel_100ns: u64,
    /// User CPU time of every thread inside the ticks, in 100 ns units.
    pub user_100ns: u64,
    /// The ticks' wall time, in milliseconds.
    pub wall_ms: f64,
    /// The process's resident memory at the end of the run, in bytes.
    pub working_set: u64,
    /// The process's highest resident memory so far, in bytes.
    pub peak_working_set: u64,
    /// Page faults inside the ticks.
    pub page_faults: u64,
    /// Urgent jobs the tick phases queued ([`crate::phase_threads::counters`]).
    pub urgent_jobs: u64,
    /// Urgent jobs the waiting tick thread ran itself.
    pub helped: u64,
    /// Times a helper thread waited on the condvar for a job.
    pub helper_waits: u64,
    /// Fork-join scopes the tick phases opened ([`soulshale_server::scope_count`]): each one
    /// costs a boxed job per part, a queue lock, a wake-up and a wait.
    pub scopes: u64,
    /// Nanoseconds the tick's parallel parts took, summed over every thread that ran one
    /// ([`soulshale_server::part_nanos`]).
    pub part_nanos: u64,
    /// Whether the platform's process counters were readable.
    pub process_counters: bool,
}

impl Resources {
    fn add(
        &mut self,
        allocs: AllocSnapshot,
        process: ProcessSnapshot,
        process_before: &ProcessSnapshot,
        phases: crate::phase_threads::PhaseCounters,
        scopes: u64,
        part_nanos: u64,
        wall_ms: f64,
    ) {
        self.ticks += 1;
        self.allocs += allocs.allocs;
        self.deallocs += allocs.deallocs;
        self.reallocs += allocs.reallocs;
        self.bytes += allocs.bytes;
        self.peak_live = self.peak_live.max(allocs.peak_live);
        self.kernel_100ns += process.kernel_100ns;
        self.user_100ns += process.user_100ns;
        self.wall_ms += wall_ms;
        self.working_set = process.working_set;
        self.peak_working_set = self.peak_working_set.max(process.peak_working_set);
        self.page_faults += process.page_faults;
        self.urgent_jobs += phases.spawned;
        self.helped += phases.helped;
        self.helper_waits += phases.helper_waits;
        self.scopes += scopes;
        self.part_nanos += part_nanos;
        self.process_counters = process.available && process_before.available;
    }

    /// Allocation calls per measured tick.
    pub fn allocs_per_tick(&self) -> f64 {
        per_tick(self.allocs as f64, self.ticks)
    }

    /// Bytes requested per measured tick.
    pub fn bytes_per_tick(&self) -> f64 {
        per_tick(self.bytes as f64, self.ticks)
    }

    /// CPU time of every thread per measured tick, in milliseconds.
    pub fn cpu_ms_per_tick(&self) -> f64 {
        per_tick((self.kernel_100ns + self.user_100ns) as f64 / 10_000.0, self.ticks)
    }

    /// The cores the ticks really used: CPU time over wall time. `1.0` is one thread busy the
    /// whole tick; a parallel phase that burns helper threads for nothing shows up here as a
    /// ratio above 1 without a matching drop in wall time.
    pub fn cores(&self) -> f64 {
        if self.wall_ms > 0.0 {
            self.cpu_ms_per_tick() / (self.wall_ms / self.ticks.max(1) as f64)
        } else {
            f64::NAN
        }
    }

    /// The line the sweep prints under the timings.
    pub fn line(&self) -> String {
        let allocs = if self.allocs == 0 {
            "no allocator counters".to_owned()
        } else {
            format!(
                "{:>9.0} allocs/tick, {:>8.2} KiB/tick, {:>6} reallocs/tick, peak live {:>7.1} MiB",
                self.allocs_per_tick(),
                self.bytes_per_tick() / 1024.0,
                per_tick(self.reallocs as f64, self.ticks),
                self.peak_live as f64 / (1024.0 * 1024.0),
            )
        };
        let process = if self.process_counters {
            format!(
                "cpu {:>6.3} ms/tick (kernel {:>5.3}), cores {:>4.2}, working set {:>7.1} MiB \
                 (peak {:>7.1} MiB), {:>7} page faults",
                self.cpu_ms_per_tick(),
                per_tick(self.kernel_100ns as f64 / 10_000.0, self.ticks),
                self.cores(),
                self.working_set as f64 / (1024.0 * 1024.0),
                self.peak_working_set as f64 / (1024.0 * 1024.0),
                self.page_faults,
            )
        } else {
            "no process counters".to_owned()
        };
        let phases = format!(
            "{:>6.1} urgent jobs/tick, {:>6.1} helped/tick, {:>7.1} helper waits/tick, \
             {:>6.1} scopes/tick, {:>6.3} ms/tick in parts",
            per_tick(self.urgent_jobs as f64, self.ticks),
            per_tick(self.helped as f64, self.ticks),
            per_tick(self.helper_waits as f64, self.ticks),
            per_tick(self.scopes as f64, self.ticks),
            per_tick(self.part_nanos as f64 / 1_000_000.0, self.ticks),
        );
        format!("resources: {allocs}; {process}; {phases}")
    }
}

fn per_tick(total: f64, ticks: usize) -> f64 {
    if ticks == 0 {
        f64::NAN
    } else {
        total / ticks as f64
    }
}

impl Run {
    /// The percentile `q` of the tick times (nearest rank).
    pub fn percentile(&self, q: f64) -> f64 {
        percentile(&self.times, q)
    }

    pub fn mean(&self) -> f64 {
        mean(&self.times)
    }

    pub fn max(&self) -> f64 {
        self.times.iter().copied().fold(f64::NAN, f64::max)
    }

    /// The mean of the harness's chunk settle.
    pub fn settle_mean(&self) -> f64 {
        mean(&self.settle)
    }

    /// The share of a 50 ms tick budget the mean leaves free.
    pub fn headroom(&self) -> f64 {
        1.0 - self.mean() / 50.0
    }

    /// The `n` most frequent clientbound packets: name, count per tick, bytes per tick, and
    /// each one's share of the packets and of the bytes.
    pub fn top_packets(&self, n: usize) -> String {
        let ticks = self.times.len().max(1) as f64;
        let mut sorted = self.packet_types.clone();
        sorted.sort_by(|a, b| b.1.cmp(&a.1));
        let mut out = String::new();
        for (name, count, bytes) in sorted.iter().take(n) {
            out.push_str(&format!(
                "  {:>9.1}/tick {:>10.0} B/tick {:>5.1} % of packets {:>5.1} % of bytes  {}\n",
                *count as f64 / ticks,
                *bytes as f64 / ticks,
                *count as f64 * 100.0 / self.packets.max(1) as f64,
                *bytes as f64 * 100.0 / self.bytes.max(1) as f64,
                name,
            ));
        }
        out
    }

    /// The line the sweep prints.
    pub fn line(&self) -> String {
        format!(
            "helpers {:>2}: {:>4} ticks, mean {:>7.3} ms, p50 {:>7.3}, p95 {:>7.3}, p99 {:>7.3}, \
             max {:>8.3}, headroom {:>5.1} %, settle {:>6.3} ms, {:>7} packets ({:>9} bytes), \
             state {:016x}",
            self.helpers,
            self.times.len(),
            self.mean(),
            self.percentile(0.5),
            self.percentile(0.95),
            self.percentile(0.99),
            self.max(),
            self.headroom() * 100.0,
            self.settle_mean(),
            self.packets,
            self.bytes,
            self.state,
        )
    }
}

/// The percentile `q` of `values` (nearest rank).
pub fn percentile(values: &[f64], q: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = ((sorted.len() - 1) as f64 * q) as usize;
    sorted[at]
}

/// The mean of `values`.
pub fn mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

fn mob_kind(raw: &str) -> String {
    if raw.contains(':') {
        raw.to_owned()
    } else {
        format!("minecraft:{raw}")
    }
}

fn player(name: &str, pos: [f64; 3], yaw: f32, index: usize) -> EntitySpec {
    EntitySpec {
        name: name.to_owned(),
        kind: "minecraft:player".to_owned(),
        pos,
        rot: [yaw, 0.0],
        seed: i64::try_from(index).unwrap_or(0) + 1,
        baby: None,
        finalize: false,
        motion: None,
        weather_state: None,
        client: true,
        inventory: Vec::new(),
        food: None,
        game_mode: None,
        join: None,
        op: false,
    }
}

fn mob(name: &str, kind: &str, pos: [f64; 3], index: usize) -> EntitySpec {
    EntitySpec {
        name: name.to_owned(),
        kind: mob_kind(kind),
        pos,
        rot: [0.0, 0.0],
        seed: i64::try_from(index).unwrap_or(0),
        baby: None,
        finalize: false,
        motion: None,
        weather_state: None,
        client: false,
        inventory: Vec::new(),
        food: None,
        game_mode: None,
        join: None,
        op: false,
    }
}

/// The crowd and the field as entities.
fn entities(cfg: &Config, layout: &Layout) -> Vec<EntitySpec> {
    let mut out = Vec::with_capacity(cfg.players + cfg.mobs);
    for i in 0..cfg.players {
        let (lane, row) = (i % LANES, i / LANES);
        let x = f64::from(1 + row as i32 * ROW) + 0.5;
        let z = lane as f64 + 0.5;
        out.push(player(&format!("p{i}"), [x, GROUND, z], -90.0, i));
    }
    let side = cfg.mobs.max(1);
    let side = ((side as f64).sqrt().ceil() as usize).max(1);
    for i in 0..cfg.mobs {
        let x = ((i % side) * MOB_GAP as usize) as i32;
        let z = ((i / side) * MOB_GAP as usize) as i32;
        let kind = cfg
            .mob_kinds
            .get(i % cfg.mob_kinds.len().max(1))
            .map_or("minecraft:cow", String::as_str);
        out.push(mob(
            &format!("m{i}"),
            kind,
            [
                f64::from(x) + 1.5,
                GROUND,
                f64::from(layout.field_z + z) + 1.5,
            ],
            i,
        ));
    }
    out
}

/// The world of `cfg` with the crowd and the field, ready for its first tick.
fn world(
    cfg: &Config,
    layout: &Layout,
    helpers: usize,
) -> Result<(ServerWorld, Vec<EntitySpec>), String> {
    let scenario = Scenario::parse(
        "scale_bench",
        &format!(
            r#"{{"dimensions": true, "client_view": true, "time": 18000, "difficulty": "normal",
                "ticks": {},
                "rules": {{"respawn_radius": "0"}},
                "region": {}}}"#,
            cfg.warmup + cfg.ticks,
            layout.region()
        ),
    )?;
    let mut world = ServerWorld::with_phase_threads(&scenario.world, helpers)?;
    let entities = entities(cfg, layout);
    world.add_entities(&entities, 0)?;
    Ok((world, entities))
}

/// The observed entity state of the whole region, as a hash.
fn state_hash(world: &ServerWorld, layout: &Layout) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut obs = Vec::new();
    world.entities(
        BlockPos::new(-64, -64, -64),
        BlockPos::new(layout.size_x + 64, 0, layout.size_z + 64),
        &mut obs,
    );
    let mut h = std::hash::DefaultHasher::new();
    format!("{obs:?}").hash(&mut h);
    h.finish()
}

/// Runs the crowd and the field with `helpers` phase threads besides the tick thread.
/// `helpers == 0` is the tick thread alone (`Compute::for_each` runs inline with one phase
/// thread, so no urgent job is queued).
pub fn run(cfg: &Config, helpers: usize) -> Result<Run, String> {
    if cfg.players == 0 {
        return Err("at least one player".to_owned());
    }
    let layout = Layout::new(cfg);
    let (mut world, entities) = world(cfg, &layout, helpers)?;
    let mut pos: Vec<Vec3> = entities
        .iter()
        .map(|e| Vec3::new(e.pos[0], e.pos[1], e.pos[2]))
        .collect();
    let mut times = Vec::new();
    let mut settle = Vec::new();
    let mut resources = Resources::default();
    let mut packets = 0;
    let mut bytes = 0;
    let mut by_type: Vec<(String, usize, usize)> = Vec::new();
    let total = cfg.warmup + cfg.ticks;
    for tick in 0..total {
        // The clients accept the server's teleports (the join's, turned back moves).
        for (i, spec) in entities.iter().enumerate().take(cfg.players) {
            let id = world.player_id(&spec.name)?;
            let pending = world
                .server_mut()
                .world(soulshale_server::WorldId(0))
                .level()
                .entities
                .player(id)
                .and_then(|p| p.connection.movement.pending_teleport());
            if let Some((teleport, to)) = pending {
                world.send_packet(
                    &spec.name,
                    ServerboundPlay::AcceptTeleportation(AcceptTeleportation {
                        id: teleport,
                        x: to.x,
                        y: to.y,
                        z: to.z,
                        y_rot: 0.0,
                        x_rot: 0.0,
                    }),
                )?;
                if let Some(p) = pos.get_mut(i) {
                    *p = to;
                }
            }
        }
        // Half the run forwards, half back.
        let forwards = tick < total / 2;
        let step = if forwards { SPEED } else { -SPEED };
        for (i, spec) in entities.iter().enumerate().take(cfg.players) {
            let Some(p) = pos.get_mut(i) else { continue };
            p.x += step;
            world.send_packet(
                &spec.name,
                ServerboundPlay::MovePlayerPos(MovePlayerPos {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                    flags: MoveFlags {
                        on_ground: true,
                        horizontal_collision: false,
                    },
                }),
            )?;
        }
        for spec in entities.iter().take(cfg.players) {
            world.send_packet(&spec.name, ServerboundPlay::ClientTickEnd(ClientTickEnd))?;
        }
        let allocs_before = ALLOC.snapshot();
        let process_before = ProcessSnapshot::capture();
        let phases_before = crate::phase_threads::counters();
        let scopes_before = soulshale_server::scope_count();
        let parts_before = soulshale_server::part_nanos();
        let (settled, ticked) = world.step_timed();
        let process_after = ProcessSnapshot::capture();
        let phases_after = crate::phase_threads::counters();
        let scopes_after = soulshale_server::scope_count();
        let parts_after = soulshale_server::part_nanos();
        let allocs_after = ALLOC.snapshot();
        if tick >= cfg.warmup {
            times.push(ticked);
            settle.push(settled);
            resources.add(
                allocs_after.since(&allocs_before),
                process_after.since(&process_before),
                &process_before,
                phases_after.since(&phases_before),
                scopes_after.saturating_sub(scopes_before),
                parts_after.saturating_sub(parts_before),
                ticked,
            );
        }
        for (_, stream) in world.take_streams() {
            if tick >= cfg.warmup {
                packets += stream.len();
                for packet in &stream {
                    bytes += packet.len();
                    let name = packet_name(packet);
                    match by_type.iter_mut().find(|(n, _, _)| *n == name) {
                        Some((_, count, size)) => {
                            *count += 1;
                            *size += packet.len();
                        }
                        None => by_type.push((name, 1, packet.len())),
                    }
                }
            }
        }
    }
    let state = state_hash(&world, &layout);
    Ok(Run {
        helpers,
        times,
        settle,
        packets,
        bytes,
        packet_types: by_type,
        state,
        resources,
    })
}

/// The clientbound packet's name from its leading id, `?` when the id is unknown.
fn packet_name(packet: &[u8]) -> String {
    soulshale_protocol::codec::Reader::new(packet)
        .varint()
        .ok()
        .and_then(|id| usize::try_from(id).ok())
        .and_then(|id| soulshale_protocol::ids::play::clientbound::NAMES.get(id).copied())
        .unwrap_or("?")
        .to_owned()
}

/// Installs the profiler's allocation probe ([`soulshale_server::allocprobe`]) on this
/// process's counters, so a `/soulshale profile` report also lists allocation calls and bytes
/// per tick phase. The first installation wins; a later one returns `false`.
pub fn install_alloc_probe() -> bool {
    soulshale_server::allocprobe::set_alloc_probe(Box::new(|| {
        let snapshot = ALLOC.snapshot();
        soulshale_server::allocprobe::AllocCounters {
            allocs: snapshot.allocs + snapshot.reallocs,
            bytes: snapshot.bytes,
        }
    }))
}

/// Runs `helpers` in the given order and prints one line per run.
pub fn sweep(cfg: &Config, helpers: &[usize]) -> Result<Vec<Run>, String> {
    let mut runs = Vec::new();
    for &n in helpers {
        let before = fan_out_counters();
        let ahead_before = ahead_counters();
        let walk_before = walk_counters();
        let cost_before = ahead_cost_counters();
        let run = run(cfg, n)?;
        let after = fan_out_counters();
        let ahead_after = ahead_counters();
        let walk_after = walk_counters();
        let cost_after = ahead_cost_counters();
        println!("{}", run.line());
        println!("{}", run.resources.line());
        println!("{}", fan_out_line(before, after, run.resources.ticks));
        println!("{}", ahead_line(ahead_before, ahead_after, run.resources.ticks));
        println!(
            "{}",
            walk_line(walk_before, walk_after, run.resources.ticks)
        );
        println!(
            "{}",
            ahead_cost_line(cost_before, cost_after, run.resources.ticks)
        );
        runs.push(run);
    }
    Ok(runs)
}

fn ahead_cost_counters() -> soulshale_server::AheadPartCost {
    soulshale_server::ahead_cost_stats()
}

/// What the two stages of the work done ahead cost per measured tick. The two longest ones are
/// the process's largest single player so far, not this run's.
fn ahead_cost_line(
    before: soulshale_server::AheadPartCost,
    after: soulshale_server::AheadPartCost,
    ticks: usize,
) -> String {
    let ticks = ticks.max(1) as f64;
    let per = |b: u64, a: u64| a.saturating_sub(b) as f64 / ticks;
    format!(
        "ahead-cost: take {:>6.3} ms/tick, collide {:>6.3} ms/tick over {:>6.1} players \
         ({:>5.1} without packets, {:>5.1} packets/tick); longest player so far: take \
         {:>6.1} us, collide {:>6.1} us",
        per(before.take_nanos, after.take_nanos) / 1_000_000.0,
        per(before.collide_nanos, after.collide_nanos) / 1_000_000.0,
        per(before.players, after.players),
        per(before.empty_players, after.empty_players),
        per(before.packets, after.packets),
        after.max_take_nanos as f64 / 1000.0,
        after.max_collide_nanos as f64 / 1000.0,
    )
}

fn walk_counters() -> [u64; 3] {
    let (a, b) = soulshale_game::survival::inside::walk_ahead_stats();
    [soulshale_server::walks_worked_out(), a, b]
}

/// What the walks through the blocks worked out ahead were worth per measured tick.
fn walk_line(before: [u64; 3], after: [u64; 3], ticks: usize) -> String {
    let ticks = ticks.max(1) as f64;
    let per = |i: usize| after[i].saturating_sub(before[i]) as f64 / ticks;
    let worked_out = per(0);
    let taken = per(1);
    format!(
        "walks:     {:>7.1} walks/tick worked out ahead, {:>7.1} taken ({:>5.1} %), \
         {:>7.1} walked again",
        worked_out,
        taken,
        if worked_out > 0.0 {
            taken * 100.0 / worked_out
        } else {
            0.0
        },
        per(2),
    )
}

fn ahead_counters() -> [u64; 5] {
    let (a, b, c, d) = soulshale_game::player::ahead_stats();
    [
        soulshale_server::ahead_cost_stats().worked_out,
        a,
        b,
        c,
        d,
    ]
}

/// What the collisions worked out ahead were worth per measured tick.
fn ahead_line(before: [u64; 5], after: [u64; 5], ticks: usize) -> String {
    let ticks = ticks.max(1) as f64;
    let per = |i: usize| after[i].saturating_sub(before[i]) as f64 / ticks;
    let worked_out = per(0);
    let taken = per(1);
    format!(
        "ahead:     {:>7.1} collisions/tick worked out ahead, {:>7.1} taken ({:>5.1} %), \
         {:>7.1} worked out again, {:>7.1} with no answer ahead, {:>7.1} with entities in the way",
        worked_out,
        taken,
        if worked_out > 0.0 {
            taken * 100.0 / worked_out
        } else {
            0.0
        },
        per(2),
        per(3),
        per(4),
    )
}

fn fan_out_counters() -> [u64; 6] {
    let (a, b, c, d, e, f) = soulshale_server::fan_out_stats();
    [a, b, c, d, e, f]
}

/// What the two stages of the entity fan-out did per measured tick.
fn fan_out_line(before: [u64; 6], after: [u64; 6], ticks: usize) -> String {
    let ticks = ticks.max(1) as f64;
    let per = |i: usize| after[i].saturating_sub(before[i]) as f64 / ticks;
    format!(
        "fan-out:   fill {:>6.3} ms/tick in {:>5.1} parts, {:>8.1} KiB/tick; send {:>6.3} ms/tick \
         in {:>5.1} parts, {:>7.1} send_batch/tick",
        per(0) / 1_000_000.0,
        per(1),
        per(2) / 1024.0,
        per(3) / 1_000_000.0,
        per(4),
        per(5),
    )
}

/// Runs the crowd and the field under the server's own profiler (`/soulshale profile`) and
/// returns the report it wrote. The profiler adds its own cost, so the tick times of this run
/// are not comparable with [`run`]'s; it answers "which phase costs what", not "how fast".
pub fn profile(cfg: &Config, helpers: usize) -> Result<String, String> {
    if cfg.players == 0 {
        return Err("at least one player".to_owned());
    }
    let layout = Layout::new(cfg);
    let (mut world, entities) = world(cfg, &layout, helpers)?;
    let mut pos: Vec<Vec3> = entities
        .iter()
        .map(|e| Vec3::new(e.pos[0], e.pos[1], e.pos[2]))
        .collect();
    let total = cfg.warmup + cfg.ticks;
    let mut started = false;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    for tick in 0.. {
        if tick >= total && started {
            // The profiler runs on wall-clock seconds; keep stepping until its report is there.
            let reports = world.dir().join("profiles");
            let done = std::fs::read_dir(&reports).is_ok_and(|mut d| d.next().is_some());
            if done || std::time::Instant::now() > deadline {
                break;
            }
        }
        if tick == cfg.warmup {
            world.command("soulshale profile 1")?;
            started = true;
        }
        for (i, spec) in entities.iter().enumerate().take(cfg.players) {
            let id = world.player_id(&spec.name)?;
            let pending = world
                .server_mut()
                .world(soulshale_server::WorldId(0))
                .level()
                .entities
                .player(id)
                .and_then(|p| p.connection.movement.pending_teleport());
            if let Some((teleport, to)) = pending {
                world.send_packet(
                    &spec.name,
                    ServerboundPlay::AcceptTeleportation(AcceptTeleportation {
                        id: teleport,
                        x: to.x,
                        y: to.y,
                        z: to.z,
                        y_rot: 0.0,
                        x_rot: 0.0,
                    }),
                )?;
                if let Some(p) = pos.get_mut(i) {
                    *p = to;
                }
            }
        }
        let forwards = tick % total < total / 2;
        let step = if forwards { SPEED } else { -SPEED };
        for (i, spec) in entities.iter().enumerate().take(cfg.players) {
            let Some(p) = pos.get_mut(i) else { continue };
            p.x += step;
            world.send_packet(
                &spec.name,
                ServerboundPlay::MovePlayerPos(MovePlayerPos {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                    flags: MoveFlags {
                        on_ground: true,
                        horizontal_collision: false,
                    },
                }),
            )?;
        }
        for spec in entities.iter().take(cfg.players) {
            world.send_packet(&spec.name, ServerboundPlay::ClientTickEnd(ClientTickEnd))?;
        }
        world.step();
        for (_, stream) in world.take_streams() {
            drop(stream);
        }
        if tick > 100_000 {
            break;
        }
    }
    let reports = world.dir().join("profiles");
    let mut newest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
    for entry in std::fs::read_dir(&reports).map_err(|e| format!("{}: {e}", reports.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let at = entry
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
        if newest.as_ref().is_none_or(|(t, _)| at > *t) {
            newest = Some((at, entry.path()));
        }
    }
    let (_, path) = newest.ok_or_else(|| format!("no report in {}", reports.display()))?;
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}
