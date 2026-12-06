//! The natural spawn round: chunk selection, mob picking and placement per category.

use super::super::MobData;
use super::super::fam::{GroupData, Relation, SpawnReason};
use super::super::kinds::Kind;
use super::super::nearby::{NearbyPlayers, RADIUS};
use super::{
    AroundMemo, Category, LocalCaps, NewMob, Placed, Potential, Round, SpawnEntry, SpawnFlags,
    SpawnInput, SpawnLimits, SpawnState, SpawnTable, Spawner, TickingMemo, TileRound, WorldRound,
    add_mob_looking, counts_for_caps, distance, finalize_in_group, natural_look, pick, spawn_cost,
    surface_y_of, valid_position_for_mob, valid_position_for_type,
};
use crate::level::Level;
use crate::level::tiles::{Phase, Phases, TilePos, TileRun, sort_chunks, tile_seed};
use distance::right_distance;
use soulshale_base::hash::FxHashMap;
use soulshale_base::random::{LegacyRandom, RandomSource};
use soulshale_base::{BlockPos, ChunkPos, Vec3};
use soulshale_chunk::{HeightmapKind, ProtoChunk};
use soulshale_data::block::{BlockState, flags, ids};
use std::sync::Arc;

/// `ServerChunkCache.tickChunks`' spawning chunks: counts, caps, and per shuffled chunk near
/// players the thunder (`tickThunder`) and one attempt per category.
pub fn tick(
    level: &mut Level,
    table: &SpawnTable,
    spawner: &mut Spawner,
    input: &SpawnInput<'_>,
    phases: &Phases<'_>,
) {
    if input.players.is_empty() {
        return;
    }
    spawner.nearby.update(input.players);
    update_reach(spawner, table, input);
    tick_world(level, table, spawner, input, phases);
}

/// The players of the tick for `performance.spawning.skip-out-of-reach`.
fn update_reach(spawner: &mut Spawner, table: &SpawnTable, input: &SpawnInput<'_>) {
    let players = spawner.nearby.players().map(|(_, pos, _)| pos);
    let limits = &input.limits;
    spawner
        .reach
        .update(limits.skip_out_of_reach, players, table, |c| {
            limits.despawn_distance(c)
        });
}

/// [`tick`] after the players were taken over: the round on the world itself.
fn tick_world(
    level: &mut Level,
    table: &SpawnTable,
    spawner: &mut Spawner,
    input: &SpawnInput<'_>,
    phases: &Phases<'_>,
) {
    spawner.close.clear();
    if !input.thunder.spawn_mobs || !input.due.contains(&true) {
        // No categories: only the shuffled chunks and their thunder.
        collect_spawning_chunks(level, spawner, phases, &input.limits);
        let chunks = std::mem::take(&mut spawner.chunks);
        for &chunk in &chunks {
            tick_spawning_chunk(level, chunk, input);
        }
        spawner.chunks = chunks;
        return;
    }
    let mut state = create_state(level, table, spawner, input);
    let categories = spawn_categories(&state, input);
    collect_spawning_chunks(level, spawner, phases, &input.limits);
    let chunks = std::mem::take(&mut spawner.chunks);
    let out_of_reach = std::mem::take(&mut spawner.out_of_reach);
    let flags = &spawner.flags;
    // The categories that may try at all: with every one out of reach, a chunk only ticks.
    let tried = categories.iter().fold(0u8, |m, c| m | 1 << c.index());
    let mut round = WorldRound {
        level,
        structures: &mut spawner.structures,
        potential: &mut spawner.potential,
        close: &mut spawner.close,
        state: &mut state,
        spawns: 0,
    };
    let mut wants = [false; 7];
    for (i, &chunk) in chunks.iter().enumerate() {
        // The chunks ahead start loading into the cache while this one spawns.
        for (ahead, stage) in [(3, 0), (2, 3)] {
            if let Some(&next) = chunks.get(i + ahead) {
                round.level.chunks.prefetch(next, stage);
            }
        }
        tick_spawning_chunk(round.level, chunk, input);
        let unreachable = out_of_reach.get(i).copied().unwrap_or(0);
        let skipped = |c: Category| unreachable & 1 << c.index() != 0;
        if tried & !unreachable == 0
            || !flags
                .get(chunk)
                .unwrap_or_else(|| can_spawn_entities_in_chunk(round.level, chunk))
        {
            continue;
        }
        let mut here = round.level.chunks.chunk(chunk).cloned();
        // `canSpawnForCategoryLocal` of every category: the local caps only change when a mob
        // is added, so the answers hold until then.
        let mut attempts = 0;
        for (want, &c) in wants.iter_mut().zip(&categories) {
            *want = !skipped(c) && round.can_spawn_local(c, &spawner.nearby, chunk);
            attempts += usize::from(*want);
        }
        if let Some(c) = &here {
            prefetch_starts(round.level, c, chunk, attempts);
        }
        let spawns = round.spawns;
        for (&want, &c) in wants.iter().zip(&categories) {
            let want = if round.spawns == spawns || skipped(c) {
                want
            } else {
                round.can_spawn_local(c, &spawner.nearby, chunk)
            };
            if want {
                spawn_category_for_chunk(
                    &mut round,
                    table,
                    &spawner.nearby,
                    flags,
                    input,
                    c,
                    chunk,
                    &mut here,
                );
            }
        }
    }
    spawner.chunks = chunks;
    spawner.out_of_reach = out_of_reach;
}

/// `tickSpawningChunk`: inhabited time, and the thunder of entity ticking chunks (which only
/// draws while it thunders).
fn tick_spawning_chunk(level: &mut Level, chunk: ChunkPos, input: &SpawnInput<'_>) {
    level.chunks.increment_inhabited_time(chunk);
    if level.is_thundering() && level.is_raining() && level.chunks.in_entity_ticking_range(chunk) {
        crate::lightning::tick_thunder(level, chunk, input.thunder);
    }
}

