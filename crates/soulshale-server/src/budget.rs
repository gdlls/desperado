//! The budget service: what the hardware allows, in one place (#141).
//!
//! It knows the CPU cores the server may use (cgroup quota and CPU affinity), the memory limit
//! (cgroup), and whether a tick is running. Producers of background work ask it before they
//! start a job or keep a cache:
//!
//! - The compute pool asks [`Budget::background_wait`] before every background job (chunk
//!   loading and generation, light, saving). With less than two cores ("scarce"), background
//!   jobs start only between ticks (or while the tick waits for one of them, see
//!   [`Budget::set_blocked`]), and only while the process stays below its CPU quota in the
//!   current 100 ms period, so the kernel never throttles the tick.
//! - The compute workers (one per core by default) run at a lower OS priority than the tick
//!   threads ([`Budget::worker_started`]; with two cores or more in the idle scheduling class):
//!   the tick wins a core whenever both want it, and generation still gets every core the tick
//!   leaves.
//! - Caches size themselves from [`Budget::cache_bytes`].
//! - [`Budget::release_memory`] hands freed memory back to the system (allocator specific,
//!   registered by the binary).
//!
//! Only *when* work runs changes, never its result: the `vanilla` profile stays exact.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};

/// Below this many cores, background work runs only in the tick's spare time.
const SCARCE_CORES: f64 = 2.0;
/// The accounting period of the CPU quota (the kernel's default `cpu.max` period).
const PERIOD: Duration = Duration::from_millis(100);
/// Share of the quota background work may fill in a period before the tick's reserve.
const QUOTA_SHARE: f64 = 0.9;
/// Background work waits for a running tick at most this long.
const MAX_HOLD: Duration = Duration::from_millis(50);

const AVAILABLE_CORES: &str = "available cores";

/// The limits the server runs under.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    /// CPU cores the process may use (fractional with a quota).
    pub cpu: f64,
    /// Where `cpu` comes from.
    pub cpu_source: &'static str,
    /// Memory limit in bytes, if any.
    pub memory: Option<u64>,
    /// Where `memory` comes from.
    pub memory_source: &'static str,
}

impl Limits {
    /// The configured limits (`performance.budget`), detected where they are 0.
    pub fn detect(cpu: f64, memory_mib: u32) -> Self {
        let cores = std::thread::available_parallelism().map_or(1, usize::from) as f64;
        let (cpu, cpu_source) = if cpu > 0.0 {
            (cpu, "performance.budget.cpu")
        } else {
            match cgroup::cpu_quota() {
                // `available_parallelism` already rounds the quota up to whole cores.
                Some(quota) if quota <= cores => (quota, "cgroup CPU quota"),
                _ => (cores, AVAILABLE_CORES),
            }
        };
        let (memory, memory_source) = if memory_mib > 0 {
            (
                Some(u64::from(memory_mib) << 20),
                "performance.budget.memory",
            )
        } else {
            match system_memory_limit() {
                Some((limit, source)) => (Some(limit), source),
                None => (None, "none"),
            }
        };
        Limits {
            cpu,
            cpu_source,
            memory,
            memory_source,
        }
    }

    /// Network I/O threads for `performance.threads.network = 0`: one per two cores, at
    /// least 2; 1 below two cores. Connections write independently, so a crowd's traffic
    /// spreads over the cores, and the other half stays with the tick and its phases.
    pub fn default_network_threads(&self) -> usize {
        if self.cpu < SCARCE_CORES {
            1
        } else {
            ((self.cpu / 2.0).floor() as usize).max(2)
        }
    }

    /// Compute workers for `performance.threads.compute = 0`: one per core, at least one. The
    /// tick threads keep their share through the workers' lower priority
    /// (`performance.threads.compute-nice`).
    pub fn default_workers(&self) -> usize {
        (self.cpu.ceil() as usize).max(1)
    }
}

