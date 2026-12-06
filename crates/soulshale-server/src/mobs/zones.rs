//! Tiled entity rounds (`performance.region-threading.entities`, tile mode stage 3): before
//! the serial walk of the entity phase, the mobs well inside a tile tick in parallel, one job
//! per tile on the compute pool.
//!
//! Each job owns its tile's entities ([`Entities::split_zones`]) and its own copy of the tick's
//! state: a [`MobContext`], a random, the survival effects, the seed streams and the activation
//! budget. Entities of other tiles are invisible to it; the players and the cells of no tile
//! are readable. A mob ticks in its tile only if the island predicate ([`eligible`]) holds:
//! a kind whose tick acts within its surroundings, not linked to other entities through
//! world-wide state, and far enough from the tile's edge that what it sees and touches lies in
//! the tile. At the barrier the tiles go back into the world tile by tile, the queued world
//! changes are applied, and the serial walk ticks everything the tiles did not, in Vanilla's
//! order. The result does not depend on the number of threads.

use std::sync::Mutex;

use soulshale_base::BlockPos;
use soulshale_base::hash::{FxHashMap, FxHashSet};
use soulshale_base::random::{LegacyRandom, RandomSource};
use soulshale_game::entities::Entities;
use soulshale_game::level::Level;
use soulshale_game::mob::activation::{self, Decision, Group};
use soulshale_game::mob::{self, Kind, MobContext, ZoneSeeds};
use soulshale_game::portal;
use soulshale_game::survival::Effect;
use soulshale_game::survival::player::Env;
use soulshale_world::entity::{CELL_SHIFT, EntityId, ZONE_MARGIN};

use super::WorldMobs;
use super::entity_phase::PhaseRun;
use crate::global::Global;
use crate::survival::{WorldBlocks, raining_at};

/// The tile rule of the entity phase, while `performance.region-threading` and its `entities`
/// key are on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ZoneRules {
    /// Edge of a tile in chunks.
    pub(crate) tile_size: i32,
}

/// What the tiled rounds keep from tick to tick.
#[derive(Debug, Default)]
pub(crate) struct Zones {
    /// The entities this tick's round ticked: the serial walk skips them.
    pub(super) ticked: FxHashSet<EntityId>,
    /// Writes the zones wanted outside themselves since the world started (each one a mob
    /// that should not have been in a zone: the island predicate misses a case).
    pub(crate) escapes: u64,
    /// Tiled rounds run since the world started.
    pub(crate) rounds: u64,
    /// Entity ticks the tiles ran since the world started.
    pub(crate) ticks: u64,
    linked: FxHashSet<EntityId>,
    /// The zones' path finders, kept from round to round.
    finders: Vec<mob::path::PathFinder>,
}

impl Zones {
    /// Whether this tick's round ticked `id` (the serial walk skips it).
    #[inline]
    pub(super) fn skips(&self, id: EntityId) -> bool {
        !self.ticked.is_empty() && self.ticked.contains(&id)
    }
}

/// Blocks a zone's mob keeps from its tile's edge: more than the range it sees and touches
/// other entities in, plus what it moves in a tick.
const MARGIN: i32 = 40;

/// Entities a tile needs for a job of its own; smaller ones stay in the serial walk.
const MIN_ENTITIES: usize = 16;

/// Most zones of a round: tiles beyond are grouped into them. Each zone copies the world's
/// slot table, so their number bounds that cost; it bounds the threads a round can use too.
/// Fixed, so that the zones (and with them the random streams) do not depend on the threads.
const MAX_ZONES: usize = 16;

/// A cell's or a tile's coordinates.
type Cell = (i32, i32);

/// One zone's job.
struct Job {
    /// The zone's tiles, sorted.
    tiles: Vec<Cell>,
    /// Its entities in the world's tick order.
    walk: Vec<EntityId>,
    ents: Entities,
    cx: MobContext,
    random: LegacyRandom,
    effects: Vec<Effect>,
    seeds: Option<ZoneSeeds>,
    budget: [u16; Group::COUNT],
    ticked: Vec<EntityId>,
}

