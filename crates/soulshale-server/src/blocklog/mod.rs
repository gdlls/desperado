//! The block log (#668): who changed which block when, looked up with `/soulshale inspect`
//! and `/soulshale blocklog lookup`, undone with `/soulshale rollback` and `restore`.
//!
//! The levels note their changes ([`soulshale_game::level::block_log`]); at the end of its
//! tick a world hands them to the log's thread, which turns them into entries and appends them
//! to the world's files ([`soulshale_storage::blocklog`]) every few seconds. Lookups and the
//! plans of rollbacks run on that thread too; a rollback then sets its blocks on the world's
//! own thread, a few milliseconds per tick ([`plan`]). While the log is off nothing of this
//! exists and a world's tick costs one load of an empty slot.

pub(crate) mod plan;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use soulshale_game::level::block_log::{Cause, Change, Kinds, What};
use soulshale_storage::blocklog::{Action, Actor, Entry, Filter, Log};

use crate::global::Global;
use crate::world::{ServerWorld, WorldId};

/// The block log once it was turned on (kept while the server runs, also when turned off).
pub(crate) type Slot = OnceLock<Arc<BlockLog>>;

/// How long entries wait before they are written.
const FLUSH_INTERVAL: Duration = Duration::from_secs(5);
/// Entries that are written at once without waiting.
const FLUSH_ENTRIES: usize = 16_384;
/// The most entries one lookup collects.
pub(crate) const MAX_RESULTS: usize = 2_000_000;
/// Milliseconds of a day.
const DAY_MS: i64 = 86_400_000;

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The `blocklog` settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    pub(crate) enabled: bool,
    pub(crate) kinds: Kinds,
    pub(crate) keep_days: u32,
    pub(crate) max_size_mb: u32,
    pub(crate) rollback_tick_millis: u32,
}

impl Settings {
    pub(crate) fn of(config: &soulshale_config::Config) -> Settings {
        let b = &config.server.blocklog;
        Settings {
            enabled: b.enabled,
            kinds: Kinds {
                players: b.record_players,
                containers: b.record_containers,
                signs: b.record_signs,
                explosions: b.record_explosions,
                fire: b.record_fire,
                fluids: b.record_fluids,
                pistons: b.record_pistons,
                entities: b.record_entities,
            },
            keep_days: b.keep_days,
            max_size_mb: b.max_size_mb,
            rollback_tick_millis: b.rollback_tick_millis,
        }
    }
}

fn pack(k: Kinds) -> u8 {
    [
        k.players,
        k.containers,
        k.signs,
        k.explosions,
        k.fire,
        k.fluids,
        k.pistons,
        k.entities,
    ]
    .iter()
    .enumerate()
    .fold(0, |bits, (i, on)| bits | (u8::from(*on) << i))
}

fn unpack(bits: u8) -> Kinds {
    let on = |i: u8| bits & (1 << i) != 0;
    Kinds {
        players: on(0),
        containers: on(1),
        signs: on(2),
        explosions: on(3),
        fire: on(4),
        fluids: on(5),
        pistons: on(6),
        entities: on(7),
    }
}

/// What a lookup gives its asker: the entries with their worlds.
pub(crate) type Found = Vec<(WorldId, Entry)>;
/// Told the entries of a lookup, on the log's thread.
pub(crate) type Reply = Box<dyn FnOnce(Found) + Send>;

enum Job {
    Record {
        dir: PathBuf,
        time_ms: i64,
        changes: Vec<Change>,
        names: Vec<(u128, String)>,
    },
    Query {
        worlds: Vec<(WorldId, PathBuf)>,
        filter: Filter,
        reply: Reply,
    },
    Prune {
        dirs: Vec<PathBuf>,
        cutoff_ms: Option<i64>,
        max_bytes: u64,
    },
    Flush(mpsc::Sender<()>),
}

/// What a command source last looked up, and the rollback it may confirm.
#[derive(Default)]
pub(crate) struct Session {
    /// The entries of the last lookup, newest first, and its title.
    pub(crate) lookup: Vec<(WorldId, Entry)>,
    pub(crate) title: String,
    /// More entries matched than the lookup kept.
    pub(crate) cut: bool,
    /// The lookup is a block's history in inspector mode (no positions shown).
    pub(crate) inspector: bool,
    /// A rollback or restore waiting for its confirmation, with when it was planned.
    pub(crate) plan: Option<(plan::Plan, Instant)>,
}

