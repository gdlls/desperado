//! Process and allocator counters for the benchmarks: how much a run allocates, how much CPU
//! time it burns across all of its threads, and how much memory the process holds.
//!
//! The tick benchmarks report wall time per tick. That says nothing about what the other cores
//! did: a parallel tick phase either moved work off the tick thread or it burned CPU on helper
//! threads for nothing. [`ProcessSnapshot`] answers that with the process's own CPU time
//! (every thread, kernel and user), so a run's CPU time over its wall time is the number of
//! cores it really used.
//!
//! The allocation counters are only fed when a binary installs [`CountingAlloc`] as its global
//! allocator (the benchmark binaries do; nothing else in the workspace does, so the counters
//! stay zero and cost nothing).

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicU64, Ordering};

/// The allocation counters every [`CountingAlloc`] updates.
#[derive(Debug)]
pub struct AllocCounters {
    allocs: AtomicU64,
    deallocs: AtomicU64,
    reallocs: AtomicU64,
    bytes: AtomicU64,
    live: AtomicU64,
    peak_live: AtomicU64,
}

impl AllocCounters {
    const fn new() -> Self {
        AllocCounters {
            allocs: AtomicU64::new(0),
            deallocs: AtomicU64::new(0),
            reallocs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            live: AtomicU64::new(0),
            peak_live: AtomicU64::new(0),
        }
    }

    /// The counters at this moment.
    pub fn snapshot(&self) -> AllocSnapshot {
        AllocSnapshot {
            allocs: self.allocs.load(Ordering::Relaxed),
            deallocs: self.deallocs.load(Ordering::Relaxed),
            reallocs: self.reallocs.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
            live: self.live.load(Ordering::Relaxed),
            peak_live: self.peak_live.load(Ordering::Relaxed),
        }
    }

    fn on_alloc(&self, size: usize) {
        let size = size as u64;
        self.allocs.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(size, Ordering::Relaxed);
        let live = self.live.fetch_add(size, Ordering::Relaxed) + size;
        self.peak_live.fetch_max(live, Ordering::Relaxed);
    }

    fn on_dealloc(&self, size: usize) {
        self.deallocs.fetch_add(1, Ordering::Relaxed);
        self.live.fetch_sub(size as u64, Ordering::Relaxed);
    }

    fn on_realloc(&self, old: usize, new: usize) {
        let (old, new) = (old as u64, new as u64);
        self.reallocs.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(new, Ordering::Relaxed);
        if new >= old {
            let live = self.live.fetch_add(new - old, Ordering::Relaxed) + (new - old);
            self.peak_live.fetch_max(live, Ordering::Relaxed);
        } else {
            self.live.fetch_sub(old - new, Ordering::Relaxed);
        }
    }
}

/// The process-wide allocation counters ([`ALLOC`]) at one moment.
pub static ALLOC: AllocCounters = AllocCounters::new();

/// The allocation counters at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocSnapshot {
    /// `alloc` and `alloc_zeroed` calls so far.
    pub allocs: u64,
    /// `dealloc` calls so far.
    pub deallocs: u64,
    /// `realloc` calls so far.
    pub reallocs: u64,
    /// Bytes requested so far (a `realloc` counts its new size).
    pub bytes: u64,
    /// Bytes handed out and not yet returned.
    pub live: u64,
    /// The highest `live` so far.
    pub peak_live: u64,
}

impl AllocSnapshot {
    /// What happened between `earlier` and `self` (never negative: counters only grow, and
    /// `live` may shrink, so it saturates at zero).
    pub fn since(&self, earlier: &AllocSnapshot) -> AllocSnapshot {
        AllocSnapshot {
            allocs: self.allocs.saturating_sub(earlier.allocs),
            deallocs: self.deallocs.saturating_sub(earlier.deallocs),
            reallocs: self.reallocs.saturating_sub(earlier.reallocs),
            bytes: self.bytes.saturating_sub(earlier.bytes),
            live: self.live.saturating_sub(earlier.live),
            peak_live: self.peak_live,
        }
    }
}

