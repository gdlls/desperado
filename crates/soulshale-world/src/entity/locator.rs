//! Where every entity of a world is ([`Locator`]): a generational slot table, `EntityId` →
//! [`Loc`].
//!
//! A zone of a tiled round gets a copy of its own ([`Locator::zone_lease`],
//! [`Locator::fill_from`]): its entities keep
//! their slots with the zone's partition numbers, every other entity is invisible (its slot's
//! generation is marked foreign, so its id misses like a stale one), and a lease of vacant
//! slots takes the zone's spawns. The join copies the zone's slots back
//! ([`Locator::adopt`], [`Locator::take_back`]). The world's lookups stay plain loads.

use soulshale_base::slot_map::{RawKey, SlotKey};
use soulshale_data::entity::EntityTypeId;

use super::EntityId;
use super::store::Loc;

/// One slot. The generation is odd while occupied and even while vacant; a vacant slot keeps
/// the next vacant slot of the free list in `loc.row`.
#[derive(Clone, Copy, Debug)]
struct Slot {
    generation: u32,
    loc: Loc,
}

const VACANT: Slot = Slot {
    generation: 0,
    loc: Loc {
        part: 0,
        row: NO_FREE,
        kind_row: 0,
        kind: EntityTypeId(0),
    },
};

const NO_FREE: u32 = u32::MAX;

/// Marks the slot of an entity outside a zone in the zone's copy: its id misses there.
const FOREIGN: u32 = 1 << 31;

/// The slot table.
#[derive(Debug, Default)]
pub(super) struct Locator {
    slots: Vec<Slot>,
    free_head: Option<u32>,
    len: u32,
    /// A zone's lease of vacant slots ([`Locator::zone_copy`]); `None` for the world's.
    lease: Option<Box<Lease>>,
}

/// The vacant slots leased to a zone, and the slots it freed.
#[derive(Debug, Default)]
struct Lease {
    free: Vec<u32>,
    freed: Vec<u32>,
    /// Slots whose generation wrapped around when the zone freed them.
    retired: Vec<u32>,
    added: u32,
}

impl Locator {
    /// Number of entries.
    #[inline]
    pub(super) fn len(&self) -> usize {
        self.len as usize
    }

    /// Whether there are none.
    #[inline]
    pub(super) fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[inline]
    fn slot(&self, id: EntityId) -> Option<&Slot> {
        let raw = id.raw();
        let slot = self.slots.get(raw.index() as usize)?;
        (slot.generation == raw.generation()).then_some(slot)
    }

    /// Whether `id` is live.
    #[inline]
    pub(super) fn contains(&self, id: EntityId) -> bool {
        self.slot(id).is_some()
    }

    /// The location of `id`, `None` if it is stale (or outside the zone).
    #[inline]
    pub(super) fn get(&self, id: EntityId) -> Option<Loc> {
        self.slot(id).map(|s| s.loc)
    }

    /// Changes the location of `id` with `f`; `false` if it is stale.
    #[inline]
    pub(super) fn update(&mut self, id: EntityId, f: impl FnOnce(&mut Loc)) -> bool {
        let raw = id.raw();
        match self.slots.get_mut(raw.index() as usize) {
            Some(slot) if slot.generation == raw.generation() => {
                f(&mut slot.loc);
                true
            }
            _ => false,
        }
    }

    /// Whether `id` is an entity outside this zone's copy (not a stale id).
    pub(super) fn is_foreign(&self, id: EntityId) -> bool {
        let raw = id.raw();
        self.slots
            .get(raw.index() as usize)
            .is_some_and(|s| s.generation == raw.generation() ^ FOREIGN)
    }

    /// Adds an entry and returns its id; `None` when a zone's lease ran out.
    ///
    /// # Panics
    /// When more than `u32::MAX - 1` slots would be needed.
    pub(super) fn insert(&mut self, loc: Loc) -> Option<EntityId> {
        let index = if let Some(lease) = &mut self.lease {
            let index = lease.free.pop()?;
            lease.added += 1;
            index
        } else {
            self.len += 1;
            self.take_vacant()
        };
        let slot = &mut self.slots[index as usize];
        slot.generation = slot.generation.wrapping_add(1);
        slot.loc = loc;
        Some(EntityId::from_raw(raw_key(index, slot.generation)))
    }

