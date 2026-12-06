//! The players the entity tracker sends to this tick ([`Viewer`]s) and what
//! `ServerPlayer.broadcastToPlayer` reads of them.

use soulshale_config::GameMode;
use soulshale_world::entity::{EntityFlags, EntityId};
use soulshale_world::tracking::Viewer;

use super::ServerWorld;

impl ServerWorld {
    /// Fills this tick's viewers and the players that moved to another chunk (anew), and
    /// updates the players' spectator flags the tracker reads.
    pub(super) fn collect_viewers(&mut self) {
        self.viewers.clear();
        self.moved_viewers.clear();
        let (store, parts) = self.level.entities.split_parts();
        for (entity, player) in parts.iter_mut().flat_map(|p| p.players.iter_mut()) {
            // What `ServerPlayer.broadcastToPlayer` reads of the player.
            if let Some(mut e) = store.get_mut(entity) {
                let spectator = player.game_mode == GameMode::Spectator;
                e.set_flags(EntityFlags::SPECTATOR, spectator);
                e.set_flags(
                    EntityFlags::CAMERA_ELSEWHERE,
                    spectator && player.connection.camera.is_some(),
                );
                let chunks = &player.connection.chunks;
                e.set_flags(
                    EntityFlags::VIEW_FILTERED,
                    !chunks.entity_overrides.is_empty() || chunks.vanish.sees,
                );
                // A vanished player is hidden by default; seers see it through `shown`.
                if chunks.vanish.vanished {
                    e.set_flags(EntityFlags::HIDDEN_BY_DEFAULT, true);
                }
            }
            let view_center = player.chunk_view.center;
            self.viewers.push(Viewer {
                entity,
                view_center,
                view_distance: player.chunk_view.view_distance,
                sent_radius: player.connection.chunks.sent_radius(view_center),
            });
            if std::mem::take(&mut player.connection.movement.chunk_move) {
                self.moved_viewers.push(entity);
            }
        }
    }

    /// [`soulshale_world::tracking::TrackerInput::shown`]: whether a plugin told the player to
    /// see the entity with this UUID (`Player.showEntity` / `hideEntity`).
    pub(super) fn shown(
        entities: &soulshale_game::entities::Entities,
        viewer: soulshale_world::entity::EntityId,
        uuid: u128,
    ) -> Option<bool> {
        let player = entities.player(viewer)?;
        let chunks = &player.connection.chunks;
        if let Some(&shown) = chunks.entity_overrides.get(&uuid) {
            return Some(shown);
        }
        // `soulshale.command.vanish.see`: vanished players stay visible.
        if chunks.vanish.sees
            && entities
                .player_by_uuid(uuid)
                .and_then(|id| entities.player(id))
                .is_some_and(|p| p.connection.chunks.vanish.vanished)
        {
            return Some(true);
        }
        None
    }
}

impl ServerWorld {
    /// The players `entity` is shown to now: those of the last tracker update, or for an
    /// entity added since (`ChunkMap.addEntity` pairs it with the players at once) the players
    /// within its tracking range whose view holds its chunk.
    pub(crate) fn viewers_now(&self, entity: EntityId) -> Vec<EntityId> {
        if self.tracker.tracks(entity) {
            return self.tracker.seen_by(entity).to_vec();
        }
        let ents = &self.level.entities;
        let Some(e) = ents.store.get(entity) else {
            return Vec::new();
        };
        let range = f64::from(self.tracker.range(e.kind()));
        if range <= 0.0 || e.flags().contains(EntityFlags::HIDDEN_BY_DEFAULT) {
            return Vec::new();
        }
        let pos = e.pos();
        #[allow(clippy::cast_possible_truncation, reason = "block coordinates")]
        let chunk =
            soulshale_base::ChunkPos::new((pos.x.floor() as i32) >> 4, (pos.z.floor() as i32) >> 4);
        ents.all_players()
            .filter(|&(id, player)| {
                let view = Viewer {
                    entity: id,
                    view_center: player.chunk_view.center,
                    view_distance: player.chunk_view.view_distance,
                    sent_radius: 0,
                };
                id != entity
                    && view.sees_chunk(chunk)
                    && ents.store.get(id).is_some_and(|p| {
                        let (dx, dz) = (p.pos().x - pos.x, p.pos().z - pos.z);
                        dx * dx + dz * dz <= range * range
                    })
            })
            .map(|(id, _)| id)
            .collect()
    }
}
