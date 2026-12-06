//! Verify mode of the tiled entity rounds (`performance.region-threading.entities`): the same
//! world, ticked once with its tile jobs one after another on one thread and once on several
//! threads, ends in the same state.

use soulshale_base::BlockPos;
use soulshale_server::{Job, Scheduler};

use crate::scenario::Scenario;
use crate::server_world::ServerWorld;
use crate::stream_identity::PhaseThreads;
use crate::world::ScenarioWorld as _;

/// Tiles of 8 chunks: a 2 × 2 block of them.
const TILE: i32 = 128;
const SIDE: i32 = 2 * TILE;

/// Runs the world both ways for `ticks` ticks; the summary on success.
pub fn check(ticks: u32) -> Result<String, String> {
    let one = run(Box::new(InlinePhases), ticks)?;
    let many = run(Box::new(PhaseThreads::new(HELPERS)), ticks)?;
    if one.0 != many.0 {
        let first = one
            .0
            .iter()
            .zip(&many.0)
            .position(|(a, b)| a != b)
            .unwrap_or(one.0.len().min(many.0.len()));
        return Err(format!(
            "tile jobs on one thread and on {} threads differ: {} vs {} entities, first \
             difference at {first}:\n{:?}\n{:?}",
            HELPERS + 1,
            one.0.len(),
            many.0.len(),
            one.0.get(first),
            many.0.get(first)
        ));
    }
    Ok(format!(
        "{} entities after {ticks} ticks ({} entity ticks in tiles) identical on 1 and {} \
         threads",
        one.0.len(),
        one.1,
        HELPERS + 1
    ))
}

const HELPERS: usize = 3;

/// The observed entities, one line each, and the entity ticks the tiles ran.
struct Outcome(Vec<String>, u64);

fn run(scheduler: Box<dyn Scheduler>, ticks: u32) -> Result<Outcome, String> {
    let kinds = [
        "zombie", "cow", "sheep", "chicken", "pig", "skeleton", "rabbit",
    ];
    let mut entities = Vec::new();
    for tile_x in 0..2 {
        for tile_z in 0..2 {
            for i in 0..40 {
                let x = tile_x * TILE + 48 + (i % 8) * 4;
                let z = tile_z * TILE + 48 + (i / 8) * 4;
                entities.push(serde_json::json!({
                    "name": format!("m{tile_x}{tile_z}{i}"),
                    "type": format!("minecraft:{}", kinds[usize::try_from(i).unwrap_or(0) % kinds.len()]),
                    "pos": [f64::from(x) + 0.5, -60.0, f64::from(z) + 0.5],
                    "seed": i + 1000 * (tile_x * 2 + tile_z),
                }));
            }
        }
    }
    let text = serde_json::json!({
        "description": "zone identity",
        "time": 18000,
        "difficulty": "normal",
        "dimensions": true,
        "profile": "technical",
        "config": "\n[performance.region-threading]\nenabled = true\nentities = true\n\
                   tile-size = 8\n",
        "region": [[0, -64, 0], [SIDE - 1, -50, SIDE - 1]],
        "ticks": ticks,
        "entities": entities,
    });
    let scenario = Scenario::parse("zone_identity", &text.to_string())?;
    let mut world = ServerWorld::with_scheduler(&scenario.world, scheduler)?;
    world.settle_light();
    world.add_entities(&scenario.entities, 0)?;
    world.settle_light();
    // Entity seeds from a stream, so that both runs create the same entities.
    soulshale_game::mob::set_entity_seed_stream(Some(1));
    for _ in 0..ticks {
        world.step();
    }
    let mut obs = Vec::new();
    world.entities(
        BlockPos::new(-64, -64, -64),
        BlockPos::new(SIDE + 64, 0, SIDE + 64),
        &mut obs,
    );
    let (rounds, zone_ticks, escapes) = world.zone_rounds();
    if rounds == 0 || zone_ticks < u64::from(ticks) * 100 {
        return Err(format!(
            "{rounds} tiled rounds ran {zone_ticks} entity ticks in {ticks} ticks"
        ));
    }
    if escapes > 0 {
        return Err(format!("{escapes} zone escapes"));
    }
    Ok(Outcome(
        obs.iter().map(|e| format!("{e:?}")).collect(),
        zone_ticks,
    ))
}

/// Phase helpers that run every job at once on the calling thread: the tile jobs of a round
/// run one after another, in tile order.
struct InlinePhases;

impl Scheduler for InlinePhases {
    fn workers(&self) -> usize {
        0
    }
    fn phase_helpers(&self) -> usize {
        HELPERS
    }
    fn spawn_urgent(&self, job: Job) {
        job();
    }
    fn spawn_background(&self, _priority: u32, job: Job) {
        job();
    }
    fn help(&self) -> bool {
        false
    }
    fn spawn_thread(
        &self,
        name: String,
        body: Job,
    ) -> std::io::Result<std::thread::JoinHandle<()>> {
        std::thread::Builder::new().name(name).spawn(body)
    }
    fn shutdown(&self) {}
}