/// A global allocator that counts what it hands out in [`ALLOC`], around the allocator `A`.
///
/// ```no_run
/// # use soulshale_test::procstat::CountingAlloc;
/// #[global_allocator]
/// static GLOBAL: CountingAlloc<std::alloc::System> = CountingAlloc(std::alloc::System);
/// ```
#[derive(Debug)]
pub struct CountingAlloc<A>(pub A);

// SAFETY: every method forwards its arguments unchanged to the inner allocator, which is a
// `GlobalAlloc` itself; the counters are plain atomics that never touch the returned memory.
unsafe impl<A: GlobalAlloc> GlobalAlloc for CountingAlloc<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC.on_alloc(layout.size());
        // SAFETY: the layout is the caller's, unaltered.
        unsafe { self.0.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        ALLOC.on_dealloc(layout.size());
        // SAFETY: `ptr` and `layout` are the caller's, unaltered.
        unsafe { self.0.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOC.on_alloc(layout.size());
        // SAFETY: the layout is the caller's, unaltered.
        unsafe { self.0.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOC.on_realloc(layout.size(), new_size);
        // SAFETY: `ptr`, `layout` and `new_size` are the caller's, unaltered.
        unsafe { self.0.realloc(ptr, layout, new_size) }
    }
}

/// The process's CPU time and memory at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProcessSnapshot {
    /// Kernel CPU time of every thread, in 100 ns units.
    pub kernel_100ns: u64,
    /// User CPU time of every thread, in 100 ns units.
    pub user_100ns: u64,
    /// Resident memory (the working set), in bytes.
    pub working_set: u64,
    /// The highest working set so far, in bytes.
    pub peak_working_set: u64,
    /// Page faults so far.
    pub page_faults: u64,
    /// Whether the platform's counters were readable (`false` leaves the fields at zero).
    pub available: bool,
}

impl ProcessSnapshot {
    /// The process's counters at this moment.
    pub fn capture() -> ProcessSnapshot {
        imp::capture()
    }

    /// Only the process's CPU time, without the memory counters. What a probe that reads it once
    /// per tick phase can afford: the memory counters cost a second system call and, on Windows,
    /// a walk over the working set.
    pub fn capture_cpu() -> ProcessSnapshot {
        imp::capture_cpu()
    }

    /// CPU time of every thread, in 100 ns units.
    pub fn cpu_100ns(&self) -> u64 {
        self.kernel_100ns + self.user_100ns
    }

    /// What happened between `earlier` and `self`: the CPU time and page faults in between, and
    /// the memory as it stands now (a working set can shrink, so it is not a difference).
    pub fn since(&self, earlier: &ProcessSnapshot) -> ProcessSnapshot {
        ProcessSnapshot {
            kernel_100ns: self.kernel_100ns.saturating_sub(earlier.kernel_100ns),
            user_100ns: self.user_100ns.saturating_sub(earlier.user_100ns),
            working_set: self.working_set,
            peak_working_set: self.peak_working_set,
            page_faults: self.page_faults.saturating_sub(earlier.page_faults),
            available: self.available && earlier.available,
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    use super::ProcessSnapshot;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    impl FileTime {
        fn ticks(self) -> u64 {
            (u64::from(self.high) << 32) | u64::from(self.low)
        }
    }

    /// `PROCESS_MEMORY_COUNTERS` of `psapi.h`.
    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn GetProcessTimes(
            process: *mut c_void,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }

    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(
            process: *mut c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    pub(super) fn capture() -> ProcessSnapshot {
        let mut out = capture_cpu();
        // SAFETY: `GetCurrentProcess` takes no arguments and returns the pseudo-handle of this
        // process, which needs no closing; the out-pointer is to a live, aligned local.
        unsafe {
            let mut counters = ProcessMemoryCounters {
                cb: u32::try_from(std::mem::size_of::<ProcessMemoryCounters>()).unwrap_or(0),
                ..ProcessMemoryCounters::default()
            };
            if GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) != 0 {
                out.working_set = counters.working_set_size as u64;
                out.peak_working_set = counters.peak_working_set_size as u64;
                out.page_faults = u64::from(counters.page_fault_count);
            }
        }
        out
    }

    pub(super) fn capture_cpu() -> ProcessSnapshot {
        let mut out = ProcessSnapshot::default();
        // SAFETY: `GetCurrentProcess` takes no arguments and returns the pseudo-handle of this
        // process, which needs no closing; the out-pointers are to live, aligned locals.
        unsafe {
            let process = GetCurrentProcess();
            let (mut creation, mut exit, mut kernel, mut user) = (
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
                FileTime::default(),
            );
            if GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) != 0 {
                out.kernel_100ns = kernel.ticks();
                out.user_100ns = user.ticks();
                out.available = true;
            }
        }
        out
    }
}

#[cfg(not(windows))]
mod imp {
    use super::ProcessSnapshot;

