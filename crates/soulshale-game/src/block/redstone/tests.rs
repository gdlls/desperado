//! Redstone behaviour on the flat test world (grass at Y -61).

use soulshale_base::BlockPos;
use soulshale_data::block::{BlockState, ids};
use soulshale_worldgen::behaviour::StateExt;

use crate::level::tests::{flat_level, tick};
use crate::level::{Level, update};

fn place(level: &mut Level, pos: BlockPos, state: BlockState) {
    assert!(level.set_block(pos, state, update::ALL), "{pos:?}");
}

fn power(level: &Level, pos: BlockPos) -> i32 {
    level.block(pos).int("power").unwrap_or(-1)
}

#[test]
fn wire_line_fades_and_lights_a_lamp() {
    let mut level = flat_level();
    let y = -60;
    for x in 1..=16 {
        place(
            &mut level,
            BlockPos::new(x, y, 0),
            ids::REDSTONE_WIRE.default_state(),
        );
    }
    place(
        &mut level,
        BlockPos::new(17, y, 0),
        ids::REDSTONE_LAMP.default_state(),
    );
    place(
        &mut level,
        BlockPos::new(0, y, 0),
        ids::REDSTONE_BLOCK.default_state(),
    );
    for x in 1..=15 {
        assert_eq!(power(&level, BlockPos::new(x, y, 0)), 16 - x, "x={x}");
    }
    assert_eq!(power(&level, BlockPos::new(16, y, 0)), 0);
    // The lamp after the 15th wire is not reached; one closer it is.
    place(
        &mut level,
        BlockPos::new(16, y, 0),
        ids::REDSTONE_LAMP.default_state(),
    );
    assert!(level.block(BlockPos::new(16, y, 0)).flag("lit"));
    place(&mut level, BlockPos::new(0, y, 0), BlockState::AIR);
    for x in 1..=15 {
        assert_eq!(power(&level, BlockPos::new(x, y, 0)), 0, "x={x}");
    }
    // Lamps turn off 4 ticks later.
    for _ in 0..3 {
        tick(&mut level);
    }
    assert!(level.block(BlockPos::new(16, y, 0)).flag("lit"));
    tick(&mut level);
    assert!(!level.block(BlockPos::new(16, y, 0)).flag("lit"));
}

#[test]
fn repeater_delays_and_torch_inverts() {
    let mut level = flat_level();
    let y = -60;
    // Block at x=0, repeater (delay 2 = 4 ticks) facing west (input from the west), lamp.
    let repeater = ids::REPEATER
        .default_state()
        .set("facing", "west")
        .set_int("delay", 2);
    place(&mut level, BlockPos::new(1, y, 0), repeater);
    place(
        &mut level,
        BlockPos::new(2, y, 0),
        ids::REDSTONE_LAMP.default_state(),
    );
    place(
        &mut level,
        BlockPos::new(0, y, 0),
        ids::REDSTONE_BLOCK.default_state(),
    );
    for t in 1..=4 {
        tick(&mut level);
        let lit = level.block(BlockPos::new(2, y, 0)).flag("lit");
        assert_eq!(lit, t == 4, "tick {t}");
    }
    // A torch on a block that becomes a power source turns off after 2 ticks.
    place(
        &mut level,
        BlockPos::new(5, y, 5),
        ids::STONE.default_state(),
    );
    place(
        &mut level,
        BlockPos::new(5, y + 1, 5),
        ids::REDSTONE_TORCH.default_state(),
    );
    place(
        &mut level,
        BlockPos::new(5, y, 5),
        ids::REDSTONE_BLOCK.default_state(),
    );
    tick(&mut level);
    assert!(level.block(BlockPos::new(5, y + 1, 5)).flag("lit"));
    tick(&mut level);
    assert!(!level.block(BlockPos::new(5, y + 1, 5)).flag("lit"));
}

