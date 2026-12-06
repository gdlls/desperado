//! The events of the kinds added since ABI 1.6: one Rust record ([`GameEvent`]) the server
//! fills per kind, as ABI 1's generic record or ABI 2's typed record of the kind.

use soulshale_abi::{self as abi};

use super::bus::{self, Fire};
use super::{NewText, TextSlot, block_pos};
use crate::v2::events::convert::Conv;
use crate::{Location, PluginHost};

/// An event of the kinds added since ABI 1.6 ([`abi::GameEvent`]): the server fills what the
/// kind documents, [`PluginHost::game_event`] writes back what the handlers changed (the
/// server applies what the kind allows).
#[derive(Clone, Debug, Default)]
pub struct GameEvent<'a> {
    /// One of [`abi::event`].
    pub kind: u32,
    /// Cancelled (in: already cancelled by the server; out: the handlers' decision).
    pub cancelled: bool,
    /// The world.
    pub world: u32,
    /// The entity the event is about (0 for none).
    pub entity: u128,
    /// Its type.
    pub entity_type: &'a str,
    /// A second entity.
    pub other: u128,
    /// Its type.
    pub other_type: &'a str,
    /// A third entity.
    pub source: u128,
    /// The player behind it.
    pub player: u128,
    /// A code of the kind.
    pub cause: u32,
    /// An identifier of the kind.
    pub key: &'a str,
    /// A block.
    pub pos: [i32; 3],
    /// A block state as text.
    pub state: &'a str,
    /// Where from.
    pub from: Location,
    /// Where to.
    pub to: Location,
    /// An item or a list of items as SNBT.
    pub item: &'a str,
    /// A second item as SNBT.
    pub other_item: &'a str,
    /// A text.
    pub text: &'a str,
    /// A number.
    pub amount: f64,
    /// An integer.
    pub value: i64,
    /// A second integer.
    pub extra: i64,
    /// Flags.
    pub flags: u32,
    /// Out: the item (SNBT) a handler put in place of `item`.
    pub item_out: Option<String>,
    /// Out: the text a handler put in place of `text`.
    pub text_out: Option<NewText>,
}

fn location(l: Location) -> abi::Location {
    let [x, y, z] = l.pos;
    abi::Location {
        world: l.world,
        pos: abi::Vec3 { x, y, z },
        yaw: l.yaw,
        pitch: l.pitch,
    }
}

fn from_location(l: abi::Location) -> Location {
    Location {
        world: l.world,
        pos: [l.pos.x, l.pos.y, l.pos.z],
        yaw: l.yaw,
        pitch: l.pitch,
    }
}

impl NewText {
    /// The text as given (plain or JSON).
    pub(crate) fn into_string(self) -> String {
        match self {
            NewText::Plain(s) | NewText::Json(s) => s,
        }
    }
}

/// A [`GameEvent`] being fired: the event and the out slots of both ABIs.
struct Fired<'e, 'a> {
    event: &'e mut GameEvent<'a>,
    /// ABI 1's `item_out`.
    item: TextSlot,
    /// The text out of both ABIs.
    text: TextSlot,
}

impl Fire for Fired<'_, '_> {
    fn v1(&mut self, cancelled: &mut bool, handlers: bus::Handlers<'_>) {
        let event = &mut *self.event;
        if event.kind == abi::event::ENTITY_RESURRECT && *cancelled {
            // ABI 1 plugins hear only of deaths a totem prevents, as before 2.x fired the others
            return;
        }
        let mut record = abi::GameEvent {
            header: abi::EventHeader {
                size: abi::size_of::<abi::GameEvent>(),
                kind: event.kind,
                cancelled: u32::from(*cancelled),
            },
            world: event.world,
            entity: abi::Uuid::from_u128(event.entity),
            entity_type: abi::Str::new(event.entity_type),
            other: abi::Uuid::from_u128(event.other),
            other_type: abi::Str::new(event.other_type),
            source: abi::Uuid::from_u128(event.source),
            player: abi::Uuid::from_u128(event.player),
            cause: event.cause,
            key: abi::Str::new(event.key),
            pos: block_pos(event.pos),
            state: abi::Str::new(event.state),
            from: location(event.from),
            to: location(event.to),
            item: abi::Str::new(event.item),
            other_item: abi::Str::new(event.other_item),
            item_out: self.item.v1(),
            text: abi::Str::new(event.text),
            text_out: self.text.v1(),
            amount: event.amount,
            value: event.value,
            extra: event.extra,
            flags: event.flags,
        };
        handlers(std::ptr::from_mut(&mut record).cast());
        *cancelled = record.header.cancelled != 0;
        event.to = from_location(record.to);
        event.amount = record.amount;
        event.value = record.value;
        event.extra = record.extra;
        event.flags = record.flags;
        if let Some(item) = self.item.take_now() {
            event.item_out = Some(item.into_string());
        }
    }

    fn v2(&mut self, cancelled: &mut bool, conv: &mut Conv, handlers: bus::Handlers<'_>) {
        crate::v2::events::game::fire(self.event, &mut self.text, cancelled, conv, handlers);
    }
}

impl PluginHost {
    /// Fires an event of the kinds added since ABI 1.6 (or of ABI 2 only, named by its ABI 2
    /// kind) when a plugin listens; `world` is the
    /// event's world when the caller owns it (handlers may then touch it). Writes the
    /// handlers' changes back into `event`; returns whether it was fired.
    pub fn game_event(
        &self,
        world: Option<&mut dyn crate::v2::World>,
        event: &mut GameEvent<'_>,
    ) -> bool {
        let kind = super::kinds::host_kind(event.kind);
        if !self.inner.events.wants(kind) {
            return false;
        }
        let cancelled = event.cancelled;
        let mut fired = Fired {
            event,
            item: TextSlot::new(),
            text: TextSlot::new(),
        };
        let cancelled = self.inner.fire_kind(kind, world, cancelled, &mut fired);
        let Fired { event, text, .. } = fired;
        event.cancelled = cancelled;
        event.text_out = text.take();
        true
    }
}
