//! A probe a benchmark installs to attribute allocations to tick phases while a
//! [`/soulshale profile`](crate::profiler) runs.
//!
//! The profiler times each phase of a world tick. Time says which phase is expensive; it does
//! not say which one churns memory. A server that allocates megabytes per tick pays for it in
//! the allocator, in cache misses and in the page faults of a growing heap, and that cost is
//! spread over the phases that happen to touch the memory afterwards. With a probe installed
//! the profile report also lists allocation calls and bytes per phase.
//!
//! Nothing is installed in a normal run: [`alloc_probe`] is a `OnceLock` read, and it is only
//! read while a profile runs.

use std::sync::OnceLock;

/// What the probe reports: the process's allocation calls and requested bytes so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AllocCounters {
    /// Allocation calls (`alloc`, `alloc_zeroed` and `realloc`) so far.
    pub allocs: u64,
    /// Bytes requested so far.
    pub bytes: u64,
}

type Probe = Box<dyn Fn() -> AllocCounters + Send + Sync>;

static PROBE: OnceLock<Probe> = OnceLock::new();

/// Installs `probe` as the profiler's allocation probe. The first call wins; a later one
/// changes nothing and returns `false`.
pub fn set_alloc_probe(probe: Probe) -> bool {
    PROBE.set(probe).is_ok()
}

/// The installed probe, if any.
pub(crate) fn alloc_probe() -> Option<&'static Probe> {
    PROBE.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_can_only_be_installed_once() {
        // The test binary may already have one (another test in the same process); either way
        // exactly one of the two calls installs.
        let first = set_alloc_probe(Box::new(AllocCounters::default));
        let second = set_alloc_probe(Box::new(AllocCounters::default));
        assert!(!(first && second), "two probes were installed");
        assert!(alloc_probe().is_some(), "no probe is installed");
    }
}
