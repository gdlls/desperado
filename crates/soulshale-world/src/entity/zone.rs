//! Zones of a tiled entity round (tile mode's entity rule): [`EntityStore::split_zones`]
//! moves the partitions of each zone's cells into a store of its own, so that zone jobs tick
//! their entities at once with the same code as a world's store; [`EntityStore::join_zones`]
//! puts everything back at the barrier.
//!
//! A zone's store numbers its own partitions from 0, in its own copy of the slot table where
//! every other entity is invisible ([`Locator::fill_from`]): a lookup of another one misses (a
//! write is an *escape*, counted; the caller's island predicate keeps the entities that reach
//! beyond their zone out of the zones). The world-wide indexes a zone reads (the players'
//! regions, the UUID index, the row order) wait in a shared read-only [`Idle`]. What a zone changes of the world-wide state (tick order, UUID index, row
//! order, removal log) is kept aside and applied at the join, zone by zone.

use std::sync::Arc;

use soulshale_base::hash::FxHashMap;

use super::store::{CELL_SHIFT, CorePart, EntityStore};
use super::{EntityId, RowOrder, SectionIndex, tick_order};

/// Vacant entity slots leased to each zone at the split (spawns during the round take them).
pub const ZONE_LEASE: usize = 256;

/// A zone job ticks no further entity while fewer leased slots than this are left
/// ([`EntityStore::zone_room`]); the rest ticks serially after the join.
pub const ZONE_MARGIN: usize = 64;

/// The world's state that zones share read-only during a round.
#[derive(Debug)]
pub(super) struct Idle {
    sections: SectionIndex,
    by_uuid: FxHashMap<u128, EntityId>,
    order: Option<Box<RowOrder>>,
}

/// A zone store's link to its world.
#[derive(Debug)]
pub(super) struct ZoneLink {
    idle: Arc<Idle>,
    /// The world's partition of each of the zone's.
    world_parts: Vec<u32>,
    /// The zone's partition of each world partition (`u32::MAX`: not the zone's).
    local_of: Vec<u32>,
    /// The zone's entities in the world's tick order: what its job ticks.
    walk: Vec<EntityId>,
    /// Tick-order slots at and above this are the zone's own tick order; below, the world's.
    slot_base: u32,
    /// World tick-order slots of entities that left the tick order (removed at the join).
    untick: Vec<u32>,
    /// Spawned and despawned entities, for the world's row order.
    pub(super) spawned: Vec<EntityId>,
    pub(super) despawned: Vec<EntityId>,
    /// Despawned entities with the UUID the world's index may have them under.
    pub(super) unindexed: Vec<(EntityId, u128)>,
    /// The section index's counts per type at the split.
    start_totals: Vec<u32>,
    /// Writes the zone wanted outside itself.
    escapes: u32,
}

impl EntityStore {
    /// Splits off one store per zone with the partitions of its cells (made if missing), for a
    /// tiled round; `zones` must not share cells, and zones without cells are skipped. Each
    /// zone's store needs [`Self::fill_zone_rows`] before its first use. Until
    /// [`Self::join_zones`] takes them back, this store holds nothing but its slot table and
    /// must not be used.
    /// Does nothing unless the store is partitioned.
    pub fn split_zones(&mut self, zones: &[Vec<(i32, i32)>]) -> Vec<EntityStore> {
        if self.order.is_none() || self.zone.is_some() {
            return Vec::new();
        }
        for &cell in zones.iter().flatten() {
            self.part_of_cell(cell);
        }
        let slot_base = u32::try_from(self.tick_order.len()).unwrap_or(u32::MAX);
        // Per world partition: its zone and its number there.
        let mut owner: Vec<Option<(usize, u32)>> = vec![None; self.parts.len()];
        let mut stores = Vec::with_capacity(zones.len());
        let mut world_parts = Vec::with_capacity(zones.len());
        for cells in zones {
            let mut zone = EntityStore {
                parts: Vec::new(),
                sections: self.sections.zone_index(),
                next_seq: self.next_seq,
                ..EntityStore::default()
            };
            let mut mine = Vec::new();
            for &cell in cells {
                let Some(&p) = self.cells.get(&cell) else {
                    continue;
                };
                if owner[p as usize].is_some() {
                    continue;
                }
                let local = u32::try_from(zone.parts.len()).unwrap_or(u32::MAX);
                owner[p as usize] = Some((stores.len(), local));
                zone.parts.push(std::mem::take(&mut self.parts[p as usize]));
                zone.cells.insert(cell, local);
                mine.push(p);
                self.drain_cell(cell, &mut zone);
            }
            if zone.parts.is_empty() {
                continue;
            }
            stores.push(zone);
            world_parts.push(mine);
        }
        for zone in &mut stores {
            zone.rows = self.rows.zone_lease(ZONE_LEASE);
        }
        let mut walks: Vec<Vec<EntityId>> = vec![Vec::new(); stores.len()];
        for id in self.tick_order.ids() {
            if let Some(loc) = self.rows.get(id)
                && let Some(&Some((z, _))) = owner.get(loc.part as usize)
            {
                walks[z].push(id);
            }
        }
        let idle = Arc::new(Idle {
            sections: std::mem::take(&mut self.sections),
            by_uuid: std::mem::take(&mut self.by_uuid),
            order: self.order.take(),
        });
        for (z, ((zone, world_parts), walk)) in
            stores.iter_mut().zip(world_parts).zip(walks).enumerate()
        {
            let local_of = owner
                .iter()
                .map(|o| match o {
                    Some((owner, local)) if *owner == z => *local,
                    _ => u32::MAX,
                })
                .collect();
            zone.zone = Some(Box::new(ZoneLink {
                idle: Arc::clone(&idle),
                world_parts,
                local_of,
                walk,
                slot_base,
                untick: Vec::new(),
                spawned: Vec::new(),
                despawned: Vec::new(),
                unindexed: Vec::new(),
                start_totals: zone.sections.totals().to_vec(),
                escapes: 0,
            }));
        }
        stores
    }

