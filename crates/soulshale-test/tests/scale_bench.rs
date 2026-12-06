//! The server-scale benchmark ([`soulshale_test::scale_bench`]): a crowd of packet-driven
//! players beside a field of mobs, with the tick phases on 0..k helper threads.
//!
//! Run with `--ignored --nocapture`; the environment picks the scenario:
//!
//! - `PLAYERS` (default 32), `MOBS` (default 1000), `TICKS` (200), `WARMUP` (20)
//! - `KINDS` a comma-separated mob list (default `zombie,villager,cow,sheep`)
//! - `HELPERS` a comma-separated helper-thread list (default `0,1,2,4,7`)
//! - `PROFILE` set to run the server's own profiler instead and print its report

use soulshale_test::scale_bench::{Config, profile, sweep};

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
fn scale_bench_sweep() {
    let cfg = config();
    let list = std::env::var("HELPERS").unwrap_or_else(|_| "0,1,2,4,7".to_owned());
    let helpers: Vec<usize> = list
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    println!(
        "scale bench: {} players, {} mobs ({:?}), {} ticks after {} warm-up, helpers {:?}",
        cfg.players, cfg.mobs, cfg.mob_kinds, cfg.ticks, cfg.warmup, helpers
    );
    let runs = sweep(&cfg, &helpers).expect("the scale benchmark runs");
    if std::env::var("PACKETS").is_ok() {
        for run in &runs {
            println!(
                "top clientbound packets (helpers {}):\n{}",
                run.helpers,
                run.top_packets(20)
            );
        }
    }
    // The state must not depend on the helper count: the parallel phases are an
    // implementation detail of the same simulation.
    let states: Vec<u64> = runs.iter().map(|r| r.state).collect();
    let mut unique = states.clone();
    unique.sort_unstable();
    unique.dedup();
    println!("scale bench: states {states:016x?}");
    assert_eq!(
        unique.len(),
        1,
        "the helper count changed the observed state: {states:016x?}"
    );
}

#[test]
#[ignore = "benchmark: run with --ignored --nocapture"]
fn scale_bench_phases() {
    let cfg = config();
    let helpers = number("HELPERS", 0);
    let report = profile(&cfg, helpers).expect("the profiler writes a report");
    println!("--- profile report (helpers {helpers}) ---\n{report}");
    assert!(report.contains("Tick phases:"), "{report}");
}
