//! Where the extra CPU of a parallel tick phase comes from.
//!
//! `worklog/26`: with 7 helper threads a real tick burns about 1.3 ms more CPU than the same
//! tick without them, and its wall time does not drop. `scale_bench` cannot say why, because
//! the jobs of a real tick do work *and* touch shared state. This benchmark holds the amount
//! of work fixed and changes only how that work behaves:
//!
//! | variant | what each of the `JOBS` jobs does |
//! |---|---|
//! | `empty` | nothing — the fork-join plumbing alone |
//! | `cpu` | arithmetic on its own stack, nothing shared |
//! | `alloc` | the same arithmetic plus heap allocations of its own |
//! | `arc` | the same arithmetic plus clones of one shared `Arc` |
//! | `mutex` | the same arithmetic plus short holds of one shared `Mutex` |
//!
//! `alloc`, `arc` and `mutex` are sized to one tick of the 200-player scenario
//! (`worklog/24`: 2 166 allocations per tick; `worklog/26`: 44–48 urgent jobs per tick), so what
//! they cost is the cost of that shape of sharing, not of an arbitrary stress test.
//!
//! The difference between `cpu` and the others is the interesting column: `cpu` is the
//! parallelisable part of a tick, and anything `cpu` does not lose on helpers is lost on
//! sharing, not on the fork-join plumbing that `empty` measures.
//!
//! Run with `--ignored --nocapture`. The environment picks the shape:
//!
//! - `JOBS` jobs per scope (default 48)
//! - `HELPERS` a comma-separated helper-thread list (default `0,1,7`)
//! - `TARGET_US` arithmetic per scope, single-threaded (default 1500)
//! - `ALLOCS`, `ARCS`, `LOCKS` shared-state operations per job (default 45 each)
//! - `ITERATIONS` scopes per measurement (default 400)
//! - `VARIANTS` a comma-separated subset of the variants above

use std::hint::black_box;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use soulshale_server::Compute;
use soulshale_test::phase_threads::PhaseThreads;
use soulshale_test::procstat::ProcessSnapshot;

/// A fixed amount of arithmetic whose result nobody needs: a dependency chain of multiply, add,
/// shift and xor, so the compiler cannot shorten it and the time does not depend on memory.
#[inline(never)]
fn burn(seed: u64, rounds: u64) -> u64 {
    let mut x = seed | 1;
    for _ in 0..rounds {
        x = x
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(0x0123_4567_89AB_CDEF);
        x ^= x >> 29;
    }
    x
}

/// How many `burn` rounds take `target_us` microseconds on this machine.
fn calibrate(target_us: f64) -> u64 {
    const PROBE: u64 = 20_000;
    let start = Instant::now();
    let mut sink = 0;
    for i in 0..10 {
        sink ^= burn(i, PROBE);
    }
    black_box(sink);
    let ns_per_round = start.elapsed().as_secs_f64() * 1e9 / (10 * PROBE) as f64;
    ((target_us * 1000.0) / ns_per_round).max(1.0) as u64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Empty,
    Cpu,
    Alloc,
    Arc,
    Mutex,
}

impl Variant {
    const ALL: [Variant; 5] = [
        Variant::Empty,
        Variant::Cpu,
        Variant::Alloc,
        Variant::Arc,
        Variant::Mutex,
    ];

    fn name(self) -> &'static str {
        match self {
            Variant::Empty => "empty",
            Variant::Cpu => "cpu",
            Variant::Alloc => "alloc",
            Variant::Arc => "arc",
            Variant::Mutex => "mutex",
        }
    }

    fn parse(name: &str) -> Option<Variant> {
        Variant::ALL
            .into_iter()
            .find(|variant| variant.name() == name.trim())
    }
}

/// The state the sharing variants share.
struct Shared {
    /// Stands in for a `SharedPacket` (`soulshale-protocol/src/shared.rs`): every viewer of a
    /// packet clones the same `Arc`, so the refcount of one allocation is written from every
    /// thread that tracks it.
    packet: Arc<[u8]>,
    /// Stands in for a queue several jobs append to under one lock.
    queue: Mutex<Vec<u64>>,
}

impl Shared {
    fn new() -> Shared {
        Shared {
            packet: Arc::from([0u8; 64]),
            queue: Mutex::new(Vec::with_capacity(128)),
        }
    }
}

#[derive(Clone, Copy)]
struct Shape {
    jobs: usize,
    rounds: u64,
    allocs: usize,
    arcs: usize,
    locks: usize,
}

fn job_body(variant: Variant, seed: u64, shape: Shape, shared: &Shared) {
    match variant {
        Variant::Empty => {}
        Variant::Cpu => {
            black_box(burn(seed, shape.rounds));
        }
        Variant::Alloc => {
            black_box(burn(seed, shape.rounds));
            for _ in 0..shape.allocs {
                let buffer: Vec<u8> = Vec::with_capacity(512);
                black_box(&buffer);
            }
        }
        Variant::Arc => {
            black_box(burn(seed, shape.rounds));
            for _ in 0..shape.arcs {
                let packet = Arc::clone(&shared.packet);
                black_box(&packet);
            }
        }
        Variant::Mutex => {
            black_box(burn(seed, shape.rounds));
            for _ in 0..shape.locks {
                let mut queue = shared.queue.lock().unwrap_or_else(PoisonError::into_inner);
                queue.push(seed);
                if queue.len() > 64 {
                    queue.clear();
                }
            }
        }
    }
}

struct Measurement {
    wall_us: f64,
    cpu_us: f64,
    kernel_us: f64,
    page_faults: f64,
    /// The time the jobs' bodies took, summed over every thread that ran one.
    parts_us: f64,
    /// Scopes the measurement opened, to check the counter against `iterations`.
    scopes: u64,
}

