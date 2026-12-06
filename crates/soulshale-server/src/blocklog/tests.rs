//! Record → lookup → rollback → restore of the block log on a superflat level.

use std::sync::Arc;

use soulshale_base::{BlockPos, ChunkPos};
use soulshale_chunk::ProtoChunk;
use soulshale_chunk::light::ChunkLight;
use soulshale_chunk::slots::{
    FlatGenerator, LightEngine, Neighbours, NullCodec, NullStore, WorldInfo,
};
use soulshale_data::block::{BlockId, BlockState};
use soulshale_game::level::block_log::{Cause, Kinds};
use soulshale_game::level::{Level, LevelSettings, update};
use soulshale_storage::blocklog::{ActorMatch, Filter, Log};
use soulshale_world::chunks::{ChunkSettings, ChunkSlots, Chunks, InlineExecutor};
use soulshale_world::entity::NetworkIds;

use super::{entry_of, plan};
use crate::world::WorldId;

struct NoLight;

impl LightEngine for NoLight {
    fn initialize_light(&self, _: &mut [ProtoChunk]) {}
    fn light_chunks(&self, _: &mut [ProtoChunk], _: &mut Neighbours<'_>) {}
    fn relight(&self, _: &[BlockPos], _: &Neighbours<'_>) -> Vec<(ChunkPos, ChunkLight)> {
        Vec::new()
    }
}

/// A classic superflat level (grass at y -61) with the chunks around the origin loaded.
fn flat_level() -> Level {
    soulshale_chunk::facts::install_vanilla(&[], &[], 1);
    let info = WorldInfo {
        dimension: "minecraft:overworld".to_owned(),
        dir: std::env::temp_dir(),
        min_y: -64,
        height: 384,
        seed: 0,
        has_sky_light: true,
        biomes: Arc::from(["minecraft:plains".to_owned()]),
        default_biome: 0,
        air: BlockState::AIR.0,
    };
    let slots = ChunkSlots {
        store: Arc::new(NullStore),
        codec: Arc::new(NullCodec),
        generator: Arc::new(FlatGenerator::classic(&info)),
        light: Arc::new(NoLight),
        executor: Arc::new(InlineExecutor),
    };
    let settings = ChunkSettings {
        view_distance: 3,
        simulation_distance: 3,
        ..ChunkSettings::default()
    };
    let mut chunks = Chunks::new(info, settings, slots);
    let level = chunks.player_ticket_level();
    chunks.add_ticket(ChunkPos::new(0, 0), level);
    for _ in 0..4 {
        chunks.tick();
    }
    Level::new(
        chunks,
        LevelSettings::default(),
        Arc::new(soulshale_game::block::Behaviours::vanilla()),
        Arc::new(NetworkIds::new()),
        0,
    )
}

const ALL: Kinds = Kinds {
    players: true,
    containers: true,
    signs: true,
    explosions: true,
    fire: true,
    fluids: true,
    pistons: true,
    entities: true,
};

fn state(name: &str) -> BlockState {
    BlockId::by_name(name).map_or(BlockState::AIR, BlockId::default_state)
}

fn by(level: &mut Level, player: u128, f: impl FnOnce(&mut Level)) {
    level.with_log_cause(|_| Cause::Player(player), f);
}

/// The changes since the last call, written to `log` at `time_ms`.
fn write(level: &mut Level, log: &mut Log, time_ms: i64) {
    let names = vec![(1, "Alice".to_owned()), (2, "Bob".to_owned())];
    let entries: Vec<_> = level
        .take_logged_changes()
        .into_iter()
        .map(|c| entry_of(c, time_ms, &names))
        .collect();
    log.append(&entries).unwrap();
}

fn found(log: &Log, filter: &Filter) -> super::Found {
    let mut out = Vec::new();
    log.for_each(filter, |e| out.push((WorldId(0), e))).unwrap();
    out
}

fn apply(level: &mut Level, planned: &plan::Plan) {
    for t in &planned.blocks {
        level.apply_logged_state(t.pos, t.state, t.nbt.as_ref());
    }
}

#[test]
fn record_lookup_rollback_and_restore() {
    let dir = std::env::temp_dir().join(format!("soulshale-blocklog-rt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut log = Log::new(dir.clone());
    let mut level = flat_level();
    level.set_block_log(Some(ALL));
    let (a, b, c) = (
        BlockPos::new(1, -60, 1),
        BlockPos::new(2, -61, 2),
        BlockPos::new(3, -60, 3),
    );
    let grass = level.block(b);
    // Alice builds and digs; Bob builds over Alice's block at `c` later.
    by(&mut level, 1, |l| {
        l.set_block(a, state("minecraft:oak_planks"), update::ALL);
        l.set_block(b, BlockState::AIR, update::ALL);
        l.set_block(c, state("minecraft:stone"), update::ALL);
    });
    // Without a cause nothing is recorded.
    level.set_block(
        BlockPos::new(5, -60, 5),
        state("minecraft:dirt"),
        update::ALL,
    );
    write(&mut level, &mut log, 1_000);
    by(&mut level, 2, |l| {
        l.set_block(c, state("minecraft:gold_block"), update::ALL);
    });
    write(&mut level, &mut log, 2_000);

    // Lookup: Alice's three changes.
    let alice = Filter {
        actors: vec![ActorMatch {
            uuid: Some(1),
            name: "Alice".to_owned(),
        }],
        since_ms: Some(0),
        ..Filter::default()
    };
    let hers = found(&log, &alice);
    assert_eq!(hers.len(), 3, "{hers:?}");
    assert!(hers.iter().all(|(_, e)| e.actor.label() == "Alice"));
    assert_eq!(found(&log, &Filter::default()).len(), 4);

    // Rollback of Alice: her blocks go, Bob's block at `c` stays.
    let broad = Filter {
        since_ms: Some(0),
        ..Filter::default()
    };
    let planned = plan::plan(found(&log, &broad), &alice, WorldId(0), false);
    assert_eq!((planned.blocks.len(), planned.kept), (2, 1), "{planned:?}");
    apply(&mut level, &planned);
    assert_eq!(level.block(a), BlockState::AIR);
    assert_eq!(level.block(b), grass);
    assert_eq!(level.block(c), state("minecraft:gold_block"));
    assert!(
        level.take_logged_changes().is_empty(),
        "a rollback is not recorded"
    );

    // Restore: her changes again.
    let planned = plan::plan(found(&log, &broad), &alice, WorldId(0), true);
    apply(&mut level, &planned);
    assert_eq!(level.block(a), state("minecraft:oak_planks"));
    assert_eq!(level.block(b), BlockState::AIR);
    assert_eq!(level.block(c), state("minecraft:gold_block"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_chest_comes_back_with_its_items() {
    let dir = std::env::temp_dir().join(format!("soulshale-blocklog-chest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut log = Log::new(dir.clone());
    let mut level = flat_level();
    let pos = BlockPos::new(4, -60, 4);
    level.set_block(pos, state("minecraft:chest"), update::ALL);
    let mut nbt = level.block_entity_nbt(pos).unwrap();
    let mut item = soulshale_nbt::Compound::new();
    item.insert(
        "id",
        soulshale_nbt::Tag::String("minecraft:diamond".to_owned()),
    );
    item.insert("count", soulshale_nbt::Tag::Int(5));
    item.insert("Slot", soulshale_nbt::Tag::Byte(0));
    nbt.insert(
        "Items",
        soulshale_nbt::Tag::List(soulshale_nbt::List(vec![soulshale_nbt::Tag::Compound(
            item,
        )])),
    );
    level.load_block_entity_nbt(pos, &nbt);
    level.set_block_log(Some(ALL));
    by(&mut level, 1, |l| {
        l.set_block(pos, BlockState::AIR, update::ALL);
    });
    write(&mut level, &mut log, 1_000);
    let all = Filter::default();
    let planned = plan::plan(found(&log, &all), &all, WorldId(0), false);
    apply(&mut level, &planned);
    assert_eq!(level.block(pos), state("minecraft:chest"));
    let items = soulshale_game::block::container::items(&level, pos).unwrap();
    assert_eq!(items[0].count, 5);
    let _ = std::fs::remove_dir_all(dir);
}
