use super::*;
use crate::level::tests::flat_level;
use crate::level::tiles::Phases;
use crate::level::tiles::TileRun;
use crate::level::tiles::{Fork, inline_fork};
use soulshale_data::entity::ids as e;

/// A table whose first biome (the flat test world's plains) spawns zombies and spiders.
fn table() -> SpawnTable {
    let mut plains = BiomeSpawns {
        name: "minecraft:plains".into(),
        ..BiomeSpawns::default()
    };
    let entry = |type_id, weight, min, max| SpawnEntry {
        type_id,
        weight,
        min,
        max,
        constant: min == max,
    };
    plains.by_category[Category::Monster.index()] =
        vec![entry(e::ZOMBIE, 100, 4, 4), entry(e::SPIDER, 100, 4, 4)];
    plains.by_category[Category::Creature.index()] =
        vec![entry(e::COW, 8, 4, 4), entry(e::SHEEP, 12, 4, 4)];
    SpawnTable::new(vec![plains], FxHashMap::default())
}

/// Runs `ticks` spawn rounds with one player at the origin and returns every mob's type
/// and position in spawn order, and the next value of the level's random.
fn spawned(ticks: usize, run: Option<&TileRun<'_>>) -> (Vec<(EntityTypeId, [i64; 3])>, i32) {
    let mut level = flat_level();
    let mut ids: soulshale_base::SlotMap<EntityId, ()> = soulshale_base::SlotMap::default();
    let players = [(ids.insert(()), Vec3::new(8.5, -60.0, 8.5))];
    let table = table();
    let mut spawner = Spawner::default();
    let input = SpawnInput {
        players: &players,
        spawn_point: None,
        spawn_enemies: true,
        difficulty: Difficulty::Normal,
        // Night: dark enough for monsters under the open sky.
        env: Environment {
            sky_darken: 11,
            ..Environment::default()
        },
        limits: SpawnLimits::default(),
        thunder: crate::lightning::StrikeInput {
            spawn_mobs: true,
            clock_time: 0,
        },
        due: [true; 7],
    };
    crate::mob::set_entity_seed_stream(Some(7));
    for _ in 0..ticks {
        level.tick_time();
        match run {
            Some(run) => tick_tiled(
                &mut level,
                &table,
                &mut spawner,
                &input,
                run,
                &Phases::INLINE,
            ),
            None => tick(&mut level, &table, &mut spawner, &input, &Phases::INLINE),
        }
    }
    crate::mob::set_entity_seed_stream(None);
    let mobs = level
        .entities
        .all_mobs()
        .filter_map(|(id, _)| level.entities.store.get(id))
        .map(|entity| {
            let p = entity.pos();
            let fixed = |v: f64| (v * 16.0).round() as i64;
            (entity.kind(), [fixed(p.x), fixed(p.y), fixed(p.z)])
        })
        .collect();
    (mobs, level.random().next_int())
}

fn tiles<'a>(fork: &'a Fork<'a>) -> TileRun<'a> {
    // The test world ticks the chunks around the origin: tiles of 2 × 2 chunks.
    TileRun::new(2, 0, fork)
}

/// The round on the world itself draws from the level's random in Vanilla's order: the
/// spawns of a seeded world are those of the code without the tile region mode (the values
/// were taken from it; they change only when the spawn logic itself does).
#[test]
fn the_world_round_keeps_its_spawns() {
    let (mobs, next) = spawned(60, None);
    let digest = mobs.iter().fold(0u64, |h, (kind, p)| {
        let mut h = h.wrapping_mul(0x100_0000_01B3) ^ u64::from(kind.0);
        for v in p {
            let v = *v as u64;
            h = h.wrapping_mul(0x100_0000_01B3) ^ v;
        }
        h
    });
    assert_eq!((mobs.len(), digest, next), EXPECTED_WORLD_ROUND);
}

/// The number of mobs, the digest of their types and positions and the level random's
/// next value after 60 rounds.
/// (#217: `checkSpawnObstruction` tests entities that block building, pack members no
/// longer spawn inside each other; #257: the player ticket makes one more chunk ring block
/// ticking and a spawn candidate; #316: without data packs the variant registries are
/// empty, so farm animals draw no variant; #355: spawning only in entity ticking chunks,
/// starts up to the first free y, constant counts and spawn rules on the level random.)
const EXPECTED_WORLD_ROUND: (usize, u64, i32) = (82, 12_213_660_348_269_917_415, 412_310_588);

