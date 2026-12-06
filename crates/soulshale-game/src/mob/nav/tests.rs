use soulshale_base::Aabb;
use soulshale_base::random::{LegacyRandom, RandomSource};
use soulshale_base::slot_map::{RawKey, SlotKey};
use soulshale_data::block::ids;

use super::*;
use crate::mob::physics::Blocks;

/// Stone below y 64 with pillars and walls of up to three blocks.
struct Pillars;

impl Blocks for Pillars {
    fn state(&self, pos: BlockPos) -> BlockState {
        let h = (pos.x.wrapping_mul(73_856_093) ^ pos.z.wrapping_mul(19_349_663)) & 15;
        if pos.y < 64 || (h < 3 && pos.y < 64 + h + 1) {
            ids::STONE.default_state()
        } else {
            BlockState::AIR
        }
    }

    fn read_epoch(&self) -> Option<(u64, u64)> {
        Some((1, 0))
    }
}

/// The deferred searches give the paths of inline searches, whatever the number of lanes.
#[test]
fn lanes_give_the_inline_paths() {
    let mut random = LegacyRandom::new(328);
    let requests: Vec<PathRequest> = (0..60_u32)
        .map(|i| {
            let coord = |r: &mut LegacyRandom| f64::from(r.next_int_bounded(40) - 20) + 0.5;
            let pos = Vec3::new(coord(&mut random), 64.0, coord(&mut random));
            let aabb = Aabb::new(
                pos.x - 0.3,
                pos.y,
                pos.z - 0.3,
                pos.x + 0.3,
                pos.y + 1.95,
                pos.z + 0.3,
            );
            let target = BlockPos::new(
                random.next_int_bounded(40) - 20,
                64,
                random.next_int_bounded(40) - 20,
            );
            PathRequest {
                owner: soulshale_world::entity::EntityId::from_raw(
                    RawKey::from_bits(1 << 32 | 1).expect("live key"),
                ),
                ticket: i,
                moving: i % 2 == 0,
                mob: PathMob::walking(pos, aabb, 0.6, 1.95),
                targets: vec![target],
                search: Search {
                    max_path_length: 35.0,
                    reach_range: 0,
                    max_visited_nodes: 560,
                    malus: &[],
                    min_y: -64,
                },
                random: LegacyRandom::new(i64::from(i)),
                reserved: None,
            }
        })
        .collect();
    let inline: Vec<(Option<Path>, u64)> = requests
        .iter()
        .map(|r| {
            let mut finder = path::PathFinder::new();
            let mut random = r.random.clone();
            let path = finder.find_path(&Pillars, &r.mob, &r.targets, r.search, &mut random);
            (path, finder.take_visited())
        })
        .collect();
    assert!(inline.iter().filter(|(p, _)| p.is_some()).count() > 40);
    let mut queue = PathQueue {
        requests,
        ..PathQueue::default()
    };
    for threads in [1, 3, 4] {
        let (requests, lanes) = queue.lanes(threads);
        for lane in lanes.iter_mut() {
            lane.run(requests, &Pillars);
        }
        let n = lanes.len();
        for (i, expected) in inline.iter().enumerate() {
            assert_eq!(
                &lanes[i % n].results[i / n],
                expected,
                "{threads} lanes, {i}"
            );
        }
    }
}

/// Why `Level::set_block` did or did not run `block_shape_changed` for a stone block replaced
/// by air with `update::ALL`.
#[test]
fn a_stone_block_replaced_by_air_scans_the_mobs() {
    use crate::level::tests::flat_level;
    use crate::level::update;
    use soulshale_data::block::ids;

    let mut level = flat_level();
    let pos = BlockPos::new(4, -60, 4);
    assert!(level.set_block(pos, ids::STONE.default_state(), update::ALL));
    let stone = level.block(pos);
    assert_ne!(
        stone.collision_shape(),
        BlockState::AIR.collision_shape(),
        "stone and air collide differently"
    );
    let before = super::block_shape_changed_calls();
    assert!(level.set_block(pos, BlockState::AIR, update::ALL));
    assert_eq!(
        super::block_shape_changed_calls() - before,
        1,
        "one scan for one block"
    );
}

