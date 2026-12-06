//! The order a single store would keep its rows in, for a world whose entities live in
//! several partitions ([`RowOrder`]).

use soulshale_base::hash::FxHashMap;

use super::EntityId;

/// Entity ids in the order one store with every entity would hold them: an id is appended
/// when it is added and a removal moves the last id into its place. With the entities in
/// several partitions, sweeps over all of them walk this order, so they visit the entities
/// exactly as the world with one partition does.
#[derive(Clone, Debug, Default)]
pub struct RowOrder {
    ids: Vec<EntityId>,
    at: FxHashMap<EntityId, u32>,
}

impl RowOrder {
    /// The order of `ids` as they are.
    pub fn of(ids: impl IntoIterator<Item = EntityId>) -> RowOrder {
        let mut order = RowOrder::default();
        for id in ids {
            order.push(id);
        }
        order
    }

    /// Appends `id`.
    pub fn push(&mut self, id: EntityId) {
        let at = u32::try_from(self.ids.len()).unwrap_or(u32::MAX);
        self.ids.push(id);
        self.at.insert(id, at);
    }

    /// Removes `id`, moving the last id into its place; `false` if it was not there.
    pub fn remove(&mut self, id: EntityId) -> bool {
        let Some(at) = self.at.remove(&id) else {
            return false;
        };
        let at = at as usize;
        self.ids.swap_remove(at);
        if let Some(&moved) = self.ids.get(at) {
            self.at.insert(moved, u32::try_from(at).unwrap_or(u32::MAX));
        }
        true
    }

    /// The place of `id`.
    #[inline]
    pub fn position(&self, id: EntityId) -> Option<u32> {
        self.at.get(&id).copied()
    }

    /// The ids in order.
    #[inline]
    pub fn ids(&self) -> &[EntityId] {
        &self.ids
    }

    /// Number of ids.
    #[inline]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Whether there are none.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }
}
