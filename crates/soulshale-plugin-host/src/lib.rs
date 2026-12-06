//! Native plugin host: loading and validation, event bus, handle tables, lifecycle, crash attribution and slot provider adapters.
//!
//! The server owns one [`PluginHost`]. It
//!
//! 1. discovers and validates the packages in `plugins/` and calls their `load` before the
//!    worlds exist ([`PluginHost::load`]), so plugins can register commands, events and slot
//!    providers;
//! 2. adds the plugins' commands to the command tree ([`PluginHost::register_commands`]) and
//!    hands their providers to the slots ([`PluginHost::take_chunk_generator`]);
//! 3. enables them once the server runs ([`PluginHost::enable_all`]), fires events at the
//!    server's hook points, runs scheduled tasks on their owners, and disables them at
//!    shutdown.
//!
//! The server implements the traits generated from the ABI 2 definition ([`v2::Server`]
//! server-wide, [`v2::World`] per world, borrowed by its owner for a call) and the few things
//! the host itself needs ([`ServerHost`]); ABI 1 plugins run on a frozen adapter on top of
//! them. Everything that crosses into plugin code goes through one guard: the plugin
//! is recorded for crash reports, serialized plugins are locked, re-entrant calls are refused unless
//! the handler allows nesting (to a limited depth),
//! and a contained panic disables the plugin.

mod commands;
mod context;
pub mod crash;
mod entry;
mod events;
mod generator;
mod goals;
pub mod loader;
mod packets;
mod permissions;
mod registry;
mod restart;
mod scheduler;
mod serial_lock;
mod server;
mod timing;
mod v1;
pub mod v2;

pub use timing::PluginTime;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock, Weak};

use soulshale_abi::{self as abi, Status, status};
use soulshale_protocol::text::style;

pub use commands::{Arg, ArgValue, SUGGEST_PREFIX, Sender};
pub use events::{
    GameEvent, InteractTarget, LoginOutcome, NewText, PlaceFacts, PlayerDeath, TextDecision,
};
pub use generator::PluginPopulator;
pub use generator::{GeneratorFailure, NamedGenerator, PluginGeneratorProvider};
pub use goals::PluginGoal;
pub use loader::{Manifest, Threading};
pub use restart::{MANAGER_SERVICE, ManagerRequest, ManagerTable, RestartDone, manager_op};
pub use scheduler::{ChunkRequest, ChunkRequestDone};
use serial_lock::SerialLock;
pub use server::ServerHost;

/// A message for players.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text<'a> {
    /// Plain text.
    Plain(&'a str),
    /// A JSON text component.
    Json(&'a str),
}

impl<'a> Text<'a> {
    /// The text as given (plain or JSON).
    pub fn as_str(&self) -> &'a str {
        match *self {
            Text::Plain(s) | Text::Json(s) => s,
        }
    }
}

/// A new extra world (`world_create`, Bukkit's `WorldCreator`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldCreator<'a> {
    /// Name and folder.
    pub name: &'a str,
    /// One of [`soulshale_abi::environment`].
    pub environment: u32,
    /// The generator name or dimension key; empty for `normal`.
    pub generator: &'a str,
    /// `None`: random.
    pub seed: Option<i64>,
    /// Whether structures are generated.
    pub structures: bool,
    /// The dimension type key of a new world (a data pack's); empty for the environment's.
    pub dimension_type: &'a str,
    /// The spawn of a new world instead of the search (position, yaw).
    pub spawn: Option<([f64; 3], f32)>,
}

/// Where an entity is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Location {
    /// The world.
    pub world: u32,
    /// The position.
    pub pos: [f64; 3],
    /// Yaw in degrees.
    pub yaw: f32,
    /// Pitch in degrees.
    pub pitch: f32,
}

/// Work for a world's owner ([`ServerHost::run_on_world`]).
pub type WorldTask = Box<dyn FnOnce(&mut dyn crate::v2::World) + Send>;

/// Every loaded world, for callbacks of the global owner (`enable`, global tasks): the server
/// thread between ticks, while no world ticks. Such a callback may read and change any world,
/// as Bukkit's main thread can.
pub trait GlobalWorlds {
    /// Borrows every loaded world from its owner. The host calls it before the first callback
    /// that may use them and outside of every plugin call, so an owner that is in a plugin call
    /// finishes it first. The server gets the worlds back when it drops this value.
    fn lend(&mut self);

    /// Runs `f` with a loaded world (after [`GlobalWorlds::lend`]);
    /// [`soulshale_abi::status::NOT_FOUND`] when there is none with that index.
    fn with_world(
        &mut self,
        world: u32,
        f: &mut dyn FnMut(&mut dyn crate::v2::World) -> Status,
    ) -> Status;

    /// Opens an extra world now, created from `creator` when its folder holds none and
    /// `create`, and lends it as well; its world index (`world_open`). Its
    /// [`soulshale_abi::event::WORLD_LOAD`] follows in the next global phase.
    fn open_world(&mut self, creator: &WorldCreator<'_>, create: bool) -> Result<u32, Status>;

    /// The index of the loaded world that holds an entity (after [`GlobalWorlds::lend`]).
    fn entity_world(&mut self, entity: u128) -> Option<u32>;
}

/// No worlds: a host without a game (tests, tools).
#[derive(Debug, Default)]
pub struct NoWorlds;

impl GlobalWorlds for NoWorlds {
    fn lend(&mut self) {}

    fn with_world(
        &mut self,
        _world: u32,
        _f: &mut dyn FnMut(&mut dyn crate::v2::World) -> Status,
    ) -> Status {
        soulshale_abi::status::NOT_FOUND
    }

    fn open_world(&mut self, _creator: &WorldCreator<'_>, _create: bool) -> Result<u32, Status> {
        Err(soulshale_abi::status::UNSUPPORTED)
    }

    fn entity_world(&mut self, _entity: u128) -> Option<u32> {
        None
    }
}

/// How plugin block changes update the world ([`soulshale_abi::set_mode`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetMode {
    /// Vanilla's `setBlock` with neighbour and shape updates.
    Update,
    /// No neighbour and shape updates; clients still see the change.
    NoPhysics,
}

