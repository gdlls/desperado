//! The tick time of block entities, scheduled block and fluid ticks and block events by kind
//! and chunk, taken only while the server measures (`/soulshale lag`, `/soulshale profile`).
//!
//! The tick loops are generic over a [`Timer`]: without a measurement they run with
//! [`Untimed`], whose calls compile to nothing, so the loops cost the same as without timing.

use std::time::{Duration, Instant};

use soulshale_base::hash::FxHashMap;
use soulshale_base::{BlockPos, ChunkPos};

/// What a timed block cost belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockCost {
    /// A block entity's tick (hoppers, furnaces, spawners), by `minecraft:block_entity_type`
    /// id.
    BlockEntity(u16),
    /// A scheduled block tick (repeaters, observers, command blocks), by block id.
    BlockTick(u16),
    /// A scheduled fluid tick, by `minecraft:fluid` id.
    FluidTick(u16),
    /// A block event (pistons, note blocks, chests), by block id.
    BlockEvent(u16),
}

/// The measured block costs: time and count by kind and chunk.
#[derive(Debug, Default)]
pub struct BlockTimings {
    /// Time and count by kind and chunk.
    pub costs: FxHashMap<(BlockCost, ChunkPos), (Duration, u64)>,
}

/// Times the blocks of a tick loop.
pub(crate) trait Timer {
    /// What a start leaves for [`Timer::record`].
    type Mark: Copy;
    /// A timed block starts.
    fn start(&self) -> Self::Mark;
    /// The block at `pos` that started at `mark` ended; `cost` names it (only asked when timed).
    fn record(&mut self, pos: BlockPos, mark: Self::Mark, cost: impl FnOnce() -> BlockCost);
}

/// No measurement runs: nothing is timed.
pub(crate) struct Untimed;

impl Timer for Untimed {
    type Mark = ();

    #[inline]
    fn start(&self) {}

    #[inline]
    fn record(&mut self, _: BlockPos, (): (), _: impl FnOnce() -> BlockCost) {}
}

impl Timer for BlockTimings {
    type Mark = Instant;

    fn start(&self) -> Instant {
        Instant::now()
    }

    fn record(&mut self, pos: BlockPos, mark: Instant, cost: impl FnOnce() -> BlockCost) {
        let spent = mark.elapsed();
        let slot = self.costs.entry((cost(), pos.chunk())).or_default();
        slot.0 += spent;
        slot.1 += 1;
    }
}
