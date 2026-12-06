//! What a new extra world does before it ticks: its spawn, then the chunks of its saved tickets.

use std::path::PathBuf;

use super::{ServerWorld, StartError, prepare_levels};

/// What a built extra world still does before it ticks: a new world searches its spawn
/// (`MinecraftServer.setInitialSpawn`) and writes it to `level.dat`, then the chunks of the
/// saved tickets load (`prepareLevels`).
pub(super) struct WorldPrep {
    pub(super) spawn: Option<NewSpawn>,
}

/// The spawn search of a new extra world.
pub(super) struct NewSpawn {
    /// The flat layers' height (`getSpawnHeight`).
    pub(super) flat_height: Option<i32>,
    /// The dimension key the spawn is stored for.
    pub(super) key: String,
    /// Its `level.dat`, written with the spawn into `folder`.
    pub(super) level_data: soulshale_storage::level_dat::LevelData,
    pub(super) folder: PathBuf,
    /// The spawn its creator gave (position, yaw): taken instead of the search, which
    /// generates chunks (Bukkit's `getFixedSpawnLocation`, #700).
    pub(super) fixed: Option<([f64; 3], f32)>,
}

impl WorldPrep {
    /// Whether preparing `world` loads chunks.
    pub(super) fn has_work(&self, world: &ServerWorld) -> bool {
        self.spawn.as_ref().is_some_and(|s| s.fixed.is_none()) || world.has_saved_tickets()
    }

    pub(super) fn run(self, world: &mut ServerWorld) -> Result<(), StartError> {
        if let Some(new) = self.spawn {
            let (pos, yaw) = match new.fixed {
                Some(([x, y, z], yaw)) => (soulshale_base::BlockPos::containing(x, y, z), yaw),
                None => (world.search_initial_spawn(new.flat_height), 0.0),
            };
            world.players.level.spawn = (
                soulshale_base::Vec3::new(
                    f64::from(pos.x) + 0.5,
                    f64::from(pos.y),
                    f64::from(pos.z) + 0.5,
                ),
                yaw,
            );
            let mut data = new.level_data;
            data.spawn = Some(soulshale_storage::level_dat::Spawn {
                dimension: new.key,
                pos: [pos.x, pos.y, pos.z],
                yaw,
                pitch: 0.0,
            });
            data.add_brand("soulshale", true);
            data.write(&new.folder)
                .map_err(|e| StartError::io(&new.folder, e))?;
        }
        prepare_levels(std::slice::from_mut(world));
        Ok(())
    }
}