/// Prefetch hint for the start blocks of a chunk's next `attempts` spawn attempts
/// (`getRandomPosWithin`), on a copy of the level's random and as if each attempt ended at its
/// start block, as most do: first their sections, then the blocks. Only reads.
fn prefetch_starts(level: &Level, chunk: &ProtoChunk, pos: ChunkPos, attempts: usize) {
    let mut random = level.random_ref().clone();
    let min_y = level.min_y();
    let mut starts = [(0u32, 0i32, 0u32); 7];
    let mut n = 0;
    for _ in 0..attempts.min(starts.len()) {
        let x = random.next_int_bounded(16);
        let z = random.next_int_bounded(16);
        let top = surface_y_of(
            level,
            Some(chunk),
            HeightmapKind::WorldSurface,
            pos.x * 16 + x,
            pos.z * 16 + z,
        );
        let y = random.next_int_between_inclusive(min_y, top);
        let Ok(index) = usize::try_from((y >> 4) - chunk.chunk.min_section()) else {
            continue;
        };
        if y < min_y + 1 || chunk.chunk.section_all_conductors(index) {
            continue;
        }
        chunk.chunk.prefetch_section(index);
        {
            starts[n] = (x as u32, y, z as u32);
        }
        n += 1;
    }
    for &(x, y, z) in &starts[..n] {
        chunk.chunk.prefetch_block(x, y, z);
    }
}

/// `NaturalSpawner.createState`: the non-persistent mobs per category, globally and per
/// player, and the charges of the mobs with a spawn cost.
fn create_state(
    level: &mut Level,
    table: &SpawnTable,
    spawner: &mut Spawner,
    input: &SpawnInput<'_>,
) -> SpawnState {
    let mut state = SpawnState {
        // `getNaturalSpawnChunkCount` ([`NearbyPlayers::spawn_chunk_count`]).
        spawnable_chunks: spawner.nearby.spawn_chunk_count(level),
        counts: [0; 7],
        local: LocalCaps::default(),
    };
    spawner.potential.charges.clear();
    spawner.mob_chunks.clear();
    // `createState`: the non-persistent mobs per category, globally and per player, and the
    // charges of the mobs with a spawn cost.
    for (id, m) in level.entities.all_mobs() {
        if !counts_for_caps(level, id, m) {
            continue;
        }
        let Some(e) = level.entities.store.get(id) else {
            continue;
        };
        let Some(c) = Category::of(e.kind()) else {
            continue;
        };
        let pos = e.pos();
        let block = BlockPos::containing(pos.x, pos.y, pos.z);
        let chunk = block.chunk();
        if !level.chunks.is_loaded_full(chunk) {
            continue;
        }
        if let Some((charge, _)) = spawn_cost(level, table, e.kind(), block) {
            spawner.potential.add(block, charge);
        }
        state.counts[c.index()] += 1;
        spawner.mob_chunks.entry(chunk).or_insert([0; 7])[c.index()] += 1;
    }
    // The local counts: the sums do not depend on the order.
    state.local = LocalCaps::count(&spawner.nearby, &spawner.mob_chunks, input.limits.caps);
    state
}

/// The categories that spawn this tick (`getFilteredSpawningCategories`).
fn spawn_categories(state: &SpawnState, input: &SpawnInput<'_>) -> Vec<Category> {
    Category::ALL
        .into_iter()
        .filter(|c| {
            (input.spawn_enemies || c.is_friendly())
                && input.due[c.index()]
                && state.can_spawn_global(*c, &input.limits)
        })
        .collect()
}

/// The most chunks within [`RADIUS`] of one player.
const NEARBY_CHUNKS: usize = ((2 * RADIUS + 1) * (2 * RADIUS + 1)) as usize;