impl SetMode {
    /// From [`soulshale_abi::set_mode`]; `None` for unknown values.
    pub fn from_abi(mode: u32) -> Option<SetMode> {
        match mode {
            soulshale_abi::set_mode::UPDATE => Some(SetMode::Update),
            soulshale_abi::set_mode::NO_PHYSICS => Some(SetMode::NoPhysics),
            _ => None,
        }
    }
}

/// A box of block positions, both corners inclusive; its blocks are ordered by Y, then Z,
/// then X (X fastest), as [`soulshale_abi::BlockBox`] arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockBox {
    /// The lowest corner.
    pub min: [i32; 3],
    /// The highest corner.
    pub max: [i32; 3],
}

impl BlockBox {
    /// The positions in array order.
    pub fn positions(self) -> impl Iterator<Item = [i32; 3]> {
        let [x0, y0, z0] = self.min;
        let [x1, y1, z1] = self.max;
        (y0..=y1).flat_map(move |y| (z0..=z1).flat_map(move |z| (x0..=x1).map(move |x| [x, y, z])))
    }
}

/// A plugin as `/plugins`, `/version <plugin>` and Query show it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginEntry {
    /// The section it is listed under: `None` for native Soulshale plugins, else the group the
    /// hosting plugin reported (`Bukkit`).
    pub group: Option<String>,
    /// Its name.
    pub name: String,
    /// Its version.
    pub version: String,
    /// Its description; may be empty.
    pub description: String,
    /// Its authors.
    pub authors: Vec<String>,
    /// Its website; may be empty.
    pub website: String,
    /// Whether it is enabled.
    pub enabled: bool,
    /// Why it is disabled when the server knows (a failed load, a crash), or, while it is
    /// enabled, what of it failed (its world generator); else empty.
    pub reason: String,
}

/// Settings of the host (`plugins.*` in `soulshale.toml`).
#[derive(Clone, Debug, Default)]
pub struct Settings {
    /// Load plugins at all.
    pub enabled: bool,
    /// Start without a plugin that crashed the server at the last run (same build) until its
    /// library changes, instead of loading it again.
    pub skip_crashed: bool,
    /// Development mode: `soulshale plugin reload <id>` loads a new build at runtime.
    pub development: bool,
    /// Pinned SHA-256 hashes: `id=hex,id=hex`.
    pub pins: String,
    /// Ids of packages that are not loaded (the caller logs why).
    pub skip: Vec<String>,
    /// The server's data version (providers and plugins built for another one are refused).
    pub data_version: i32,
    /// Provides Mojang's server jar (`vanilla_server_jar`); `None` when the server has none.
    pub server_jar: Option<ServerJar>,
}

/// Returns the path of Mojang's server jar, downloading it first when needed.
#[derive(Clone)]
pub struct ServerJar(pub Arc<dyn Fn() -> Result<PathBuf, String> + Send + Sync>);

impl std::fmt::Debug for ServerJar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ServerJar")
    }
}

const LOADING: u8 = 0;
const RUNNING: u8 = 1;

/// A pointer that may cross threads (plugin user data; the plugin guarantees its use).
#[derive(Clone, Copy, Debug)]
pub(crate) struct SendPtr(pub(crate) *mut std::ffi::c_void);

// SAFETY: user data belongs to the plugin, which declares how it may be used (threading mode).
unsafe impl Send for SendPtr {}
// SAFETY: as above.
unsafe impl Sync for SendPtr {}

/// A loaded plugin. Never unloaded: its library stays mapped until the process ends.
pub(crate) struct Plugin {
    pub(crate) manifest: Manifest,
    pub(crate) local: u32,
    pub(crate) abi_id: abi::PluginId,
    pub(crate) data_dir: PathBuf,
    pub(crate) sha256: String,
    pub(crate) info: entry::Entry,
    pub(crate) tag: &'static crash::Tag,
    serialized: Option<SerialLock>,
    pub(crate) enabled: AtomicBool,
    pub(crate) config: Mutex<Option<toml::Table>>,
    /// Refused calls already logged: (why, event kind or `u32::MAX`).
    refused: Mutex<std::collections::HashSet<(crash::Refused, u32)>>,
    /// The time of its calls while the server measures.
    timing: timing::Timing,
}

// SAFETY: `info` points to static data and functions of the plugin's library, which is never
// unloaded.
unsafe impl Send for Plugin {}
// SAFETY: as above; mutable state is behind atomics and locks.
unsafe impl Sync for Plugin {}

impl std::fmt::Debug for Plugin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Plugin")
            .field("id", &self.manifest.id)
            .field("version", &self.manifest.version)
            .finish_non_exhaustive()
    }
}

impl Plugin {
    /// The plugin's id.
    pub(crate) fn id(&self) -> &str {
        &self.manifest.id
    }

    /// Calls into the plugin: records it for crash reports, holds its lock in serialized mode,
    /// refuses re-entrant calls and disables it when it panicked. `what` names the call in logs.
    pub(crate) fn call(&self, what: &str, f: impl FnOnce() -> Status) -> Status {
        if !self.enabled.load(Ordering::Acquire) {
            return status::DISABLED;
        }
        self.enter(what, None, true, f)
    }

    /// [`Plugin::call`] without the lock of a serialized plugin (a listener it registered with
    /// [`abi::packet_listen::CONCURRENT`]). Holding no lock, the call adds no edge to the wait
    /// graph of the deadlock check; calls back into the plugin from it lock as usual.
    pub(crate) fn call_unlocked(&self, what: &str, f: impl FnOnce() -> Status) -> Status {
        if !self.enabled.load(Ordering::Acquire) {
            return status::DISABLED;
        }
        self.enter(what, None, false, f)
    }

    /// [`Plugin::call`] of an event handler of `kind`; it may nest into a call of the plugin
    /// running on this thread when subscribed with [`abi::subscribe_flag::NESTED`].
    pub(crate) fn call_event(
        &self,
        kind: u32,
        nested: bool,
        locked: bool,
        f: impl FnOnce() -> Status,
    ) -> Status {
        if !self.enabled.load(Ordering::Acquire) {
            return status::DISABLED;
        }
        self.enter("an event handler", Some((kind, nested)), locked, f)
    }

    /// [`Plugin::call`] of a pure query (the permission provider's check): it may nest into a
    /// call of the plugin running on this thread.
    pub(crate) fn call_query(&self, what: &str, f: impl FnOnce() -> Status) -> Status {
        if !self.enabled.load(Ordering::Acquire) {
            return status::DISABLED;
        }
        self.enter(what, Some((u32::MAX, true)), true, f)
    }