/// Packs wander up to 20 blocks from their start, across the 32-block tiles of this test:
/// the mobs land in several tiles, only in ticking chunks, and the tiles together respect
/// the mob cap up to one pack per tile.
#[test]
fn tiled_spawns_cross_tile_borders_and_stay_in_ticking_chunks() {
    let fork: &Fork<'_> = &inline_fork;
    let (mobs, _) = spawned(60, Some(&tiles(fork)));
    assert!(mobs.len() > 8, "{} mobs", mobs.len());
    let level = flat_level();
    let mut seen = std::collections::BTreeSet::new();
    for (_, p) in &mobs {
        let chunk = ChunkPos::new((p[0] >> 8) as i32, (p[2] >> 8) as i32);
        assert!(level.is_block_ticking(chunk), "mob in {chunk:?}");
        seen.insert(TilePos::of(chunk, 2));
    }
    assert!(seen.len() >= 3, "tiles {seen:?}");
    // The monster cap is 70; the tiles that spawn in the same tick can overshoot it by
    // their packs (a few of the tiles over the 9 × 9 block-ticking chunks of view 3).
    assert!(mobs.len() <= 70 + 6 * 12, "{} mobs", mobs.len());
}

/// One thread or many: the same mobs at the same places.
#[test]
fn tiled_spawns_do_not_depend_on_threads() {
    let threaded = |n: usize, job: &(dyn Fn(usize) + Sync)| {
        std::thread::scope(|scope| {
            for i in 0..n {
                scope.spawn(move || job(i));
            }
        });
    };
    let inline: &Fork<'_> = &inline_fork;
    let (a, _) = spawned(60, Some(&tiles(inline)));
    let (b, _) = spawned(60, Some(&tiles(&threaded)));
    assert_eq!(a, b);
    assert!(!a.is_empty());
}

/// With everything in one tile or too few chunks the tiled round is the world round.
#[test]
fn a_tiled_round_that_does_not_apply_is_the_world_round() {
    let fork: &Fork<'_> = &inline_fork;
    let small = TileRun::new(2, 1_000_000, fork);
    assert_eq!(spawned(60, Some(&small)), spawned(60, None));
}

/// A player's headroom split between tiles by their share of the player's spawning chunks:
/// the parts add up to the headroom, are whole lots of 4 but for one, and over the ticks each
/// tile gets its proportional part.
#[test]
fn tiles_split_a_players_headroom_by_their_chunks() {
    let tiles = [100u32, 70, 60, 59];
    let all: u32 = tiles.iter().sum();
    for headroom in [0, 1, 3, 7, 10, 70, 289, 1000] {
        let mut got = [0i64; 4];
        for time in 0..i64::from(all) {
            let mut prior = 0;
            let parts: Vec<i32> = tiles
                .iter()
                .map(|&n| {
                    let p = natural::share(headroom, prior, n, all, time);
                    prior += n;
                    p
                })
                .collect();
            assert_eq!(parts.iter().sum::<i32>(), headroom, "{headroom} at {time}");
            assert!(
                parts.iter().filter(|&&p| p % 4 != 0).count() <= 1,
                "{parts:?}"
            );
            for (&p, g) in parts.iter().zip(&mut got) {
                *g += i64::from(p);
            }
        }
        // Over a full turn every tile got its proportional part, up to the short last lot.
        for (&g, &n) in got.iter().zip(&tiles) {
            let exact = i64::from(headroom) * i64::from(n);
            assert!(
                (g - exact).abs() <= 3 * i64::from(all),
                "{headroom}: {g} vs {exact}"
            );
        }
    }
    assert_eq!(natural::share(5, 0, 0, 0, 3), 0);
    assert_eq!(natural::share(-3, 0, 5, 10, 3), 0);
}

/// The End's biome (`the_end`): endermen only, four to a pack, as `spawns_by_category` has it.
fn end_table() -> SpawnTable {
    let mut end = BiomeSpawns {
        name: "minecraft:the_end".into(),
        ..BiomeSpawns::default()
    };
    end.by_category[Category::Monster.index()] = vec![SpawnEntry {
        type_id: EntityTypeId::by_name("minecraft:enderman").expect("the enderman entity type"),
        weight: 10,
        min: 4,
        max: 4,
        constant: true,
    }];
    SpawnTable::new(vec![end], FxHashMap::default())
}

/// The End's dimension type: a fixed time, ambient light 0.25, a block light limit of 0 and a
/// constant monster light test of 15 (`minecraft:the_end`).
fn end_env() -> Environment {
    Environment {
        has_fixed_time: true,
        ambient_light: 0.25,
        monster_block_light_limit: 0,
        monster_light_test: (15, 15),
        ..Environment::default()
    }
}

