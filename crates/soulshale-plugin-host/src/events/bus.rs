//! Subscriptions of both ABIs and their dispatch.
//!
//! A subscription of either ABI lands in the list of its event (built-in events by their ABI 1
//! kind, plugin events by the index of their name), sorted by priority and load order. The
//! lists are published as an immutable snapshot ([`ArcSwap`]): a dispatch takes no lock. A
//! dispatch walks the list in runs of subscribers of one ABI; per run the event builds its
//! record of that ABI ([`Fire`]), lets the run's handlers change it and takes the changes back,
//! so handlers of both ABIs see one event in priority order.

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock, Weak};

use arc_swap::ArcSwap;
use soulshale_abi::v2::events as e2;
use soulshale_abi::{self as abi, Status, status};

use crate::context::CallCtx;
use crate::v2::events::convert::Conv;
use crate::{Inner, Plugin, SendPtr};

/// Built-in event kinds of ABI 1 (and plugin events of ABI 1 from 192 on), then the slots of
/// built-in events of ABI 2 only (`kinds::V2_ONLY`).
const MASK_BITS: u32 = 512;

/// The most plugin event names (ABI 2; ABI 1 reaches the first 64).
const MAX_CUSTOM: usize = 1 << 16;

/// The ABI a subscriber was built for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Abi {
    /// ABI 1: the records of [`soulshale_abi::v1`].
    V1,
    /// ABI 2: the records of [`soulshale_abi::v2::events`].
    V2,
}

/// A plugin's data for its handler; dropped through the plugin's `drop` when the last snapshot
/// holding it is gone (a running dispatch may still use it after an unsubscribe).
#[derive(Debug)]
pub(crate) struct UserData {
    ptr: SendPtr,
    drop: Option<abi::v2::DropFn>,
    plugin: Weak<Plugin>,
}

impl Drop for UserData {
    fn drop(&mut self) {
        let (Some(drop), Some(plugin)) = (self.drop, self.plugin.upgrade()) else {
            return;
        };
        let ptr = self.ptr;
        plugin.call_always("dropping an event handler's data", || {
            // SAFETY: the plugin's drop function takes its own data, once.
            unsafe { drop(ptr.0) };
            status::OK
        });
    }
}

/// An event subscription.
#[derive(Clone, Debug)]
pub(crate) struct Subscriber {
    pub(crate) plugin: u32,
    pub(crate) priority: i32,
    /// [`abi::subscribe_flag`] bits (the same in both ABIs).
    pub(crate) flags: u32,
    pub(crate) callback: abi::EventFn,
    pub(crate) user: Arc<UserData>,
    pub(crate) abi: Abi,
    /// The handler's id for `events.unsubscribe` (ABI 2), 0 for ABI 1.
    pub(crate) id: u64,
}

/// Where a subscription is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    /// A built-in event, by its ABI 1 kind.
    Kind(usize),
    /// A plugin event, by the index of its name.
    Custom(usize),
}

impl Slot {
    /// The slot of an ABI 1 kind.
    pub(crate) fn of_v1(kind: u32) -> Option<Slot> {
        let index = kind.checked_sub(abi::limits::FIRST_CUSTOM_EVENT);
        match index {
            Some(i) if kind <= abi::limits::LAST_CUSTOM_EVENT => {
                Some(Slot::Custom(usize::try_from(i).ok()?))
            }
            _ => Some(Slot::Kind(usize::try_from(kind).ok()?)),
        }
    }

    /// The ABI 1 kind whose mask bit tells whether the slot has subscribers.
    fn mask_bit(self) -> Option<u32> {
        match self {
            Slot::Kind(kind) => u32::try_from(kind).ok(),
            Slot::Custom(i) => u32::try_from(i)
                .ok()
                .map(|i| abi::limits::FIRST_CUSTOM_EVENT + i)
                .filter(|&k| k <= abi::limits::LAST_CUSTOM_EVENT),
        }
    }
}

