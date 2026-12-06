//! Redstone torches and wall torches (`RedstoneTorchBlock`, `RedstoneWallTorchBlock`) with
//! burnout: a torch that turns off 8 times within 60 ticks stays off for 160 ticks.

use std::collections::VecDeque;

use soulshale_base::{BlockPos, Direction};
use soulshale_data::block::{BlockId, BlockState, ids};
use soulshale_worldgen::behaviour::{PosExt, StateExt};

use crate::level::Level;
use crate::level::signal::DIRECTIONS;

/// `RECENT_TOGGLE_TIMER`.
const RECENT_TOGGLE_TIMER: i64 = 60;
/// `MAX_RECENT_TOGGLES`.
const MAX_RECENT_TOGGLES: usize = 8;
/// `RESTART_DELAY`.
const RESTART_DELAY: i32 = 160;
/// `TOGGLE_DELAY`.
const TOGGLE_DELAY: i32 = 2;
/// Ticks between two sweeps of the positions that stopped toggling: their lists are never read
/// again, so without a sweep the map would grow with every torch that ever toggled.
const SWEEP_INTERVAL: i64 = 64;

/// Drops the toggles of one position that are older than `RECENT_TOGGLE_TIMER`.
fn expire(toggles: &mut VecDeque<i64>, now: i64) {
    while let Some(&when) = toggles.front() {
        if now - when > RECENT_TOGGLE_TIMER {
            toggles.pop_front();
        } else {
            break;
        }
    }
}

/// Drops every position whose toggles all expired. Nothing reads the list of a position that
/// stopped toggling, so without this the map would keep one entry per torch that ever toggled.
fn sweep(level: &mut Level, now: i64) {
    level.torch_toggles.retain(|_, toggles| {
        expire(toggles, now);
        !toggles.is_empty()
    });
}

fn lit(state: BlockState) -> bool {
    state.flag("lit")
}

fn is_wall(state: BlockState) -> bool {
    state.is(ids::REDSTONE_WALL_TORCH)
}

/// `ownSignal`.
fn own_signal(state: BlockState) -> i32 {
    if lit(state) { 15 } else { 0 }
}

/// `getSignal`: everywhere but into the block it is attached to.
pub(super) fn signal(_: &Level, state: BlockState, _: BlockPos, direction: Direction) -> i32 {
    let attached = if is_wall(state) {
        state.direction("facing").unwrap_or(Direction::North)
    } else {
        Direction::Up
    };
    if direction != attached {
        own_signal(state)
    } else {
        0
    }
}

/// `getDirectSignal`: only into the block above.
pub(super) fn direct_signal(
    level: &Level,
    state: BlockState,
    pos: BlockPos,
    direction: Direction,
) -> i32 {
    if direction == Direction::Down {
        signal(level, state, pos, direction)
    } else {
        0
    }
}

/// `hasNeighborSignal`: the block the torch is attached to is powered.
fn has_neighbor_signal(level: &Level, pos: BlockPos, state: BlockState) -> bool {
    if is_wall(state) {
        let opposite = state
            .direction("facing")
            .unwrap_or(Direction::North)
            .opposite();
        level.has_signal(pos.relative(opposite), opposite)
    } else {
        level.has_signal(pos.below(), Direction::Down)
    }
}

/// `notifyNeighbors`.
fn notify_neighbors(level: &mut Level, pos: BlockPos, state: BlockState) {
    for direction in DIRECTIONS {
        level.update_neighbors_at(pos.relative(direction), state.block());
    }
}

/// `onPlace`.
pub(super) fn on_place(
    level: &mut Level,
    state: BlockState,
    pos: BlockPos,
    _: BlockState,
    _: bool,
) {
    notify_neighbors(level, pos, state);
}

/// `affectNeighborsAfterRemoval`.
pub(super) fn affect_neighbors_after_removal(
    level: &mut Level,
    state: BlockState,
    pos: BlockPos,
    moved: bool,
) {
    if !moved {
        notify_neighbors(level, pos, state);
    }
}

/// `neighborChanged`.
pub(super) fn neighbor_changed(
    level: &mut Level,
    state: BlockState,
    pos: BlockPos,
    _: BlockId,
    _: bool,
) {
    if lit(state) == has_neighbor_signal(level, pos, state)
        && !level.chunks.block_tick_runs_this_tick(pos, state.block().0)
    {
        level.schedule_block_tick(pos, state.block(), TOGGLE_DELAY);
    }
}