/// [`tick`] in tile region mode ([`crate::level::tiles`]): the spawning chunks are grouped by
/// tile; every tile shuffles its chunks and runs its spawn attempts in parallel on the level
/// as it is at the start of the round, with its own random; then the tiles' chunks tick
/// (inhabited time, thunder) and their mobs are added, tile by tile. Falls back to [`tick`]'s
/// order when the round does not apply (see [`TileRun`]).
pub fn tick_tiled(
    level: &mut Level,
    table: &SpawnTable,
    spawner: &mut Spawner,
    input: &SpawnInput<'_>,
    run: &TileRun<'_>,
    phases: &Phases<'_>,
) {
    if input.players.is_empty() {
        return;
    }
    spawner.nearby.update(input.players);
    update_reach(spawner, table, input);
    // Too few players for the chunks a tiled round needs: the world round, without
    // collecting the chunks around them first.
    if input.players.len().saturating_mul(NEARBY_CHUNKS) < run.min_chunks {
        spawner.tiles.clear();
        tick_world(level, table, spawner, input, phases);
        return;
    }
    let mut chunks = std::mem::take(&mut spawner.chunks);
    chunks.clear();
    chunks.extend(spawner.nearby.chunks());
    let chunks = chunks;
    if !run.applies(&chunks) {
        spawner.chunks = chunks;
        spawner.tiles.clear();
        tick_world(level, table, spawner, input, phases);
        return;
    }
    // Without categories only the chunks tick (their thunder).
    let (state, categories) = if input.thunder.spawn_mobs && input.due.contains(&true) {
        let state = create_state(level, table, spawner, input);
        let categories = spawn_categories(&state, input);
        (state, categories)
    } else {
        (SpawnState::default(), Vec::new())
    };
    let caps = (!categories.is_empty()).then_some(&state.local);
    let groups = split_headroom(level, &spawner.nearby, &run.group(&chunks), caps, phases);
    let mut jobs = Vec::with_capacity(groups.len());
    for (tile, chunks, left) in groups {
        let own = spawner.tiles.remove(&tile).unwrap_or_default();
        jobs.push((tile, (chunks, own, left)));
    }
    // Tiles that are no longer busy drop their caches.
    spawner.tiles.clear();
    let shared: &Level = level;
    let nearby = &spawner.nearby;
    let reach = &spawner.reach;
    let world_potential = &spawner.potential;
    let (seed, time) = (shared.seed(), shared.game_time());
    let caps = &state.local;
    let categories = &categories;
    let no_flags = SpawnFlags::default();
    let replies = run.map(
        Phase::Spawning,
        jobs,
        |tile, (mut spawning, mut own, left)| {
            let mut random = LegacyRandom::new(tile_seed(seed, time, tile, Phase::Spawning));
            // `collectSpawningChunks` of the tile, shuffled with its random.
            sort_chunks(&mut spawning);
            shuffle(&mut spawning, &mut random);
            own.close.clear();
            own.reach.prepare(reach, &spawning);
            let mut round = TileRound {
                level: shared,
                random,
                seeds: LegacyRandom::new(tile_seed(seed, time, tile, Phase::SpawnSeeds)),
                structures: &mut own.structures,
                close: &mut own.close,
                world_potential,
                potential: Potential::default(),
                caps,
                left,
                out: Vec::new(),
            };
            if !categories.is_empty() {
                for &chunk in &spawning {
                    if !can_spawn_entities_in_chunk(shared, chunk) {
                        continue;
                    }
                    let mut here = None;
                    let unreachable = if reach.on {
                        here = shared.chunks.chunk(chunk).cloned();
                        let despawn = |c| input.limits.despawn_distance(c);
                        own.reach.unreachable(
                            reach,
                            despawn,
                            chunk,
                            here.as_deref(),
                            shared.min_y(),
                        )
                    } else {
                        0
                    };
                    for &c in categories {
                        if unreachable & 1 << c.index() == 0
                            && round.can_spawn_local(c, nearby, chunk)
                        {
                            spawn_category_for_chunk(
                                &mut round, table, nearby, &no_flags, input, c, chunk, &mut here,
                            );
                        }
                    }
                }
            }
            let mobs = round.out;
            (own, spawning, mobs)
        },
    );
    for reply in replies {
        // The tile's changes: its spawning chunks and its new mobs. Its caches stay with it.
        let (own, spawning, mobs) = reply.changes;
        spawner.tiles.insert(reply.tile, own);
        for chunk in spawning {
            // `tickSpawningChunk`.
            level.chunks.increment_inhabited_time(chunk);
            if level.chunks.in_entity_ticking_range(chunk) {
                crate::lightning::tick_thunder(level, chunk, input.thunder);
            }
        }
        let mut added = Vec::with_capacity(mobs.len());
        for mut new in mobs {
            // A mount another mob of this tick took already is not taken twice.
            new.extra.retain(|e| match e.relation {
                Relation::Existing(vehicle) => {
                    level.entities.store.contains(vehicle)
                        && level.entities.passengers_of(vehicle).is_empty()
                }
                _ => true,
            });
            let id = add_mob_looking(
                level,
                new.mob,
                new.pos,
                (new.y_rot, new.look),
                new.extra,
                SpawnReason::Natural,
            );
            if let Some(Placed::Index(i)) = new.follows
                && let Some(&leader) = added.get(i)
            {
                super::super::fam::wildlife::fish::follow_from_spawn(
                    &mut level.entities,
                    id,
                    leader,
                );
            }
            added.push(id);
        }
    }
    spawner.chunks = chunks;
}

/// Per tile the close players with their number of the tile's spawning chunks.
type TileCount = (TilePos, Vec<ChunkPos>, Vec<(u32, u32)>);

/// A tile with its spawning chunks and its share of the players' headroom per slot.
type TileShare = (TilePos, Vec<ChunkPos>, FxHashMap<u32, [i32; 7]>);

/// The pre-pass of [`tick_tiled`]: keeps the tiles' spawning chunks (block ticking, a player
/// close enough for spawning), checked as a parallel phase, and with `caps` gives every tile
/// its share of each close player's room below the local cap per category, in proportion to
/// that player's spawning chunks in the tile ([`share`]). Each tile only sees its own spawns:
/// without the split every tile would fill the whole room.
fn split_headroom(
    level: &Level,
    nearby: &NearbyPlayers,
    tiles: &[(TilePos, Vec<ChunkPos>)],
    caps: Option<&LocalCaps>,
    phases: &Phases<'_>,
) -> Vec<TileShare> {
    let slots = if caps.is_some() {
        nearby.slot_count()
    } else {
        0
    };
    let counted: Vec<TileCount> = phases.map(tiles, 1, |part, out| {
        let mut here = vec![0u32; slots];
        for (tile, chunks) in part {
            let mut touched = Vec::new();
            let mut kept = Vec::with_capacity(chunks.len());
            for &c in chunks {
                if !level.is_block_ticking(c) {
                    continue;
                }
                let mut any = false;
                for &s in nearby.around(c) {
                    if nearby.is_close_for_spawning(s, c) {
                        any = true;
                        let Some(n) = here.get_mut(s as usize) else {
                            break;
                        };
                        if *n == 0 {
                            touched.push(s);
                        }
                        *n += 1;
                    }
                }
                if any {
                    kept.push(c);
                }
            }
            let counts = touched
                .into_iter()
                .map(|s| (s, std::mem::take(&mut here[s as usize])))
                .collect();
            out.push((*tile, kept, counts));
        }
    });
    let Some(caps) = caps else {
        return counted
            .into_iter()
            .map(|(tile, chunks, _)| (tile, chunks, FxHashMap::default()))
            .collect();
    };
    let mut total = vec![0u32; slots];
    for (_, _, counts) in &counted {
        for &(s, n) in counts {
            total[s as usize] += n;
        }
    }
    // The shares in tile order; `before` is a player's spawning chunks in earlier tiles.
    let time = level.game_time();
    let mut before = vec![0u32; slots];
    counted
        .into_iter()
        .map(|(tile, chunks, counts)| {
            let left = counts
                .into_iter()
                .map(|(s, n)| {
                    let (all, prior) = (total[s as usize], before[s as usize]);
                    before[s as usize] += n;
                    let count = &caps.counts[s as usize];
                    let left = std::array::from_fn(|c| {
                        let headroom = (caps.caps[c] - count[c]).max(0);
                        share(headroom, prior, n, all, time)
                    });
                    (s, left)
                })
                .collect();
            (tile, chunks, left)
        })
        .collect()
}