fn measure(
    compute: &Compute,
    variant: Variant,
    shape: Shape,
    shared: &Shared,
    iterations: usize,
) -> Measurement {
    let run = |count: usize| {
        for _ in 0..count {
            compute.scope(|scope| {
                for i in 0..shape.jobs {
                    let seed = i as u64;
                    scope.spawn(move || job_body(variant, seed, shape, shared));
                }
            });
        }
    };
    // Warm-up: the threads, the allocator and the CPU's frequency.
    run(iterations / 10 + 1);
    let before = ProcessSnapshot::capture();
    let scopes_before = soulshale_server::scope_count();
    let parts_before = soulshale_server::part_nanos();
    let start = Instant::now();
    run(iterations);
    let wall_us = start.elapsed().as_secs_f64() * 1e6 / iterations as f64;
    let spent = ProcessSnapshot::capture().since(&before);
    Measurement {
        wall_us,
        cpu_us: spent.cpu_100ns() as f64 / 10.0 / iterations as f64,
        kernel_us: spent.kernel_100ns as f64 / 10.0 / iterations as f64,
        page_faults: spent.page_faults as f64 / iterations as f64,
        parts_us: soulshale_server::part_nanos().saturating_sub(parts_before) as f64 / 1000.0
            / iterations as f64,
        scopes: soulshale_server::scope_count().saturating_sub(scopes_before),
    }
}

fn number(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(default)
}

fn numbers(name: &str, default: &str) -> Vec<usize> {
    std::env::var(name)
        .unwrap_or_else(|_| default.to_owned())
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect()
}

/// How finely the platform's process CPU counter moves.
///
/// A phase of a tick lasts a fraction of a millisecond, so a CPU counter that advances in steps
/// of several milliseconds cannot attribute CPU time to a phase: the difference between two
/// reads is then zero or a whole step, and averaging over a few hundred ticks only spreads the
/// error. This diagnostic prints the steps a busy loop observes.
#[test]
#[ignore = "diagnostic: run with --ignored --nocapture"]
fn cpu_counter_resolution() {
    let mut previous = ProcessSnapshot::capture_cpu();
    let mut steps: Vec<u64> = Vec::new();
    let mut reads = 0u64;
    let start = Instant::now();
    let mut sink = 0u64;
    while start.elapsed() < std::time::Duration::from_millis(500) {
        for i in 0..200u64 {
            sink = sink.wrapping_add(burn(i, 50));
        }
        let now = ProcessSnapshot::capture_cpu();
        reads += 1;
        let delta = now.cpu_100ns().saturating_sub(previous.cpu_100ns());
        if delta > 0 {
            steps.push(delta);
            previous = now;
        }
    }
    black_box(sink);
    assert!(!steps.is_empty(), "the CPU counter never moved");
    steps.sort_unstable();
    let us = |index: usize| steps[index] as f64 / 10.0;
    println!(
        "cpu counter: {reads} reads, {} moved; steps in us: min {:.1}, median {:.1}, max {:.1}",
        steps.len(),
        us(0),
        us(steps.len() / 2),
        us(steps.len() - 1),
    );
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture"]
fn phase_overhead() {
    let jobs = number("JOBS", 48);
    let helpers = numbers("HELPERS", "0,1,7");
    let iterations = number("ITERATIONS", 400);
    let target_us = number("TARGET_US", 1500) as f64;
    let shape = Shape {
        jobs,
        rounds: calibrate(target_us / jobs as f64),
        allocs: number("ALLOCS", 45),
        arcs: number("ARCS", 45),
        locks: number("LOCKS", 45),
    };
    let variants: Vec<Variant> = std::env::var("VARIANTS")
        .unwrap_or_else(|_| "empty,cpu,alloc,arc,mutex".to_owned())
        .split(',')
        .filter_map(|name| Variant::parse(name))
        .collect();
    let shared = Shared::new();

    println!(
        "phase overhead: {iterations} scopes of {jobs} jobs, {target_us:.0} us of arithmetic per \
         scope ({:.1} ns/round), {} allocs, {} arc clones, {} lock holds per job",
        target_us * 1000.0 / shape.rounds as f64,
        shape.allocs,
        shape.arcs,
        shape.locks,
    );
    // Measure everything first, print afterwards: the baseline row is needed for every other
    // row, and printing between measurements would not change the order the work is done in.
    let mut rows: Vec<(usize, Variant, Measurement)> = Vec::new();
    for &n in &helpers {
        let compute = Compute::new(Arc::new(PhaseThreads::new(n)));
        for &variant in &variants {
            rows.push((n, variant, measure(&compute, variant, shape, &shared, iterations)));
        }
    }
    let baseline = helpers.iter().position(|n| *n == 0).unwrap_or(0);
    println!(
        "helpers variant    wall us    cpu us  kernel us   faults   cores   parts us   wall gain   cpu extra"
    );
    for (index, (n, variant, m)) in rows.iter().enumerate() {
        let base = &rows[baseline * variants.len() + (index % variants.len())].2;
        println!(
            "{n:>7} {:<8} {:>8.2} {:>9.2} {:>10.2} {:>8.2} {:>7.2} {:>9.2}   {:>6.2}x   {:>+8.1} us",
            variant.name(),
            m.wall_us,
            m.cpu_us,
            m.kernel_us,
            m.page_faults,
            m.cpu_us / m.wall_us,
            m.parts_us,
            base.wall_us / m.wall_us,
            m.cpu_us - base.cpu_us,
        );
    }
    let scopes = rows.iter().map(|(_, _, m)| m.scopes).sum::<u64>();
    println!(
        "scope counter: {scopes} scopes over {} measurements, {} per measurement \
         ({iterations} expected)",
        rows.len(),
        scopes / rows.len() as u64,
    );
}