/// Runs `ticks` spawn rounds in the End's environment with one player at the origin and
/// returns every spawned mob's type.
fn spawned_in_the_end(ticks: usize) -> Vec<EntityTypeId> {
    let mut level = flat_level();
    let mut ids: soulshale_base::SlotMap<EntityId, ()> = soulshale_base::SlotMap::default();
    let players = [(ids.insert(()), Vec3::new(8.5, -60.0, 8.5))];
    let table = end_table();
    let mut spawner = Spawner::default();
    let input = SpawnInput {
        players: &players,
        spawn_point: None,
        spawn_enemies: true,
        difficulty: Difficulty::Normal,
        env: end_env(),
        limits: SpawnLimits::default(),
        thunder: crate::lightning::StrikeInput {
            spawn_mobs: true,
            clock_time: 0,
        },
        due: [true; 7],
    };
    crate::mob::set_entity_seed_stream(Some(7));
    for _ in 0..ticks {
        level.tick_time();
        tick(&mut level, &table, &mut spawner, &input, &Phases::INLINE);
    }
    crate::mob::set_entity_seed_stream(None);
    level
        .entities
        .all_mobs()
        .filter_map(|(id, _)| level.entities.store.get(id))
        .map(|entity| entity.kind())
        .collect()
}

/// The End spawns endermen (upstream issue #8): a constant monster light test of 15 and an
/// ambient light of 0.25 leave the `isDarkEnoughToSpawn` test the same as in the overworld
/// at night, so packs of four endermen fill the monster cap.
#[test]
fn the_end_spawns_ender_men() {
    let enderman = EntityTypeId::by_name("minecraft:enderman").expect("the enderman entity type");
    let mobs = spawned_in_the_end(60);
    assert!(!mobs.is_empty(), "no mob spawned in the End");
    assert!(
        mobs.iter().all(|k| *k == enderman),
        "the End spawns endermen only: {:?}",
        mobs.iter()
            .filter(|k| **k != enderman)
            .map(|k| k.info().name)
            .collect::<Vec<_>>()
    );
}

/// The End's monster light test (upstream issue #8). The sky light above the End's surface is
/// 15, so the `sky > nextInt(32)` roll of `Monster.isDarkEnoughToSpawn` rejects 15 of 32
/// draws — 46.875 % — and a nominal pack of four comes out as Binomial(4, 17/32): two most
/// often, then three, then one, then four. The wiki's "groups of four" is the entry's `count`,
/// not what a pack puts into the world.
#[test]
fn the_end_light_roll_rejects_fifteen_of_32() {
    let level = flat_level();
    let env = end_env();
    let pos = BlockPos::new(8, -60, 8);
    assert!(
        level.block(pos).is_air(),
        "{pos:?} is not the free block above the surface"
    );
    assert_eq!(level.light(pos), (15, 0), "open sky above the End's surface");
    let mut random = LegacyRandom::new(0);
    const DRAWS: u64 = 1 << 16;
    let mut dark = 0u64;
    for _ in 0..DRAWS {
        if is_dark_enough_to_spawn(&level, &env, pos, &mut random) {
            dark += 1;
        }
    }
    // 17/32 of the draws pass; four standard deviations of a binomial with 65 536 draws is 511.
    let expected = 17 * DRAWS / 32;
    assert!(
        dark.abs_diff(expected) <= 511,
        "{dark} of {DRAWS} draws were dark enough, expected {expected} (17/32)"
    );
}

/// Runs `ticks` spawn rounds in the End's environment with one player at the origin, only the
/// monster category due, and takes every mob out of the world after each round so that the
/// cap never fills up and every round starts from an empty world. That is a sampling device —
/// it changes how many packs are tried, not what a pack does — and it keeps the density of a
/// round at what the real cap allows. Returns how many mobs the rounds put into the world.
fn end_packs(ticks: usize) -> usize {
    let mut level = flat_level();
    let mut ids: soulshale_base::SlotMap<EntityId, ()> = soulshale_base::SlotMap::default();
    let players = [(ids.insert(()), Vec3::new(8.5, -60.0, 8.5))];
    let table = end_table();
    let mut spawner = Spawner::default();
    // The other six categories have an empty list in the End and end their packs before
    // anything is drawn, which is all they contribute to the counters.
    let mut due = [false; 7];
    due[Category::Monster.index()] = true;
    let input = SpawnInput {
        players: &players,
        spawn_point: None,
        spawn_enemies: true,
        difficulty: Difficulty::Normal,
        env: end_env(),
        limits: SpawnLimits::default(),
        thunder: crate::lightning::StrikeInput {
            spawn_mobs: true,
            clock_time: 0,
        },
        due,
    };
    let mut total = 0;
    crate::mob::set_entity_seed_stream(Some(7));
    for _ in 0..ticks {
        level.tick_time();
        tick(&mut level, &table, &mut spawner, &input, &Phases::INLINE);
        let spawned: Vec<EntityId> = level.entities.all_mobs().map(|(id, _)| id).collect();
        total += spawned.len();
        for id in spawned {
            level.entities.despawn(id);
        }
    }
    crate::mob::set_entity_seed_stream(None);
    total
}

