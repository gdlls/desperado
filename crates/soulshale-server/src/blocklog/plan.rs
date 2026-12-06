//! Rollbacks and restores: which state each block gets back, planned on the log's thread from
//! the entries, then set on the world's thread a few milliseconds per tick.
//!
//! A rollback undoes the selected entries of a block from the newest back: the block gets the
//! state before the oldest of them. A block whose newest entry is not selected (somebody else
//! changed it later) is left alone, so a rollback never undoes another player's work. A
//! restore sets the state after the newest selected entry under the same rule. Items taken
//! from or put into containers are put back or taken out again after the blocks.

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use soulshale_base::BlockPos;
use soulshale_data::block::BlockState;
use soulshale_game::item::ItemStack;
use soulshale_nbt::{Compound, Tag};
use soulshale_storage::blocklog::{Action, Entry, Filter, block_id};

use super::{BlockLog, Found, lock};
use crate::commands::CommandSource;
use crate::global::Global;
use crate::world::{ServerWorld, WorldId};

/// A block to set.
#[derive(Clone, Debug)]
pub(crate) struct Target {
    pub(crate) pos: BlockPos,
    pub(crate) state: BlockState,
    pub(crate) nbt: Option<Compound>,
}

/// Items to put into (> 0) or take from (< 0) a container.
#[derive(Clone, Debug)]
pub(crate) struct ItemTarget {
    pub(crate) pos: BlockPos,
    pub(crate) item: ItemStack,
    pub(crate) amount: i32,
}

/// A planned rollback or restore of one world.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub(crate) restore: bool,
    pub(crate) world: WorldId,
    pub(crate) blocks: Vec<Target>,
    pub(crate) items: Vec<ItemTarget>,
    /// The selected entries it undoes (or redoes).
    pub(crate) entries: usize,
    /// The blocks left alone because somebody else changed them later.
    pub(crate) kept: usize,
}

/// A block state of the log; a state whose properties changed since is read as its block's
/// default state. A moving piston (a move cut off by the time filter) becomes air.
fn parse_state(text: &str) -> Option<BlockState> {
    let state = soulshale_worldgen::template::parse_state_string(text)
        .or_else(|| soulshale_worldgen::template::parse_state_string(block_id(text)))?;
    Some(if block_id(text) == "minecraft:moving_piston" {
        BlockState::AIR
    } else {
        state
    })
}

fn parse_nbt(bytes: &[u8]) -> Option<Compound> {
    let mut input = bytes;
    let mut budget = soulshale_nbt::Budget::record(bytes.len());
    match soulshale_nbt::read::read_network(&mut input, &mut budget) {
        Ok(Some(Tag::Compound(c))) => Some(c),
        _ => None,
    }
}

fn pos_of(p: [i32; 3]) -> BlockPos {
    BlockPos::new(p[0], p[1], p[2])
}