/// The budget service; shared by the server, its worlds and the compute pool.
pub struct Budget {
    limits: Limits,
    scarce: bool,
    /// The CPU limit is a quota (not whole cores): background work is paced per period.
    paced: bool,
    /// Nice value of the compute workers.
    worker_nice: i32,
    /// The compute workers run in the idle scheduling class (`compute-idle`, not scarce).
    worker_idle: bool,
    /// A tick is running.
    in_tick: AtomicBool,
    /// When the running tick started, in nanoseconds since `epoch`.
    tick_start: AtomicU64,
    epoch: Instant,
    /// Ticks waiting for background jobs (synchronous chunk loads): those jobs must run.
    blocked: AtomicUsize,
    /// Average tick duration in nanoseconds (exponential, for the CPU reserve).
    tick_nanos: AtomicU64,
    /// Start of the current quota period and the process CPU time at its start.
    period: Mutex<(Instant, Duration)>,
    /// Wakes the compute workers when background work may run again.
    wake: OnceLock<Box<dyn Fn() + Send + Sync>>,
    /// Returns freed memory to the system (registered by the binary for its allocator).
    release: OnceLock<fn()>,
    /// Returns what the calling thread's allocator heap keeps (mimalloc: its free pages), for
    /// allocators that cannot do that for all threads at once.
    thread_release: OnceLock<fn()>,
    /// Bumped by [`Budget::release_memory`]: threads that saw an older round run
    /// `thread_release` at their next idle point ([`Budget::release_thread_memory`]).
    release_round: AtomicU64,
    /// Wake threads that sleep until work comes, so they reach their idle point.
    idle_wakers: Mutex<Vec<Box<dyn Fn() + Send + Sync>>>,
    /// Idle releases keep what is slow to build or read again ([`Budget::keep_rebuildable`]).
    keep_rebuildable: AtomicBool,
}

thread_local! {
    /// The last [`Budget::release_round`] this thread handed back.
    static RELEASED_ROUND: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

impl std::fmt::Debug for Budget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Budget")
            .field("limits", &self.limits)
            .field("scarce", &self.scarce)
            .finish_non_exhaustive()
    }
}

impl Budget {
    /// A budget for `limits` whose compute workers run at nice value `worker_nice`, and in
    /// the idle scheduling class with `worker_idle` unless the cores are scarce.
    pub fn new(limits: Limits, worker_nice: u8, worker_idle: bool) -> Self {
        Budget {
            worker_nice: i32::from(worker_nice),
            worker_idle: worker_idle && limits.cpu >= SCARCE_CORES,
            scarce: limits.cpu < SCARCE_CORES,
            paced: limits.cpu_source != AVAILABLE_CORES,
            limits,
            in_tick: AtomicBool::new(false),
            tick_start: AtomicU64::new(0),
            epoch: Instant::now(),
            blocked: AtomicUsize::new(0),
            tick_nanos: AtomicU64::new(0),
            period: Mutex::new((Instant::now(), process_cpu())),
            wake: OnceLock::new(),
            release: OnceLock::new(),
            thread_release: OnceLock::new(),
            release_round: AtomicU64::new(0),
            idle_wakers: Mutex::new(Vec::new()),
            keep_rebuildable: AtomicBool::new(false),
        }
    }

    /// Weak hardware: the releases of an empty server keep what is slow to build or read again
    /// there: the world generators (seconds of a slow core at the next join) and the program's
    /// pages (read back at random from slow storage such as SD cards; the system still
    /// reclaims them when it needs the memory).
    pub fn keep_rebuildable(&self) {
        self.keep_rebuildable.store(true, Ordering::Relaxed);
    }

    /// Whether [`Budget::keep_rebuildable`] is on.
    pub fn keeps_rebuildable(&self) -> bool {
        self.keep_rebuildable.load(Ordering::Relaxed)
    }

    /// The limits.
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Whether the hardware is scarce (less than two cores): background work then runs only
    /// in the tick's spare time.
    pub fn scarce(&self) -> bool {
        self.scarce
    }

    /// Bytes a cache of `share` (fraction of the memory limit) may keep, between `min` and
    /// `max`; `max` without a memory limit.
    pub fn cache_bytes(&self, share: f64, min: usize, max: usize) -> usize {
        match self.limits.memory {
            Some(limit) => ((limit as f64 * share) as usize).clamp(min, max),
            None => max,
        }
    }

    /// The compute pool's wake-up for [`Budget::leave_tick`] and [`Budget::set_blocked`].
    pub(crate) fn set_wake(&self, wake: Box<dyn Fn() + Send + Sync>) {
        let _ = self.wake.set(wake);
    }

    /// Registers the allocator's way to return freed memory to the system.
    pub fn set_memory_release(&self, release: fn()) {
        let _ = self.release.set(release);
    }

    /// Registers the allocator's way to return what the calling thread keeps: then every
    /// [`Budget::release_memory`] has each thread run it once at its next idle point.
    pub fn set_thread_memory_release(&self, release: fn()) {
        let _ = self.thread_release.set(release);
    }