    /// [`Plugin::call`] of one of its commands: it may nest into a call of the plugin running on
    /// this thread, which ran the command line itself (`commands.run`, Paper's synchronous
    /// `dispatchCommand`, e.g. `execute as @a run <its command>`).
    pub(crate) fn call_command(&self, f: impl FnOnce() -> Status) -> Status {
        if !self.enabled.load(Ordering::Acquire) {
            return status::DISABLED;
        }
        self.enter("a command", Some((u32::MAX, true)), true, f)
    }

    /// [`Plugin::call`] also for a disabled plugin (cleanup: `disable`, dropping user data).
    pub(crate) fn call_always(&self, what: &str, f: impl FnOnce() -> Status) -> Status {
        self.enter(what, None, true, f)
    }

    fn enter(
        &self,
        what: &str,
        event: Option<(u32, bool)>,
        locked: bool,
        f: impl FnOnce() -> Status,
    ) -> Status {
        let nested = event.is_some_and(|(_, n)| n);
        let _entered = match crash::enter(self.tag, nested) {
            Ok(entered) => entered,
            Err(refused) => return self.refuse(refused, what, event),
        };
        let serial = self.serialized.as_ref().filter(|_| locked);
        let _lock = match serial.map(SerialLock::lock) {
            Some(None) => return self.refuse(crash::Refused::Deadlock, what, event),
            lock => lock,
        };
        let result = if self.timing.is_on() {
            self.timing.time(f)
        } else {
            f()
        };
        if result == status::PANICKED && self.enabled.swap(false, Ordering::AcqRel) {
            log::error!(
                "Plugin {} panicked in {what} and is disabled; the server keeps running",
                self.id()
            );
        }
        result
    }

    /// Drops a refused call, logged once per reason and event kind.
    fn refuse(&self, why: crash::Refused, what: &str, event: Option<(u32, bool)>) -> Status {
        let kind = event.map_or(u32::MAX, |(k, _)| k);
        let first = self
            .refused
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((why, kind));
        if first {
            match why {
                crash::Refused::TooDeep => log::warn!(
                    "Plugin {} was called {} calls deep ({what}); the call is dropped \
                     (logged once)",
                    self.id(),
                    abi::limits::MAX_CALL_DEPTH
                ),
                crash::Refused::Reentered => log::warn!(
                    "Plugin {} was called again while in a call ({what}); the call is \
                     dropped (logged once)",
                    self.id()
                ),
                crash::Refused::Deadlock => log::error!(
                    "Plugin {} was called ({what}) while it runs on another thread that waits \
                     for a plugin this thread is in (this thread: {}); the call is dropped, \
                     waiting would deadlock (logged once)",
                    self.id(),
                    crash::current_chain().join(" -> ")
                ),
            }
        }
        status::WRONG_PHASE
    }

    /// Calls a provider of the plugin: attributed like any call, but without the plugin lock
    /// (providers are thread-safe by contract) and regardless of the enabled flag.
    pub(crate) fn call_provider(&self, f: impl FnOnce() -> Status) -> Status {
        let _entered = crash::enter(self.tag, true);
        f()
    }
}

/// A service a plugin offers to others.
#[derive(Debug)]
pub(crate) struct Service {
    pub(crate) plugin: u32,
    pub(crate) name: String,
    pub(crate) version: u32,
    pub(crate) table: SendPtr,
}

/// The permission provider.
#[derive(Debug)]
pub(crate) struct PermissionProvider {
    pub(crate) plugin: u32,
    pub(crate) check: abi::PermissionFn,
    pub(crate) user: SendPtr,
}

/// State of one host, shared with the C functions through [`HOSTS`].
pub(crate) struct Inner {
    pub(crate) index: u16,
    pub(crate) dir: PathBuf,
    pub(crate) settings: Settings,
    /// Changes of registry entries (`modify_registry`); before `plugins`, so they are freed
    /// while their plugins are still there.
    pub(crate) registry_modifiers: registry::Modifiers,
    pub(crate) plugins: RwLock<Vec<Arc<Plugin>>>,
    phase: AtomicU8,
    /// Local index + 1 of the plugin being reloaded (its registrations replace the old ones).
    reloading: AtomicU32,
    /// Local index + 1 of the plugin a restart (`soulshale plugins reload`) loads again.
    restarting: AtomicU32,
    /// The running restart.
    restart: restart::Restart,
    pub(crate) events: events::Events,
    pub(crate) packets: packets::Packets,
    pub(crate) commands: commands::Commands,
    pub(crate) permission: RwLock<Option<PermissionProvider>>,
    /// Registered permission nodes with their [`abi::permission_default`].
    pub(crate) permission_defaults: RwLock<HashMap<String, u32>>,
    /// Services by registration order.
    pub(crate) services: RwLock<Vec<Service>>,
    /// Plugins that plugins host (`set_hosted_plugins`), by the hosting plugin.
    pub(crate) hosted: RwLock<Vec<(u32, Vec<PluginEntry>)>>,
    /// Packages that did not load (shown disabled, with the reason).
    failed: RwLock<Vec<PluginEntry>>,
    /// Plugin message channels: (plugin, channel).
    pub(crate) channels: RwLock<Vec<(u32, String)>>,
    pub(crate) generator: Mutex<Option<(u32, abi::ChunkGeneratorProvider)>>,
    /// Named generators (`register_generator`): name, plugin, provider.
    pub(crate) named_generators: Mutex<Vec<(String, u32, abi::ChunkGeneratorProvider)>>,
    /// Generators that failed while their worlds are loaded (#714).
    pub(crate) generator_failures: Mutex<Vec<generator::GeneratorFailure>>,
    /// Chunk populators in registration order.
    pub(crate) populators: Mutex<Vec<(u32, abi::ChunkPopulatorProvider)>>,
    pub(crate) tasks: scheduler::Tasks,
    pub(crate) server: OnceLock<Arc<dyn ServerHost>>,
    pub(crate) tick: AtomicU64,
    /// Number of the next development copy of a library.
    dev_copies: AtomicU32,
}

// SAFETY: the provider table holds the plugin's function pointers and user data, which the
// plugin declares thread-safe (providers are called from many threads by contract).
unsafe impl Send for Inner {}
// SAFETY: as above.
unsafe impl Sync for Inner {}