#[test]
fn comparator_subtracts_and_reads_a_composter() {
    let mut level = flat_level();
    let y = -60;
    let composter = ids::COMPOSTER.default_state().set_int("level", 5);
    place(&mut level, BlockPos::new(0, y, 0), composter);
    let comparator = ids::COMPARATOR.default_state().set("facing", "west");
    place(&mut level, BlockPos::new(1, y, 0), comparator);
    place(
        &mut level,
        BlockPos::new(2, y, 0),
        ids::REDSTONE_WIRE.default_state(),
    );
    // The comparator was placed without `setPlacedBy`: a neighbour update makes it look.
    level.neighbor_changed(BlockPos::new(1, y, 0), ids::STONE);
    tick(&mut level);
    tick(&mut level);
    assert_eq!(level.comparator_output(BlockPos::new(1, y, 0)), 5);
    assert_eq!(power(&level, BlockPos::new(2, y, 0)), 5);
    // Subtract mode with a side input of 3.
    let state = level.block(BlockPos::new(1, y, 0)).set("mode", "subtract");
    level.set_block(BlockPos::new(1, y, 0), state, update::ALL);
    place(
        &mut level,
        BlockPos::new(1, y, 3),
        ids::REDSTONE_BLOCK.default_state(),
    );
    for z in 1..=2 {
        place(
            &mut level,
            BlockPos::new(1, y, z),
            ids::REDSTONE_WIRE.default_state(),
        );
    }
    // Wire at z=1 carries 14 > 5: the comparator turns off.
    for _ in 0..4 {
        tick(&mut level);
    }
    assert_eq!(level.comparator_output(BlockPos::new(1, y, 0)), 0);
}

/// Measures the torch burnout bookkeeping on a field of torches whose supports are switched
/// between a redstone block and stone on staggered 9 tick cycles, so that every torch turns off
/// once every 9 ticks: 6 turns off inside the 60 tick window, just short of the 8 that burn it
/// out, and the toggle lists stay as long as they can get. Prints the tick time distribution and
/// the mean tick per position in a 64 tick period, which shows what a periodic sweep costs.
/// `cargo test -p soulshale-game --release-fast -- --ignored torch_toggles_bench --nocapture`.
#[test]
#[ignore = "benchmark: cargo test -p soulshale-game --release-fast -- --ignored torch_toggles_bench --nocapture"]
fn torch_toggles_bench() {
    use std::time::{Duration, Instant};

    use soulshale_worldgen::behaviour::PosExt;

    const SIDE: i32 = 32;
    const TICKS: usize = 768;
    /// Ticks of one on/off cycle of a torch's support.
    const PERIOD: usize = 9;
    /// Ticks of the cycle the support is a redstone block.
    const POWERED: usize = 4;
    /// Ticks of the period the per-tick means are grouped by.
    const GROUP: usize = 64;
    let y = -60;
    let mut level = flat_level();
    // Two blocks apart, so that no torch powers a neighbour's support.
    let supports: Vec<BlockPos> = (0..SIDE)
        .flat_map(|x| (0..SIDE).map(move |z| BlockPos::new(x * 2, y, z * 2)))
        .collect();
    let mut powered = vec![false; supports.len()];
    let stone = ids::STONE.default_state();
    let block = ids::REDSTONE_BLOCK.default_state();
    let mut times: Vec<Duration> = Vec::with_capacity(TICKS);
    let mut switches = 0usize;
    let phase = "setup";
    let set = |level: &mut Level, pos: BlockPos, state: BlockState, phase: &str| {
        assert!(
            level.set_block(pos, state, update::ALL),
            "{phase}: {pos:?} -> {state:?}"
        );
    };
    for support in &supports {
        set(&mut level, *support, stone, phase);
        set(
            &mut level,
            support.above(),
            ids::REDSTONE_TORCH.default_state(),
            phase,
        );
    }
    let phase = "cycle";
    for t in 0..TICKS {
        for (i, support) in supports.iter().enumerate() {
            let want = (t + i) % PERIOD < POWERED;
            if want != powered[i] {
                powered[i] = want;
                set(
                    &mut level,
                    *support,
                    if want { block } else { stone },
                    phase,
                );
                switches += 1;
            }
        }
        let start = Instant::now();
        tick(&mut level);
        times.push(start.elapsed());
    }
    // With every support plain stone again, a torch that did not burn out relights. `set_block`
    // reports no change for a support that already is stone.
    for support in &supports {
        let _ = level.set_block(*support, stone, update::ALL);
    }
    for _ in 0..10 {
        tick(&mut level);
    }
    let burnt = supports
        .iter()
        .filter(|s| !level.block(s.above()).flag("lit"))
        .count();
    let total: Duration = times.iter().sum();
    let mut sorted = times.clone();
    sorted.sort_unstable();
    let at = |q: usize| sorted[(sorted.len() - 1) * q / 100];
    let worst_at = times
        .iter()
        .position(|&t| t == sorted[sorted.len() - 1])
        .unwrap_or(0);
    let mut groups = [Duration::ZERO; GROUP];
    let mut counts = [0u32; GROUP];
    for (t, &time) in times.iter().enumerate() {
        groups[t % GROUP] += time;
        counts[t % GROUP] += 1;
    }
    let group_mean = |i: usize| groups[i] / counts[i].max(1);
    let torches = supports.len();
    println!("{torches} torches, {switches} support switches, {burnt} burnt out");
    println!(
        "tick: mean {:?}, p50 {:?}, p95 {:?}, p99 {:?}, max {:?} (tick {worst_at})",
        total / u32::try_from(TICKS).unwrap_or(1),
        at(50),
        at(95),
        at(99),
        sorted[sorted.len() - 1]
    );
    let cheapest = (0..GROUP).map(group_mean).min().unwrap_or_default();
    let dearest = (0..GROUP).map(group_mean).max().unwrap_or_default();
    let dearest_at = (0..GROUP).max_by_key(|&i| group_mean(i)).unwrap_or(0);
    println!(
        "mean per tick of a {GROUP} tick period: cheapest {cheapest:?}, dearest {dearest:?} (tick {dearest_at} of the period)"
    );
    assert_eq!(burnt, 0, "the cycle stays under the 8 toggles of a burnout");
}

