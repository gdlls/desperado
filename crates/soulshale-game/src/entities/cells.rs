//! Cell partitions of [`Entities`] (tile mode's entity rule): while partitioned, every entity
//! but the players lives in the partition of its cell, its core row in the store's and its
//! kind data and side state in the [`KindPart`] with the same index. Players stay in
//! partition 0, which is no cell's: every zone reads them. One [`RowOrder`] per kind store
//! keeps the order of a world with one partition, so sweeps visit the entities as without
//! partitions.

use soulshale_data::entity::ids;
use soulshale_world::entity::{EntityId, RowOrder, TickCursor, pair_mut};

use super::part::KindStore;
use super::{Entities, KindPart};

impl Entities {
    /// Whether the entities live in cell partitions.
    #[inline]
    pub fn is_partitioned(&self) -> bool {
        self.kind_orders.is_some() || self.zone.is_some()
    }

    /// Puts the entities into cell partitions (`on`) or back into one. Either way the world
    /// behaves the same: sweeps and the tick order keep the order of one partition.
    pub fn set_partitioned(&mut self, on: bool) {
        if on == self.is_partitioned() {
            return;
        }
        if on {
            self.store.partition();
            self.kind_orders = Some(self.parts[0].kind_orders().into_boxed_slice());
            self.rehome();
            return;
        }
        let Some(orders) = self.kind_orders.take() else {
            return;
        };
        self.store.unpartition();
        let parts = std::mem::take(&mut self.parts);
        let store = &mut self.store;
        let one = KindPart::merge(parts, &orders, |id, row| store.set_kind_row(id, row));
        self.parts = vec![one];
    }

    /// Starts the entity tick's walk over the tick order ([`EntityStore::tick_cursor`]) after
    /// the barrier that moves entities into their cells' partitions ([`Entities::rehome`]).
    ///
    /// [`EntityStore::tick_cursor`]: soulshale_world::entity::EntityStore::tick_cursor
    pub fn tick_cursor(&mut self) -> TickCursor {
        self.rehome();
        self.store.tick_cursor()
    }

    /// Moves every entity whose cell changed into its cell's partition (a barrier of the
    /// entity phase); nothing while not partitioned.
    pub fn rehome(&mut self) {
        if self.kind_orders.is_none() {
            return;
        }
        let mut ids = std::mem::take(&mut self.rehome_scratch);
        ids.clear();
        ids.extend(self.store.ids());
        for &id in &ids {
            self.move_home(id);
        }
        self.rehome_scratch = ids;
    }

    /// Moves `id` into its cell's partition if it is elsewhere (players stay in partition 0).
    fn move_home(&mut self, id: EntityId) {
        let Some(loc) = self.store.loc(id) else {
            return;
        };
        if loc.kind == ids::PLAYER {
            return;
        }
        let Some(to) = self.store.home_of(id) else {
            return;
        };
        self.move_to_part(id, to);
    }

    /// Moves `id` with its kind data into partition `to`.
    pub(super) fn move_to_part(&mut self, id: EntityId, to: u32) {
        let Some(loc) = self.store.loc(id) else {
            return;
        };
        if to == loc.part || self.store.move_row(id, to).is_none() {
            return;
        }
        self.sync_parts();
        let Some((src, dst)) = pair_mut(&mut self.parts, loc.part as usize, to as usize) else {
            return;
        };
        let (row, moved) = src.move_to(dst, id, KindStore::of(loc.kind), loc.kind_row);
        if let Some(row) = row {
            self.store.set_kind_row(id, row);
        }
        if let Some(moved) = moved {
            self.store.set_kind_row(moved, loc.kind_row);
        }
    }

    /// Gives every partition of the store its [`KindPart`].
    pub(super) fn sync_parts(&mut self) {
        let n = self.store.parts().len();
        if self.parts.len() < n {
            self.parts.resize_with(n, KindPart::default);
        }
    }

    /// The row order of a kind store while partitioned.
    #[inline]
    pub(super) fn kind_order(&self, store: KindStore) -> Option<&RowOrder> {
        self.kind_orders.as_ref()?.get(store as usize)
    }

    /// Records a new entity of `kind` in its kind store's row order while partitioned.
    #[inline]
    pub(super) fn order_spawned(
        &mut self,
        id: EntityId,
        kind: soulshale_data::entity::EntityTypeId,
    ) {
        if let Some(orders) = &mut self.kind_orders
            && let Some(order) = KindStore::of(kind).and_then(|s| orders.get_mut(s as usize))
        {
            order.push(id);
        } else if let Some(zone) = &mut self.zone {
            zone.spawned.push((id, kind));
        }
    }

    /// Drops a removed entity of `kind` from its kind store's row order while partitioned.
    #[inline]
    pub(super) fn order_removed(
        &mut self,
        id: EntityId,
        kind: soulshale_data::entity::EntityTypeId,
    ) {
        if let Some(orders) = &mut self.kind_orders
            && let Some(order) = KindStore::of(kind).and_then(|s| orders.get_mut(s as usize))
        {
            order.remove(id);
        } else if let Some(zone) = &mut self.zone {
            zone.despawned.push((id, kind));
        }
    }
}