    /// The per-thread release ([`Budget::set_thread_memory_release`]).
    pub fn thread_release(&self) -> Option<fn()> {
        self.thread_release.get().copied()
    }

    /// Registers a wake-up for threads that sleep until work comes (they then call
    /// [`Budget::release_thread_memory`] and sleep again).
    pub fn add_idle_waker(&self, wake: Box<dyn Fn() + Send + Sync>) {
        self.idle_wakers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(wake);
    }

    /// Returns freed memory to the system, if the allocator supports it. With a per-thread
    /// release ([`Budget::set_thread_memory_release`]) every thread hands back its part too.
    pub fn release_memory(&self) {
        if let Some(release) = self.release.get() {
            release();
        }
        if self.thread_release.get().is_some() {
            let round = self.release_round.fetch_add(1, Ordering::Relaxed) + 1;
            RELEASED_ROUND.set(round);
            for wake in self
                .idle_wakers
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
            {
                wake();
            }
        }
    }

    /// Called by long-lived threads where they are idle (before they sleep, between ticks):
    /// hands back what this thread's allocator heap keeps, once per [`Budget::release_memory`].
    /// Otherwise one atomic load.
    #[inline]
    pub fn release_thread_memory(&self) {
        if self.thread_release_due()
            && let Some(release) = self.thread_release.get()
        {
            RELEASED_ROUND.set(self.release_round.load(Ordering::Relaxed));
            release_thread_caches();
            release();
        }
    }

    /// Whether [`Budget::release_thread_memory`] would hand back memory on this thread.
    #[inline]
    pub fn thread_release_due(&self) -> bool {
        let round = self.release_round.load(Ordering::Relaxed);
        round != 0 && RELEASED_ROUND.get() != round
    }

    /// [`Budget::release_memory`] for a server nobody plays on: the program's own code and
    /// constant tables leave memory as well. The system reads them from the program file
    /// again when they are used, so this is not for a busy server.
    pub fn release_idle_memory(&self) {
        self.release_memory();
        if !self.keeps_rebuildable() {
            page_out_program();
        }
    }

    /// A tick starts.
    pub fn enter_tick(&self) {
        self.tick_start
            .store(self.nanos_since_epoch(), Ordering::Relaxed);
        self.in_tick.store(true, Ordering::Release);
    }

    /// The tick ended after `nanos`.
    pub fn leave_tick(&self, nanos: u64) {
        let avg = self.tick_nanos.load(Ordering::Relaxed);
        self.tick_nanos
            .store(avg - avg / 8 + nanos / 8, Ordering::Relaxed);
        self.in_tick.store(false, Ordering::Release);
        if self.scarce {
            self.wake();
        }
    }

    /// The tick waits for background jobs (`true`) or stops waiting (`false`): while it waits,
    /// background work runs even during the tick.
    pub fn set_blocked(&self, blocked: bool) {
        if blocked {
            self.blocked.fetch_add(1, Ordering::AcqRel);
            if self.scarce {
                self.wake();
            }
        } else {
            self.blocked.fetch_sub(1, Ordering::AcqRel);
        }
    }