/// The mobs a share of the headroom is handed out in: `Mob.getMaxSpawnClusterSize` of most
/// mobs, the most one chunk's spawn attempt usually adds. A tile spawns while its share is
/// not used up, so its last pack overshoots it; whole lots keep the tiles that get a share
/// (and overshoot) few, like Vanilla's one last pack per player.
const LOT: i32 = 4;

/// The part of `headroom` for `n` of a player's `all` spawning chunks that follow `prior`
/// others. The headroom is handed out in [`LOT`]s, each part gets its proportional number of
/// lots rounded down or up, and the parts of all chunks add up to `headroom` exactly (the
/// last lot is short). Which parts round up turns with `time`, so a small headroom does not
/// always go to the same tile.
pub(super) fn share(headroom: i32, prior: u32, n: u32, all: u32, time: i64) -> i32 {
    if all == 0 || headroom <= 0 {
        return 0;
    }
    let h = i64::from(headroom);
    let (lots, all) = ((h + i64::from(LOT) - 1) / i64::from(LOT), i64::from(all));
    let offset = time.rem_euclid(all);
    let upto = |k: u32| ((lots * i64::from(k) + offset) / all * i64::from(LOT)).min(h);
    i32::try_from(upto(prior + n) - upto(prior)).unwrap_or(0)
}

/// `Util.shuffle`.
fn shuffle<T>(chunks: &mut [T], random: &mut LegacyRandom) {
    let n = chunks.len();
    for i in (1..n).rev() {
        let j = usize::try_from(random.next_int_bounded(i32::try_from(i + 1).unwrap_or(i32::MAX)))
            .unwrap_or(0);
        chunks.swap(i, j);
    }
}

/// `collectSpawningChunks`: ticking chunks with a player within 128 blocks, shuffled with the
/// level random (`Util.shuffle`). The checks of the chunks around the players run as a
/// parallel phase; their `canSpawnEntitiesInChunk` is kept for the tick ([`SpawnFlags`]), and
/// the categories out of every player's reach ([`reach`]) for each spawning chunk
/// (`Spawner::out_of_reach`, in the order of the chunks).
fn collect_spawning_chunks(
    level: &mut Level,
    spawner: &mut Spawner,
    phases: &Phases<'_>,
    limits: &SpawnLimits,
) {
    const TICKING: u16 = 1;
    const CAN_SPAWN: u16 = 2;
    const CLOSE: u16 = 4;
    spawner.chunks.clear();
    spawner.out_of_reach.clear();
    let mut candidates = std::mem::take(&mut spawner.candidates);
    candidates.clear();
    // The natural spawn counter of the server's player tickets gives Vanilla's order; a
    // level without them (tests) takes the chunks around the players, sorted.
    level.chunks.spawn_candidates(&mut candidates);
    let ordered = !candidates.is_empty();
    if !ordered {
        candidates.extend(spawner.nearby.chunks());
    }
    spawner.reach_memo.prepare(&spawner.reach, &candidates);
    let mut spawning = Vec::new();
    {
        let shared: &Level = level;
        let nearby = &spawner.nearby;
        let (reach, memo) = (&spawner.reach, &spawner.reach_memo);
        let flags = phases.map(&candidates, crate::level::tiles::PHASE_PART, |part, out| {
            out.extend(part.iter().map(|&c| {
                let ticking = shared.is_block_ticking(c);
                let can_spawn = can_spawn_entities_in_chunk(shared, c);
                let close = ticking && nearby.any_close_for_spawning(c);
                let out_of_reach = if close && can_spawn && reach.on {
                    let here = shared.chunks.chunk(c).map(|a| &**a);
                    memo.unreachable(
                        reach,
                        |k| limits.despawn_distance(k),
                        c,
                        here,
                        shared.min_y(),
                    )
                } else {
                    0
                };
                (if ticking { TICKING } else { 0 })
                    | (if can_spawn { CAN_SPAWN } else { 0 })
                    | (if close { CLOSE } else { 0 })
                    | u16::from(out_of_reach) << 8
            }));
        });
        spawner.flags.reset(&candidates);
        for (&c, f) in candidates.iter().zip(flags) {
            spawner.flags.set(c, f & CAN_SPAWN != 0);
            if f & CLOSE != 0 {
                spawning.push((c, (f >> 8) as u8));
            }
        }
    }
    spawner.candidates = candidates;
    if !ordered {
        spawning.sort_unstable_by_key(|(c, _)| (c.x, c.z));
    }
    shuffle(&mut spawning, level.random());
    let (chunks, out_of_reach) = (&mut spawner.chunks, &mut spawner.out_of_reach);
    for (c, mask) in spawning {
        chunks.push(c);
        out_of_reach.push(mask);
    }
}

/// `ServerLevel.canSpawnEntitiesInChunk`: the chunk's entities tick (`canPositionTick`, its
/// level is entity ticking) and it is inside the world border.
pub(super) fn can_spawn_entities_in_chunk(level: &Level, chunk: ChunkPos) -> bool {
    level.chunks.visibility(chunk) == soulshale_world::chunks::Visibility::Ticking
        && level.border.is_chunk_within_bounds(chunk)
}

/// The nether fortress enemies (`NetherFortressStructure.FORTRESS_ENEMIES`).
pub(super) fn fortress_enemies() -> &'static [SpawnEntry] {
    use soulshale_data::entity::ids as e;
    static LIST: std::sync::OnceLock<[SpawnEntry; 5]> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let entry = |type_id, weight, min, max| SpawnEntry {
            type_id,
            weight,
            min,
            max,
            constant: min == max,
        };
        [
            entry(e::BLAZE, 10, 2, 3),
            entry(e::ZOMBIFIED_PIGLIN, 5, 4, 4),
            entry(e::WITHER_SKELETON, 8, 5, 5),
            entry(e::SKELETON, 2, 5, 5),
            entry(e::MAGMA_CUBE, 3, 4, 4),
        ]
    })
}