/// The block log of the server.
pub(crate) struct BlockLog {
    tx: mpsc::Sender<Job>,
    /// Recording is on.
    on: AtomicBool,
    /// What is recorded ([`Kinds`] as bits).
    kinds: AtomicU8,
    pub(crate) rollback_tick_millis: AtomicU32,
    /// The log folders of the worlds that recorded.
    dirs: Mutex<Vec<(WorldId, PathBuf)>>,
    /// The rollbacks and restores to apply, per world.
    pub(crate) jobs: Mutex<Vec<plan::Apply>>,
    /// Some world has a rollback to apply.
    pub(crate) jobs_waiting: AtomicBool,
    /// The sessions of the command sources by UUID (0 for the console).
    pub(crate) sessions: Mutex<HashMap<u128, Session>>,
    /// The settings last applied.
    settings: Mutex<Settings>,
    /// When entries were last pruned; `None` before the first time.
    pruned: Mutex<Option<Instant>>,
}

impl std::fmt::Debug for BlockLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BlockLog")
            .field("on", &self.on)
            .finish_non_exhaustive()
    }
}

impl BlockLog {
    /// Starts the log's thread.
    fn start(settings: Settings) -> std::io::Result<BlockLog> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("Soulshale block log".to_owned())
            .spawn(move || run(&rx))?;
        Ok(BlockLog {
            tx,
            on: AtomicBool::new(settings.enabled),
            kinds: AtomicU8::new(pack(settings.kinds)),
            rollback_tick_millis: AtomicU32::new(settings.rollback_tick_millis),
            dirs: Mutex::new(Vec::new()),
            jobs: Mutex::new(Vec::new()),
            jobs_waiting: AtomicBool::new(false),
            sessions: Mutex::new(HashMap::new()),
            settings: Mutex::new(settings),
            pruned: Mutex::new(None),
        })
    }

    /// What the worlds record now; `None` while off.
    pub(crate) fn kinds(&self) -> Option<Kinds> {
        self.on
            .load(Ordering::Relaxed)
            .then(|| unpack(self.kinds.load(Ordering::Relaxed)))
    }

    /// The log folder of a world that recorded.
    pub(crate) fn dir_of(&self, world: WorldId) -> Option<PathBuf> {
        lock(&self.dirs)
            .iter()
            .find(|(w, _)| *w == world)
            .map(|(_, d)| d.clone())
    }

    fn register(&self, world: WorldId, dir: PathBuf) {
        let mut dirs = lock(&self.dirs);
        if !dirs.iter().any(|(w, _)| *w == world) {
            dirs.push((world, dir));
        }
    }

    fn send(&self, job: Job) {
        if self.tx.send(job).is_err() {
            log::warn!("The block log's thread is gone; block changes are not recorded");
        }
    }

    /// Looks up the entries of `filter` in `worlds` on the log's thread; `reply` gets them
    /// there (after everything recorded so far is written). `false` when the thread is gone.
    pub(crate) fn query(
        &self,
        worlds: Vec<(WorldId, PathBuf)>,
        filter: Filter,
        reply: Reply,
    ) -> bool {
        let job = Job::Query {
            worlds,
            filter,
            reply,
        };
        let sent = self.tx.send(job).is_ok();
        if !sent {
            log::warn!("The block log's thread is gone; block changes are not recorded");
        }
        sent
    }

    /// Writes what was recorded and waits for it.
    fn flush_and_wait(&self) {
        let (done, wait) = mpsc::channel();
        self.send(Job::Flush(done));
        let _ = wait.recv_timeout(Duration::from_secs(30));
    }

    fn prune(&self, settings: &Settings) {
        let cutoff_ms = (settings.keep_days > 0)
            .then(|| now_ms().saturating_sub(i64::from(settings.keep_days) * DAY_MS));
        let dirs = lock(&self.dirs).iter().map(|(_, d)| d.clone()).collect();
        self.send(Job::Prune {
            dirs,
            cutoff_ms,
            max_bytes: u64::from(settings.max_size_mb) * 1024 * 1024,
        });
    }
}

/// Once per server tick: starts the log when it is turned on and follows changes of its
/// settings (a config reload); prunes old entries at the start and once a day.
pub(crate) fn server_tick(server: &crate::server::Server, tick: u64) {
    if !tick.is_multiple_of(20) {
        return;
    }
    let global = server.global();
    let settings = Settings::of(server.config());
    let log = match global.operator.blocklog.get() {
        Some(log) => log,
        None if !settings.enabled => return,
        None => {
            let Ok(log) = BlockLog::start(settings).map_err(|e| {
                log::warn!("Cannot start the block log: {e}");
            }) else {
                return;
            };
            global.operator.blocklog.get_or_init(|| Arc::new(log));
            log::info!("Block log on: /soulshale inspect, rollback and restore");
            return;
        }
    };
    let changed = {
        let mut current = lock(&log.settings);
        let changed = *current != settings;
        *current = settings;
        changed
    };
    if changed {
        log.on.store(settings.enabled, Ordering::Relaxed);
        log.kinds.store(pack(settings.kinds), Ordering::Relaxed);
        log.rollback_tick_millis
            .store(settings.rollback_tick_millis, Ordering::Relaxed);
    }
    let due = {
        // The worlds name their folders in their first tick with the log: then the first
        // pruning runs, and again once a day.
        let mut pruned = lock(&log.pruned);
        let due = changed || pruned.is_none_or(|at| at.elapsed() >= Duration::from_hours(24));
        if due && !lock(&log.dirs).is_empty() {
            *pruned = Some(Instant::now());
            true
        } else {
            false
        }
    };
    if due {
        log.prune(&settings);
    }
}