/// What all jobs read.
struct Shared<'a> {
    level: &'a Level,
    run: &'a PhaseRun<'a>,
    global: &'a Global,
    activation: &'a activation::Activation,
    linked: &'a FxHashSet<EntityId>,
    /// The world's entities (their slot table: each job copies it into its zone's).
    world: &'a Entities,
    /// Edge of a tile in blocks.
    tile_blocks: i32,
}

impl WorldMobs {
    /// Runs the tiled round of the entity phase if the rule is on and the world can use it;
    /// [`Zones::ticked`] names what it ticked.
    pub(super) fn tick_zones(
        &mut self,
        level: &mut Level,
        run: &mut PhaseRun<'_>,
        ents: &mut Entities,
        rules: Option<ZoneRules>,
    ) {
        self.zones.ticked.clear();
        let Some(rules) = rules else {
            return;
        };
        let Some(threads) = run
            .survival
            .compute
            .as_ref()
            .map(crate::compute::Compute::phase_threads)
        else {
            return;
        };
        if threads <= 1 || !ents.is_partitioned() || !run.global.plugins.region_safe() {
            return;
        }
        let tiles = zones_of(tiles_of(ents, rules.tile_size));
        if tiles.len() < 2 {
            return;
        }
        let mut linked = std::mem::take(&mut self.zones.linked);
        linked.clear();
        ents.linked_entities(&mut linked);
        let cells: Vec<Vec<Cell>> = tiles.iter().map(|(_, c)| c.clone()).collect();
        let mut zones = ents.split_zones(&cells);
        let walks: Vec<Vec<EntityId>> =
            zones.iter_mut().map(|z| z.store.take_zone_walk()).collect();
        let owner: FxHashMap<EntityId, usize> = walks
            .iter()
            .enumerate()
            .flat_map(|(i, w)| w.iter().map(move |&id| (id, i)))
            .collect();
        let n = zones.len();
        let cxs = self
            .cx
            .split_zones(n, |id| owner.get(&id).copied(), &mut self.zones.finders);
        let seeds = mob::zone_seeds(n);
        let mut level_random = level.lend_random();
        let budget = self.activation.budget();
        let jobs: Vec<Mutex<Job>> = zones
            .into_iter()
            .zip(cxs)
            .zip(seeds)
            .zip(walks)
            .zip(&tiles)
            .map(|((((ents, cx), seeds), walk), (zone_tiles, _))| {
                Mutex::new(Job {
                    tiles: zone_tiles.clone(),
                    walk,
                    ents,
                    cx,
                    random: LegacyRandom::new(level_random.next_long()),
                    effects: Vec::new(),
                    seeds: Some(seeds),
                    budget,
                    ticked: Vec::new(),
                })
            })
            .collect();
        level.restore_random(level_random);
        {
            let shared = Shared {
                level,
                run,
                global: run.global,
                activation: &self.activation,
                linked: &linked,
                world: ents,
                tile_blocks: rules.tile_size * 16,
            };
            let job = |i: usize| {
                if let Some(slot) = jobs.get(i) {
                    let mut job = slot
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    tick_zone(&mut job, &shared);
                }
            };
            if let Some(compute) = &run.survival.compute {
                compute.for_each(n, &job);
            }
        }
        let mut back = Vec::with_capacity(n);
        for slot in jobs {
            let job = slot
                .into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            self.zones.ticks += job.ticked.len() as u64;
            self.zones.ticked.extend(job.ticked);
            self.cx.absorb(job.cx, &mut self.zones.finders);
            run.survival.effects.extend(job.effects);
            back.push(job.ents);
        }
        let escapes = ents.join_zones(back);
        self.zones.escapes += u64::from(escapes);
        self.zones.rounds += 1;
        self.zones.linked = linked;
        // The tiles' block changes and sounds, tile by tile.
        if !self.cx.actions.is_empty() || !self.cx.dragon_events.is_empty() {
            std::mem::swap(&mut level.entities, ents);
            self.apply_actions(level, run.survival, run.global, run.dimension);
            std::mem::swap(&mut level.entities, ents);
        }
    }
}