/// What the End's enderman packs come out as (upstream issue #8). The nominal size is the
/// entry's constant `count` of 4 in every End biome of the Vanilla pack, so a pack below four
/// is a rejected placement: the histogram says how often that happens and what rejected the
/// rest. Nothing here compares against Vanilla — it is our side of the distribution only, and
/// the world is the flat test world, not the End's terrain (its columns put one free block in
/// five above the surface, so far more placements fail than in the End itself).
/// `cargo test -p soulshale-game --lib -- --ignored the_end_pack_sizes --nocapture`.
#[test]
#[ignore = "measurement: cargo test -p soulshale-game --lib -- --ignored the_end_pack_sizes --nocapture"]
fn the_end_pack_sizes() {
    use super::pack_probe;
    pack_probe::reset();
    let mobs = end_packs(600);
    let s = pack_probe::stats();
    let packs: u64 = s.packs.iter().sum();
    println!("--- End enderman packs over 600 rounds (flat world, not the End's terrain) ---");
    println!("chunk attempts: {}", s.chunk_calls);
    println!("pack attempts:  {packs}");
    println!(
        "inner iterations {} (passed the distance test {}, picked an entry {})",
        s.iterations, s.reached, s.picked
    );
    // Binomial(4, 17/32): what a whole group of four comes out as when nothing but the
    // `sky > nextInt(32)` roll turns a placement down.
    let binomial = [4.83, 21.89, 37.21, 28.11, 7.97];
    let first: u64 = s.first_packs.iter().sum();
    let whole: u64 = s.first_picked.iter().sum();
    let places: u64 = s.positions.iter().sum();
    let pct = |n: u64, of: u64| n as f64 * 100.0 / f64::from(u32::try_from(of).unwrap_or(1));
    println!("  n   all passes   first pass   whole group   Binomial(4, 17/32)   one position call");
    for n in 0..5 {
        println!(
            "  {n}   {:>9.2} %   {:>9.2} %   {:>10.2} %   {:>19.2} %   {:>17.2} %",
            pct(s.packs[n], packs),
            pct(s.first_packs[n], first),
            pct(s.first_picked[n], whole),
            binomial[n],
            pct(s.positions[n], places),
        );
    }
    println!("whole groups: {whole} of {first} first passes");
    println!("packs by the max they ended with: {:?}", s.maxes);
    println!(
        "rejections: distance {} / no entry {} / invalid type {} / energy {} / \
         pre-spawn skip {} / pre-spawn abort {} / no behaviour {} / invalid position {}",
        s.distance,
        s.no_entry,
        s.invalid_type,
        s.energy,
        s.pre_spawn_skip,
        s.pre_spawn_abort,
        s.no_kind,
        s.invalid_position,
    );
    println!(
        "pack ended by: group size reached {} / cluster size reached {}",
        s.group_reached, s.cluster_capped
    );
    println!(
        "isValidSpawnPostitionForType: {} calls, turned down by the block {} / the spawn rules {} \
         / the box {}",
        s.type_calls, s.type_position, s.type_rules, s.type_collision
    );
    println!(
        "isDarkEnoughToSpawn: {} rolls, {} turned down by `sky > nextInt(32)` ({:.2} %)",
        s.light_rolls,
        s.light_rejected,
        s.light_rejected as f64 * 100.0 / f64::from(u32::try_from(s.light_rolls).unwrap_or(1)),
    );
    println!("mobs put into the world over the rounds: {mobs}");
    // A sample too small to read a distribution out of is a broken measurement, not a result:
    // the first version of this test tried all seven categories and drew 42 packs.
    assert!(
        s.picked > 2_000,
        "only {} packs picked an entry: the counters say nothing at this size",
        s.picked
    );
    // The cluster size of an enderman is 4 (`Mob.getMaxSpawnClusterSize`), so no pack can put
    // more than four into the world, and `max` is never above the entry's `count` of 4.
    assert!(
        s.packs[5..].iter().all(|c| *c == 0),
        "a pack put more than four mobs into the world: {:?}",
        s.packs
    );
    assert!(
        s.maxes[5..].iter().all(|c| *c == 0),
        "a pack ran with a max above four: {:?}",
        s.maxes
    );
}