impl std::fmt::Debug for Inner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginHost")
            .field("dir", &self.dir)
            .finish_non_exhaustive()
    }
}

/// All hosts of the process (normally one; tests may run several servers). A plugin id holds
/// the host's index in its upper 16 bits.
static HOSTS: RwLock<Vec<Weak<Inner>>> = RwLock::new(Vec::new());

/// Libraries loaded in this process: a library's statics are shared, so it can only serve one
/// host.
static LOADED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

impl Inner {
    /// The host and plugin of a plugin id from a C call.
    pub(crate) fn resolve(id: abi::PluginId) -> Option<(Arc<Inner>, Arc<Plugin>)> {
        let host = usize::try_from(id >> 16).ok()?;
        let inner = HOSTS
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(host)?
            .upgrade()?;
        let plugin = inner.plugin(id & 0xffff)?;
        Some((inner, plugin))
    }

    pub(crate) fn plugin(&self, local: u32) -> Option<Arc<Plugin>> {
        self.plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(usize::try_from(local).ok()?)
            .cloned()
    }

    /// Whether `plugin` may register now: during `load`, or its own development reload.
    pub(crate) fn may_register(&self, plugin: &Plugin) -> bool {
        self.phase.load(Ordering::Acquire) == LOADING
            || self.reloading.load(Ordering::Acquire) == plugin.local + 1
            || self.is_restarting(plugin)
    }

    /// Whether a restart loads `plugin` again right now.
    pub(crate) fn is_restarting(&self, plugin: &Plugin) -> bool {
        self.restarting.load(Ordering::Acquire) == plugin.local + 1
    }

    /// Whether the plugins are enabled (after `load`).
    pub(crate) fn is_running(&self) -> bool {
        self.phase.load(Ordering::Acquire) == RUNNING
    }

    /// Whether `plugin` is being reloaded right now.
    pub(crate) fn is_reloading(&self, plugin: &Plugin) -> bool {
        self.reloading.load(Ordering::Acquire) == plugin.local + 1
    }

    pub(crate) fn server(&self) -> Option<&Arc<dyn ServerHost>> {
        self.server.get()
    }
}

/// The plugin host of a server.
#[derive(Clone, Debug)]
pub struct PluginHost {
    inner: Arc<Inner>,
}

impl PluginHost {
    /// A host without plugins.
    pub fn empty() -> PluginHost {
        Self::new(PathBuf::new(), Settings::default())
    }

    fn new(dir: PathBuf, settings: Settings) -> PluginHost {
        let mut hosts = HOSTS.write().unwrap_or_else(PoisonError::into_inner);
        let index = hosts
            .iter()
            .position(|w| w.strong_count() == 0)
            .unwrap_or(hosts.len());
        let inner = Arc::new(Inner {
            index: u16::try_from(index).unwrap_or(u16::MAX),
            dir,
            settings,
            registry_modifiers: registry::Modifiers::default(),
            plugins: RwLock::new(Vec::new()),
            phase: AtomicU8::new(LOADING),
            reloading: AtomicU32::new(0),
            restarting: AtomicU32::new(0),
            restart: restart::Restart::default(),
            events: events::Events::default(),
            packets: packets::Packets::default(),
            commands: commands::Commands::default(),
            permission: RwLock::new(None),
            permission_defaults: RwLock::new(HashMap::new()),
            services: RwLock::new(Vec::new()),
            hosted: RwLock::new(Vec::new()),
            failed: RwLock::new(Vec::new()),
            channels: RwLock::new(Vec::new()),
            generator: Mutex::new(None),
            named_generators: Mutex::new(Vec::new()),
            generator_failures: Mutex::new(Vec::new()),
            populators: Mutex::new(Vec::new()),
            tasks: scheduler::Tasks::default(),
            server: OnceLock::new(),
            tick: AtomicU64::new(0),
            dev_copies: AtomicU32::new(0),
        });
        inner
            .packets
            .tap
            .install(Arc::new(packets::Bridge(Arc::downgrade(&inner))));
        if index == hosts.len() {
            hosts.push(Arc::downgrade(&inner));
        } else if let Some(slot) = hosts.get_mut(index) {
            *slot = Arc::downgrade(&inner);
        }
        PluginHost { inner }
    }

    /// Discovers, validates and loads the plugins in `dir` (normally `plugins/`), in
    /// dependency order, and calls their `load`. Failures are logged; the plugin is skipped and
    /// listed as disabled. Never refuses the start: a plugin that crashed the server at the
    /// last run loads again, except in a crash loop ([`crash::review`]).
    pub fn load(dir: &Path, settings: Settings) -> PluginHost {
        let enabled = settings.enabled;
        let host = Self::new(dir.to_owned(), settings);
        if !enabled {
            return host;
        }
        if let Err(e) = std::fs::create_dir_all(dir) {
            log::error!("Cannot create {}: {e}", dir.display());
            return host;
        }
        let packages = loader::order(loader::discover(dir));
        if packages.is_empty() {
            return host;
        }
        crash::install(dir);
        let installed: Vec<(&str, &str)> = packages
            .iter()
            .map(|p| (p.manifest.id.as_str(), p.sha256.as_str()))
            .collect();
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let crashed = crash::review(dir, &installed, now, host.inner.settings.skip_crashed);
        let file = dir.join(crash::CRASH_FILE);
        let pins = parse_pins(&host.inner.settings.pins);
        for package in packages {
            let id = package.manifest.id.clone();
            if host.inner.settings.skip.contains(&id) {
                continue;
            }
            match crashed.iter().find(|c| match c {
                crash::Crashed::Retry { id: i, .. } | crash::Crashed::Skip { id: i, .. } => {
                    *i == id
                }
            }) {
                Some(crash::Crashed::Skip {
                    persistent: true, ..
                }) => {
                    log::error!(
                        "Skipping plugin {id}: it crashed the server at the last run \
                         (plugins.skip-crashed = true). It is skipped until its library changes \
                         or {} is deleted. {WITHOUT}",
                        file.display()
                    );
                    host.failed(&package, "crashed the server");
                    continue;
                }
                Some(crash::Crashed::Skip { .. }) => {
                    log::error!(
                        "Skipping plugin {id} for this start: it crashed the server at the last \
                         two runs in a row. The server runs without it now; it loads again at \
                         the next start or when its library changes. Update or remove it if it \
                         keeps crashing. {WITHOUT}"
                    );
                    host.failed(&package, "crashed the server");
                    continue;
                }
                Some(crash::Crashed::Retry { .. }) => log::warn!(
                    "Plugin {id} crashed the server at the last run; loading it again. If it \
                     crashes again within {} minutes, the next start goes without it once",
                    crash::LOOP_WINDOW_SECS / 60
                ),
                None => {}
            }
            if let Some(refused) = pin_refusal(&pins, &id, &package.sha256) {
                log::error!("Skipping plugin {id}: {refused}");
                host.failed(&package, &refused);
                continue;
            }
            if let Err(e) = host.load_package(&package) {
                log::error!("Skipping plugin {id}: {e}");
                host.failed(&package, &e);
            }
        }
        host
    }

