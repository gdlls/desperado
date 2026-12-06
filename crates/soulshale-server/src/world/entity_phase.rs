//! The entry of a world's entity phase.

use super::ServerWorld;
use crate::global::Global;

impl ServerWorld {
    /// The tiled rounds of the entity phase run so far, the entity ticks they ran and the
    /// writes their zones wanted outside themselves (`performance.region-threading.entities`).
    pub fn entity_zones(&self) -> (u64, u64, u64) {
        let zones = &self.mobs.zones;
        (zones.rounds, zones.ticks, zones.escapes)
    }

    /// The game events and block contacts of the players' ticks, then the level events,
    /// sounds and particles they made: Vanilla sends those in the connection tick, after this
    /// tick's broadcast.
    pub(super) fn after_player_ticks(&mut self, global: &Global) {
        self.post_player_game_events();
        crate::world_updates::WorldUpdates::send_events(&mut self.level, global, self.id);
    }

    /// `entityTickList.forEach(tickNonPassenger)`: every entity in tick order; players move
    /// through their packets.
    pub(super) fn tick_entities(&mut self, global: &Global) {
        self.mobs
            .tick_dragon_fight(&mut self.level, &mut self.survival, global, &self.dimension);
        let items = crate::mobs::ItemTick {
            settings: crate::blocks::ItemSettings {
                lifetime: i16::try_from(self.rules.items.despawn_ticks).unwrap_or(i16::MAX),
                merge_radius: self.rules.items.merge_radius,
                idle_interval: self.rules.items.idle_interval,
            },
        };
        let region = &self.rules.region_threading;
        let tiles = (region.enabled && region.entities).then(|| crate::mobs::zones::ZoneRules {
            tile_size: i32::from(region.tile_size),
        });
        // The tiles need the entities in cell partitions; they stay partitioned when the rule
        // goes off again (the same behaviour, see `Entities::set_partitioned`).
        if tiles.is_some() && !self.level.entities.is_partitioned() {
            self.level.entities.set_partitioned(true);
        }
        self.mobs.tick_entities(
            &mut self.level,
            &mut self.survival,
            global,
            &self.dimension,
            items,
            tiles,
        );
        // `ServerPlayer.tick`'s `wardenSpawnTracker.tick()`, before the block entities.
        crate::survival::WorldSurvival::tick_warden_spawn_trackers(&mut self.level.entities);
    }
}