/// `tick`.
pub(super) fn tick(level: &mut Level, state: BlockState, pos: BlockPos) {
    let signal = has_neighbor_signal(level, pos, state);
    let now = level.game_time();
    if now - level.torch_toggle_sweep >= SWEEP_INTERVAL {
        level.torch_toggle_sweep = now;
        sweep(level, now);
    }
    // The toggles of `pos` are expired by `toggled_too_frequently` below, the only reader of
    // them; the sweep above is what drops the ones nobody reads again.
    if lit(state) {
        if signal && crate::block::hook_events::redstone(level, pos, state, 15, 0) == 0 {
            level.set_block_and_update(pos, state.set_flag("lit", false));
            if toggled_too_frequently(level, pos, true) {
                level.level_event(None, 1502, pos, 0);
                let block = level.block(pos).block();
                level.schedule_block_tick(pos, block, RESTART_DELAY);
            }
        }
    } else if !signal
        && !toggled_too_frequently(level, pos, false)
        && crate::block::hook_events::redstone(level, pos, state, 0, 15) == 15
    {
        level.set_block_and_update(pos, state.set_flag("lit", true));
    }
}

/// `isToggledTooFrequently`.
fn toggled_too_frequently(level: &mut Level, pos: BlockPos, add: bool) -> bool {
    let now = level.game_time();
    let toggles = level.torch_toggles.entry(pos).or_default();
    expire(toggles, now);
    if add {
        toggles.push_back(now);
    }
    let too_often = toggles.len() >= MAX_RECENT_TOGGLES;
    let empty = toggles.is_empty();
    if empty {
        level.torch_toggles.remove(&pos);
    }
    too_often
}

#[cfg(test)]
mod tests {
    use super::{MAX_RECENT_TOGGLES, RECENT_TOGGLE_TIMER, sweep, toggled_too_frequently};
    use crate::level::Level;
    use crate::level::tests::flat_level;
    use soulshale_base::BlockPos;

    /// The flat list the level kept before the per-position map: every torch tick drained the
    /// expired prefix of the whole level and every `isToggledTooFrequently` scanned the whole
    /// list for its own position. It is the reference the map has to answer exactly like.
    struct Flat {
        toggles: Vec<(BlockPos, i64)>,
    }

    impl Flat {
        fn tick(&mut self, now: i64) {
            let expired = self
                .toggles
                .iter()
                .take_while(|(_, when)| now - when > RECENT_TOGGLE_TIMER)
                .count();
            self.toggles.drain(..expired);
        }

        fn toggled_too_frequently(&mut self, pos: BlockPos, now: i64, add: bool) -> bool {
            if add {
                self.toggles.push((pos, now));
            }
            self.toggles
                .iter()
                .filter(|(p, _)| *p == pos)
                .take(MAX_RECENT_TOGGLES)
                .count()
                >= MAX_RECENT_TOGGLES
        }
    }

