//! The entity store: core columns in partitions, a locator from id to partition and row, the
//! tick order, the section index and the UUID index.
//!
//! **Partitions.** The rows of the entities live in partitions ([`CorePart`]). A world without
//! the tile mode's entity rule has exactly one partition, and everything behaves as one dense
//! store. The locator ([`Loc`]) names each entity's partition and row; ids stay stable when an
//! entity moves between partitions.

use soulshale_base::hash::{FxHashMap, FxHashSet};
use soulshale_base::{Aabb, Vec3};

use super::cells::cell_of;
use super::locator::Locator;
use super::sections::Subset;
use super::tick_order::{self, TickCursor, TickOrder};
use super::zone::ZoneLink;
use super::{
    CoreColumns, Dimensions, EntityFlags, EntityId, EntityMut, EntityRef, NO_SEQ, NewEntity, Pose,
    Removed, RowOrder, SectionIndex, class_of, section_of,
};
use crate::entity::KindSet;
use soulshale_data::entity::EntityTypeId;

/// Where an entity's data is: its partition, its row there, and its kind with its row in
/// the kind store (copies of the core columns, so a lookup by id needs no column read).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Loc {
    /// The partition.
    pub part: u32,
    /// The row in the partition's columns.
    pub row: u32,
    /// The row in the kind store (as [`CoreColumns::kind_row`]).
    pub kind_row: u32,
    /// The kind.
    pub kind: EntityTypeId,
}

/// One partition of the store: the core columns of its entities and their tick order.
#[derive(Debug, Default)]
pub struct CorePart {
    pub(super) core: CoreColumns,
    /// Slot in the tick order per row, [`tick_order::NONE`] while not ticking.
    pub(super) order_slot: Vec<u32>,
}

impl CorePart {
    /// The core columns of the partition, for sweeps. Change entities through
    /// [`EntityStore::get_mut`].
    #[inline]
    pub fn columns(&self) -> &CoreColumns {
        &self.core
    }

    fn shrink_to_fit(&mut self) {
        self.core.shrink_to_fit();
        self.order_slot.shrink_to_fit();
    }
}

/// All entities as one run of rows, for sweeps that index rows (the tracker): the columns of
/// a world with one partition, or a copy of all partitions' columns one after the other.
#[derive(Clone, Copy, Debug)]
pub struct FlatRows<'a> {
    /// The columns.
    pub core: &'a CoreColumns,
    store: &'a EntityStore,
}

impl FlatRows<'_> {
    /// The flat row of `id`.
    #[inline]
    pub fn row(&self, id: EntityId) -> Option<usize> {
        match &self.store.order {
            None => Some(self.store.loc(id)?.row as usize),
            Some(order) => Some(order.position(id)? as usize),
        }
    }

    /// The store the rows are of.
    #[inline]
    pub fn store(&self) -> &EntityStore {
        self.store
    }
}

/// Room for [`EntityStore::flat_rows`] of a world with several partitions.
#[derive(Debug, Default)]
pub struct FlatScratch {
    core: CoreColumns,
}

/// The entities of one world.
#[derive(Debug)]
pub struct EntityStore {
    pub(super) rows: Locator,
    /// Never empty: partition 0 always exists.
    pub(super) parts: Vec<CorePart>,
    pub(super) sections: SectionIndex,
    pub(super) removed: Vec<Removed>,
    /// Chunks whose entities tick (Vanilla's `Visibility.TICKING`), set by the world: only
    /// entities in these chunks are in the tick order.
    pub(super) ticking_chunks: FxHashSet<(i32, i32)>,
    /// UUID → entity (`EntityLookup.byUuid`). With duplicate UUIDs it names one of them.
    pub(super) by_uuid: FxHashMap<u128, EntityId>,
    /// How many live entities with a UUID `by_uuid` does *not* name, per UUID; only UUIDs that
    /// actually occur more than once have an entry, so an empty map means no scan ever runs.
    pub(super) duplicates: FxHashMap<u128, u32>,
    /// The next `tick_seq`.
    pub(super) next_seq: u64,
    /// The tick order of all partitions.
    pub(super) tick_order: TickOrder,
    /// With the entities in cell partitions: the order of the rows of a store with one
    /// partition ([`RowOrder`]); `None` with one partition.
    pub(super) order: Option<Box<RowOrder>>,
    /// Cell (chunk x and z `>> CELL_SHIFT`) → its partition, while partitioned.
    pub(super) cells: FxHashMap<(i32, i32), u32>,
    /// A zone's link to its world while split off; `None` for a world's store.
    pub(super) zone: Option<Box<ZoneLink>>,
}