    fn nanos_since_epoch(&self) -> u64 {
        u64::try_from(self.epoch.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }

    fn wake(&self) {
        if let Some(wake) = self.wake.get() {
            wake();
        }
    }

    /// Whether a compute worker may start a background job now: `None` if it may, else how
    /// long to wait at most before asking again (a wake-up may come earlier).
    pub(crate) fn background_wait(&self) -> Option<Duration> {
        if !self.scarce || self.blocked.load(Ordering::Acquire) > 0 {
            return None;
        }
        if self.in_tick.load(Ordering::Acquire) {
            // The end of the tick wakes the workers. A tick that runs long may be waiting for
            // background work somewhere: it is held back at most `MAX_HOLD`.
            let running = self
                .nanos_since_epoch()
                .saturating_sub(self.tick_start.load(Ordering::Relaxed));
            let left = MAX_HOLD.saturating_sub(Duration::from_nanos(running));
            if !left.is_zero() {
                return Some(left);
            }
        }
        if !self.paced {
            return None;
        }
        // Keep the process below its quota in this period, with the tick's reserve.
        let now = Instant::now();
        let cpu = process_cpu();
        let mut period = self.period.lock().unwrap_or_else(PoisonError::into_inner);
        let elapsed = now.duration_since(period.0);
        if elapsed >= PERIOD {
            *period = (now, cpu);
            return None;
        }
        let used = cpu.saturating_sub(period.1);
        let reserve = Duration::from_nanos(self.tick_nanos.load(Ordering::Relaxed) * 2);
        let allowed = PERIOD
            .mul_f64(self.limits.cpu * QUOTA_SHARE)
            .saturating_sub(reserve);
        if used < allowed {
            None
        } else {
            Some(PERIOD - elapsed)
        }
    }

    /// Called by every compute worker when it starts: lower OS priority, so the tick threads
    /// win the core whenever both want it.
    pub(crate) fn worker_started(&self) {
        if self.worker_nice > 0 {
            lower_thread_priority(self.worker_nice);
        }
        if self.worker_idle
            && let Err(e) = soulshale_base::thread::set_idle_class()
        {
            log::debug!("Compute worker scheduling class unchanged: {e}");
        }
    }

    /// One line for the log.
    pub fn describe(&self) -> String {
        let memory = match self.limits.memory {
            Some(bytes) => format!("{} MiB ({})", bytes >> 20, self.limits.memory_source),
            None => "no memory limit".to_owned(),
        };
        format!(
            "{:.2} CPU cores ({}), {memory}{}",
            self.limits.cpu,
            self.limits.cpu_source,
            if self.scarce {
                "; background work runs between ticks"
            } else {
                ""
            }
        )
    }
}

/// Asks the kernel to drop the read-only file pages of the program and its libraries from
/// memory (`MADV_PAGEOUT`). Their contents do not change: they are read from the files again
/// on the next access. The kernel does it for files the process owns or may write; for others
/// nothing happens.
fn page_out_program() {
    #[cfg(target_os = "linux")]
    {
        let Ok(maps) = std::fs::read_to_string("/proc/self/maps") else {
            return;
        };
        for line in maps.lines() {
            // `start-end perms offset dev inode path`
            let mut fields = line.split_ascii_whitespace();
            let (Some(range), Some(perms)) = (fields.next(), fields.next()) else {
                continue;
            };
            let inode = fields.nth(2);
            if !matches!(perms, "r-xp" | "r--p") || matches!(inode, None | Some("0")) {
                continue;
            }
            let Some((Ok(start), Ok(end))) = range
                .split_once('-')
                .map(|(s, e)| (usize::from_str_radix(s, 16), usize::from_str_radix(e, 16)))
            else {
                continue;
            };
            // SAFETY: the range is a mapping of this process; `MADV_PAGEOUT` only reclaims
            // its pages and keeps what they contain. A failure changes nothing.
            unsafe {
                libc::madvise(
                    start as *mut libc::c_void,
                    end.saturating_sub(start),
                    libc::MADV_PAGEOUT,
                );
            }
        }
    }
}

/// The memory limit the system sets the process, and where it comes from.
#[cfg(not(windows))]
fn system_memory_limit() -> Option<(u64, &'static str)> {
    cgroup::memory_limit().map(|limit| (limit, "cgroup memory limit"))
}

/// The memory limit of the job object the process runs in (the smaller of its process and
/// job limit), if any.
#[cfg(windows)]
fn system_memory_limit() -> Option<(u64, &'static str)> {
    use windows_sys::Win32::System::JobObjects::{
        JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_PROCESS_MEMORY,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        QueryInformationJobObject,
    };

    let size = u32::try_from(std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>()).ok()?;
    // SAFETY: a plain C struct for which all zero bytes are valid.
    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: a null handle asks for the job of the calling process; `info` is writable and
    // `size` bytes long. Outside a job the call fails and nothing is written.
    let ok = unsafe {
        QueryInformationJobObject(
            std::ptr::null_mut(),
            JobObjectExtendedLimitInformation,
            (&raw mut info).cast(),
            size,
            std::ptr::null_mut(),
        )
    } != 0;
    if !ok {
        return None;
    }
    let flags = info.BasicLimitInformation.LimitFlags;
    let process = (flags & JOB_OBJECT_LIMIT_PROCESS_MEMORY != 0).then_some(info.ProcessMemoryLimit);
    let job = (flags & JOB_OBJECT_LIMIT_JOB_MEMORY != 0).then_some(info.JobMemoryLimit);
    process
        .into_iter()
        .chain(job)
        .map(|limit| limit as u64)
        .filter(|&limit| limit > 0)
        .min()
        .map(|limit| (limit, "job object memory limit"))
}

/// CPU time of the whole process.
fn process_cpu() -> Duration {
    #[cfg(unix)]
    {
        let mut ts = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        // SAFETY: `ts` is a valid, writable timespec.
        if unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut ts) } == 0 {
            return Duration::new(
                u64::try_from(ts.tv_sec).unwrap_or(0),
                u32::try_from(ts.tv_nsec).unwrap_or(0),
            );
        }
    }
    Duration::ZERO
}