/// Measures `block_shape_changed`, which `Level::set_block` runs for every block whose collision
/// shape changed: it looks at every mob of the level to find the ones whose remaining path passes
/// near the block. A block far from every path makes nobody due, so the time is the scan alone.
/// Prints the time per call and per mob, with every mob pathing and with every mob idle.
/// `cargo test -p soulshale-game --release-fast -- --ignored block_shape_changed_bench --nocapture`.
#[test]
#[ignore = "benchmark: cargo test -p soulshale-game --release-fast -- --ignored block_shape_changed_bench --nocapture"]
fn block_shape_changed_bench() {
    use std::time::Instant;

    use crate::level::tests::flat_level;
    use crate::mob::path::{Path, PathNode, PathType};

    const SIDE: i32 = 64;
    const CALLS: u32 = 2_000;
    let mut level = flat_level();
    let mobs = SIDE * SIDE;
    for i in 0..mobs {
        let x = (i % SIDE) - SIDE / 2;
        let z = (i / SIDE) - SIDE / 2;
        let nbt = format!(
            "{{id:\"minecraft:pig\",Pos:[{x}.5d,-60.0d,{z}.5d],UUID:[I;{i},{i},{i},{i}]}}"
        );
        assert!(level.load_entity(soulshale_nbt::snbt::parse_compound(&nbt).expect("snbt")));
    }
    assert_eq!(level.entities.mobs.iter().count(), mobs as usize);
    println!(
        "size_of MobData = {} B, Navigation = {} B",
        std::mem::size_of::<crate::mob::MobData>(),
        std::mem::size_of::<Navigation>()
    );
    // Far above and outside the grid: no path passes near it, so nobody is due.
    let far = BlockPos::new(0, 200, 0);
    let measure = |level: &mut crate::level::Level, what: &str| {
        let start = Instant::now();
        for _ in 0..CALLS {
            super::block_shape_changed(level, far);
        }
        let elapsed = start.elapsed();
        println!(
            "{what}: {:?} per call, {:.1} ns per mob",
            elapsed / CALLS,
            elapsed.as_nanos() as f64 / f64::from(CALLS) / f64::from(mobs)
        );
    };
    measure(&mut level, "every mob idle");
    // Every mob walks 8 nodes east: a live path the scan has to read to the end.
    for (n, (_, m)) in level.entities.mobs.iter_mut().enumerate() {
        let n = i32::try_from(n).unwrap_or(0);
        let x = (n % SIDE) - SIDE / 2;
        let z = (n / SIDE) - SIDE / 2;
        m.nav.path = Some(Path {
            nodes: (1..=8)
                .map(|d| PathNode {
                    x: x + d,
                    y: -60,
                    z,
                    kind: PathType::Walkable,
                })
                .collect(),
            next: 0,
            target: BlockPos::new(x + 8, -60, z),
            dist_to_target: 8.0,
            reached: false,
        });
    }
    measure(&mut level, "every mob pathing");
}

/// Measures a TNT explosion in a mob-dense world. `Level::set_block` runs `block_shape_changed`
/// for every block whose collision shape changed, and an explosion sets every destroyed block
/// with `update::ALL`, so one explosion scans every mob once per destroyed block.
/// `cargo test -p soulshale-game --release-fast -- --ignored explosion_scans_every_mob_bench --nocapture`.
#[test]
#[ignore = "benchmark: cargo test -p soulshale-game --release-fast -- --ignored explosion_scans_every_mob_bench --nocapture"]
fn explosion_scans_every_mob_bench() {
    use std::time::Instant;

    use crate::level::explosion::BlockInteraction;
    use crate::level::tests::flat_level;
    use crate::level::update;
    use crate::mob::path::{Path, PathNode, PathType};
    use soulshale_base::Vec3;
    use soulshale_data::block::ids;

    const SIDE: i32 = 64;
    let mobs = SIDE * SIDE;
    for (idle, what) in [(true, "every mob idle"), (false, "every mob pathing")] {
        let mut level = flat_level();
        // A dirt floor to blow up: stone's blast resistance of 6 outlasts a radius 4 TNT.
        for x in -24..24 {
            for z in -24..24 {
                assert!(level.set_block(
                    BlockPos::new(x, -60, z),
                    ids::DIRT.default_state(),
                    update::ALL
                ));
            }
        }
        for i in 0..mobs {
            let x = (i % SIDE) - SIDE / 2;
            let z = (i / SIDE) - SIDE / 2;
            let nbt = format!(
                "{{id:\"minecraft:pig\",Pos:[{x}.5d,-59.0d,{z}.5d],UUID:[I;{i},{i},{i},{i}]}}"
            );
            assert!(level.load_entity(soulshale_nbt::snbt::parse_compound(&nbt).expect("snbt")));
        }
        if !idle {
            for (n, (_, m)) in level.entities.mobs.iter_mut().enumerate() {
                let n = i32::try_from(n).unwrap_or(0);
                let x = (n % SIDE) - SIDE / 2;
                let z = (n / SIDE) - SIDE / 2;
                m.nav.path = Some(Path {
                    nodes: (1..=8)
                        .map(|d| PathNode {
                            x: x + d,
                            y: -59,
                            z,
                            kind: PathType::Walkable,
                        })
                        .collect(),
                    next: 0,
                    target: BlockPos::new(x + 8, -59, z),
                    dist_to_target: 8.0,
                    reached: false,
                });
            }
        }
        let before = super::block_shape_changed_calls();
        let start = Instant::now();
        let blown = level.explode(
            None,
            None,
            Vec3::new(0.5, -59.0, 0.5),
            4.0,
            BlockInteraction::Destroy,
        );
        // `explode` leaves the block phase to `finish_explosion`, once the entities it hit took
        // their damage: that is where the blocks are set to air.
        level.finish_explosion();
        let elapsed = start.elapsed();
        let calls = super::block_shape_changed_calls() - before;
        let left = level.entities.mobs.iter().count();
        println!(
            "{mobs} mobs, {what}: radius 4 blew up {blown} blocks in {elapsed:?}, {calls} scans, {left} mobs left"
        );
    }
}