    /// Lists a package that did not load as disabled, unless it is listed already (its `load`
    /// failed).
    fn failed(&self, package: &loader::Package, reason: &str) {
        let manifest = &package.manifest;
        let loaded = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|p| p.id() == manifest.id);
        if !loaded {
            self.inner
                .failed
                .write()
                .unwrap_or_else(PoisonError::into_inner)
                .push(PluginEntry {
                    group: None,
                    name: manifest.name.clone(),
                    version: manifest.version.clone(),
                    description: manifest.description.clone(),
                    authors: manifest.authors.clone(),
                    website: manifest.website.clone(),
                    enabled: false,
                    reason: reason.to_owned(),
                });
        }
    }

    /// Loads one package and calls its `load`; the plugin's registrations are kept.
    fn load_package(&self, package: &loader::Package) -> Result<(), String> {
        let manifest = &package.manifest;
        for dependency in &manifest.depends {
            if !self.is_loaded(dependency) {
                return Err(format!("its dependency {dependency} did not load"));
            }
        }
        let library = canonical(&package.library);
        {
            let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
            if loaded.contains(&library) {
                return Err(format!(
                    "{} is already loaded by another server in this process",
                    library.display()
                ));
            }
            loaded.push(library.clone());
        }
        log::info!(
            "Loading plugin {} {} (SHA-256 {})",
            style::console(style::NAME, &manifest.id),
            manifest.version,
            package.sha256
        );
        if !manifest.uses.is_empty() {
            log::info!(
                "Plugin {} declares that it uses: {}",
                manifest.id,
                manifest.uses.join(", ")
            );
        }
        let info = entry::open(&library, manifest, self.inner.settings.data_version)?;
        let local = {
            let mut plugins = self
                .inner
                .plugins
                .write()
                .unwrap_or_else(PoisonError::into_inner);
            let local = u32::try_from(plugins.len()).map_err(|_| "too many plugins")?;
            let data_dir = self.inner.dir.join(&manifest.id);
            std::fs::create_dir_all(&data_dir)
                .map_err(|e| format!("{}: {e}", data_dir.display()))?;
            plugins.push(Arc::new(Plugin {
                manifest: manifest.clone(),
                local,
                abi_id: (u32::from(self.inner.index) << 16) | local,
                data_dir,
                sha256: package.sha256.clone(),
                info,
                tag: crash::Tag::new(&manifest.id, &package.sha256),
                serialized: (manifest.threading == Threading::Serialized).then(SerialLock::default),
                enabled: AtomicBool::new(true),
                refused: Mutex::default(),
                timing: timing::Timing::default(),
                config: Mutex::new(None),
            }));
            local
        };
        let plugin = self.inner.plugin(local).ok_or("plugin vanished")?;
        let result = plugin.call("load", || {
            // SAFETY: the host table is static; `load` is the validated entry of the plugin.
            unsafe { plugin.info.load(plugin.abi_id) }
        });
        if result != status::OK {
            plugin.enabled.store(false, Ordering::Release);
            self.inner.forget(local);
            return Err(format!("its load failed (status {result})"));
        }
        Ok(())
    }

    fn is_loaded(&self, id: &str) -> bool {
        self.inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|p| p.id() == id && p.enabled.load(Ordering::Acquire))
    }

    /// Ids of the enabled plugins in load order.
    pub fn plugins(&self) -> Vec<String> {
        self.inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .filter(|p| p.enabled.load(Ordering::Acquire))
            .map(|p| p.id().to_owned())
            .collect()
    }

    /// Every plugin for `/plugins`, `/version` and Query: the native plugins in load order
    /// (disabled ones too), then the plugins they host, as reported. A hosted plugin counts as
    /// disabled while its host is. A plugin whose world generator failed carries the reason.
    pub fn list(&self) -> Vec<PluginEntry> {
        let mut list = self.entries();
        for failure in self.generator_failures() {
            if let Some(entry) = list
                .iter_mut()
                .find(|e| e.name == failure.plugin && e.reason.is_empty())
            {
                entry.reason = failure.reason();
            }
        }
        list
    }

    fn entries(&self) -> Vec<PluginEntry> {
        let plugins = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        let enabled = |local: u32| {
            plugins
                .get(usize::try_from(local).unwrap_or(usize::MAX))
                .is_some_and(|p| p.enabled.load(Ordering::Acquire))
        };
        let mut list: Vec<PluginEntry> = plugins
            .iter()
            .map(|p| PluginEntry {
                group: None,
                name: p.manifest.name.clone(),
                version: p.manifest.version.clone(),
                description: p.manifest.description.clone(),
                authors: p.manifest.authors.clone(),
                website: p.manifest.website.clone(),
                enabled: p.enabled.load(Ordering::Acquire),
                reason: String::new(),
            })
            .collect();
        list.extend(
            self.inner
                .failed
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
                .cloned(),
        );
        let hosted = self
            .inner
            .hosted
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        for (host, entries) in hosted.iter() {
            let on = enabled(*host);
            list.extend(entries.iter().map(|e| PluginEntry {
                enabled: e.enabled && on,
                ..e.clone()
            }));
        }
        list
    }

    /// Connects the host to the running server. Until then server functions fail with
    /// `WRONG_PHASE`.
    pub fn set_server(&self, server: Arc<dyn ServerHost>) {
        let _ = self.inner.server.set(server);
    }

    /// Ends the registration phase and enables every plugin in load order.
    pub fn enable_all(&self, worlds: &mut dyn GlobalWorlds) {
        self.inner.phase.store(RUNNING, Ordering::Release);
        let plugins = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if !plugins.is_empty() {
            worlds.lend();
        }
        for plugin in plugins {
            let mut ctx = context::CallCtx::lifecycle(worlds, &plugin);
            let result = plugin.call("enable", || {
                // SAFETY: validated entry; the context lives for the call.
                unsafe { (plugin.info.enable)(ctx.as_raw()) }
            });
            if result == status::OK {
                log::info!(
                    "{} plugin {} {}",
                    style::console(style::SUCCESS, "Enabled"),
                    style::console(style::NAME, plugin.id()),
                    plugin.manifest.version
                );
            } else if result != status::DISABLED {
                log::error!(
                    "Enabling plugin {} failed (status {result}); it is disabled",
                    plugin.id()
                );
                plugin.enabled.store(false, Ordering::Release);
                self.inner.forget(plugin.local);
            }
        }
    }

    /// Disables every plugin in reverse load order (shutdown) and drops their tasks.
    pub fn disable_all(&self) {
        let plugins = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        for plugin in plugins.iter().rev() {
            if !plugin.enabled.load(Ordering::Acquire) {
                continue;
            }
            let mut ctx = context::CallCtx::new(None, plugin);
            log::info!("Disabling plugin {}", plugin.id());
            plugin.call("disable", || {
                // SAFETY: validated entry; the context lives for the call.
                unsafe { (plugin.info.disable)(ctx.as_raw()) }
            });
            plugin.enabled.store(false, Ordering::Release);
        }
        self.inner.tasks.report_slow(true);
        self.inner.tasks.clear(&self.inner);
    }

    /// Development reload (`plugins.development`): loads the current build of a plugin under a
    /// fresh file name next to the old one, moves its state with `save_state`/`restore_state`
    /// and replaces its event handlers, command callbacks and tasks. The old library stays
    /// mapped (a deliberate leak). Command trees and providers are fixed at startup: a changed
    /// tree or a new provider needs a restart.
    pub fn reload(&self, id: &str) -> Result<(), String> {
        if !self.inner.settings.development {
            return Err(
                "reloading needs plugins.development = true; restart the server instead".into(),
            );
        }
        let old = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|p| p.id() == id)
            .cloned()
            .ok_or_else(|| format!("no plugin {id}"))?;
        let package = loader::discover(&self.inner.dir)
            .into_iter()
            .find(|p| p.manifest.id == id)
            .ok_or_else(|| format!("the package of {id} is gone"))?;
        if let Some(refused) =
            pin_refusal(&parse_pins(&self.inner.settings.pins), id, &package.sha256)
        {
            return Err(refused);
        }
        let bytes = std::fs::read(&package.library)
            .map_err(|e| format!("{}: {e}", package.library.display()))?;
        if loader::sha256_bytes(&bytes) != package.sha256 {
            return Err(format!(
                "{} changed while reloading",
                package.library.display()
            ));
        }
        let copies = loader::private_dir(&self.inner.dir, ".dev")?;
        let n = self.inner.dev_copies.fetch_add(1, Ordering::Relaxed);
        let copy = copies.join(format!(
            "{id}-{}-{n}-{}",
            std::process::id(),
            loader::library_file(&package.manifest.library)
        ));
        std::fs::write(&copy, &bytes).map_err(|e| format!("{}: {e}", copy.display()))?;
        let info = entry::open(&copy, &package.manifest, self.inner.settings.data_version)?;

        // Save the state and stop the old build.
        let mut state = Vec::new();
        if let Some(save) = old.info.save_state {
            let sink = abi::ByteSink {
                size: abi::size_of::<abi::ByteSink>(),
                state: std::ptr::from_mut(&mut state).cast(),
                write: v1::collect_bytes,
            };
            // SAFETY: validated entry; the sink lives for the call.
            old.call("save_state", || unsafe { save(&sink) });
        }
        if old.enabled.load(Ordering::Acquire) {
            let mut ctx = context::CallCtx::new(None, &old);
            // SAFETY: validated entry; the context lives for the call.
            old.call("disable", || unsafe { (old.info.disable)(ctx.as_raw()) });
        }
        old.enabled.store(false, Ordering::Release);
        self.inner.tasks.drop_plugin(&self.inner, old.local);

        // Start the new build in the old one's place.
        let new = Arc::new(Plugin {
            manifest: package.manifest.clone(),
            local: old.local,
            abi_id: old.abi_id,
            data_dir: old.data_dir.clone(),
            sha256: package.sha256.clone(),
            info,
            tag: crash::Tag::new(id, &package.sha256),
            serialized: (package.manifest.threading == Threading::Serialized)
                .then(SerialLock::default),
            enabled: AtomicBool::new(true),
            refused: Mutex::default(),
            timing: timing::Timing::default(),
            config: Mutex::new(None),
        });
        if let Some(slot) = self
            .inner
            .plugins
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .get_mut(usize::try_from(old.local).unwrap_or(usize::MAX))
        {
            *slot = Arc::clone(&new);
        }
        self.inner.events.remove_plugin(&self.inner, old.local);
        self.inner.registry_modifiers.remove_plugin(old.local);
        self.inner.packets.remove(old.local, None);
        self.inner.packets.remove_transactions(old.local, None);
        self.inner
            .services
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|s| s.plugin != old.local);
        self.inner
            .channels
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(p, _)| *p != old.local);
        self.inner.commands.begin_reload(old.local);
        self.inner.reloading.store(old.local + 1, Ordering::Release);
        // SAFETY: the host table is static; `load` is the validated entry of the new build.
        let loaded = new.call("load", || unsafe { new.info.load(new.abi_id) });
        self.inner.reloading.store(0, Ordering::Release);
        if loaded != status::OK {
            new.enabled.store(false, Ordering::Release);
            self.inner.forget(new.local);
            return Err(format!(
                "the new build's load failed (status {loaded}); {id} is disabled"
            ));
        }
        if let Some(restore) = new.info.restore_state {
            // SAFETY: validated entry; the bytes live for the call.
            new.call("restore_state", || unsafe {
                restore(abi::Bytes::new(&state))
            });
        }
        let mut ctx = context::CallCtx::new(None, &new);
        // SAFETY: validated entry; the context lives for the call.
        let enabled = new.call("enable", || unsafe { (new.info.enable)(ctx.as_raw()) });
        if enabled != status::OK {
            new.enabled.store(false, Ordering::Release);
            self.inner.forget(new.local);
            return Err(format!(
                "the new build's enable failed (status {enabled}); {id} is disabled"
            ));
        }
        log::info!(
            "Reloaded plugin {id} {} (SHA-256 {})",
            new.manifest.version,
            new.sha256
        );
        Ok(())
    }

    /// Whether a world's entity phase may run tiled (`performance.region-threading.entities`):
    /// every plugin with an event handler is region-safe
    /// ([`abi::v2::plugin_flag::REGION_SAFE`]); otherwise it runs serially. Read once per tick.
    pub fn region_safe(&self) -> bool {
        let plugins = self
            .inner
            .plugins
            .read()
            .unwrap_or_else(PoisonError::into_inner);
        self.inner.events.all_subscribers(|plugin| {
            plugins
                .iter()
                .any(|p| p.local == plugin && p.info.region_safe())
        })
    }

    /// Whether any plugin listens to an event kind ([`abi::event`], or the ABI 2 kind of an
    /// event of ABI 2 only); hook points check this before they build an event.
    #[inline]
    pub fn wants(&self, kind: u32) -> bool {
        self.inner.events.wants(events::kinds::host_kind(kind))
    }

    /// Runs the tasks due on the global owner (call once per tick in the global pre-phase).
    pub fn run_global_tasks(&self, tick: u64, worlds: &mut dyn GlobalWorlds) {
        self.inner.tick.store(tick, Ordering::Release);
        self.inner.tasks.run_global(&self.inner, tick, worlds);
    }

    /// How many tasks due at once the calling thread has put on world queues so far: a value
    /// that changed while a player's packet was handled means a plugin deferred a change to
    /// the end of the packets, so the player's next packets wait for it (as on Paper, where
    /// the change was made at once).
    pub fn same_tick_world_tasks(&self) -> u64 {
        scheduler::same_tick_world_tasks()
    }

    /// Runs the tasks due on a world (call once per world tick, with the world borrowed).
    pub fn run_world_tasks(&self, world: &mut dyn crate::v2::World, tick: u64) {
        self.inner.tasks.run_world(&self.inner, world, tick);
    }

    /// Runs the callbacks of the chunk requests that ended in `world`.
    pub fn chunk_requests_done(&self, world: &mut dyn crate::v2::World, done: &[ChunkRequestDone]) {
        self.inner
            .tasks
            .chunk_requests_done(&self.inner, world, done);
    }

    /// Whether a player has a permission node: the permission provider decides; without one
    /// or when it does not decide, operators have every node.
    pub fn has_permission(&self, player: u128, node: &str, operator: bool) -> bool {
        permissions::has_permission(&self.inner, player, node, operator)
    }

    /// The permission provider's explicit answer for a node, else the default a plugin
    /// registered for it; `None` when nobody decides it (the caller's own default applies).
    pub fn permission_answer(&self, player: u128, node: &str, operator: bool) -> Option<bool> {
        permissions::permission_answer(&self.inner, player, node, operator)
    }
}