/// The tiles with enough entities and their cells, in tile order.
fn tiles_of(ents: &Entities, tile_size: i32) -> Vec<(Cell, Vec<Cell>, usize)> {
    let cells_per_tile = (tile_size >> CELL_SHIFT).max(1);
    // Per tile: its cells and their entities.
    let mut tiles: FxHashMap<Cell, (Vec<Cell>, usize)> = FxHashMap::default();
    for (cell, part) in ents.store.cells() {
        let rows = part.columns().len();
        if rows == 0 {
            continue;
        }
        let tile = (
            cell.0.div_euclid(cells_per_tile),
            cell.1.div_euclid(cells_per_tile),
        );
        let entry = tiles.entry(tile).or_default();
        entry.0.push(cell);
        entry.1 += rows;
    }
    let mut tiles: Vec<_> = tiles
        .into_iter()
        .filter(|(_, (_, rows))| *rows >= MIN_ENTITIES)
        .map(|(tile, (mut cells, rows))| {
            cells.sort_unstable();
            (tile, cells, rows)
        })
        .collect();
    tiles.sort_unstable_by_key(|(tile, _, _)| *tile);
    tiles
}

/// The zones of a round: each tile its own, or with more than [`MAX_ZONES`] tiles, the tiles
/// grouped into that many by their entities (the busiest first, each into the lightest zone).
/// Per zone its tiles and their cells, sorted.
fn zones_of(mut tiles: Vec<(Cell, Vec<Cell>, usize)>) -> Vec<(Vec<Cell>, Vec<Cell>)> {
    if tiles.len() <= MAX_ZONES {
        return tiles
            .into_iter()
            .map(|(tile, cells, _)| (vec![tile], cells))
            .collect();
    }
    tiles.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    let mut zones: Vec<(Vec<Cell>, Vec<Cell>, usize)> =
        vec![(Vec::new(), Vec::new(), 0); MAX_ZONES];
    for (tile, cells, rows) in tiles {
        let Some(zone) = zones.iter_mut().min_by_key(|z| z.2) else {
            break;
        };
        zone.0.push(tile);
        zone.1.extend(cells);
        zone.2 += rows;
    }
    zones
        .into_iter()
        .map(|(mut tiles, mut cells, _)| {
            tiles.sort_unstable();
            cells.sort_unstable();
            (tiles, cells)
        })
        .collect()
}

/// One tile's job: ticks the mobs of its walk that may tick in the tile, in the world's
/// order, with the tile's seed streams.
fn tick_zone(job: &mut Job, shared: &Shared<'_>) {
    job.ents.fill_zone_rows(shared.world);
    let saved = job.seeds.take().map(mob::swap_zone_seeds);
    let walk = std::mem::take(&mut job.walk);
    for &id in &walk {
        // Room for what the mob may spawn; the rest ticks serially.
        if job.ents.store.zone_room() < ZONE_MARGIN {
            break;
        }
        if !eligible(&job.ents, shared, &job.tiles, id) {
            continue;
        }
        tick_mob(job, shared, id);
        job.ticked.push(id);
    }
    if let Some(saved) = saved {
        job.seeds = Some(mob::swap_zone_seeds(saved));
    }
}

/// The island predicate: whether `id` may tick in tile `tile` (see the module docs).
fn eligible(ents: &Entities, shared: &Shared<'_>, tiles: &[Cell], id: EntityId) -> bool {
    let Some(e) = ents.store.get(id) else {
        return false;
    };
    if !Kind::of(e.kind()).is_some_and(zone_kind) || shared.linked.contains(&id) {
        return false;
    }
    if ents.mob(id).is_none_or(|m| m.removed) {
        return false;
    }
    let pos = e.pos();
    let (x, z) = (
        soulshale_base::math::floor(pos.x),
        soulshale_base::math::floor(pos.z),
    );
    let tile = (
        x.div_euclid(shared.tile_blocks),
        z.div_euclid(shared.tile_blocks),
    );
    // Inside one of the zone's tiles, far enough from its edges.
    let inside = |v: i32| {
        let v = v.rem_euclid(shared.tile_blocks);
        v >= MARGIN && shared.tile_blocks - v > MARGIN
    };
    tiles.binary_search(&tile).is_ok() && inside(x) && inside(z)
}