/// Chunks per cell side as a shift: a cell is 4 × 4 chunks.
pub const CELL_SHIFT: i32 = 2;

impl Default for EntityStore {
    fn default() -> Self {
        EntityStore {
            rows: Locator::default(),
            parts: vec![CorePart::default()],
            sections: SectionIndex::default(),
            removed: Vec::new(),
            ticking_chunks: FxHashSet::default(),
            by_uuid: FxHashMap::default(),
            duplicates: FxHashMap::default(),
            next_seq: 0,
            tick_order: TickOrder::default(),
            order: None,
            cells: FxHashMap::default(),
            zone: None,
        }
    }
}

impl EntityStore {
    /// An empty store.
    pub fn new() -> EntityStore {
        EntityStore::default()
    }

    /// Gives back the room of removed entities (for a world nobody plays in).
    pub fn shrink_to_fit(&mut self) {
        for part in &mut self.parts {
            part.shrink_to_fit();
        }
        self.sections.shrink_to_fit();
        self.tick_order.shrink_to_fit();
        self.rows.shrink_to_fit();
        self.removed.shrink_to_fit();
        self.ticking_chunks.shrink_to_fit();
        self.by_uuid.shrink_to_fit();
        self.duplicates.shrink_to_fit();
    }

    /// Number of entities.
    #[inline]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Whether the store is empty.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Whether `id` refers to a live entity.
    #[inline]
    pub fn contains(&self, id: EntityId) -> bool {
        self.rows.contains(id)
    }

    /// Where `id` lives; [`Loc::part`] indexes [`Self::parts`] (a zone's store does not see
    /// entities outside the zone).
    #[inline]
    pub fn loc(&self, id: EntityId) -> Option<Loc> {
        self.rows.get(id)
    }

    /// The partitions; [`Loc::part`] indexes them.
    #[inline]
    pub fn parts(&self) -> &[CorePart] {
        &self.parts
    }

    /// The core columns of a world with one partition, for sweeps (`None` with several).
    /// Change entities through [`Self::get_mut`].
    #[inline]
    pub fn single_part(&self) -> Option<&CoreColumns> {
        match self.parts.as_slice() {
            [part] => Some(&part.core),
            _ => None,
        }
    }

    /// All entities as one run of rows ([`FlatRows`]); with several partitions their columns
    /// are copied into `scratch` one after the other.
    pub fn flat_rows<'a>(&'a self, scratch: &'a mut FlatScratch) -> FlatRows<'a> {
        let Some(order) = &self.order else {
            return FlatRows {
                core: &self.parts[0].core,
                store: self,
            };
        };
        let core = &mut scratch.core;
        core.clear();
        for &id in order.ids() {
            if let Some(loc) = self.loc(id)
                && let Some(part) = self.parts.get(loc.part as usize)
            {
                core.push_row_of(&part.core, loc.row as usize);
            }
        }
        FlatRows { core, store: self }
    }