    /// A small generator of its own: the sequence has to be the same on every run.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self, bound: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 33) % bound as u64) as usize
        }
    }

    /// The per-position map answers `isToggledTooFrequently` exactly like the flat list did, for
    /// any mix of positions, game times and `add` flags: burning out is a game rule, so the
    /// index that replaced the scan may not change a single answer.
    #[test]
    fn the_position_map_answers_like_the_flat_list() {
        let mut level = flat_level();
        let mut flat = Flat {
            toggles: Vec::new(),
        };
        let mut rng = Lcg(0x5eed);
        let positions: Vec<BlockPos> = (0..6).map(|i| BlockPos::new(i * 4, -60, 0)).collect();
        let mut now = 0;
        let mut burnt_out = 0;
        for round in 0..4_000 {
            // Mostly small steps, so that the ages sweep through every value around the 60 tick
            // window, with a few long gaps that expire whole lists.
            let step = if round % 17 == 0 {
                rng.next(120)
            } else {
                rng.next(4)
            };
            now += i64::try_from(step).unwrap_or(0);
            level.set_game_time(now);
            flat.tick(now);
            for _ in 0..rng.next(4) {
                let pos = positions[rng.next(positions.len())];
                let add = rng.next(4) != 0;
                let expected = flat.toggled_too_frequently(pos, now, add);
                let actual = toggled_too_frequently(&mut level, pos, add);
                assert_eq!(actual, expected, "round {round}, {pos:?}, add {add}, t {now}");
                burnt_out += usize::from(actual);
            }
        }
        // The sequence has to reach both answers, or it proves nothing.
        assert!(burnt_out > 0, "some torches burnt out");
        assert!(burnt_out < 4_000, "not every call burnt out");
    }

    /// A toggle is inside the window up to and including 60 ticks of age, and outside it at 61.
    #[test]
    fn a_toggle_is_inside_the_window_up_to_sixty_ticks() {
        let mut level = flat_level();
        let edge = BlockPos::new(0, -60, 0);
        let past = BlockPos::new(8, -60, 0);
        level.set_game_time(0);
        for _ in 0..7 {
            assert!(!toggled_too_frequently(&mut level, edge, true));
            assert!(!toggled_too_frequently(&mut level, past, true));
        }
        // 60 ticks old: the seven toggles still count and the eighth burns the torch out.
        level.set_game_time(60);
        assert!(toggled_too_frequently(&mut level, edge, true));
        // 61 ticks old: they are gone and one toggle is far from burning out.
        level.set_game_time(61);
        assert!(!toggled_too_frequently(&mut level, past, true));
    }

    /// The sweep drops the positions that stopped toggling and keeps the ones still inside the
    /// window, without changing what a later `isToggledTooFrequently` answers.
    #[test]
    fn the_sweep_drops_the_positions_that_stopped_toggling() {
        let mut level = flat_level();
        let quiet = BlockPos::new(0, -60, 0);
        let busy = BlockPos::new(8, -60, 0);
        level.set_game_time(100);
        for _ in 0..3 {
            assert!(!toggled_too_frequently(&mut level, quiet, true));
        }
        level.set_game_time(150);
        assert!(!toggled_too_frequently(&mut level, busy, true));
        // 61 ticks after the last toggle of `quiet`: its list expired, `busy` is 11 ticks old.
        level.set_game_time(161);
        sweep(&mut level, 161);
        assert_eq!(level.torch_toggles.len(), 1, "{:?}", level.torch_toggles);
        assert_eq!(level.torch_toggles[&busy].len(), 1);
        // `quiet` starts over: seven toggles still do not burn it out.
        for _ in 0..7 {
            assert!(!toggled_too_frequently(&mut level, quiet, true));
        }
        assert_eq!(level.torch_toggles[&quiet].len(), 7);
        // `busy` kept the toggle the sweep left it: six more reach eight and burn it out.
        for _ in 0..6 {
            assert!(!toggled_too_frequently(&mut level, busy, true));
        }
        assert!(toggled_too_frequently(&mut level, busy, true));
    }

    /// A torch that turns off 8 times within 60 ticks stays off, and the torch next to it that
    /// toggled less often keeps working: the positions do not share a counter.
    #[test]
    fn a_burnt_out_torch_does_not_burn_out_its_neighbour() {
        use crate::level::tests::tick;
        use crate::level::update;
        use soulshale_data::block::ids;
        use soulshale_worldgen::behaviour::{PosExt, StateExt};

        let mut level = flat_level();
        let y = -60;
        let noisy = BlockPos::new(4, y, 0);
        let calm = BlockPos::new(12, y, 0);
        for support in [noisy, calm] {
            assert!(level.set_block(support, ids::STONE.default_state(), update::ALL));
            assert!(level.set_block(
                support.above(),
                ids::REDSTONE_TORCH.default_state(),
                update::ALL
            ));
        }
        // One turn-off and one turn-on every six ticks.
        let drive = |level: &mut Level, support: BlockPos| {
            for state in [ids::REDSTONE_BLOCK.default_state(), ids::STONE.default_state()] {
                assert!(level.set_block(support, state, update::ALL));
                for _ in 0..3 {
                    tick(level);
                }
            }
        };
        for _ in 0..9 {
            drive(&mut level, noisy);
        }
        for _ in 0..3 {
            drive(&mut level, calm);
        }
        // The noisy torch burnt out: its support is plain stone again and it stays off for the
        // 160 ticks of `RESTART_DELAY`.
        for _ in 0..40 {
            tick(&mut level);
        }
        assert!(
            !level.block(noisy.above()).flag("lit"),
            "8 toggles in 60 ticks burn the torch out, {:?}",
            level.torch_toggles
        );
        assert!(
            level.block(calm.above()).flag("lit"),
            "the neighbour toggled 3 times and is still lit"
        );
    }
}
