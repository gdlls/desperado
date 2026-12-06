//! Cell partitions of the entity store (tile mode's entity rule): while partitioned, every
//! entity lives in the partition of its cell (4 × 4 chunks), moved there at the barriers of the
//! entity phase. A [`RowOrder`] keeps the row order a store with one partition would have, so
//! sweeps and the tick order see the entities exactly as without partitions.

use soulshale_base::SectionPos;

use super::store::{CELL_SHIFT, CorePart, EntityStore, Loc};
use super::{EntityId, RowOrder, tick_order};

/// The cell of a section.
#[inline]
pub(super) fn cell_of(section: SectionPos) -> (i32, i32) {
    (section.x >> CELL_SHIFT, section.z >> CELL_SHIFT)
}

impl EntityStore {
    /// Starts the cell partitions. The entities stay in partition 0 (which is no cell's) until
    /// they are moved to [`Self::home_of`] with [`Self::move_row`].
    pub fn partition(&mut self) {
        if self.order.is_none() {
            self.order = Some(Box::new(RowOrder::of(
                self.parts[0].core.id.iter().copied(),
            )));
        }
    }

    /// The partition `id` belongs in: its cell's, made if missing. `None` when the store is not
    /// partitioned or `id` is gone.
    pub fn home_of(&mut self, id: EntityId) -> Option<u32> {
        self.order.as_ref()?;
        let loc = self.loc(id)?;
        let section = *self
            .parts
            .get(loc.part as usize)?
            .core
            .section
            .get(loc.row as usize)?;
        Some(self.part_of_cell(cell_of(section)))
    }

    /// Moves the row of `id` to partition `to`. Its kind row stays: the caller moves the kind
    /// data and reports the new row with [`Self::set_kind_row`]. Returns where it was; `None`
    /// when nothing moved.
    pub fn move_row(&mut self, id: EntityId, to: u32) -> Option<Loc> {
        let from = self.loc(id)?;
        let (src, dst) = pair_mut(&mut self.parts, from.part as usize, to as usize)?;
        let row = from.row as usize;
        let slot = *src.order_slot.get(row)?;
        let new_row = u32::try_from(dst.core.len()).ok()?;
        dst.core.push_row_of(&src.core, row);
        dst.order_slot.push(slot);
        src.core.swap_remove(row);
        src.order_slot.swap_remove(row);
        if let Some(&moved) = src.core.id.get(row) {
            self.rows.update(moved, |l| l.row = from.row);
        }
        self.rows.update(id, |l| {
            l.part = to;
            l.row = new_row;
        });
        Some(from)
    }

    /// Ends the cell partitions: all rows go back into partition 0 in row order ([`RowOrder`]).
    /// The kind stores are the caller's.
    pub fn unpartition(&mut self) {
        let Some(order) = self.order.take() else {
            return;
        };
        let mut one = CorePart::default();
        for &id in order.ids() {
            let Some(loc) = self.loc(id) else {
                continue;
            };
            let Some(part) = self.parts.get(loc.part as usize) else {
                continue;
            };
            let row = loc.row as usize;
            one.core.push_row_of(&part.core, row);
            one.order_slot.push(
                part.order_slot
                    .get(row)
                    .copied()
                    .unwrap_or(tick_order::NONE),
            );
        }
        for (row, &id) in one.core.id.iter().enumerate() {
            self.rows.update(id, |l| {
                l.part = 0;
                l.row = u32::try_from(row).unwrap_or(u32::MAX);
            });
        }
        self.parts = vec![one];
        self.cells.clear();
    }
}

/// Elements `first` and `second` of a slice, mutably; `None` if they are the same or out of
/// range.
pub fn pair_mut<T>(slice: &mut [T], first: usize, second: usize) -> Option<(&mut T, &mut T)> {
    match first.cmp(&second) {
        std::cmp::Ordering::Less => {
            let (low, high) = slice.split_at_mut(second);
            Some((low.get_mut(first)?, high.first_mut()?))
        }
        std::cmp::Ordering::Greater => {
            let (low, high) = slice.split_at_mut(first);
            Some((high.first_mut()?, low.get_mut(second)?))
        }
        std::cmp::Ordering::Equal => None,
    }
}
