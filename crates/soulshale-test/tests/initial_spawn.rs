//! The spawn a new world searches (`MinecraftServer.setInitialSpawn`, #554) for `level-seed=1`.
//! The column it picks lies under trees of neighbouring chunks, so the height depends on the
//! order in which chunks are decorated: Vanilla 26.3 itself wrote Y 78, 78, 78, 74 and 70 in
//! five runs. The search decorates in Vanilla's order in every profile (the `paper` profile
//! otherwise decorates in its own order), which gives Vanilla's most frequent result.

#![allow(
    clippy::unwrap_used,
    reason = "tests may unwrap, index and do unchecked arithmetic on the values they build"
)]

use std::path::PathBuf;

use soulshale_server::{ServerBuilder, VanillaPack};
use soulshale_storage::level_dat::LevelData;

/// The spawn of a new default overworld with `level-seed=1` in Vanilla's order of features
/// steps, Vanilla 26.3's most frequent one.
const VANILLA_SEED_1: [i32; 3] = [160, 78, 160];

/// Starts a server on a new world with `level-seed=1` in `profile`, stops it and reads the
/// spawn it wrote to `level.dat`.
fn initial_spawn(profile: &str) -> [i32; 3] {
    let dir = std::env::temp_dir().join(format!(
        "soulshale-initial-spawn-{profile}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("eula.txt"), "eula=true\n").unwrap();
    std::fs::write(
        dir.join("server.properties"),
        "level-seed=1\nview-distance=2\nsimulation-distance=2\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("soulshale.toml"),
        format!("profile = \"{profile}\"\n"),
    )
    .unwrap();
    let cache = std::env::var_os("SOULSHALE_CACHE").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/vanilla-cache"),
        PathBuf::from,
    );
    let cache = std::fs::canonicalize(&cache).unwrap_or(cache);
    // The shared Vanilla pack cache, where the link `dir/cache` used to stand; that link was a
    // symlink, which only the Unix build made, so Windows extracted a pack per test.
    let mut builder = ServerBuilder::new(&dir);
    builder
        .vanilla_pack(VanillaPack::Download)
        .network(false)
        .cache_dir(&cache);
    let mut server = builder.start().unwrap();
    server.stop();
    server.run();
    assert!(
        !dir.join("cache").exists(),
        "the server directory has no Vanilla pack cache of its own: {}",
        dir.display()
    );
    let spawn = LevelData::read(&dir.join("world"))
        .unwrap()
        .and_then(|level| level.spawn)
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(spawn.dimension, "minecraft:overworld");
    spawn.pos
}

#[test]
fn vanilla_profile_spawn_is_vanillas() {
    assert_eq!(initial_spawn("vanilla"), VANILLA_SEED_1);
}

#[test]
fn paper_profile_spawn_is_vanillas() {
    assert_eq!(initial_spawn("paper"), VANILLA_SEED_1);
}