/// Measures the 48 × 48 wire plane powered from four redstone blocks below it, switched on and
/// off, with Vanilla's wire and with Alternate Current, and checks that both end with the same
/// powers. `cargo test -p soulshale-game --release -- --ignored alternate_current_bench
/// --nocapture`.
#[test]
#[ignore]
fn alternate_current_bench() {
    use crate::block::Behaviours;
    use crate::level::NEIGHBOR_STEPS;
    use crate::level::tests::flat_level_with;

    const SIZE: i32 = 48;
    const ROUNDS: usize = 10;
    let y = -60;
    let sources = [(12, 12), (12, 36), (36, 12), (36, 36)];
    let run = |alternate: bool| {
        let mut behaviours = Behaviours::vanilla();
        if alternate {
            super::alternate_current::install(&mut behaviours);
        }
        let mut level = flat_level_with(behaviours);
        for x in 0..SIZE {
            for z in 0..SIZE {
                place(
                    &mut level,
                    BlockPos::new(x, y, z),
                    ids::REDSTONE_WIRE.default_state(),
                );
            }
        }
        let ground = level.block(BlockPos::new(0, y - 1, 0));
        let mut snapshots = Vec::new();
        let steps = NEIGHBOR_STEPS.with(|s| s.get());
        let start = std::time::Instant::now();
        for _ in 0..ROUNDS {
            for on in [true, false] {
                for &(x, z) in &sources {
                    let state = if on {
                        ids::REDSTONE_BLOCK.default_state()
                    } else {
                        ground
                    };
                    place(&mut level, BlockPos::new(x, y - 1, z), state);
                }
                let mut powers = Vec::with_capacity((SIZE * SIZE) as usize);
                for x in 0..SIZE {
                    for z in 0..SIZE {
                        powers.push(power(&level, BlockPos::new(x, y, z)));
                    }
                }
                snapshots.push(powers);
            }
        }
        let elapsed = start.elapsed();
        let steps = NEIGHBOR_STEPS.with(|s| s.get()) - steps;
        (snapshots, elapsed, steps)
    };
    let (vanilla, vanilla_time, vanilla_steps) = run(false);
    let (alternate, alternate_time, alternate_steps) = run(true);
    let switches = (ROUNDS * 2) as u32;
    println!(
        "vanilla: {:?} and {} neighbour/shape update steps per switch",
        vanilla_time / switches,
        vanilla_steps / u64::from(switches)
    );
    println!(
        "alternate-current: {:?} and {} neighbour/shape update steps per switch",
        alternate_time / switches,
        alternate_steps / u64::from(switches)
    );
    assert!(vanilla.iter().flatten().any(|&p| p > 0));
    assert_eq!(vanilla, alternate);
}

/// With `UNKNOWN=1` the benchmarks below run with a synchronous load's `unknown` ticket that
/// lives on like a spawn chunk's while mobs read it (#427): loaded outside the view distance,
/// then purged and its chunk read once per round. Returns the chunk's position.
fn unknown_ticket(level: &mut Level) -> Option<BlockPos> {
    std::env::var_os("UNKNOWN")?;
    let pos = BlockPos::new(8 * 16, -60, 0);
    level.load_chunk(pos.chunk());
    assert!(level.chunks.is_full(pos.chunk()));
    Some(pos)
}