    /// Moves the sections and the ticking chunks of `cell` into `zone`.
    fn drain_cell(&mut self, (cx, cz): (i32, i32), zone: &mut EntityStore) {
        let side = 1 << CELL_SHIFT;
        for x in (cx << CELL_SHIFT)..(cx << CELL_SHIFT) + side {
            for z in (cz << CELL_SHIFT)..(cz << CELL_SHIFT) + side {
                self.sections.drain_chunk(x, z, &mut zone.sections);
                if self.ticking_chunks.contains(&(x, z)) {
                    zone.ticking_chunks.insert((x, z));
                }
            }
        }
    }

    /// Takes the zones of [`Self::split_zones`] back, zone by zone: their partitions return,
    /// then what they changed of the world-wide state (entities that started ticking go to the
    /// end of the tick order, zone after zone). Returns the zones' escapes.
    pub fn join_zones(&mut self, zones: Vec<EntityStore>) -> u32 {
        let mut idle = None;
        let mut zones: Vec<(EntityStore, ZoneLink)> = zones
            .into_iter()
            .filter_map(|mut z| {
                let link = *z.zone.take()?;
                Some((z, link))
            })
            .collect();
        for (_, link) in &mut zones {
            // Every clone but one goes, so that the last one can be unwrapped.
            let shared = std::mem::replace(&mut link.idle, Arc::new(Idle::empty()));
            if idle.is_none() {
                idle = Some(shared);
            }
        }
        let Some(idle) = idle else {
            return 0;
        };
        #[allow(
            clippy::expect_used,
            reason = "zone links are private and every one was taken above"
        )]
        let idle = Arc::try_unwrap(idle).expect("zone idle state still shared");
        self.sections = idle.sections;
        self.by_uuid = idle.by_uuid;
        self.order = idle.order;
        let mut escapes = 0;
        for (zone, link) in zones {
            escapes += link.escapes;
            self.join_zone(zone, &link);
        }
        escapes
    }

    fn join_zone(&mut self, mut zone: EntityStore, link: &ZoneLink) {
        let rows = std::mem::take(&mut zone.rows);
        for (part, &p) in std::mem::take(&mut zone.parts)
            .into_iter()
            .zip(&link.world_parts)
        {
            for &id in &part.core.id {
                self.rows.adopt(&rows, id, p);
            }
            if let Some(slot) = self.parts.get_mut(p as usize) {
                *slot = part;
            }
        }
        self.rows.take_back(&rows);
        self.sections
            .absorb(std::mem::take(&mut zone.sections), &link.start_totals);
        for &slot in &link.untick {
            self.tick_order.remove(slot);
        }
        for id in zone.tick_order.ids() {
            let slot = self.tick_order.push(id);
            if let Some(loc) = self.loc(id)
                && let Some(s) = self
                    .parts
                    .get_mut(loc.part as usize)
                    .and_then(|p| p.order_slot.get_mut(loc.row as usize))
            {
                *s = slot;
            }
        }
        for &(id, uuid) in &link.unindexed {
            self.unindex_uuid(id, uuid);
        }
        for (uuid, id) in zone.by_uuid.drain() {
            self.index_uuid(id, uuid);
        }
        for (uuid, count) in zone.duplicates.drain() {
            let own = self.duplicates.entry(uuid).or_insert(0);
            *own = own.saturating_add(count);
        }
        if let Some(order) = &mut self.order {
            for &id in &link.spawned {
                order.push(id);
            }
            for &id in &link.despawned {
                order.remove(id);
            }
        }
        self.removed.append(&mut zone.removed);
        self.next_seq = self.next_seq.max(zone.next_seq);
    }

    /// Fills a zone's slot table from its world's store (on the zone's job, before its
    /// first lookup): the zone's entities with its partitions, every other one invisible.
    pub fn fill_zone_rows(&mut self, world: &EntityStore) {
        if let Some(link) = &self.zone {
            let local_of = &link.local_of;
            self.rows.fill_from(&world.rows, |p| {
                local_of.get(p as usize).copied().filter(|&l| l != u32::MAX)
            });
        }
    }

    /// Whether this is a zone's store ([`Self::split_zones`]).
    #[inline]
    pub fn is_zone(&self) -> bool {
        self.zone.is_some()
    }

    /// A zone's entities in the world's tick order, taken (empty for a world's store).
    pub fn take_zone_walk(&mut self) -> Vec<EntityId> {
        self.zone
            .as_mut()
            .map(|z| std::mem::take(&mut z.walk))
            .unwrap_or_default()
    }

    /// The cells with partitions while partitioned.
    pub fn cells(&self) -> impl Iterator<Item = ((i32, i32), &CorePart)> + '_ {
        self.cells
            .iter()
            .filter_map(|(&cell, &p)| Some((cell, self.parts.get(p as usize)?)))
    }

    /// The world's partitions a zone's store holds.
    pub fn zone_parts(&self) -> &[u32] {
        self.zone.as_ref().map_or(&[], |z| &z.world_parts)
    }

    /// Leased entity slots a zone has left for spawns (`usize::MAX` for a world's store); its
    /// job stops below [`ZONE_MARGIN`].
    #[inline]
    pub fn zone_room(&self) -> usize {
        self.rows.lease_left()
    }

    /// Writes a zone wanted outside itself so far.
    pub fn zone_escapes(&self) -> u32 {
        self.zone.as_ref().map_or(0, |z| z.escapes)
    }

    /// A lookup that missed: in a zone's store, an entity outside the zone counts as an
    /// escape.
    #[cold]
    pub(super) fn miss(&mut self, id: EntityId) -> Option<super::EntityMut<'_>> {
        if let Some(zone) = &mut self.zone
            && self.rows.is_foreign(id)
        {
            zone.escapes += 1;
        }
        None
    }

    /// The world's UUID index, read from a zone's store.
    #[inline]
    pub(super) fn idle_by_uuid(&self, uuid: u128) -> Option<EntityId> {
        self.zone.as_ref()?.idle.by_uuid.get(&uuid).copied()
    }

    /// The world's row order, read from a zone's store.
    #[inline]
    pub(super) fn idle_order(&self) -> Option<&RowOrder> {
        self.zone.as_ref()?.idle.order.as_deref()
    }

    /// The world's section index (its player regions), read from a zone's store.
    #[inline]
    pub(super) fn idle_sections(&self) -> Option<&SectionIndex> {
        Some(&self.zone.as_ref()?.idle.sections)
    }

    /// Appends `id` to the tick order and returns its slot (a zone's own order above the
    /// world's slots).
    #[inline]
    pub(super) fn order_push(&mut self, id: EntityId) -> u32 {
        let slot = self.tick_order.push(id);
        match &self.zone {
            None => slot,
            Some(zone) => slot.saturating_add(zone.slot_base),
        }
    }

    /// Takes the entity in `slot` out of the tick order (no-op for [`tick_order::NONE`]); a
    /// zone defers the world's slots to the join.
    #[inline]
    pub(super) fn order_remove(&mut self, slot: u32) {
        match &mut self.zone {
            None => self.tick_order.remove(slot),
            Some(_) if slot == tick_order::NONE => {}
            Some(zone) if slot >= zone.slot_base => self.tick_order.remove(slot - zone.slot_base),
            Some(zone) => zone.untick.push(slot),
        }
    }
}