/// The folder of a world's log.
fn dir_of_world(world: &ServerWorld) -> PathBuf {
    world.data.dir().join("blocklog")
}

/// At the end of a world's tick: the level records what the log wants, its changes go to the
/// log's thread, and a rollback goes on.
pub(crate) fn tick_world(world: &mut ServerWorld, global: &Global) {
    let Some(log) = global.operator.blocklog.get() else {
        return;
    };
    let kinds = log.kinds();
    if world.level().block_log_kinds() != kinds {
        world.level_mut().set_block_log(kinds);
        if kinds.is_some() {
            log.register(world.id(), dir_of_world(world));
        }
    }
    if kinds.is_some() {
        record(world, log);
    }
    if log.jobs_waiting.load(Ordering::Relaxed) {
        plan::step(world, global, log);
    }
}

/// Hands the level's changes to the log's thread.
fn record(world: &mut ServerWorld, log: &BlockLog) {
    let changes = world.level_mut().take_logged_changes();
    if changes.is_empty() {
        return;
    }
    let mut names: Vec<(u128, String)> = Vec::new();
    for change in &changes {
        if let Cause::Player(uuid) = change.cause
            && !names.iter().any(|(u, _)| *u == uuid)
        {
            let name = world
                .level()
                .entities
                .players
                .iter()
                .find(|(id, _)| {
                    world
                        .level()
                        .entities
                        .store
                        .get(*id)
                        .is_some_and(|e| e.uuid() == uuid)
                })
                .map(|(_, p)| p.profile.name.clone());
            names.push((uuid, name.unwrap_or_default()));
        }
    }
    log.send(Job::Record {
        dir: dir_of_world(world),
        time_ms: now_ms(),
        changes,
        names,
    });
}

/// A world stops: what it recorded last is written before the server exits.
pub(crate) fn stop_world(world: &mut ServerWorld, global: &Global) {
    let Some(log) = global.operator.blocklog.get() else {
        return;
    };
    if log.kinds().is_some() {
        record(world, log);
    }
    log.flush_and_wait();
}

/// After a player's packets: the blocks it clicked in inspector mode are looked up.
pub(crate) fn inspect(
    global: &Global,
    world: WorldId,
    player: &mut soulshale_game::player::PlayerData,
    uuid: u128,
) {
    if player.connection.inspector.clicked.is_empty() {
        return;
    }
    let clicked = std::mem::take(&mut player.connection.inspector.clicked);
    let sink = Arc::clone(&player.connection.sink);
    let Some(log) = global.operator.blocklog.get() else {
        return;
    };
    let Some(dir) = log.dir_of(world) else {
        crate::commands::blocklog_cmd::send_nothing_recorded(sink.as_ref());
        return;
    };
    let Some(global) = global.arc() else {
        return;
    };
    for pos in clicked {
        let p = [pos.x, pos.y, pos.z];
        let filter = Filter {
            area: Some((p, p)),
            ..Filter::default()
        };
        let sink = Arc::clone(&sink);
        let global = Arc::clone(&global);
        log.query(
            vec![(world, dir.clone())],
            filter,
            Box::new(move |found| {
                crate::commands::blocklog_cmd::inspected(&global, uuid, sink.as_ref(), p, found);
            }),
        );
    }
}

// --- The log's thread ------------------------------------------------------------------------

fn run(rx: &mpsc::Receiver<Job>) {
    let mut logs: HashMap<PathBuf, Log> = HashMap::new();
    let mut pending: HashMap<PathBuf, Vec<Entry>> = HashMap::new();
    let mut count = 0usize;
    let mut oldest: Option<Instant> = None;
    loop {
        let wait = oldest.map_or(Duration::from_hours(1), |o| {
            FLUSH_INTERVAL.saturating_sub(o.elapsed())
        });
        let job = match rx.recv_timeout(wait) {
            Ok(job) => Some(job),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                flush(&mut logs, &mut pending);
                return;
            }
        };
        match job {
            Some(Job::Record {
                dir,
                time_ms,
                changes,
                names,
            }) => {
                let list = pending.entry(dir).or_default();
                let before = list.len();
                list.extend(changes.into_iter().map(|c| entry_of(c, time_ms, &names)));
                count += list.len() - before;
                oldest.get_or_insert_with(Instant::now);
            }
            Some(Job::Query {
                worlds,
                filter,
                reply,
            }) => {
                flush(&mut logs, &mut pending);
                reply(query(&mut logs, worlds, &filter));
            }
            Some(Job::Prune {
                dirs,
                cutoff_ms,
                max_bytes,
            }) => {
                flush(&mut logs, &mut pending);
                prune(&mut logs, dirs, cutoff_ms, max_bytes);
            }
            Some(Job::Flush(done)) => {
                flush(&mut logs, &mut pending);
                let _ = done.send(());
            }
            None => {}
        }
        if job_due(oldest) || count >= FLUSH_ENTRIES {
            flush(&mut logs, &mut pending);
        }
        if pending.is_empty() {
            count = 0;
            oldest = None;
        }
    }
}

