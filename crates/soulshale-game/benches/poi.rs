//! POI queries (`PoiManager.getInRange`) of villagers, bees and the raid code: one job-site
//! search of radius 48 in a world whose POI sections are spread over many chunk columns.
//!
//! The cost of one query must depend on the chunks it reads, not on how many POI sections the
//! dimension has loaded.

use microbench::{Bench, bench_group, bench_main, black_box};
use soulshale_base::BlockPos;
use soulshale_data::block::{BlockId, BlockState};
use soulshale_game::poi::{ChunkSectionBlocks, Occupancy, PoiManager, PoiType};

/// One chunk section with a composter (a job site) and the head of a bed (a home).
struct Blocks {
    composter: BlockState,
    bed_head: BlockState,
}

impl Blocks {
    #[allow(
        clippy::expect_used,
        reason = "benchmark setup: the three block names are Vanilla's own"
    )]
    fn new() -> Blocks {
        let bed = BlockId::by_name("minecraft:red_bed")
            .expect("red_bed")
            .default_state();
        Blocks {
            composter: BlockId::by_name("minecraft:composter")
                .expect("composter")
                .default_state(),
            bed_head: bed.with("part", "head").expect("head"),
        }
    }
}

impl ChunkSectionBlocks for Blocks {
    fn may_have_poi(&self) -> bool {
        true
    }

    fn state(&self, x: u32, y: u32, z: u32) -> BlockState {
        match (x, y, z) {
            (3, 4, 5) => self.composter,
            (11, 2, 7) => self.bed_head,
            _ => BlockState::AIR,
        }
    }
}

/// A dimension with `side * side` loaded chunks, each with two POI sections.
fn world(side: i32) -> PoiManager {
    let blocks = Blocks::new();
    let mut manager = PoiManager::new_live();
    for cz in 0..side {
        for cx in 0..side {
            let mut sections = [4, 5]
                .into_iter()
                .map(|y| (y, &blocks as &dyn ChunkSectionBlocks));
            manager.load_chunk(soulshale_base::ChunkPos::new(cx, cz), None, &mut sections);
        }
    }
    manager
}

fn queries(c: &mut Bench, side: i32) {
    let manager = world(side);
    let mut group = c.benchmark_group(format!("poi_job_site_search_{side}x{side}"));
    let mut step = 0i32;
    group.bench_function("in_range_48", |b| {
        b.iter(|| {
            // A villager walking through the middle of the area.
            let x = 8 + (step % (side * 16 - 16));
            let z = 8 + ((step / 3) % (side * 16 - 16));
            step += 1;
            let found = manager.in_range(
                PoiType::is_job_site,
                black_box(BlockPos::new(x, 68, z)),
                48,
                Occupancy::HasSpace,
            );
            black_box(found.len());
        });
    });
    group.bench_function("find_closest_48", |b| {
        b.iter(|| {
            let x = 8 + (step % (side * 16 - 16));
            let z = 8 + ((step / 3) % (side * 16 - 16));
            step += 1;
            let found = manager.find_closest(
                PoiType::is_job_site,
                |_| true,
                black_box(BlockPos::new(x, 68, z)),
                48,
                Occupancy::HasSpace,
            );
            black_box(found.is_some());
        });
    });
    group.finish();
}

fn poi(c: &mut Bench) {
    queries(c, 16);
    queries(c, 48);
}

bench_group!(benches, poi);
bench_main!(benches);