/// The kinds whose tick sees and touches only entities around them (no teleports, owners,
/// villages, raids, POI, boss state or far-reaching senses).
fn zone_kind(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Zombie
            | Kind::Skeleton
            | Kind::Creeper
            | Kind::Spider
            | Kind::Cow
            | Kind::Pig
            | Kind::Sheep
            | Kind::Chicken
            | Kind::Husk
            | Kind::Drowned
            | Kind::Stray
            | Kind::Bogged
            | Kind::Parched
            | Kind::CaveSpider
            | Kind::Slime
            | Kind::MagmaCube
            | Kind::Goat
            | Kind::Axolotl
            | Kind::Frog
            | Kind::Tadpole
            | Kind::Armadillo
            | Kind::Fox
            | Kind::Panda
            | Kind::PolarBear
            | Kind::Rabbit
            | Kind::Turtle
            | Kind::Mooshroom
            | Kind::Bat
            | Kind::Squid
            | Kind::GlowSquid
            | Kind::Dolphin
            | Kind::Cod
            | Kind::Salmon
            | Kind::Pufferfish
            | Kind::TropicalFish
    )
}

/// The mob branch of [`WorldMobs::tick_one`] in a tile: the world changes it queues apply at
/// the barrier.
fn tick_mob(job: &mut Job, shared: &Shared<'_>, id: EntityId) {
    let (level, run) = (shared.level, shared.run);
    let Job {
        ents,
        cx,
        random,
        effects,
        budget,
        ..
    } = job;
    let Some(mut entity) = ents.store.get_mut(id) else {
        return;
    };
    entity.set_old_pos();
    let pos = entity.as_ref().pos();
    if !level.is_block_ticking(BlockPos::containing(pos.x, pos.y, pos.z).chunk()) {
        return;
    }
    let mut think = false;
    cx.ai_throttled = false;
    if run.activation {
        match shared.activation.check_in(budget, ents, id) {
            Decision::Active => {}
            Decision::Throttled => cx.ai_throttled = true,
            Decision::Inactive => {
                if let Some(m) = ents.mob_mut(id) {
                    activation::age(m);
                }
                return;
            }
            Decision::Think => think = true,
        }
    }
    if !think && portal::tick_portal(level, ents, id, run.in_end, &mut cx.travel) {
        return;
    }
    {
        let global = shared.global;
        let survival = &*run.survival;
        let blocks = WorldBlocks(&level.chunks);
        let (weather, climate) = (&survival.weather, survival.climate());
        let chunks = &level.chunks;
        let raining = |pos| raining_at(chunks, climate.map(|c| &**c), weather, pos);
        let mut no_gateway = |_| false;
        let names = |name: &str, uuid| crate::scoreboard::display_name(global, name, uuid);
        let teams = |holder: &str| crate::scoreboard::entity_team(global, holder);
        let mut env = Env {
            types: &run.state.damage_types,
            facts: &run.state.block_facts,
            blocks: &blocks,
            rules: run.rules,
            difficulty: run.state.difficulty(),
            game_time: run.state.game_time(),
            min_y: survival.min_y,
            logical_height: survival.logical_height,
            dimension: run.dimension,
            raining_at: &raining,
            border: None,
            void_damage: survival.void_damage,
            enter_gateway: &mut no_gateway,
            random,
            out: effects,
            hooks: run.hooks,
            hook_world: soulshale_game::hooks::HookWorld::NONE,
            display_name: &names,
            entity_team: &teams,
            inside_ahead: &[],
            lend: None,
        };
        if think {
            mob::think(level, ents, &mut env, cx, id);
        } else {
            mob::tick(level, ents, &mut env, cx, id);
        }
    }
    cx.ai_throttled = false;
    if !think {
        portal::enter_portals(level, ents, id, &mut cx.gateways);
    }
    if ents.mob(id).is_some_and(|m| m.removed) {
        ents.despawn_removed_mob(id);
    }
    for d in std::mem::take(&mut cx.discarded) {
        ents.despawn(d);
    }
}