impl Idle {
    fn empty() -> Idle {
        Idle {
            sections: SectionIndex::default(),
            by_uuid: FxHashMap::default(),
            order: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use soulshale_base::{SectionPos, Vec3};
    use soulshale_data::entity::ids;

    use super::super::{EntityId, EntityStore, NetworkId, NewEntity};

    /// A partitioned store with entities in cells (0, 0), (1, 0) and (3, 0); all chunks tick.
    fn world() -> EntityStore {
        let mut store = EntityStore::new();
        store.partition();
        for x in 0..16 {
            for z in 0..4 {
                store.set_chunk_ticking(x, z, true);
            }
        }
        for (i, x) in [1.0, 2.0, 3.0, 70.0, 71.0, 72.0, 200.0, 201.0]
            .into_iter()
            .enumerate()
        {
            spawn(&mut store, u128::try_from(i).unwrap_or(0), x);
        }
        store
    }

    fn spawn(store: &mut EntityStore, uuid: u128, x: f64) {
        let pos = Vec3::new(x, 64.0, 5.0);
        let part = store.part_at(pos);
        let new = NewEntity::new(
            ids::ZOMBIE,
            NetworkId(i32::try_from(uuid).unwrap_or(0)),
            uuid,
            pos,
        );
        store.spawn_in(part, new, |_| 0);
    }

    fn by(store: &EntityStore, uuid: u128) -> EntityId {
        store.by_uuid(uuid).expect("entity")
    }

    /// The changes of zone 0 (cell (0, 0)) and zone 1 (cell (1, 0)).
    fn zone0(store: &mut EntityStore) {
        let id = by(store, 0);
        store
            .get_mut(id)
            .expect("own")
            .set_pos(Vec3::new(20.0, 64.0, 5.0));
        let gone = by(store, 1);
        store.despawn(gone);
        spawn(store, 100, 4.0);
    }

    fn zone1(store: &mut EntityStore) {
        store.despawn(by(store, 3));
        let id = by(store, 4);
        store
            .get_mut(id)
            .expect("own")
            .set_pos(Vec3::new(75.0, 80.0, 5.0));
    }

    fn uuids(store: &EntityStore, ids: impl Iterator<Item = EntityId>) -> Vec<u128> {
        ids.map(|id| store.get(id).expect("live").uuid()).collect()
    }

    #[test]
    fn a_split_round_ends_like_the_same_changes_without_zones() {
        let mut serial = world();
        zone0(&mut serial);
        zone1(&mut serial);

        let mut split = world();
        let mut zones = split.split_zones(&[vec![(0, 0)], vec![(1, 0)]]);
        for zone in &mut zones {
            zone.fill_zone_rows(&split);
        }
        assert_eq!(zones.len(), 2);
        let walk = zones[0].take_zone_walk();
        assert_eq!(uuids(&zones[0], walk.into_iter()), [0, 1, 2]);
        // A zone does not see entities outside itself.
        let idle = by(&zones[0], 6);
        assert!(zones[0].get(idle).is_none());
        assert!(zones[0].get_mut(idle).is_none());
        assert_eq!(zones[0].zone_escapes(), 1);
        let (first, second) = zones.split_at_mut(1);
        zone0(&mut first[0]);
        zone1(&mut second[0]);
        assert_eq!(split.join_zones(zones), 1);

        assert_eq!(split.len(), serial.len());
        let mut cursor = split.tick_cursor();
        let mut order = Vec::new();
        while let Some(id) = split.next_to_tick(&mut cursor) {
            order.push(id);
        }
        let mut cursor = serial.tick_cursor();
        let mut expected = Vec::new();
        while let Some(id) = serial.next_to_tick(&mut cursor) {
            expected.push(id);
        }
        assert_eq!(
            uuids(&split, order.into_iter()),
            uuids(&serial, expected.into_iter())
        );
        let mut rows = uuids(&split, split.ids());
        rows.sort_unstable();
        let mut serial_rows = uuids(&serial, serial.ids());
        serial_rows.sort_unstable();
        assert_eq!(rows, serial_rows);
        for uuid in [0, 2, 4, 5, 6, 7, 100] {
            let (a, b) = (by(&split, uuid), by(&serial, uuid));
            let (a, b) = (split.get(a).expect("a"), serial.get(b).expect("b"));
            assert_eq!(a.pos(), b.pos());
            let section = a.section();
            assert_eq!(
                uuids(
                    &split,
                    split.sections().in_section(section, false).iter().copied()
                ),
                uuids(
                    &serial,
                    serial.sections().in_section(section, false).iter().copied()
                ),
            );
        }
        assert!(split.by_uuid(1).is_none() && split.by_uuid(3).is_none());
        assert_eq!(split.removed().len(), serial.removed().len());
        assert_eq!(
            split
                .sections()
                .in_section(SectionPos::new(4, 5, 0), false)
                .len(),
            1
        );
        // Another round reuses the slots given back.
        let mut zones = split.split_zones(&[vec![(0, 0)]]);
        for zone in &mut zones {
            zone.fill_zone_rows(&split);
        }
        assert_eq!(split.join_zones(zones), 0);
        assert_eq!(split.len(), serial.len());
    }
}