/// Lowers the calling thread's scheduling priority (raising the nice value needs no rights).
fn lower_thread_priority(nice: i32) {
    if let Err(e) = soulshale_base::thread::set_nice(nice) {
        // Not allowed here (a sandbox or seccomp filter): the worker keeps the default priority.
        log::debug!("Compute worker priority unchanged: {e}");
    }
}

/// Reading the limits of the process's cgroup (v2, and v1 as found in older containers).
mod cgroup {
    use std::path::{Path, PathBuf};

    const ROOT: &str = "/sys/fs/cgroup";

    /// The process's cgroup v2 directory and its ancestors up to the mount root.
    fn v2_dirs() -> Vec<PathBuf> {
        let Ok(text) = std::fs::read_to_string("/proc/self/cgroup") else {
            return Vec::new();
        };
        let Some(path) = text.lines().find_map(|l| l.strip_prefix("0::")) else {
            return Vec::new();
        };
        let mut dir = Path::new(ROOT).join(path.trim_start_matches('/'));
        let mut dirs = Vec::new();
        loop {
            dirs.push(dir.clone());
            if dir == Path::new(ROOT) || !dir.pop() || !dir.starts_with(ROOT) {
                break;
            }
        }
        dirs
    }

    fn read(path: &Path) -> Option<String> {
        std::fs::read_to_string(path)
            .ok()
            .map(|s| s.trim().to_owned())
    }

    /// The smallest CPU quota in cores along the cgroup path.
    pub(super) fn cpu_quota() -> Option<f64> {
        let v2 = v2_dirs()
            .iter()
            .filter_map(|dir| {
                let text = read(&dir.join("cpu.max"))?;
                let mut parts = text.split_whitespace();
                let quota: f64 = parts.next()?.parse().ok()?;
                let period: f64 = parts.next()?.parse().ok()?;
                (period > 0.0).then(|| quota / period)
            })
            .reduce(f64::min);
        v2.or_else(|| {
            let dir = Path::new(ROOT).join("cpu");
            let quota: f64 = read(&dir.join("cpu.cfs_quota_us"))?.parse().ok()?;
            let period: f64 = read(&dir.join("cpu.cfs_period_us"))?.parse().ok()?;
            (quota > 0.0 && period > 0.0).then(|| quota / period)
        })
    }

    /// The smallest memory limit in bytes along the cgroup path (`memory.max`, or
    /// `memory.high` when lower).
    pub(super) fn memory_limit() -> Option<u64> {
        let v2 = v2_dirs()
            .iter()
            .flat_map(|dir| ["memory.max", "memory.high"].map(|f| dir.join(f)))
            .filter_map(|file| read(&file)?.parse::<u64>().ok())
            .min();
        v2.or_else(|| {
            let limit: u64 = read(Path::new("/sys/fs/cgroup/memory/memory.limit_in_bytes"))?
                .parse()
                .ok()?;
            // v1 reports "no limit" as a huge number.
            (limit < 1 << 60).then_some(limit)
        })
    }
}

/// Frees what the calling thread keeps for compression (packet, cold chunk and storage
/// contexts, a few hundred KiB to a few MiB each); the next use makes them again, which costs
/// far less than the work it serves. Runs with every per-thread release
/// ([`Budget::release_thread_memory`]).
pub(crate) fn release_thread_caches() {
    soulshale_protocol::compress::release_thread_compressors();
    soulshale_chunk::cold::release_thread_contexts();
    soulshale_storage::compression::release_thread_contexts();
}

/// Has the storage IO threads and the file writer thread hand back what they keep with every
/// [`Budget::release_memory`] ([`Budget::release_thread_memory`]).
pub(crate) fn hook_storage_threads(
    budget: &Arc<Budget>,
    io: &soulshale_storage::service::IoPool,
    writer: &soulshale_storage::writer::FileWriter,
) {
    let Some(release) = budget.thread_release() else {
        return;
    };
    let hook = Arc::clone(budget);
    io.set_idle_hook(Box::new(move || hook.release_thread_memory()));
    let wake = io.clone();
    budget.add_idle_waker(Box::new(move || wake.wake_idle()));
    let writer = writer.clone();
    budget.add_idle_waker(Box::new(move || {
        writer.submit(move || {
            release_thread_caches();
            release();
        });
    }));
}