/// Plans a rollback (or a restore) of the entries of `world` in `found` that pass `wanted`.
/// `found` holds every entry of the time and area of `wanted`, so that later changes of
/// others are seen.
pub(crate) fn plan(found: Found, wanted: &Filter, world: WorldId, restore: bool) -> Plan {
    let mut plan = Plan {
        restore,
        world,
        blocks: Vec::new(),
        items: Vec::new(),
        entries: 0,
        kept: 0,
    };
    let mut by_pos: std::collections::HashMap<[i32; 3], Vec<Entry>> =
        std::collections::HashMap::new();
    for (w, e) in found {
        if w != world {
            continue;
        }
        if e.action == Action::Container {
            if wanted.matches(&e)
                && let Some(item) = e.old_nbt.as_deref().and_then(parse_nbt)
            {
                let item = soulshale_game::item_nbt::stack_from_nbt(&item);
                if !item.is_empty() {
                    plan.entries += 1;
                    plan.items.push(ItemTarget {
                        pos: pos_of(e.pos),
                        item,
                        amount: if restore { e.amount } else { -e.amount },
                    });
                }
            }
            continue;
        }
        by_pos.entry(e.pos).or_default().push(e);
    }
    for (pos, mut list) in by_pos {
        // Stable: entries of the same millisecond keep the order they were written in.
        list.sort_by_key(|e| e.time_ms);
        let mut newest_first = list.iter().rev();
        let Some(newest) = newest_first.next() else {
            continue;
        };
        if !wanted.matches(newest) {
            plan.kept += 1;
            continue;
        }
        plan.entries += 1;
        let (text, nbt) = if restore {
            plan.entries += newest_first.take_while(|e| wanted.matches(e)).count();
            (&newest.new, newest.new_nbt.as_deref())
        } else {
            let mut oldest = newest;
            for e in newest_first {
                if !wanted.matches(e) {
                    break;
                }
                plan.entries += 1;
                oldest = e;
            }
            (&oldest.old, oldest.old_nbt.as_deref())
        };
        if let Some(state) = parse_state(text) {
            plan.blocks.push(Target {
                pos: pos_of(pos),
                state,
                nbt: nbt.and_then(parse_nbt),
            });
        }
    }
    // Chunk by chunk, bottom up: few chunk loads, supports before what they hold.
    plan.blocks
        .sort_by_key(|t| (t.pos.x >> 4, t.pos.z >> 4, t.pos.y));
    plan
}

/// A confirmed plan being applied.
pub(crate) struct Apply {
    plan: Plan,
    next_block: usize,
    next_item: usize,
    changed: usize,
    started: Instant,
    source: CommandSource,
}

impl std::fmt::Debug for Apply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Apply")
            .field("world", &self.plan.world)
            .field("next_block", &self.next_block)
            .finish_non_exhaustive()
    }
}

/// Queues a confirmed plan for its world.
pub(crate) fn start(log: &BlockLog, plan: Plan, source: CommandSource) {
    lock(&log.jobs).push(Apply {
        plan,
        next_block: 0,
        next_item: 0,
        changed: 0,
        started: Instant::now(),
        source,
    });
    log.jobs_waiting.store(true, Ordering::Relaxed);
}

/// Sets the next blocks of the world's rollback for `rollback-tick-millis`; tells the source
/// when it is done.
pub(crate) fn step(world: &mut ServerWorld, global: &Global, log: &BlockLog) {
    let job = {
        let mut jobs = lock(&log.jobs);
        let index = jobs.iter().position(|j| j.plan.world == world.id());
        let job = index.map(|i| jobs.remove(i));
        if jobs.is_empty() && job.is_none() {
            log.jobs_waiting.store(false, Ordering::Relaxed);
        }
        job
    };
    let Some(mut job) = job else {
        return;
    };
    let millis = u64::from(log.rollback_tick_millis.load(Ordering::Relaxed).max(1));
    let deadline = Instant::now() + Duration::from_millis(millis);
    let level = world.level_mut();
    while job.next_block < job.plan.blocks.len() {
        let t = &job.plan.blocks[job.next_block];
        job.next_block += 1;
        if level.apply_logged_state(t.pos, t.state, t.nbt.as_ref()) {
            job.changed += 1;
        }
        if job.next_block % 64 == 0 && Instant::now() >= deadline {
            break;
        }
    }
    if job.next_block >= job.plan.blocks.len() {
        while job.next_item < job.plan.items.len() {
            let t = &job.plan.items[job.next_item];
            job.next_item += 1;
            if level.apply_logged_items(t.pos, &t.item, t.amount) != 0 {
                job.changed += 1;
            }
        }
    }
    if job.next_block < job.plan.blocks.len() {
        lock(&log.jobs).push(job);
        return;
    }
    crate::commands::blocklog_cmd::applied(
        global,
        &job.source,
        job.plan.restore,
        job.changed,
        job.started.elapsed(),
    );
}