/// `NaturalSpawner.mobsAt`: the fortress enemies on nether bricks in a fortress, a
/// structure's spawn override, else the biome's list.
pub(super) fn mobs_at<'t>(
    level: &Level,
    table: &'t SpawnTable,
    index: &mut super::super::structures::StructureIndex,
    category: Category,
    pos: BlockPos,
    near: Option<&ProtoChunk>,
) -> &'t [SpawnEntry] {
    let mut fortress = false;
    let mut overridden: Option<&'t [SpawnEntry]> = None;
    // Only structures that can change the list are looked up: the fortress (for monsters on
    // nether bricks) and those with an override for this category. The block below is only
    // read inside a fortress.
    let monster = category == Category::Monster;
    let below_bricks =
        || level.block(BlockPos::new(pos.x, pos.y - 1, pos.z)).block() == ids::NETHER_BRICKS;
    let overrides = |name: &str| {
        table
            .structures
            .get(name)
            .is_some_and(|o| o[category.index()].is_some())
    };
    let wanted = |name: &str| (monster && name == "minecraft:fortress") || overrides(name);
    if monster || table.any_override(category) {
        index.structures_at_of(level, pos, wanted, |name, in_piece, in_box| {
            if monster && in_box && name == "minecraft:fortress" && below_bricks() {
                fortress = true;
            }
            if overridden.is_none()
                && let Some(o) = table
                    .structures
                    .get(name)
                    .and_then(|o| o[category.index()].as_ref())
                && (if o.piece { in_piece } else { in_box })
            {
                overridden = Some(&o.spawns);
            }
        });
    }
    if fortress {
        return fortress_enemies();
    }
    if let Some(list) = overridden {
        return list;
    }
    table
        .biome(level.biome_near(pos, near))
        .map_or(&[], |b| &b.by_category[category.index()])
}

/// `Mob.getMaxSpawnClusterSize`.
pub fn max_spawn_cluster_size(kind: Kind) -> i32 {
    match kind {
        Kind::Wolf => 8,
        Kind::Horse
        | Kind::Donkey
        | Kind::Mule
        | Kind::SkeletonHorse
        | Kind::ZombieHorse
        | Kind::Llama
        | Kind::TraderLlama
        | Kind::Camel
        | Kind::CamelHusk => 6,
        Kind::Ghast | Kind::HappyGhast | Kind::Pillager => 1,
        Kind::Cod | Kind::Pufferfish | Kind::TropicalFish => 8,
        Kind::Salmon => 5,
        _ => 4,
    }
}