/// The once-per-tick part of [`unknown_ticket`]: the purge, then a read of the chunk.
fn keep_unknown_ticket(level: &mut Level, ticket: Option<BlockPos>) {
    if let Some(pos) = ticket {
        level.chunks.purge_stale_tickets();
        let _ = level.block(pos);
    }
}

/// Measures the dust part of the `redstone` server benchmark: 93 lines of 15 dust, each
/// switched on and off at one end. Prints the time and update steps per switch of all lines.
/// `cargo test -p soulshale-game --release -- --ignored wire_lines_bench --nocapture`.
#[test]
#[ignore]
fn wire_lines_bench() {
    use crate::level::NEIGHBOR_STEPS;

    const ROUNDS: u32 = 200;
    let y = -60;
    let mut level = flat_level();
    // 3 × 31 lines like the benchmark, inside the player's view distance (no synchronous
    // loads, so reads take the fast path).
    let starts: Vec<BlockPos> = (0..31)
        .flat_map(|row| (0..3).map(move |u| BlockPos::new(-40 + 20 * u, y, -31 + 2 * row)))
        .collect();
    for start in &starts {
        for dx in 1..=15 {
            place(
                &mut level,
                start.offset(dx, 0, 0),
                ids::REDSTONE_WIRE.default_state(),
            );
        }
    }
    let ticket = unknown_ticket(&mut level);
    let rounds = std::env::var("ROUNDS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(ROUNDS);
    let steps = NEIGHBOR_STEPS.with(|s| s.get());
    let start = std::time::Instant::now();
    for _ in 0..rounds {
        for (source, first) in [
            (ids::REDSTONE_BLOCK.default_state(), 15),
            (BlockState::AIR, 0),
        ] {
            keep_unknown_ticket(&mut level, ticket);
            for start in &starts {
                place(&mut level, *start, source);
            }
            assert_eq!(power(&level, starts[0].offset(1, 0, 0)), first);
        }
    }
    let switches = rounds * 2;
    println!(
        "{:?} and {} neighbour/shape update steps per switch",
        start.elapsed() / switches,
        (NEIGHBOR_STEPS.with(|s| s.get()) - steps) / u64::from(switches)
    );
}

/// Measures the whole `redstone` server benchmark contraption: 93 observer clocks, each driving
/// a 15-dust line into a sticky piston that moves a block, ticked like the world tick. Prints
/// the mean and the worst tick. `cargo test -p soulshale-game --release -- --ignored
/// redstone_clocks_bench --nocapture`.
#[test]
#[ignore]
fn redstone_clocks_bench() {
    use crate::level::NEIGHBOR_STEPS;

    let y = -60;
    let mut level = flat_level();
    let units: Vec<BlockPos> = (0..31)
        .flat_map(|row| (0..3).map(move |u| BlockPos::new(-46 + 20 * u, y, -31 + 2 * row)))
        .collect();
    for unit in &units {
        for dx in 2..=16 {
            place(
                &mut level,
                unit.offset(dx, 0, 0),
                ids::REDSTONE_WIRE.default_state(),
            );
        }
        place(
            &mut level,
            unit.offset(17, 0, 0),
            ids::STICKY_PISTON.default_state().set("facing", "up"),
        );
        place(
            &mut level,
            unit.offset(17, 1, 0),
            ids::STONE.default_state(),
        );
    }
    for unit in &units {
        let observer = ids::OBSERVER.default_state();
        place(&mut level, *unit, observer.set("facing", "east"));
        place(
            &mut level,
            unit.offset(1, 0, 0),
            observer.set("facing", "west"),
        );
    }
    for _ in 0..20 {
        tick(&mut level);
    }
    let ticket = unknown_ticket(&mut level);
    let ticks = std::env::var("TICKS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(600u32);
    let steps = NEIGHBOR_STEPS.with(|s| s.get());
    let mut worst = std::time::Duration::ZERO;
    let start = std::time::Instant::now();
    let mut lit = 0;
    for _ in 0..ticks {
        let tick_start = std::time::Instant::now();
        tick(&mut level);
        keep_unknown_ticket(&mut level, ticket);
        worst = worst.max(tick_start.elapsed());
        lit += i32::from(power(&level, units[0].offset(2, 0, 0)) > 0);
    }
    assert!(lit > 0, "the clocks run");
    println!(
        "mean tick {:?}, worst tick {:?}, {} neighbour/shape update steps per tick",
        start.elapsed() / ticks,
        worst,
        (NEIGHBOR_STEPS.with(|s| s.get()) - steps) / u64::from(ticks)
    );
}