    /// The ids of all entities in row order: the order the rows were added in, a removal
    /// moving the last row into its place (with several partitions: [`RowOrder`]).
    pub fn ids(&self) -> impl DoubleEndedIterator<Item = EntityId> + '_ {
        self.id_slice().iter().copied()
    }

    fn id_slice(&self) -> &[EntityId] {
        match &self.order {
            Some(order) => order.ids(),
            None => match self.idle_order() {
                Some(order) => order.ids(),
                None => &self.parts[0].core.id,
            },
        }
    }

    /// The entity in the last row ([`Self::ids`]).
    pub fn last_row(&self) -> Option<EntityId> {
        self.id_slice().last().copied()
    }

    /// The entity with `uuid` in the last row that has it ([`Self::ids`]).
    pub fn last_with_uuid(&self, uuid: u128) -> Option<EntityId> {
        self.id_slice()
            .iter()
            .rev()
            .copied()
            .find(|&id| self.get(id).is_some_and(|e| e.uuid() == uuid))
    }

    /// Whether the entities live in cell partitions (tile mode's entity rule).
    #[inline]
    pub fn is_partitioned(&self) -> bool {
        self.order.is_some() || self.zone.is_some()
    }

    /// The row order of a world with one partition ([`RowOrder`]); `None` with one partition.
    #[inline]
    pub fn row_order(&self) -> Option<&RowOrder> {
        self.order.as_deref().or_else(|| self.idle_order())
    }

    /// The entity with a UUID (`getEntity(UUID)`), through the index.
    #[inline]
    pub fn by_uuid(&self, uuid: u128) -> Option<EntityId> {
        match self.by_uuid.get(&uuid) {
            Some(&id) => Some(id),
            None => self.idle_by_uuid(uuid),
        }
    }

    /// The section index.
    #[inline]
    pub fn sections(&self) -> &SectionIndex {
        &self.sections
    }

    /// Read access to one entity.
    #[inline]
    pub fn get(&self, id: EntityId) -> Option<EntityRef<'_>> {
        let loc = self.loc(id)?;
        Some(EntityRef {
            core: &self.parts.get(loc.part as usize)?.core,
            row: loc.row as usize,
        })
    }

    /// Read access to one entity, with where it lives.
    #[inline]
    pub fn get_at(&self, id: EntityId) -> Option<(EntityRef<'_>, Loc)> {
        let loc = self.loc(id)?;
        Some((
            EntityRef {
                core: &self.parts.get(loc.part as usize)?.core,
                row: loc.row as usize,
            },
            loc,
        ))
    }

    /// Write access to one entity. In a zone's store only to the zone's entities (a miss for
    /// another one counts as an escape).
    #[inline]
    pub fn get_mut(&mut self, id: EntityId) -> Option<EntityMut<'_>> {
        let Some(loc) = self.loc(id) else {
            return self.miss(id);
        };
        Some(EntityMut {
            store: self,
            part: loc.part as usize,
            row: loc.row as usize,
        })
    }

    /// The partition a new entity at `pos` goes into ([`Self::spawn_in`]): its cell's while
    /// partitioned (made if missing), else the only one.
    pub fn part_at(&mut self, pos: Vec3) -> u32 {
        if self.order.is_none() && self.zone.is_none() {
            return 0;
        }
        self.part_of_cell(cell_of(section_of(pos)))
    }

    /// The partition of a cell, made if missing (partition 0 is no cell's). A zone's store
    /// makes none: a cell outside the zone gets its first partition until the join.
    pub(super) fn part_of_cell(&mut self, cell: (i32, i32)) -> u32 {
        if self.zone.is_some() {
            return self.cells.get(&cell).copied().unwrap_or(0);
        }
        let parts = &mut self.parts;
        *self.cells.entry(cell).or_insert_with(|| {
            parts.push(CorePart::default());
            u32::try_from(parts.len() - 1).unwrap_or(u32::MAX)
        })
    }

    /// Adds an entity and appends it to the tick order. `kind_row` gets the new id and returns
    /// the entity's row in its kind store (e.g. `|id| players.push(id, data)`). It goes into
    /// partition 0; see [`Self::spawn_in`].
    pub fn spawn(&mut self, new: NewEntity, kind_row: impl FnOnce(EntityId) -> u32) -> EntityId {
        self.spawn_in(0, new, kind_row)
    }

    /// [`Self::spawn`] into partition `part` (from [`Self::part_at`]; partition 0 if it does
    /// not exist).
    pub fn spawn_in(
        &mut self,
        part: u32,
        new: NewEntity,
        kind_row: impl FnOnce(EntityId) -> u32,
    ) -> EntityId {
        let part = if (part as usize) < self.parts.len() {
            part
        } else {
            0
        };
        #[allow(
            clippy::expect_used,
            reason = "u32 rows: four billion live entries exceed any memory first"
        )]
        let row = u32::try_from(self.parts[part as usize].core.len()).expect("entity store full");
        #[allow(
            clippy::expect_used,
            reason = "a world's table grows; a zone stops ticking while fewer than \
                      `ZONE_MARGIN` of its leased slots are left"
        )]
        let id = self
            .rows
            .insert(Loc {
                part,
                row,
                kind_row: 0,
                kind: new.kind,
            })
            .expect("zone lease exhausted");
        if let Some(order) = &mut self.order {
            order.push(id);
        } else if let Some(zone) = &mut self.zone {
            zone.spawned.push(id);
        }
        let dims = Dimensions::of(new.kind);
        let section = section_of(new.pos);
        let aabb = dims.bounding_box(new.pos);
        // `addEntity`: it starts ticking if its section ticks.
        let ticking = self.ticking_chunks.contains(&(section.x, section.z));
        let seq = if ticking { self.take_seq() } else { NO_SEQ };
        let slot = if ticking {
            self.order_push(id)
        } else {
            tick_order::NONE
        };
        let part = &mut self.parts[part as usize];
        let core = &mut part.core;
        core.id.push(id);
        core.network_id.push(new.network_id);
        core.uuid.push(new.uuid);
        core.kind.push(new.kind);
        let kind_row = kind_row(id);
        core.kind_row.push(kind_row);
        self.rows.update(id, |loc| loc.kind_row = kind_row);
        core.pos.push(new.pos);
        core.old_pos.push(new.pos);
        core.velocity.push(new.velocity);
        core.rot.push(new.rot);
        core.dims.push(dims);
        core.aabb.push(aabb);
        core.flags.push(new.flags);
        core.pose.push(Pose::Standing);
        core.section.push(section);
        core.tick_seq.push(seq);
        part.order_slot.push(slot);
        self.sections
            .insert(section, class_of(new.kind), new.kind, id, aabb);
        self.index_uuid(id, new.uuid);
        id
    }

    /// The next `tick_seq`.
    #[inline]
    fn take_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        seq
    }

    /// Gives `id` another UUID (`Entity.setUUID` while loading a summoned entity's data).
    pub fn set_uuid(&mut self, id: EntityId, uuid: u128) {
        let Some(loc) = self.loc(id) else {
            return;
        };
        let Some(old) = self.get(id).map(|e| e.uuid()) else {
            return;
        };
        if old == uuid || loc.part as usize >= self.parts.len() {
            return;
        }
        self.unindex_uuid(id, old);
        self.parts[loc.part as usize].core.uuid[loc.row as usize] = uuid;
        self.index_uuid(id, uuid);
    }

    /// Removes an entity. The caller removes the returned kind row from its kind store and
    /// reports the entity that moved into that row with [`Self::set_kind_row`]. The removal is
    /// also logged for the tracker until [`Self::clear_removed`].
    pub fn despawn(&mut self, id: EntityId) -> Option<Removed> {
        let Some(loc) = self.loc(id) else {
            let _ = self.miss(id);
            return None;
        };
        self.rows.remove(id)?;
        if let Some(order) = &mut self.order {
            order.remove(id);
        } else if let Some(zone) = &mut self.zone {
            zone.despawned.push(id);
        }
        let row = loc.row as usize;
        let uuid = self.parts[loc.part as usize].core.uuid[row];
        self.unindex_uuid(id, uuid);
        let part = &mut self.parts[loc.part as usize];
        let core = &mut part.core;
        let removed = Removed {
            id,
            network_id: core.network_id[row],
            kind: core.kind[row],
            kind_row: core.kind_row[row],
        };
        self.sections
            .remove(core.section[row], class_of(removed.kind), id);
        let slot = part.order_slot[row];
        core.swap_remove(row);
        part.order_slot.swap_remove(row);
        if let Some(&moved) = core.id.get(row) {
            self.rows.update(moved, |l| l.row = loc.row);
        }
        self.order_remove(slot);
        self.removed.push(removed);
        Some(removed)
    }

    /// Adds `id` to the UUID index. The first entity with a UUID is named by `by_uuid`; every
    /// further one only raises that UUID's count in `duplicates`.
    pub(super) fn index_uuid(&mut self, id: EntityId, uuid: u128) {
        match self.by_uuid.entry(uuid) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(id);
            }
            std::collections::hash_map::Entry::Occupied(_) => {
                let count = self.duplicates.entry(uuid).or_insert(0);
                *count = count.saturating_add(1);
            }
        }
    }

    /// Removes `id` from the UUID index once it left the columns; another entity with the
    /// same UUID takes its place.
    pub(super) fn unindex_uuid(&mut self, id: EntityId, uuid: u128) {
        if let Some(zone) = &mut self.zone
            && self.by_uuid.get(&uuid) != Some(&id)
        {
            // Indexed in the world's index: removed there at the join.
            zone.unindexed.push((id, uuid));
            return;
        }
        if self.by_uuid.get(&uuid) != Some(&id) {
            self.unindex_duplicate(uuid);
            return;
        }
        self.by_uuid.remove(&uuid);
        // Only a UUID that really has a second holder needs the scan below.
        if self.duplicates.contains_key(&uuid) {
            self.index_duplicate(id, uuid);
        }
    }

    /// One entity with `uuid` that `by_uuid` does not name left.
    fn unindex_duplicate(&mut self, uuid: u128) {
        if let Some(count) = self.duplicates.get_mut(&uuid) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.duplicates.remove(&uuid);
            }
        }
    }

    /// Indexes another live entity with `uuid` than `id`, if there is one (rare: duplicates).
    /// Only reached while that UUID really has more than one holder, so the scan is bounded by
    /// the duplicates of that one UUID in time and by the store size in space.
    #[cold]
    fn index_duplicate(&mut self, id: EntityId, uuid: u128) {
        #[cfg(test)]
        DUPLICATE_SCANS.with(|c| c.set(c.get().wrapping_add(1)));
        let other = self
            .ids()
            .find(|&o| o != id && self.get(o).is_some_and(|e| e.uuid() == uuid));
        if let Some(other) = other {
            self.by_uuid.insert(uuid, other);
            self.unindex_duplicate(uuid);
        }
    }

    /// Records that the kind store moved `id` to `kind_row`.
    pub fn set_kind_row(&mut self, id: EntityId, kind_row: u32) {
        if let Some(loc) = self.loc(id)
            && let Some(part) = self.parts.get_mut(loc.part as usize)
        {
            self.rows.update(id, |l| l.kind_row = kind_row);
            part.core.kind_row[loc.row as usize] = kind_row;
        }
    }

    /// Entities removed since the last [`Self::clear_removed`], in removal order.
    #[inline]
    pub fn removed(&self) -> &[Removed] {
        &self.removed
    }

    /// Clears the removal log; called after the tracker ran.
    pub fn clear_removed(&mut self) {
        self.removed.clear();
    }

    /// Clears the per-tick sync flags (`hasImpulse`, `hurtMarked`, dirty data, position sync) of
    /// all entities;
    /// called after the tracker ran and the updates were encoded.
    pub fn clear_sync_flags(&mut self) {
        let sync = EntityFlags::HAS_IMPULSE
            | EntityFlags::HURT_MARKED
            | EntityFlags::DATA_DIRTY
            | EntityFlags::POSITION_SYNC;
        for part in &mut self.parts {
            for flags in &mut part.core.flags {
                flags.set(sync, false);
            }
        }
    }

    /// Whether an entity is in the tick order.
    pub fn is_ticking(&self, id: EntityId) -> bool {
        self.loc(id).is_some_and(|loc| {
            self.parts
                .get(loc.part as usize)
                .is_some_and(|p| p.order_slot[loc.row as usize] != tick_order::NONE)
        })
    }

    /// Whether the entities of a chunk tick.
    pub fn is_chunk_ticking(&self, x: i32, z: i32) -> bool {
        self.ticking_chunks.contains(&(x, z))
    }

    /// Sets whether the entities of a chunk tick (`updateChunkStatus`): its entities start
    /// ticking at the end of the tick order, section by section from the bottom, or stop.
    pub fn set_chunk_ticking(&mut self, x: i32, z: i32, ticking: bool) {
        let changed = if ticking {
            self.ticking_chunks.insert((x, z))
        } else {
            self.ticking_chunks.remove(&(x, z))
        };
        if !changed {
            return;
        }
        let ids: Vec<EntityId> = self.sections.in_chunk(x, z).collect();
        for id in ids {
            if ticking {
                self.start_ticking(id);
            } else {
                self.stop_ticking(id);
            }
        }
    }

    /// Adds an entity back to the end of the tick order (e.g. when its chunk starts ticking).
    pub fn start_ticking(&mut self, id: EntityId) {
        let Some(loc) = self.loc(id) else {
            return;
        };
        let row = loc.row as usize;
        if self
            .parts
            .get(loc.part as usize)
            .is_none_or(|p| p.order_slot[row] != tick_order::NONE)
        {
            return;
        }
        let seq = self.take_seq();
        let slot = self.order_push(id);
        let part = &mut self.parts[loc.part as usize];
        part.order_slot[row] = slot;
        part.core.tick_seq[row] = seq;
    }

    /// Takes an entity out of the tick order. The others keep their order.
    pub fn stop_ticking(&mut self, id: EntityId) {
        if let Some(loc) = self.loc(id)
            && let Some(part) = self.parts.get_mut(loc.part as usize)
        {
            let row = loc.row as usize;
            let slot = std::mem::replace(&mut part.order_slot[row], tick_order::NONE);
            part.core.tick_seq[row] = NO_SEQ;
            self.order_remove(slot);
        }
    }

    /// Starts a walk over the tick order (Vanilla's `entityTickList.forEach`): entities added
    /// during the walk are not visited, removed ones are skipped. One walk at a time.
    pub fn tick_cursor(&mut self) -> TickCursor {
        let rows = &self.rows;
        let parts = &mut self.parts;
        self.tick_order.compact(|id, slot| {
            if let Some(loc) = rows.get(id)
                && let Some(s) = parts
                    .get_mut(loc.part as usize)
                    .and_then(|p| p.order_slot.get_mut(loc.row as usize))
            {
                *s = slot;
            }
        });
        TickCursor::new(self.tick_order.len())
    }

    /// The next entity of a walk started with [`Self::tick_cursor`].
    #[inline]
    pub fn next_to_tick(&self, cursor: &mut TickCursor) -> Option<EntityId> {
        cursor.next(&self.tick_order)
    }

    /// Calls `f` for every entity (or only every player) whose bounding box intersects `aabb`,
    /// in Vanilla's order (`EntitySectionStorage.getEntities`).
    pub fn for_each_in(&self, aabb: &Aabb, players_only: bool, f: impl FnMut(EntityId)) {
        let subset = if players_only {
            Subset::Players
        } else {
            Subset::All
        };
        self.for_each_in_subset(aabb, subset, f);
    }

    /// Whether the store holds any entity of a type in `kinds` (a few bit tests).
    #[inline]
    pub fn has_any_of(&self, kinds: &KindSet) -> bool {
        self.sections.any_of(kinds)
    }

    /// Like [`Self::for_each_in`] for the entities of the types in `kinds` (players too when
    /// the set has them): the order of [`Self::for_each_in`] without the other entities.
    pub fn for_each_of_kinds_in(&self, aabb: &Aabb, kinds: &KindSet, f: impl FnMut(EntityId)) {
        self.sections.for_each_intersecting_of(aabb, kinds, f);
    }

    /// Like [`Self::for_each_in`] for every entity that is not a player: queries for other
    /// kinds (items a player picks up) skip the players of crowded sections.
    pub fn for_each_non_player_in(&self, aabb: &Aabb, f: impl FnMut(EntityId)) {
        self.for_each_in_subset(aabb, Subset::Others, f);
    }

    /// Calls `f` for every player whose position is within `range` blocks of `pos` on the X
    /// and Z axes, and for some farther ones (the caller measures), in no particular order,
    /// until `f` returns `true`. For questions about positions without an order, like the
    /// distance to the nearest player; not for bounding boxes, which reach past a position.
    pub fn players_around(&self, pos: Vec3, range: f64, f: impl FnMut(EntityId) -> bool) {
        // A zone's index has no player regions: players stay in the world's.
        self.idle_sections()
            .unwrap_or(&self.sections)
            .players_around(pos.x, pos.z, range, f);
    }

    fn for_each_in_subset(&self, aabb: &Aabb, subset: Subset, mut f: impl FnMut(EntityId)) {
        if subset == Subset::All {
            self.sections.for_each_intersecting(aabb, f);
            return;
        }
        self.sections.for_each_near(aabb, subset, |id| {
            if let Some(e) = self.get(id)
                && e.aabb().intersects(aabb)
            {
                f(id);
            }
        });
    }
}