impl Inner {
    /// Replaces the plugins `local` hosts.
    pub(crate) fn set_hosted(&self, local: u32, entries: Vec<PluginEntry>) {
        let mut hosted = self.hosted.write().unwrap_or_else(PoisonError::into_inner);
        hosted.retain(|(p, _)| *p != local);
        if !entries.is_empty() {
            hosted.push((local, entries));
        }
    }

    /// Removes everything a plugin registered (after a failed load or enable).
    pub(crate) fn forget(&self, local: u32) {
        if let (Some(server), Some(plugin)) = (self.server(), self.plugin(local)) {
            server.plugin_disabled(plugin.id());
        }
        self.populators
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(p, _)| *p != local);
        self.events.remove_plugin(self, local);
        self.registry_modifiers.remove_plugin(local);
        self.packets.remove(local, None);
        self.packets.remove_transactions(local, None);
        self.tasks.drop_plugin(self, local);
        self.services
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|s| s.plugin != local);
        self.channels
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(p, _)| *p != local);
        self.set_hosted(local, Vec::new());
        let mut permission = self
            .permission
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        if permission.as_ref().is_some_and(|p| p.plugin == local) {
            *permission = None;
        }
    }
}

/// The warning when a start goes without a crashed plugin.
const WITHOUT: &str = "WARNING: what it provides is off while players can join: with the \
                       Bukkit layer every Paper/Spigot plugin, including protection, permission \
                       and login plugins. Stop the server if it must not run without them";