/// `spawnCategoryForChunk` and `spawnCategoryForPosition`. `here` keeps the chunk for the
/// next category of the same chunk (Vanilla reads its height and start block from the chunk
/// itself); it is dropped before a mob is added, so it never outlives a change of the level.
#[allow(clippy::too_many_arguments, reason = "Vanilla's method parameters")]
fn spawn_category_for_chunk<R: Round>(
    round: &mut R,
    table: &SpawnTable,
    nearby: &NearbyPlayers,
    flags: &SpawnFlags,
    input: &SpawnInput<'_>,
    category: Category,
    chunk: ChunkPos,
    here: &mut Option<Arc<ProtoChunk>>,
) {
    if here.is_none() {
        *here = round.level().chunks.chunk(chunk).cloned();
    }
    let x0 = chunk.x * 16 + round.random().next_int_bounded(16);
    let z0 = chunk.z * 16 + round.random().next_int_bounded(16);
    // `chunk.getHeight(WORLD_SURFACE) + 1`: the first free y above the column.
    let top = surface_y_of(
        round.level(),
        here.as_deref(),
        HeightmapKind::WorldSurface,
        x0,
        z0,
    );
    let min_y = round.level().min_y();
    let y = round.random().next_int_between_inclusive(min_y, top);
    if y < min_y + 1 {
        return;
    }
    let start = BlockPos::new(x0, y, z0);
    let in_chunk = here.as_deref().and_then(|c| {
        let index = usize::try_from((y >> 4) - c.chunk.min_section()).ok()?;
        (index < c.chunk.sections().len()).then_some((c, index))
    });
    let conductor = match in_chunk {
        // A section of conductors only answers without visiting it.
        Some((c, index)) if c.chunk.section_all_conductors(index) => true,
        Some((c, index)) => BlockState(c.chunk.sections()[index].block(
            (x0 & 15) as u32,
            (y & 15) as u32,
            (z0 & 15) as u32,
        ))
        .has(flags::REDSTONE_CONDUCTOR),
        None => round.level().block(start).has(flags::REDSTONE_CONDUCTOR),
    };
    if conductor {
        return;
    }
    // `canSpawnEntitiesInChunk` of the chunks the positions fall into, and the spawn list of
    // the first position (`getRandomSpawnMobAt` and `canSpawnMobAt` ask for the same one).
    let mut ticking = TickingMemo::default();
    let mut around = AroundMemo::default();
    let mut listed: Option<(BlockPos, &[SpawnEntry])> = None;
    let mut cluster = 0;
    #[cfg(test)]
    pack_probe::with(|s| s.chunk_calls += 1);
    #[cfg(test)]
    let mut position_probe = pack_probe::Position::new();
    for _pass in 0..3 {
        let (mut x, mut z) = (x0, z0);
        let mut current: Option<SpawnEntry> = None;
        let mut max = (round.random().next_float() * 4.0).ceil() as i32;
        #[cfg(test)]
        let mut probe = pack_probe::Pack::new(max, _pass == 0);
        let mut group_index = 0u32;
        let mut group = GroupData::None;
        let mut members: Vec<Placed> = Vec::new();
        let mut group_size = 0;
        let mut ll = 0;
        while ll < max {
            ll += 1;
            #[cfg(test)]
            pack_probe::with(|s| s.iterations += 1);
            x += round.random().next_int_bounded(6) - round.random().next_int_bounded(6);
            z += round.random().next_int_bounded(6) - round.random().next_int_bounded(6);
            let pos = BlockPos::new(x, y, z);
            let (xx, zz) = (f64::from(x) + 0.5, f64::from(z) + 0.5);
            let at = Vec3::new(xx, f64::from(y), zz);
            // `getNearestPlayer`: only compared with 24 (`isRightDistanceToPlayerAndSpawnPoint`
            // rejects closer positions) and the despawn distances up to 128.
            let nearest = nearby.nearest_distance_sqr_around(at, 576.0, around.get(nearby, pos));
            if !right_distance(
                round.level(),
                input,
                chunk,
                pos,
                nearest,
                flags,
                &mut ticking,
            ) {
                #[cfg(test)]
                pack_probe::with(|s| s.distance += 1);
                continue;
            }
            #[cfg(test)]
            pack_probe::with(|s| s.reached += 1);
            if current.is_none() {
                // `getRandomSpawnMobAt`: most water ambient spawns fail in some biomes.
                if category == Category::WaterAmbient
                    && table
                        .biome(round.level().biome(pos))
                        .is_some_and(|b| b.is("minecraft:reduced_water_ambient_spawns"))
                    && round.random().next_float() < 0.98
                {
                    #[cfg(test)]
                    pack_probe::with(|s| s.no_entry += 1);
                    break;
                }
                let list = {
                    let (level, structures) = round.level_structures();
                    mobs_at(level, table, structures, category, pos, here.as_deref())
                };
                listed = Some((pos, list));
                let Some(entry) = pick(list, round.random()) else {
                    #[cfg(test)]
                    pack_probe::with(|s| s.no_entry += 1);
                    break;
                };
                max = entry.sample_count(round.random());
                #[cfg(test)]
                {
                    probe.set_max(max);
                    probe.picked();
                    pack_probe::with(|s| s.picked += 1);
                }
                current = Some(entry);
            }
            let Some(entry) = current else {
                break;
            };
            let known = listed.filter(|l| l.0 == pos).map(|l| l.1);
            let valid = round.with_level_structures_random(|level, structures, random| {
                valid_position_for_type(
                    level, table, structures, input, category, entry, pos, nearest, known, random,
                )
            });
            if !valid {
                #[cfg(test)]
                pack_probe::with(|s| s.invalid_type += 1);
                continue;
            }
            // `SpawnState.canSpawn`: the spawn cost's energy budget.
            let cost = spawn_cost(round.level(), table, entry.type_id, pos);
            if let Some((charge, budget)) = cost
                && round.energy_change(pos, charge) > budget
            {
                #[cfg(test)]
                pack_probe::with(|s| s.energy += 1);
                continue;
            }
            // Paper's `PreCreatureSpawnEvent`.
            let pos_v = Vec3::new(xx, f64::from(y), zz);
            match crate::gameplay_events::pre_spawn_in(round.level(), entry.type_id, pos_v, None) {
                crate::gameplay_events::PreSpawn::Spawn => {}
                crate::gameplay_events::PreSpawn::Skip => {
                    #[cfg(test)]
                    pack_probe::with(|s| s.pre_spawn_skip += 1);
                    continue;
                }
                crate::gameplay_events::PreSpawn::Abort => {
                    #[cfg(test)]
                    pack_probe::with(|s| s.pre_spawn_abort += 1);
                    return;
                }
            }
            let Some(kind) = Kind::of(entry.type_id) else {
                // Types without behaviour yet do not spawn; the attempt ends like a failed
                // creation in Vanilla.
                #[cfg(test)]
                pack_probe::with(|s| s.no_kind += 1);
                return;
            };
            let seed = round.entity_seed();
            let mut mob = MobData::new(kind, seed);
            let y_rot = round.random().next_float() * 360.0;
            if !valid_position_for_mob(round.level(), input, &mob, pos_v, nearest) {
                // The rejected mob was created all the same: its entity id is taken.
                let _ = round.level().network_ids().next();
                #[cfg(test)]
                pack_probe::with(|s| s.invalid_position += 1);
                continue;
            }
            let follows = super::super::fam::wildlife::fish::school_leader(kind, group)
                .and_then(|l| members.get(usize::try_from(l).ok()?).copied());
            let extra = round.with_level_random(|level, random| {
                finalize_in_group(
                    level,
                    Some(table),
                    &input.env,
                    &mut mob,
                    pos,
                    input.difficulty,
                    group_index,
                    &mut group,
                    SpawnReason::Natural,
                    random,
                )
            });
            // `AbstractCubeMob.onSyncedDataUpdated(ID_SIZE)`: a cube whose spawn size changed
            // turns (and its body) to its head yaw, the constructor's.
            let resized = matches!(kind, Kind::Slime | Kind::MagmaCube | Kind::SulfurCube)
                && super::super::fam::undead::cubes::size(&mob) != 1;
            let y_rot = if resized {
                super::super::constructor_y_rot(seed)
            } else {
                y_rot
            };
            let look = if resized {
                (y_rot, y_rot)
            } else {
                natural_look(seed)
            };
            group_index += 1;
            cluster += 1;
            group_size += 1;
            #[cfg(test)]
            {
                probe.spawned();
                position_probe.spawned();
            }
            let group_reached = super::super::fam::is_max_group_size_reached(&mob, group_size);
            *here = None;
            // `afterSpawn`: the charge, the counts.
            let placed = round.spawned(
                nearby,
                chunk,
                category,
                NewMob {
                    mob,
                    pos: pos_v,
                    y_rot,
                    look,
                    extra,
                    block: pos,
                    charge: cost.map_or(0.0, |c| c.0),
                    follows,
                },
            );
            members.push(placed);
            if cluster >= max_spawn_cluster_size(kind) {
                #[cfg(test)]
                pack_probe::with(|s| s.cluster_capped += 1);
                return;
            }
            if group_reached {
                #[cfg(test)]
                pack_probe::with(|s| s.group_reached += 1);
                break;
            }
        }
    }
}

/// Test-only accounting of the natural spawner's packs: how many mobs one pack attempt put
/// into the world and what rejected the others. Upstream issue #8 asks whether the End's
/// enderman packs come out smaller than Vanilla's four; the nominal size is the `count` of the
/// spawn entry, so everything below four is a rejected placement. Nothing of this is compiled
/// into a release build.
#[cfg(test)]
pub mod pack_probe {
    use std::cell::RefCell;