    /// A vacant slot of the world's table: the free list's first, else a new one.
    fn take_vacant(&mut self) -> u32 {
        if let Some(index) = self.free_head {
            let next = self.slots[index as usize].loc.row;
            self.free_head = (next != NO_FREE).then_some(next);
            return index;
        }
        #[allow(
            clippy::expect_used,
            reason = "u32 rows: four billion live entries exceed any memory first"
        )]
        let index = u32::try_from(self.slots.len())
            .ok()
            .filter(|&i| i != NO_FREE)
            .expect("entity table full");
        self.slots.push(VACANT);
        index
    }

    /// Removes `id`; returns where it was. Its id and all copies go stale.
    pub(super) fn remove(&mut self, id: EntityId) -> Option<Loc> {
        let loc = self.get(id)?;
        let index = id.raw().index();
        let slot = &mut self.slots[index as usize];
        // An even generation marks the slot vacant. A slot whose generation wraps around to 0
        // is retired instead of reused, so stale ids can never become valid again.
        slot.generation = slot.generation.wrapping_add(1);
        let reuse = slot.generation != 0;
        if let Some(lease) = &mut self.lease {
            if reuse {
                lease.freed.push(index);
            } else {
                lease.retired.push(index);
            }
        } else {
            if reuse {
                self.push_free(index);
            }
            self.len -= 1;
        }
        Some(loc)
    }

    fn push_free(&mut self, index: u32) {
        if let Some(slot) = self.slots.get_mut(index as usize) {
            slot.loc.row = self.free_head.unwrap_or(NO_FREE);
            self.free_head = Some(index);
        }
    }

    /// Vacant slots left in a zone's lease (`usize::MAX` for the world's table).
    #[inline]
    pub(super) fn lease_left(&self) -> usize {
        self.lease.as_ref().map_or(usize::MAX, |l| l.free.len())
    }

    /// A zone's table with `count` vacant slots of this one leased to it; empty until
    /// [`Self::fill_from`]. This table must not add or remove entries until the zone's is
    /// back ([`Self::adopt`], [`Self::take_back`]).
    pub(super) fn zone_lease(&mut self, count: usize) -> Locator {
        let mut free: Vec<u32> = (0..count).map(|_| self.take_vacant()).collect();
        // Handed out in ascending order (the lease is popped from the back).
        free.sort_unstable_by(|a, b| b.cmp(a));
        Locator {
            slots: Vec::new(),
            free_head: None,
            len: self.len,
            lease: Some(Box::new(Lease {
                free,
                ..Lease::default()
            })),
        }
    }

    /// Fills a zone's table from the world's: `local` gives the zone's partition of a world
    /// partition, `None` for partitions outside the zone (their entities become invisible).
    pub(super) fn fill_from(&mut self, world: &Locator, local: impl Fn(u32) -> Option<u32>) {
        self.slots.clear();
        self.slots.extend(world.slots.iter().map(|s| {
            if s.generation & 1 == 0 {
                return *s;
            }
            match local(s.loc.part) {
                Some(part) => Slot {
                    generation: s.generation,
                    loc: Loc { part, ..s.loc },
                },
                None => Slot {
                    generation: s.generation ^ FOREIGN,
                    loc: s.loc,
                },
            }
        }));
    }

    /// Takes the slot of `id` from a zone's copy, in world partition `part` (an entity of the
    /// zone at the join).
    pub(super) fn adopt(&mut self, zone: &Locator, id: EntityId, part: u32) {
        let index = id.raw().index() as usize;
        if let (Some(slot), Some(from)) = (self.slots.get_mut(index), zone.slot(id)) {
            *slot = Slot {
                generation: from.generation,
                loc: Loc { part, ..from.loc },
            };
        }
    }

    /// Takes a zone's copy back after [`Self::adopt`] took its entities: the slots it freed
    /// become vacant here too, the unused leased ones go back into the free list, and the
    /// count follows its additions and removals.
    pub(super) fn take_back(&mut self, zone: &Locator) {
        let Some(lease) = &zone.lease else {
            return;
        };
        let removed = u32::try_from(lease.freed.len() + lease.retired.len()).unwrap_or(u32::MAX);
        self.len = (self.len + lease.added).saturating_sub(removed);
        for &index in lease.freed.iter().chain(&lease.retired) {
            if let (Some(slot), Some(from)) = (
                self.slots.get_mut(index as usize),
                zone.slots.get(index as usize),
            ) {
                slot.generation = from.generation;
            }
        }
        for &index in lease.free.iter().rev().chain(&lease.freed) {
            self.push_free(index);
        }
    }

    /// Frees spare capacity.
    pub(super) fn shrink_to_fit(&mut self) {
        self.slots.shrink_to_fit();
    }
}

fn raw_key(index: u32, generation: u32) -> RawKey {
    #[allow(
        clippy::expect_used,
        reason = "occupied generations are odd, which `from_bits` always accepts"
    )]
    RawKey::from_bits((u64::from(generation) << 32) | u64::from(index)).expect("odd generation")
}