fn canonical(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned())
}

/// Why `plugins.pins` refuses package `id` with the library hash `sha256`: once pins are set,
/// only listed packages with their pinned hash load.
fn pin_refusal(pins: &HashMap<&str, &str>, id: &str, sha256: &str) -> Option<String> {
    if pins.is_empty() {
        return None;
    }
    match pins.get(id) {
        Some(pin) if pin.eq_ignore_ascii_case(sha256) => None,
        Some(pin) => Some(format!(
            "its SHA-256 {sha256} does not match the pin {pin} (plugins.pins)"
        )),
        None => Some(format!(
            "it is not listed in plugins.pins (SHA-256 {sha256}); only pinned plugins load"
        )),
    }
}

fn parse_pins(pins: &str) -> HashMap<&str, &str> {
    pins.split(',')
        .filter_map(|p| p.split_once('='))
        .map(|(id, sha)| (id.trim(), sha.trim()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &'static str, authors: &'static str) -> abi::HostedPlugin {
        abi::HostedPlugin {
            size: abi::size_of::<abi::HostedPlugin>(),
            enabled: 1,
            group: abi::Str::new("Bukkit"),
            name: abi::Str::new(name),
            version: abi::Str::new("1.2"),
            description: abi::Str::new("Does things"),
            authors: abi::Str::new(authors),
            website: abi::Str::EMPTY,
        }
    }

    fn copy(records: &[abi::HostedPlugin]) -> Option<Vec<PluginEntry>> {
        // SAFETY: the records and their strings live for the call.
        unsafe {
            v1::lifecycle::copy_hosted(
                records.as_ptr(),
                records.len(),
                size_of::<abi::HostedPlugin>(),
            )
        }
    }

    fn names(host: &PluginHost) -> Vec<String> {
        host.list().into_iter().map(|e| e.name).collect()
    }

    #[test]
    fn hosted_plugins_are_copied_and_checked() {
        let entries = copy(&[record("Essentials", "kenzie, snowleo")]).unwrap_or_default();
        assert_eq!(
            entries,
            vec![PluginEntry {
                group: Some("Bukkit".into()),
                name: "Essentials".into(),
                version: "1.2".into(),
                description: "Does things".into(),
                authors: vec!["kenzie".into(), "snowleo".into()],
                website: String::new(),
                enabled: true,
                reason: String::new(),
            }]
        );
        assert_eq!(copy(&[]), Some(Vec::new()));
        assert_eq!(copy(&[record("", "")]), None);
        let long = "x".repeat(257);
        let mut too_long = record("A", "");
        too_long.name = abi::Str::new(&long);
        assert_eq!(copy(&[too_long]), None);
        let bad = [0xff_u8, 0xfe];
        let mut not_utf8 = record("A", "");
        not_utf8.version = abi::Str {
            ptr: bad.as_ptr(),
            len: bad.len(),
        };
        assert_eq!(copy(&[not_utf8]), None);
        let mut small = record("A", "");
        small.size = 8;
        assert_eq!(copy(&[small]), None);
    }

    #[test]
    fn hosted_plugins_are_replaced_cleared_and_forgotten() {
        let host = PluginHost::empty();
        let inner = &host.inner;
        inner.set_hosted(
            0,
            copy(&[record("A", ""), record("B", "")]).unwrap_or_default(),
        );
        inner.set_hosted(1, copy(&[record("C", "")]).unwrap_or_default());
        assert_eq!(names(&host), ["A", "B", "C"]);
        // Without an enabled host plugin they count as disabled.
        assert!(host.list().iter().all(|e| !e.enabled));
        inner.set_hosted(0, copy(&[record("D", "")]).unwrap_or_default());
        assert_eq!(names(&host), ["C", "D"]);
        inner.set_hosted(0, Vec::new());
        assert_eq!(names(&host), ["C"]);
        inner.forget(1);
        assert!(host.list().is_empty());
    }

    #[test]
    fn nested_calls_need_the_flag_and_stop_at_the_depth_limit() {
        let a = crash::Tag::new("a", "0");
        let b = crash::Tag::new("b", "0");
        let outer = crash::enter(a, false).ok();
        assert!(outer.is_some());
        // Directly inside `a`: only a nesting handler may run.
        assert_eq!(
            crash::enter(a, false).err(),
            Some(crash::Refused::Reentered)
        );
        let mut held = vec![crash::enter(b, false).ok()];
        // Inside `a` through `b`: still a re-entry of `a`.
        assert_eq!(
            crash::enter(a, false).err(),
            Some(crash::Refused::Reentered)
        );
        held.push(crash::enter(a, true).ok());
        assert_eq!(crash::current_plugin().as_deref(), Some("a"));
        assert!(held.iter().all(Option::is_some));
        while held.len() + 2 < usize::try_from(abi::limits::MAX_CALL_DEPTH).unwrap_or(0) {
            held.push(crash::enter(a, true).ok());
        }
        held.push(crash::enter(b, true).ok());
        assert!(held.iter().all(Option::is_some));
        assert_eq!(crash::enter(b, true).err(), Some(crash::Refused::TooDeep));
        held.clear();
        assert_eq!(crash::current_plugin().as_deref(), Some("a"));
        drop(outer);
        assert_eq!(crash::current_plugin(), None);
        assert!(crash::enter(a, false).is_ok());
    }

    #[test]
    fn the_serial_lock_reenters_only_on_its_thread() {
        let lock = Arc::new(SerialLock::default());
        let outer = lock.lock();
        // A nested call of the holding thread does not deadlock.
        assert!(lock.lock().is_some());
        let other = Arc::clone(&lock);
        let (tx, rx) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            let held = other.lock();
            let _ = tx.send(held.is_some());
        });
        assert!(
            rx.recv_timeout(std::time::Duration::from_millis(100))
                .is_err()
        );
        drop(outer);
        // Contention without a cycle waits; it is never refused.
        assert_eq!(
            rx.recv_timeout(std::time::Duration::from_secs(10)).ok(),
            Some(true)
        );
        assert!(thread.join().is_ok());
    }

    /// #413: serialized plugin A on the overworld thread calls into B while B on the nether
    /// thread calls into A. One of the two calls is refused instead of both threads hanging.
    #[test]
    fn two_serialized_plugins_calling_each_other_on_two_threads_do_not_deadlock() {
        use std::sync::Barrier;
        use std::sync::mpsc::RecvTimeoutError;

        let (a, b) = (
            Arc::new(SerialLock::default()),
            Arc::new(SerialLock::default()),
        );
        let both_in = Arc::new(Barrier::new(2));
        let (tx, rx) = std::sync::mpsc::channel();
        let world = |name: &str, own: &Arc<SerialLock>, other: &Arc<SerialLock>| {
            let (own, other) = (Arc::clone(own), Arc::clone(other));
            let (both_in, tx) = (Arc::clone(&both_in), tx.clone());
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || {
                    let outer = own.lock();
                    both_in.wait();
                    let inner = other.lock().is_some();
                    let _ = tx.send((outer.is_some(), inner));
                })
                .ok()
        };
        let threads = [world("overworld", &a, &b), world("nether", &b, &a)];
        let mut results = Vec::new();
        for _ in 0..2 {
            match rx.recv_timeout(std::time::Duration::from_secs(10)) {
                Ok(result) => results.push(result),
                Err(RecvTimeoutError::Timeout) => panic!("the two plugins deadlocked"),
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        assert!(
            threads
                .into_iter()
                .all(|t| t.is_some_and(|t| t.join().is_ok()))
        );
        // Both outer calls ran; at least one inner call was refused (both only if both threads
        // closed the cycle at once, which the shared registry rules out), the other ran.
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|&(outer, _)| outer));
        assert_eq!(results.iter().filter(|&&(_, inner)| inner).count(), 1);
    }

    #[test]
    fn bukkit_command_permissions_default_to_everyone() {
        let host = PluginHost::empty();
        assert!(host.has_permission(1, "bukkit.command.plugins", false));
        assert!(host.has_permission(1, "bukkit.command.version", false));
        assert!(!host.has_permission(1, "bukkit.command.reload", false));
        assert!(host.has_permission(1, "bukkit.command.reload", true));
    }
}