    /// What the spawner did on this thread.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct PackStats {
        /// Pack attempts by the number of mobs they put into the world (0 = none).
        pub packs: [u64; 9],
        /// The same, for the first of a position's three passes only: the later passes start
        /// with `totalSpawned` above zero and are cut short by the cluster size.
        pub first_packs: [u64; 9],
        /// The same again, for the first passes that drew an entry at all — a whole group of
        /// the entry's `count`, which is what Binomial(4, 17/32) describes.
        pub first_picked: [u64; 9],
        /// `spawnCategoryForPosition` calls by the number of mobs all three passes put into
        /// the world together.
        pub positions: [u64; 9],
        /// Pack attempts by the `max` they ended with (the entry's `count` once one was picked).
        pub maxes: [u64; 9],
        /// `spawnCategoryForChunk` calls.
        pub chunk_calls: u64,
        /// Inner loop iterations (`for k in 0..max`).
        pub iterations: u64,
        /// Iterations that reached the spawn list (`isRightDistanceToPlayerAndSpawnPoint` passed).
        pub reached: u64,
        /// Pack attempts that picked an entry (`getRandomSpawnMobAt`).
        pub picked: u64,
        /// Rejected by `isRightDistanceToPlayerAndSpawnPoint`.
        pub distance: u64,
        /// The biome's spawn list was empty (or the water ambient roll failed).
        pub no_entry: u64,
        /// Rejected by `isValidSpawnPostitionForType`.
        pub invalid_type: u64,
        /// `isValidSpawnPostitionForType` calls, and what turned them down: the block under
        /// and around the position (`spawn_position_ok`), the spawn rules
        /// (`SpawnPlacements.checkSpawnRules`) and the box (`isUnobstructed`).
        pub type_calls: u64,
        pub type_position: u64,
        pub type_rules: u64,
        pub type_collision: u64,
        /// `Monster.isDarkEnoughToSpawn` calls and how many its `sky > nextInt(32)` roll
        /// turned down — the term upstream issue #8 asks about.
        pub light_rolls: u64,
        pub light_rejected: u64,
        /// Rejected by the spawn cost's energy budget.
        pub energy: u64,
        /// Paper's `PreCreatureSpawnEvent`: skipped.
        pub pre_spawn_skip: u64,
        /// Paper's `PreCreatureSpawnEvent`: aborted the whole attempt.
        pub pre_spawn_abort: u64,
        /// The type has no behaviour yet (`getMobForSpawn` returned null).
        pub no_kind: u64,
        /// Rejected by `isValidPositionForMob`.
        pub invalid_position: u64,
        /// The pack ended because `isMaxGroupSizeReached`.
        pub group_reached: u64,
        /// The attempt ended because the cluster size was reached.
        pub cluster_capped: u64,
    }

    thread_local! {
        static STATS: RefCell<PackStats> = RefCell::new(PackStats::default());
    }

    /// The counters of this thread.
    pub fn stats() -> PackStats {
        STATS.with(|s| *s.borrow())
    }

    /// Zeroes the counters of this thread.
    pub fn reset() {
        STATS.with(|s| *s.borrow_mut() = PackStats::default());
    }

    pub(in crate::mob::spawn) fn with(f: impl FnOnce(&mut PackStats)) {
        STATS.with(|s| f(&mut s.borrow_mut()));
    }

    /// One pack attempt (one of Vanilla's three `for` passes): counts what it spawned and
    /// records it when the attempt ends, however it ends (`break`, `return` or the loop).
    pub(super) struct Pack {
        spawned: u32,
        max: i32,
        first: bool,
        picked: bool,
    }

    impl Pack {
        pub(super) fn new(max: i32, first: bool) -> Pack {
            Pack {
                spawned: 0,
                max,
                first,
                picked: false,
            }
        }

        pub(super) fn spawned(&mut self) {
            self.spawned += 1;
        }

        pub(super) fn picked(&mut self) {
            self.picked = true;
        }

        pub(super) fn set_max(&mut self, max: i32) {
            self.max = max;
        }
    }

    impl Drop for Pack {
        fn drop(&mut self) {
            with(|s| {
                let at = (self.spawned as usize).min(8);
                s.packs[at] += 1;
                s.maxes[(self.max.max(0) as usize).min(8)] += 1;
                // The second and third pass start with `totalSpawned` above zero, so the
                // cluster size cuts them short: only the first pass is a whole group.
                if self.first {
                    s.first_packs[at] += 1;
                    // And only a pass that drew an entry is a group at all; the others were
                    // turned down by the distance test before anything was chosen.
                    if self.picked {
                        s.first_picked[at] += 1;
                    }
                }
            });
        }
    }

    /// One `spawnCategoryForPosition` call: its three passes share Vanilla's `totalSpawned`,
    /// so this is what a player sees as one spawn event at a place.
    pub(super) struct Position {
        spawned: u32,
    }

    impl Position {
        pub(super) fn new() -> Position {
            Position { spawned: 0 }
        }

        pub(super) fn spawned(&mut self) {
            self.spawned += 1;
        }
    }

    impl Drop for Position {
        fn drop(&mut self) {
            with(|s| s.positions[(self.spawned as usize).min(8)] += 1);
        }
    }
}

/// What one [`spawn_cost`] lookup costs with and without a spawn cost in the table. The
/// difference is the work `SpawnTable::any_cost` takes out of `create_state`'s per-mob scan
/// (audit A-1, `worklog/34`): a table without costs answers `None` for every type at every
/// position, so reading the rough biome of the position first was work for nothing.
/// `cargo test -p soulshale-game --lib -- --ignored spawn_cost_lookup --nocapture`.
#[cfg(test)]
mod cost_bench {
    use super::super::BiomeSpawns;
    use super::*;
    use crate::level::tests::flat_level;
    use soulshale_base::random::{LegacyRandom, RandomSource};
    use soulshale_data::entity::{EntityTypeId, ids as e};

    /// A one-biome table, with a spawn cost on a type the benchmark never asks about when
    /// `with_cost`: the lookup then reads the rough biome and scans the list and still
    /// answers `None`, which is the work the empty table no longer does.
    fn table(with_cost: bool) -> SpawnTable {
        let mut plains = BiomeSpawns {
            name: "minecraft:plains".into(),
            ..BiomeSpawns::default()
        };
        if with_cost {
            let enderman =
                EntityTypeId::by_name("minecraft:enderman").expect("the enderman entity type");
            plains.spawn_costs.push((enderman, 1.0, 1.0));
        }
        SpawnTable::new(vec![plains], FxHashMap::default())
    }

