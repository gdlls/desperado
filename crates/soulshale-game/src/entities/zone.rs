//! Zones of a tiled entity round for [`Entities`]: [`Entities::split_zones`] gives each zone
//! its cells' partitions (core rows, kind data and side state) as entities of its own, so that
//! zone jobs tick them with the same code as a world's; [`Entities::join_zones`] puts them back
//! at the barrier (see `soulshale_world::entity::EntityStore::split_zones`).
//!
//! A zone sees only its own entities (with the players in its cells). The world-wide state a zone needs to read during its
//! entities' ticks is copied (players by UUID) or empty (riding, leashes, NPCs, POI, raids,
//! plugin goals): the island predicate keeps entities that depend on it out of the zones. What
//! a zone adds to world-wide logs and indexes goes back at the join, zone after zone.

use soulshale_base::hash::FxHashSet;
use soulshale_data::entity::{EntityTypeId, ids};
use soulshale_world::entity::{CELL_SHIFT, EntityId, Removed};

use super::part::KindStore;
use super::{Entities, KindPart};

/// A zone's link to its world.
#[derive(Debug)]
pub(crate) struct KindZone {
    /// Spawned and despawned entities, for the world's kind row orders.
    pub(super) spawned: Vec<(EntityId, EntityTypeId)>,
    pub(super) despawned: Vec<(EntityId, EntityTypeId)>,
    /// Despawned entities whose network ids the world's index may have.
    network_gone: Vec<Removed>,
}

impl KindZone {
    /// Records a despawned entity for the world's network id index.
    pub(super) fn network_gone(&mut self, removed: Removed) {
        self.network_gone.push(removed);
    }
}

impl Entities {
    /// Splits off one [`Entities`] per zone (cells as in
    /// `EntityStore::split_zones`); empty unless partitioned. Until [`Self::join_zones`] takes
    /// them back, these entities hold nothing and must not be used.
    pub fn split_zones(&mut self, zones: &[Vec<(i32, i32)>]) -> Vec<Entities> {
        if self.kind_orders.is_none() || self.zone.is_some() {
            return Vec::new();
        }
        self.lend_players_to(zones);
        let stores = self.store.split_zones(zones);
        let need = stores
            .iter()
            .flat_map(soulshale_world::entity::EntityStore::zone_parts)
            .map(|&p| p as usize + 1)
            .max()
            .unwrap_or(0);
        if self.parts.len() < need {
            self.parts.resize_with(need, KindPart::default);
        }
        let parts: Vec<Vec<KindPart>> = stores
            .iter()
            .map(|s| {
                s.zone_parts()
                    .iter()
                    .map(|&p| std::mem::take(&mut self.parts[p as usize]))
                    .collect()
            })
            .collect();
        stores
            .into_iter()
            .zip(parts)
            .map(|(store, parts)| Entities {
                minecart_improvements: self.minecart_improvements,
                item_obfuscation: self.item_obfuscation,
                game_time: self.game_time,
                day_time: self.day_time,
                store,
                parts,
                players_by_uuid: self.players_by_uuid.clone(),
                zone: Some(Box::new(KindZone {
                    spawned: Vec::new(),
                    despawned: Vec::new(),
                    network_gone: Vec::new(),
                })),
                ..Entities::default()
            })
            .collect()
    }

    /// Fills a zone's slot table from its world's entities (on the zone's job, before its
    /// first use).
    pub fn fill_zone_rows(&mut self, world: &Entities) {
        self.store.fill_zone_rows(&world.store);
    }

    /// Takes the zones of [`Self::split_zones`] back, zone by zone. Returns their escapes
    /// (writes they wanted outside themselves).
    pub fn join_zones(&mut self, zones: Vec<Entities>) -> u32 {
        let mut stores = Vec::with_capacity(zones.len());
        let mut rest = Vec::with_capacity(zones.len());
        for mut zone in zones {
            let Some(link) = zone.zone.take() else {
                continue;
            };
            let world_parts = zone.store.zone_parts().to_vec();
            stores.push(std::mem::take(&mut zone.store));
            rest.push((zone, link, world_parts));
        }
        let escapes = self.store.join_zones(stores);
        for (zone, link, world_parts) in rest {
            self.join_zone(zone, &link, &world_parts);
        }
        for id in std::mem::take(&mut self.zone_players) {
            self.move_to_part(id, 0);
        }
        escapes
    }

    fn join_zone(&mut self, mut zone: Entities, link: &KindZone, world_parts: &[u32]) {
        for (part, &p) in std::mem::take(&mut zone.parts).into_iter().zip(world_parts) {
            if let Some(slot) = self.parts.get_mut(p as usize) {
                *slot = part;
            }
        }
        if let Some(orders) = &mut self.kind_orders {
            for &(id, kind) in &link.spawned {
                if let Some(order) = KindStore::of(kind).and_then(|s| orders.get_mut(s as usize)) {
                    order.push(id);
                }
            }
            for &(id, kind) in &link.despawned {
                if let Some(order) = KindStore::of(kind).and_then(|s| orders.get_mut(s as usize)) {
                    order.remove(id);
                }
            }
        }
        for removed in &link.network_gone {
            let net = removed.network_id.0;
            if self.by_network_id.get(&net) == Some(&removed.id) {
                self.by_network_id.remove(&net);
                if removed.kind == ids::ENDER_DRAGON {
                    for i in 1..=8 {
                        self.by_network_id.remove(&net.wrapping_add(i));
                    }
                }
            }
        }
        self.by_network_id.extend(zone.by_network_id.drain());
        self.destroyed.append(&mut zone.destroyed);
        self.npcs_gone.append(&mut zone.npcs_gone);
        self.equipment_updates.append(&mut zone.equipment_updates);
        self.projectile_spawned.append(&mut zone.projectile_spawned);
        self.waypoint_mobs.extend(zone.waypoint_mobs.drain());
        self.waypoint_retrack.extend(zone.waypoint_retrack.drain());
    }

    /// Moves the players in the cells of `zones` into their cells' partitions: a zone owns
    /// them for the round (outside tiled rounds they stay in partition 0).
    fn lend_players_to(&mut self, zones: &[Vec<(i32, i32)>]) {
        let cells: FxHashSet<(i32, i32)> = zones.iter().flatten().copied().collect();
        let mut lent = std::mem::take(&mut self.zone_players);
        lent.clear();
        lent.extend(self.all_players().map(|(id, _)| id).filter(|&id| {
            self.store.get(id).is_some_and(|e| {
                let s = e.section();
                cells.contains(&(s.x >> CELL_SHIFT, s.z >> CELL_SHIFT))
            })
        }));
        for &id in &lent {
            if let Some(to) = self.store.home_of(id) {
                self.move_to_part(id, to);
            }
        }
        self.zone_players = lent;
    }

    /// Adds to `out` the entities linked beyond themselves through world-wide state a zone
    /// does not carry: riders and their vehicles, leashed entities and their holders, NPCs and
    /// mobs with plugin goals. A tiled round leaves them to the serial walk.
    pub fn linked_entities(&self, out: &mut FxHashSet<EntityId>) {
        out.extend(self.riding.vehicle.iter().flat_map(|(&a, &b)| [a, b]));
        out.extend(self.leashes.iter().flat_map(|(&a, &b)| [a, b]));
        out.extend(self.npcs.keys().copied());
        out.extend(self.plugin_goals.mobs());
    }

    /// Whether these are a zone's entities ([`Self::split_zones`]).
    #[inline]
    pub fn is_zone(&self) -> bool {
        self.zone.is_some()
    }
}