#[cfg(test)]
thread_local! {
    static DUPLICATE_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How often [`EntityStore::index_duplicate`] scanned the columns since the last
/// [`reset_duplicate_scans`] (test builds only).
#[cfg(test)]
pub fn duplicate_scans() -> usize {
    DUPLICATE_SCANS.with(std::cell::Cell::get)
}

/// Starts counting [`duplicate_scans`] again (test builds only).
#[cfg(test)]
pub fn reset_duplicate_scans() {
    DUPLICATE_SCANS.with(|c| c.set(0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::NetworkId;
    use soulshale_data::entity::ids;

    /// `count` entities with the UUIDs `base..base + count`.
    fn fill(store: &mut EntityStore, count: usize, base: u128) -> Vec<EntityId> {
        (0..count)
            .map(|n| {
                let uuid = base + n as u128;
                let net = NetworkId(i32::try_from(n).unwrap_or(0) + 1);
                let pos = Vec3::new(n as f64, 64.0, 0.0);
                store.spawn(NewEntity::new(ids::PLAYER, net, uuid, pos), |_| 0)
            })
            .collect()
    }

    /// xorshift64*: a deterministic sequence, so a failure can be replayed.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        /// A value in `0..n` (`n > 0`).
        fn below(&mut self, n: usize) -> usize {
            let n = u64::try_from(n).unwrap_or(1).max(1);
            usize::try_from(self.next() % n).unwrap_or(0)
        }
    }

    /// The UUID index names a live holder of every UUID that has one, names none of those that
    /// have none, and counts every UUID's other holders — through random spawns, despawns and
    /// `set_uuid` calls over a UUID pool small enough to collide a lot.
    ///
    /// This is the property the per-UUID count exists for: it holds for any row order, so it
    /// does not depend on how the store lays its rows out.
    #[test]
    fn the_index_names_a_live_holder_and_counts_the_others() {
        const POOL: u128 = 40;
        const STEPS: usize = 20_000;
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut store = EntityStore::new();
        let mut live: Vec<EntityId> = Vec::new();
        let mut network_id = 1;
        for step in 0..STEPS {
            let roll = rng.below(10);
            if roll < 5 || live.is_empty() {
                let uuid = rng.below(POOL as usize) as u128;
                let net = NetworkId(network_id);
                network_id += 1;
                let id = store.spawn(NewEntity::new(ids::PLAYER, net, uuid, Vec3::ZERO), |_| 0);
                live.push(id);
            } else if roll < 8 {
                let at = rng.below(live.len());
                let id = live.swap_remove(at);
                assert!(store.despawn(id).is_some(), "step {step}");
            } else {
                let at = rng.below(live.len());
                let id = live[at];
                let uuid = rng.below(POOL as usize) as u128;
                store.set_uuid(id, uuid);
            }
            assert_eq!(live.len(), store.len(), "step {step}");
            for uuid in 0..POOL {
                let holders: Vec<EntityId> = live
                    .iter()
                    .copied()
                    .filter(|&id| store.get(id).is_some_and(|e| e.uuid() == uuid))
                    .collect();
                match store.by_uuid(uuid) {
                    Some(named) => {
                        assert!(
                            holders.contains(&named),
                            "step {step}, uuid {uuid}: the index names an entity that does not hold it"
                        );
                    }
                    None => assert!(
                        holders.is_empty(),
                        "step {step}, uuid {uuid}: a holder exists but the index names none"
                    ),
                }
                let others = u32::try_from(holders.len().saturating_sub(1)).unwrap_or(u32::MAX);
                assert_eq!(
                    store.duplicates.get(&uuid).copied(),
                    (others > 0).then_some(others),
                    "step {step}, uuid {uuid}: the count of the other holders"
                );
            }
        }
        assert!(!live.is_empty(), "the sequence removed everything");
    }

    /// Leaving with a UUID nothing else holds does not scan the store, even while some *other*
    /// UUID is held twice.
    #[test]
    fn a_unique_uuid_leaves_without_scanning_for_a_duplicate_somewhere_else() {
        let mut store = EntityStore::new();
        let all = fill(&mut store, 10_000, 1);
        // A second holder of the first entity's UUID, at the far end of the store.
        let dup = NewEntity::new(ids::PLAYER, NetworkId(99_999), 1, Vec3::ZERO);
        store.spawn(dup, |_| 0);
        assert_eq!(store.duplicates.len(), 1);
        reset_duplicate_scans();
        for &id in &all[1..101] {
            assert!(store.despawn(id).is_some());
        }
        assert_eq!(
            duplicate_scans(),
            0,
            "removing an entity with a unique UUID scanned the columns"
        );
    }

    /// A UUID held more than once: the entity the index names hands over to another holder,
    /// the count follows, and the last holder leaves without a scan.
    #[test]
    fn a_second_holder_takes_over_when_the_named_one_leaves() {
        let mut store = EntityStore::new();
        let at = |n: i32| NewEntity::new(ids::PLAYER, NetworkId(n), 7, Vec3::ZERO);
        let first = store.spawn(at(1), |_| 0);
        let second = store.spawn(at(2), |_| 0);
        let third = store.spawn(at(3), |_| 0);
        assert_eq!(store.by_uuid(7), Some(first));
        assert_eq!(store.duplicates.get(&7), Some(&2));

        reset_duplicate_scans();
        assert!(store.despawn(first).is_some());
        assert_eq!(store.by_uuid(7), Some(second), "the lowest other row");
        assert_eq!(store.duplicates.get(&7), Some(&1));

        assert!(store.despawn(second).is_some());
        assert_eq!(store.by_uuid(7), Some(third));
        assert_eq!(store.duplicates.get(&7), None, "the last duplicate is gone");

        assert!(store.despawn(third).is_some());
        assert_eq!(store.by_uuid(7), None);
        assert!(store.duplicates.is_empty());
        assert_eq!(duplicate_scans(), 2, "only the two hand-overs scan");
    }

    /// A `set_uuid` that lands on a UUID already held counts as a duplicate of that UUID, and
    /// one that leaves a doubly held UUID hands it over.
    #[test]
    fn set_uuid_counts_duplicates_per_uuid() {
        let mut store = EntityStore::new();
        let at = |n: i32, uuid: u128| NewEntity::new(ids::PLAYER, NetworkId(n), uuid, Vec3::ZERO);
        let a = store.spawn(at(1, 1), |_| 0);
        let b = store.spawn(at(2, 2), |_| 0);
        assert!(store.duplicates.is_empty());

        // `b` becomes the second holder of UUID 1.
        store.set_uuid(b, 1);
        assert_eq!(store.by_uuid(1), Some(a), "the first holder stays named");
        assert_eq!(store.duplicates.get(&1), Some(&1));

        // `a` gives up UUID 1 — `b` takes over — and becomes the only holder of UUID 3.
        store.set_uuid(a, 3);
        assert_eq!(store.by_uuid(1), Some(b));
        assert_eq!(store.duplicates.get(&1), None, "the last duplicate is gone");
        assert_eq!(store.by_uuid(3), Some(a));
        assert!(store.duplicates.is_empty());

        // `b` gives up UUID 1 for good and becomes the second holder of UUID 3.
        store.set_uuid(b, 3);
        assert_eq!(store.by_uuid(1), None);
        assert_eq!(store.by_uuid(3), Some(a));
        assert_eq!(store.duplicates.get(&3), Some(&1));
    }

    /// What a despawn costs while one duplicate UUID is in the store, and while none is.
    #[test]
    #[allow(
        clippy::cast_precision_loss,
        reason = "nanoseconds per despawn: the ratio is what is read, not the exact value"
    )]
    #[ignore = "benchmark: cargo test -p soulshale-world --profile release-fast --lib -- --ignored duplicate_uuid_despawn_bench --nocapture"]
    fn duplicate_uuid_despawn_bench() {
        const N: usize = 10_000;
        const DESPAWNS: usize = 1_000;
        for with_duplicate in [false, true] {
            let mut samples = Vec::new();
            for _ in 0..7 {
                let mut store = EntityStore::new();
                let all = fill(&mut store, N, 1);
                if with_duplicate {
                    // A second entity with the UUID of the first one.
                    let dup = NewEntity::new(ids::PLAYER, NetworkId(99_999), 1, Vec3::ZERO);
                    store.spawn(dup, |_| 0);
                }
                let started = std::time::Instant::now();
                for &id in &all[1..=DESPAWNS] {
                    assert!(store.despawn(id).is_some());
                }
                let per = started.elapsed().as_nanos() as f64 / DESPAWNS as f64;
                samples.push(per);
            }
            samples.sort_by(f64::total_cmp);
            println!(
                "duplicate in store: {with_duplicate:5} — median {:.0} ns/despawn (best {:.0}, worst {:.0})",
                samples[samples.len() / 2],
                samples[0],
                samples[samples.len() - 1],
            );
        }
    }
}