    #[test]
    #[ignore = "measurement: cargo test -p soulshale-game --lib -- --ignored spawn_cost_lookup --nocapture"]
    fn spawn_cost_lookup() {
        let level = flat_level();
        let empty = table(false);
        let priced = table(true);
        let mut random = LegacyRandom::new(1);
        let positions: Vec<BlockPos> = (0..4096)
            .map(|_| {
                BlockPos::new(
                    random.next_int_bounded(48) - 24,
                    -60,
                    random.next_int_bounded(48) - 24,
                )
            })
            .collect();
        const ROUNDS: usize = 200;
        const CALLS: usize = 1 << 16;
        let run = |t: &SpawnTable| {
            let start = std::time::Instant::now();
            let mut found = 0u64;
            for i in 0..CALLS {
                if spawn_cost(&level, t, e::ZOMBIE, positions[i & 4095]).is_some() {
                    found += 1;
                }
            }
            std::hint::black_box(found);
            start.elapsed().as_nanos() as f64 / CALLS as f64
        };
        // Warm both up, then alternate the order every round.
        run(&empty);
        run(&priced);
        let (mut empty_ns, mut priced_ns) = (Vec::new(), Vec::new());
        for round in 0..ROUNDS {
            if round % 2 == 0 {
                empty_ns.push(run(&empty));
                priced_ns.push(run(&priced));
            } else {
                priced_ns.push(run(&priced));
                empty_ns.push(run(&empty));
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let (a, b) = (mean(&empty_ns), mean(&priced_ns));
        println!("--- one spawn_cost lookup, {ROUNDS} ABBA rounds of {CALLS} calls ---");
        println!("table without a spawn cost: {a:.2} ns");
        println!("table with a spawn cost:    {b:.2} ns");
        println!("taken out of a lookup:      {:.2} ns ({:.1} %)", b - a, (b - a) * 100.0 / b);
        println!(
            "per tick at 200 mobs: {:.2} us, at 20 000 mobs: {:.1} us",
            (b - a) * 200.0 / 1000.0,
            (b - a) * 20_000.0 / 1000.0
        );
    }

    /// `SpawnTable::any_cost` must not change an answer: a table with no cost anywhere says
    /// `None` for every type at every position, and a table with a cost still finds it.
    #[test]
    fn a_table_without_costs_answers_none_everywhere() {
        let level = flat_level();
        let empty = table(false);
        let priced = table(true);
        let enderman =
            EntityTypeId::by_name("minecraft:enderman").expect("the enderman entity type");
        for pos in [
            BlockPos::new(0, -60, 0),
            BlockPos::new(8, -60, 8),
            BlockPos::new(-24, -60, 24),
            BlockPos::new(1000, 200, -1000),
        ] {
            assert_eq!(spawn_cost(&level, &empty, enderman, pos), None, "{pos:?}");
            assert_eq!(spawn_cost(&level, &empty, e::ZOMBIE, pos), None, "{pos:?}");
            assert_eq!(
                spawn_cost(&level, &priced, enderman, pos),
                Some((1.0, 1.0)),
                "{pos:?}"
            );
            assert_eq!(spawn_cost(&level, &priced, e::ZOMBIE, pos), None, "{pos:?}");
        }
    }

    /// What one `create_state` pass costs per mob — audit A-1's scan of every mob in the
    /// world, once per tick. Tells how much of it the spawn cost lookup was.
    /// `cargo test -p soulshale-game --lib -- --ignored create_state_cost --nocapture`.
    #[test]
    #[ignore = "measurement: cargo test -p soulshale-game --lib -- --ignored create_state_cost --nocapture"]
    fn create_state_cost() {
        use super::super::super::Environment;
        use super::super::add_mob_with;
        use crate::survival::rules::Difficulty;
        use soulshale_world::entity::EntityId;

        const MOBS: usize = 20_000;
        const ROUNDS: usize = 200;
        let mut level = flat_level();
        let kind = Kind::of(e::ZOMBIE).expect("the zombie kind");        for i in 0..MOBS {
            let pos = Vec3::new(
                f64::from((i % 80) as i32) - 40.0,
                -60.0,
                f64::from(((i / 80) % 80) as i32) - 40.0,
            );
            add_mob_with(
                &mut level,
                MobData::new(kind, i as i64),
                pos,
                0.0,
                Vec::new(),
                SpawnReason::Natural,
            );
        }
        let mut ids: soulshale_base::SlotMap<EntityId, ()> = soulshale_base::SlotMap::default();
        let players = [(ids.insert(()), Vec3::new(8.5, -60.0, 8.5))];
        let table = table(false);
        let mut spawner = Spawner::default();
        let input = SpawnInput {
            players: &players,
            spawn_point: None,
            spawn_enemies: true,
            difficulty: Difficulty::Normal,
            env: Environment::default(),
            limits: SpawnLimits::default(),
            thunder: crate::lightning::StrikeInput {
                spawn_mobs: true,
                clock_time: 0,
            },
            due: [true; 7],
        };
        let counted = level.entities.all_mobs().count();
        let mut best = f64::MAX;
        let mut total = 0.0;
        for _ in 0..ROUNDS {
            let start = std::time::Instant::now();
            std::hint::black_box(create_state(&mut level, &table, &mut spawner, &input));
            let ns = start.elapsed().as_nanos() as f64;
            best = best.min(ns);
            total += ns;
        }
        println!("--- create_state over {MOBS} mobs, {ROUNDS} passes ---");
        println!("mobs in the world: {counted}");
        println!(
            "per mob: {:.1} ns best, {:.1} ns mean",
            best / MOBS as f64,
            total / (ROUNDS * MOBS) as f64
        );
        println!(
            "per tick at {MOBS} mobs: {:.1} us best, {:.1} us mean",
            best / 1000.0,
            total / ROUNDS as f64 / 1000.0
        );
        assert_eq!(counted, MOBS, "the benchmark world lost mobs");
    }
}