    /// Linux's `USER_HZ`, the unit of `utime` and `stime` in `/proc/self/stat`. It is 100 on
    /// every glibc and musl system the harness runs on; the CPU time is only read for a
    /// benchmark's report, so the assumption is stated here instead of linking `sysconf`.
    const USER_HZ: u64 = 100;

    pub(super) fn capture() -> ProcessSnapshot {
        let mut out = capture_cpu();
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                let mut parts = line.split_whitespace();
                let (Some(key), Some(value)) = (parts.next(), parts.next()) else {
                    continue;
                };
                let bytes = value.parse::<u64>().unwrap_or(0).saturating_mul(1024);
                match key {
                    "VmRSS:" => out.working_set = bytes,
                    "VmHWM:" => out.peak_working_set = bytes,
                    _ => {}
                }
            }
        }
        out
    }

    pub(super) fn capture_cpu() -> ProcessSnapshot {
        let mut out = ProcessSnapshot::default();
        let Ok(stat) = std::fs::read_to_string("/proc/self/stat") else {
            return out;
        };
        // The command name is in parentheses and may hold spaces: the fields start after the
        // last `)`, with the state as the first one. Past the state, `utime` (field 14 of the
        // line) is the 11th value and `stime` (field 15) the 12th.
        let Some(fields) = stat.rsplit_once(')').map(|(_, rest)| rest) else {
            return out;
        };
        let mut fields = fields.split_whitespace();
        let _state = fields.next();
        let ticks = |index: usize| -> u64 {
            fields
                .clone()
                .nth(index)
                .and_then(|f| f.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let per_tick = 10_000_000 / USER_HZ;
        out.user_100ns = ticks(10).saturating_mul(per_tick);
        out.kernel_100ns = ticks(11).saturating_mul(per_tick);
        out.available = true;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_difference_never_goes_negative() {
        let earlier = AllocSnapshot {
            allocs: 10,
            deallocs: 4,
            reallocs: 2,
            bytes: 1000,
            live: 500,
            peak_live: 700,
        };
        let now = AllocSnapshot {
            allocs: 12,
            deallocs: 9,
            reallocs: 2,
            bytes: 1200,
            live: 300,
            peak_live: 800,
        };
        let delta = now.since(&earlier);
        assert_eq!(delta.allocs, 2);
        assert_eq!(delta.deallocs, 5);
        assert_eq!(delta.reallocs, 0);
        assert_eq!(delta.bytes, 200);
        assert_eq!(delta.live, 0, "a shrinking live count saturates at zero");
        assert_eq!(delta.peak_live, 800);
    }

    #[test]
    fn the_process_counters_are_readable() {
        let snapshot = ProcessSnapshot::capture();
        assert!(snapshot.available, "the process counters were not readable");
        // The test itself has run: some CPU time has passed, or the platform's counters are
        // too coarse to notice, which is why nothing is asserted about the amount.
        assert_eq!(snapshot.cpu_100ns(), snapshot.kernel_100ns + snapshot.user_100ns);
    }

    #[test]
    fn the_cpu_only_capture_reads_the_same_cpu_time() {
        let full = ProcessSnapshot::capture();
        let cpu = ProcessSnapshot::capture_cpu();
        assert!(cpu.available, "the CPU counters were not readable");
        // The two reads are moments apart, so the CPU time may only grow, and it grows by far
        // less than the memory counters' cost would show if it were missing.
        assert!(cpu.cpu_100ns() >= full.cpu_100ns());
        assert_eq!(cpu.working_set, 0, "the CPU-only capture reads no memory");
        assert_eq!(cpu.page_faults, 0, "the CPU-only capture reads no page faults");
    }
}