/// The published subscriptions.
#[derive(Debug, Default)]
struct Table {
    kinds: Vec<Arc<[Subscriber]>>,
    custom: Vec<Arc<[Subscriber]>>,
}

impl Table {
    fn list(&self, slot: Slot) -> Option<&Arc<[Subscriber]>> {
        match slot {
            Slot::Kind(i) => self.kinds.get(i),
            Slot::Custom(i) => self.custom.get(i),
        }
        .filter(|l| !l.is_empty())
    }

    fn list_mut(&mut self, slot: Slot) -> &mut Arc<[Subscriber]> {
        let (lists, i) = match slot {
            Slot::Kind(i) => (&mut self.kinds, i),
            Slot::Custom(i) => (&mut self.custom, i),
        };
        if lists.len() <= i {
            lists.resize_with(i + 1, || Arc::from([]));
        }
        &mut lists[i]
    }
}

#[derive(Debug, Default)]
pub(crate) struct Events {
    /// Bit `kind` is set when the ABI 1 kind (or its ABI 2 twin) has subscribers.
    mask: [AtomicU64; (MASK_BITS / 64) as usize],
    /// The subscriptions; writers replace the snapshot under `writer`.
    table: ArcSwap<Table>,
    writer: Mutex<()>,
    /// Names of the plugin events; index `i` is ABI 1 kind `FIRST_CUSTOM_EVENT + i` (the
    /// first 64) and ABI 2 kind `FIRST_CUSTOM + i`.
    custom: RwLock<Vec<String>>,
    /// The last handler id handed out.
    next_id: AtomicU64,
}

impl Events {
    #[inline]
    pub(crate) fn wants(&self, kind: u32) -> bool {
        self.mask
            .get((kind / 64) as usize)
            .is_some_and(|m| m.load(Ordering::Relaxed) & (1 << (kind % 64)) != 0)
    }

    /// Whether `ok` holds for the plugin of every subscription.
    pub(crate) fn all_subscribers(&self, ok: impl Fn(u32) -> bool) -> bool {
        let table = self.table.load();
        table
            .kinds
            .iter()
            .chain(&table.custom)
            .flat_map(|list| list.iter())
            .all(|s| ok(s.plugin))
    }

    /// The subscribers of a slot.
    pub(crate) fn list(&self, slot: Slot) -> Option<Arc<[Subscriber]>> {
        self.table.load().list(slot).cloned()
    }

    /// The index of a plugin event name, registered on first use (`limit` names at most).
    fn custom_index(&self, name: &str, limit: usize) -> Option<usize> {
        if let Some(i) = self.custom_index_of(name) {
            return (i < limit).then_some(i);
        }
        let mut custom = self.custom.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(i) = custom.iter().position(|n| n == name) {
            return (i < limit).then_some(i);
        }
        if custom.len() >= limit {
            return None;
        }
        custom.push(name.to_owned());
        Some(custom.len() - 1)
    }

    fn custom_index_of(&self, name: &str) -> Option<usize> {
        self.custom
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .position(|n| n == name)
    }

    /// The ABI 1 kind of a plugin event name, registered on first use; `None` when all 64
    /// ABI 1 kinds are taken.
    pub(crate) fn custom_kind(&self, name: &str) -> Option<u32> {
        let room = (abi::limits::LAST_CUSTOM_EVENT - abi::limits::FIRST_CUSTOM_EVENT + 1) as usize;
        let i = self.custom_index(name, room)?;
        u32::try_from(i)
            .ok()
            .map(|i| abi::limits::FIRST_CUSTOM_EVENT + i)
    }

    /// The ABI 2 kind of a plugin event name, registered on first use.
    pub(crate) fn custom_kind_v2(&self, name: &str) -> Option<u32> {
        let i = self.custom_index(name, MAX_CUSTOM)?;
        u32::try_from(i).ok().map(|i| e2::event::FIRST_CUSTOM + i)
    }

    /// The slot of an already registered plugin event name.
    pub(crate) fn custom_slot_of(&self, name: &str) -> Option<Slot> {
        self.custom_index_of(name).map(Slot::Custom)
    }

