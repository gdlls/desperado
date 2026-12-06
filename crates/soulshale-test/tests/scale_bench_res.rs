//! The server-scale benchmark with a counting allocator ([`soulshale_test::scale_bench`]):
//! what the ticks allocate, how much CPU time they burn across all threads, and how much
//! memory the process holds.
//!
//! The timings of `scale_bench.rs` are the ones to compare; this binary adds two atomic
//! counters to every allocation and two process-counter reads to every tick, so its tick times
//! are a little higher and its state hash is the check that nothing else changed.
//!
//! Run with `--ignored --nocapture`; the environment picks the scenario:
//!
//! - `PLAYERS` (default 32), `MOBS` (default 1000), `TICKS` (200), `WARMUP` (20)
//! - `KINDS` a comma-separated mob list (default `zombie,villager,cow,sheep`)
//! - `HELPERS` a comma-separated helper-thread list (default `0,7`)

use soulshale_test::procstat::CountingAlloc;
use soulshale_test::scale_bench::{Config, install_alloc_probe, profile, sweep};

#[global_allocator]
static GLOBAL: CountingAlloc<std::alloc::System> = CountingAlloc(std::alloc::System);

fn number(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

fn config() -> Config {
    let kinds = std::env::var("KINDS").unwrap_or_else(|_| "zombie,villager,cow,sheep".to_owned());
    Config {
        players: number("PLAYERS", 32),
        mobs: number("MOBS", 1000),
        mob_kinds: kinds
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect(),
        ticks: number("TICKS", 200) as u32,
        warmup: number("WARMUP", 20) as u32,
    }
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture"]
fn scale_bench_resources() {
    let cfg = config();
    let list = std::env::var("HELPERS").unwrap_or_else(|_| "0,7".to_owned());
    let helpers: Vec<usize> = list
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    println!(
        "scale bench resources: {} players, {} mobs ({:?}), {} ticks after {} warm-up, helpers {:?}",
        cfg.players, cfg.mobs, cfg.mob_kinds, cfg.ticks, cfg.warmup, helpers
    );
    let runs = sweep(&cfg, &helpers).expect("the scale benchmark runs");
    for run in &runs {
        assert!(
            run.resources.allocs > 0,
            "the counting allocator was not installed: no allocation was counted"
        );
        assert!(
            run.resources.process_counters,
            "the process counters were not readable"
        );
    }
    // The state must not depend on the helper count: the parallel phases are an
    // implementation detail of the same simulation.
    let states: Vec<u64> = runs.iter().map(|r| r.state).collect();
    let mut unique = states.clone();
    unique.sort_unstable();
    unique.dedup();
    println!("scale bench resources: states {states:016x?}");
    assert_eq!(
        unique.len(),
        1,
        "the helper count changed the observed state: {states:016x?}"
    );
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture"]
fn scale_bench_alloc_phases() {
    let cfg = config();
    let helpers = number("HELPERS", 0);
    assert!(
        install_alloc_probe(),
        "another test of this binary installed the allocation probe first"
    );
    let report = profile(&cfg, helpers).expect("the profiler writes a report");
    println!("--- profile report with allocations (helpers {helpers}) ---\n{report}");
    assert!(report.contains("Tick phases:"), "{report}");
    assert!(
        report.contains("Allocations by phase"),
        "the report has no allocation table: {report}"
    );
}