fn job_due(oldest: Option<Instant>) -> bool {
    oldest.is_some_and(|o| o.elapsed() >= FLUSH_INTERVAL)
}

fn log_of(logs: &mut HashMap<PathBuf, Log>, dir: PathBuf) -> &mut Log {
    logs.entry(dir.clone()).or_insert_with(|| Log::new(dir))
}

fn flush(logs: &mut HashMap<PathBuf, Log>, pending: &mut HashMap<PathBuf, Vec<Entry>>) {
    for (dir, entries) in pending.drain() {
        // A failed write is logged by the log; the entries are lost, the game goes on.
        let _ = log_of(logs, dir).append(&entries);
    }
}

fn query(
    logs: &mut HashMap<PathBuf, Log>,
    worlds: Vec<(WorldId, PathBuf)>,
    filter: &Filter,
) -> Found {
    let mut found = Vec::new();
    for (world, dir) in worlds {
        let result = log_of(logs, dir).for_each(filter, |e| {
            if found.len() < MAX_RESULTS {
                found.push((world, e));
            }
        });
        if let Err(e) = result {
            log::warn!("Cannot read the block log: {e}");
        }
    }
    found
}

fn prune(
    logs: &mut HashMap<PathBuf, Log>,
    dirs: Vec<PathBuf>,
    cutoff_ms: Option<i64>,
    max_bytes: u64,
) {
    for dir in dirs {
        match log_of(logs, dir.clone()).prune(cutoff_ms, max_bytes) {
            Ok(p) if p.entries > 0 => log::info!(
                "Block log {}: removed {} old entries ({} KiB)",
                dir.display(),
                p.entries,
                p.bytes / 1024
            ),
            Ok(_) => {}
            Err(e) => log::warn!("Cannot prune the block log {}: {e}", dir.display()),
        }
    }
}

/// A block state as the log stores it.
fn state_text(state: soulshale_data::block::BlockState) -> String {
    soulshale_game::block::hook_events::state_text(state)
}

fn nbt_bytes(c: &soulshale_nbt::Compound) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    soulshale_nbt::write::write_network_compound(c, &mut out).ok()?;
    Some(out)
}

/// The entry of a recorded change.
fn entry_of(change: Change, time_ms: i64, names: &[(u128, String)]) -> Entry {
    let actor = match change.cause {
        Cause::Player(uuid) => Actor::Player {
            uuid,
            name: names
                .iter()
                .find(|(u, _)| *u == uuid)
                .map(|(_, n)| n.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| crate::player_list::Uuid(uuid).to_string()),
        },
        cause => Actor::Cause(cause.name().unwrap_or_default()),
    };
    let pos = [change.pos.x, change.pos.y, change.pos.z];
    let old_nbt = change.old_nbt.as_ref().and_then(nbt_bytes);
    match change.what {
        What::Block => {
            let action = if change.new.is_air() {
                Action::Break
            } else if change.old.is_air() || !change.old.fluid_state().is_empty() {
                Action::Place
            } else {
                Action::Change
            };
            Entry {
                time_ms,
                pos,
                action,
                actor,
                old: state_text(change.old),
                new: state_text(change.new),
                old_nbt,
                new_nbt: None,
                amount: 0,
            }
        }
        What::Sign(new) => Entry {
            time_ms,
            pos,
            action: Action::Sign,
            actor,
            old: state_text(change.old),
            new: state_text(change.new),
            old_nbt,
            new_nbt: nbt_bytes(&new),
            amount: 0,
        },
        What::Container(item, amount) => {
            let id = soulshale_game::item::item_id(&item).name().to_owned();
            Entry {
                time_ms,
                pos,
                action: Action::Container,
                actor,
                old: id.clone(),
                new: id,
                old_nbt: nbt_bytes(&soulshale_game::item_nbt::stack_to_nbt(&item)),
                new_nbt: None,
                amount,
            }
        }
    }
}

#[cfg(test)]
mod tests;