    /// The name of a registered plugin event.
    pub(crate) fn custom_name(&self, index: usize) -> Option<String> {
        self.custom
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(index)
            .cloned()
    }

    /// Adds an ABI 1 subscription.
    pub(crate) fn add(
        &self,
        plugin: u32,
        kind: u32,
        priority: i32,
        flags: u32,
        callback: abi::EventFn,
        user: *mut c_void,
    ) -> Status {
        let Some(slot) = Slot::of_v1(kind) else {
            return status::UNSUPPORTED;
        };
        let known = match slot {
            Slot::Kind(_) => super::kinds::to_v2(kind).is_some(),
            Slot::Custom(i) => self.custom_name(i).is_some(),
        };
        if !known || !valid_flags(flags) {
            return status::UNSUPPORTED;
        }
        self.insert(
            slot,
            Subscriber {
                plugin,
                priority,
                flags,
                callback,
                user: Arc::new(UserData {
                    ptr: SendPtr(user),
                    drop: None,
                    plugin: Weak::new(),
                }),
                abi: Abi::V1,
                id: 0,
            },
        );
        status::OK
    }

    /// Adds an ABI 2 subscription; its handler id.
    pub(crate) fn add_v2(
        &self,
        plugin: &Arc<Plugin>,
        spec: &e2::SubscribeSpec,
    ) -> crate::v2::Result<u64> {
        let slot = if spec.kind >= e2::event::FIRST_CUSTOM {
            let i = usize::try_from(spec.kind - e2::event::FIRST_CUSTOM)
                .ok()
                .filter(|&i| self.custom_name(i).is_some());
            Slot::Custom(i.ok_or_else(|| {
                crate::v2::Error::not_found("no plugin event of that kind (events.kind_of)")
            })?)
        } else {
            let kind = super::kinds::to_v1(spec.kind)
                .ok_or_else(|| crate::v2::Error::not_found("unknown event kind"))?;
            Slot::Kind(usize::try_from(kind).map_err(|_| crate::v2::Error::unsupported())?)
        };
        if !valid_flags(spec.flags) {
            return Err(crate::v2::Error::invalid("unknown subscribe flags"));
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        self.insert(
            slot,
            Subscriber {
                plugin: plugin.local,
                priority: spec.priority,
                flags: spec.flags,
                callback: spec.run,
                user: Arc::new(UserData {
                    ptr: SendPtr(spec.user),
                    drop: spec.drop,
                    plugin: Arc::downgrade(plugin),
                }),
                abi: Abi::V2,
                id,
            },
        );
        Ok(id)
    }

    fn insert(&self, slot: Slot, subscriber: Subscriber) {
        let _writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut table = Table::clone_of(&self.table.load());
        let list = table.list_mut(slot);
        let mut subscribers = list.to_vec();
        // After every subscriber with a lower or equal priority, and among equal priorities
        // after earlier plugins.
        let key = (subscriber.priority, subscriber.plugin);
        let at = subscribers
            .iter()
            .position(|s| (s.priority, s.plugin) > key)
            .unwrap_or(subscribers.len());
        subscribers.insert(at, subscriber);
        *list = subscribers.into();
        self.table.store(Arc::new(table));
        if let Some(bit) = slot.mask_bit() {
            self.set_mask(bit);
        }
    }

    /// Removes a plugin's subscriptions (failed load, development reload).
    pub(crate) fn remove_plugin(&self, _inner: &Inner, plugin: u32) {
        self.retain(|_, s| s.plugin != plugin);
    }

    /// Removes a plugin's ABI 1 subscriptions of one kind, or all of its subscriptions (`None`).
    pub(crate) fn remove(&self, plugin: u32, only: Option<u32>) {
        let only = only.and_then(Slot::of_v1);
        self.retain(|slot, s| {
            s.plugin != plugin || only.is_some_and(|o| o != slot || s.abi != Abi::V1)
        });
    }

    /// Removes an ABI 2 handler of a plugin; whether it existed.
    pub(crate) fn remove_id(&self, plugin: u32, id: u64) -> bool {
        let mut found = false;
        self.retain(|_, s| {
            let hit = s.plugin == plugin && s.id == id && s.abi == Abi::V2;
            found |= hit;
            !hit
        });
        found
    }

    fn retain(&self, mut keep: impl FnMut(Slot, &Subscriber) -> bool) {
        let writer = self.writer.lock().unwrap_or_else(PoisonError::into_inner);
        let mut table = Table::clone_of(&self.table.load());
        for (lists, wrap) in [
            (&mut table.kinds, Slot::Kind as fn(usize) -> Slot),
            (&mut table.custom, Slot::Custom),
        ] {
            for (i, list) in lists.iter_mut().enumerate() {
                if list.iter().any(|s| !keep(wrap(i), s)) {
                    *list = list.iter().filter(|s| keep(wrap(i), s)).cloned().collect();
                }
            }
        }
        // The new mask is built aside and each word stored once: a reader never sees a kind
        // that keeps subscribers cleared.
        let mut mask = [0u64; (MASK_BITS / 64) as usize];
        let kinds = table
            .kinds
            .iter()
            .enumerate()
            .map(|(i, l)| (Slot::Kind(i), l));
        let custom = table
            .custom
            .iter()
            .enumerate()
            .map(|(i, l)| (Slot::Custom(i), l));
        for (slot, _) in kinds.chain(custom).filter(|(_, l)| !l.is_empty()) {
            if let Some(bit) = slot.mask_bit()
                && let Some(word) = mask.get_mut((bit / 64) as usize)
            {
                *word |= 1 << (bit % 64);
            }
        }
        for (m, word) in self.mask.iter().zip(mask) {
            m.store(word, Ordering::Relaxed);
        }
        let old = self.table.swap(Arc::new(table));
        drop(writer);
        // The removed handlers' data is dropped through their plugins outside the lock (a
        // plugin's drop may unsubscribe).
        drop(old);
    }

    fn set_mask(&self, kind: u32) {
        if let Some(m) = self.mask.get((kind / 64) as usize) {
            m.fetch_or(1 << (kind % 64), Ordering::Relaxed);
        }
    }
}

impl Table {
    fn clone_of(table: &Table) -> Table {
        Table {
            kinds: table.kinds.clone(),
            custom: table.custom.clone(),
        }
    }
}

fn valid_flags(flags: u32) -> bool {
    flags
        & !(abi::subscribe_flag::IGNORE_CANCELLED
            | abi::subscribe_flag::NESTED
            | soulshale_abi::v2::events::subscribe_flag::CONCURRENT)
        == 0
}

/// The handlers of one run: called with the run's record.
pub(crate) type Handlers<'a> = &'a mut dyn FnMut(*mut abi::EventHeader);

/// An event as records of both ABIs.
pub(crate) trait Fire {
    /// Builds the ABI 1 record (with `cancelled`), runs `handlers` on it and takes back what
    /// they changed (`cancelled` too).
    fn v1(&mut self, cancelled: &mut bool, handlers: Handlers<'_>);
    /// The same with the ABI 2 record; `conv` converts names, states, worlds and items.
    fn v2(&mut self, cancelled: &mut bool, conv: &mut Conv, handlers: Handlers<'_>);
}

/// Builds a record of either ABI with `header`, runs the handlers on it and takes back
/// `cancelled`; evaluates to the record.
macro_rules! record {
    ($handlers:expr, $cancelled:expr, $kind:expr, $($ty:ident)::+ { $($field:ident $(: $value:expr)?),* $(,)? }) => {{
        let mut record = $($ty)::+ {
            header: soulshale_abi::EventHeader {
                #[allow(clippy::cast_possible_truncation, reason = "event records are small")]
                size: size_of::<$($ty)::+>() as u32,
                kind: $kind,
                cancelled: u32::from(*$cancelled),
            },
            $($field $(: $value)?),*
        };
        ($handlers)(std::ptr::from_mut(&mut record).cast());
        *$cancelled = record.header.cancelled != 0;
        record
    }};
}

pub(crate) use record;

/// An event built from two closures, one per ABI.
pub(crate) struct Both<A, B>(pub(crate) A, pub(crate) B);

impl<A, B> Fire for Both<A, B>
where
    A: FnMut(&mut bool, Handlers<'_>),
    B: FnMut(&mut bool, &mut Conv, Handlers<'_>),
{
    fn v1(&mut self, cancelled: &mut bool, handlers: Handlers<'_>) {
        (self.0)(cancelled, handlers);
    }

    fn v2(&mut self, cancelled: &mut bool, conv: &mut Conv, handlers: Handlers<'_>) {
        (self.1)(cancelled, conv, handlers);
    }
}

impl Inner {
    /// Delivers an event to the subscribers of its slot (`kind` its ABI 1 kind, for logs and
    /// crash attribution) except those of plugin `except`, in priority order; returns whether
    /// it ended cancelled.
    pub(crate) fn fire(
        &self,
        slot: Slot,
        kind: u32,
        mut world: Option<&mut dyn crate::v2::World>,
        except: Option<u32>,
        cancelled: bool,
        event: &mut dyn Fire,
    ) -> bool {
        let mut cancelled = cancelled;
        let Some(list) = self.events.list(slot) else {
            return cancelled;
        };
        let here = world.as_deref_mut().map(|w| w.handle());
        let mut conv: Option<Conv> = None;
        let mut start = 0;
        while let Some(first) = list.get(start) {
            let abi = first.abi;
            let len = list[start..].iter().take_while(|s| s.abi == abi).count();
            let run = &list[start..start + len];
            start += len;
            let mut handlers = |header: *mut abi::EventHeader| {
                for subscriber in run {
                    if Some(subscriber.plugin) != except {
                        self.call_handler(kind, subscriber, &mut world, header);
                    }
                }
            };
            match abi {
                Abi::V1 => event.v1(&mut cancelled, &mut handlers),
                Abi::V2 => {
                    let conv = conv.get_or_insert_with(|| Conv::new(self, first.plugin, here));
                    event.v2(&mut cancelled, conv, &mut handlers);
                }
            }
        }
        cancelled
    }

    fn call_handler(
        &self,
        kind: u32,
        subscriber: &Subscriber,
        world: &mut Option<&mut dyn crate::v2::World>,
        header: *mut abi::EventHeader,
    ) {
        let Some(plugin) = self.plugin(subscriber.plugin) else {
            return;
        };
        // SAFETY: `header` points to the live record of this dispatch.
        let cancelled = unsafe { (*header).cancelled };
        if cancelled != 0 && subscriber.flags & abi::subscribe_flag::IGNORE_CANCELLED != 0 {
            return;
        }
        let mut ctx = CallCtx::new(crate::context::reborrow(world), &plugin);
        let nested = subscriber.flags & abi::subscribe_flag::NESTED != 0;
        // Events on no owner may run without a serialized plugin's lock when it asks for it.
        let ownerless = matches!(
            kind,
            soulshale_abi::host_slot::PLAYER_PRE_LOGIN
                | super::kinds::VOICE_CONNECTED
                | super::kinds::VOICE_DISCONNECTED
                | super::kinds::VOICE_SPEAK
        );
        let locked = !ownerless
            || subscriber.flags & soulshale_abi::v2::events::subscribe_flag::CONCURRENT == 0;
        plugin.call_event(kind, nested, locked, || {
            // SAFETY: the plugin's handler and user data live as long as its library (the data
            // as long as this snapshot); the record and context are valid for the call.
            unsafe { (subscriber.callback)(subscriber.user.ptr.0, ctx.as_raw(), header) }
        });
        if subscriber.priority >= abi::priority::MONITOR {
            // Monitors observe the outcome; they cannot change it.
            // SAFETY: as above.
            unsafe { (*header).cancelled = cancelled };
        }
    }
}
