//! The event bus ([`bus`]) and the typed hook points the server calls. Every hook fires its
//! event to the plugins of both ABIs, each with the record of its ABI.
//!
//! With no subscriber a hook costs one load and branch on the subscription mask.

use std::cell::Cell;
use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::sync::PoisonError;

use soulshale_abi::v2::events as e2;
use soulshale_abi::{self as abi, Status, status};

use crate::{Inner, PluginHost};

pub(crate) mod bus;
mod game;
pub(crate) mod kinds;

use bus::{Both, record};
pub(crate) use bus::{Events, Slot};
pub use game::GameEvent;

fn uuid(v: Option<u128>) -> abi::Uuid {
    v.map_or(abi::Uuid::NIL, abi::Uuid::from_u128)
}

fn block_pos([x, y, z]: [i32; 3]) -> abi::BlockPos {
    abi::BlockPos { x, y, z }
}

fn id(uuid: u128) -> abi::Uuid {
    abi::Uuid::from_u128(uuid)
}

impl Inner {
    /// Fires a built-in event of ABI 1 kind `kind` to both ABIs; whether it ended cancelled.
    pub(crate) fn fire_kind(
        &self,
        kind: u32,
        world: Option<&mut dyn crate::v2::World>,
        cancelled: bool,
        event: &mut dyn bus::Fire,
    ) -> bool {
        match Slot::of_v1(kind) {
            Some(slot) => self.fire(slot, kind, world, None, cancelled, event),
            None => cancelled,
        }
    }
}

impl PluginHost {
    /// A player joined; `world` is its world, borrowed by its owner, and `message` the join
    /// message as JSON. Returns the message a plugin put in its place.
    pub fn player_join(
        &self,
        world: &mut dyn crate::v2::World,
        player: u128,
        name: &str,
        message: &str,
    ) -> Option<NewText> {
        self.player_presence(abi::event::PLAYER_JOIN, world, player, name, message)
    }

    /// A player left; `world` is its world before the player is saved and removed (as Paper
    /// fires `PlayerQuitEvent`), `message` the leave message as JSON. Returns the message a
    /// plugin put in its place.
    pub fn player_leave(
        &self,
        world: &mut dyn crate::v2::World,
        player: u128,
        name: &str,
        message: &str,
    ) -> Option<NewText> {
        self.player_presence(abi::event::PLAYER_LEAVE, world, player, name, message)
    }

    fn player_presence(
        &self,
        kind: u32,
        world: &mut dyn crate::v2::World,
        player: u128,
        name: &str,
        message: &str,
    ) -> Option<NewText> {
        if !self.wants(kind) {
            return None;
        }
        let index = world.handle().index;
        let slot = TextSlot::new();
        let kind2 = kinds::to_v2(kind).unwrap_or_default();
        self.inner.fire_kind(
            kind,
            Some(world),
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::PlayerEvent {
                            player: id(player),
                            name: abi::Str::new(name),
                            world: index,
                            message: abi::Str::new(message),
                            message_out: slot.v1(),
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind2,
                        e2::PlayerJoinEvent {
                            player: id(player),
                            name: abi::Str::new(name),
                            world: conv.world(index),
                            message: abi::Str::new(message),
                            message_out: slot.v2(),
                        }
                    );
                },
            ),
        );
        slot.take()
    }

    /// Whether a plugin registered a plugin message channel (check before copying a payload).
    pub fn wants_channel(&self, channel: &str) -> bool {
        self.wants(abi::event::PLAYER_PLUGIN_MESSAGE)
            && self
                .inner
                .channels
                .read()
                .unwrap_or_else(PoisonError::into_inner)
                .iter()
                .any(|(_, c)| c == channel)
    }

    /// A player sent a plugin message on a registered channel.
    pub fn plugin_message(&self, world: u32, player: u128, channel: &str, data: &[u8]) {
        if !self.wants_channel(channel) {
            return;
        }
        let kind = abi::event::PLAYER_PLUGIN_MESSAGE;
        self.inner.fire_kind(
            kind,
            None,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::PluginMessageEvent {
                            world,
                            player: id(player),
                            channel: abi::Str::new(channel),
                            data: abi::Bytes::new(data),
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_PLUGIN_MESSAGE,
                        e2::PluginMessageEvent {
                            player: id(player),
                            channel: abi::Str::new(channel),
                            data: abi::Bytes::new(data),
                        }
                    );
                },
            ),
        );
    }

    /// A Bedrock player answered (`data` the answer as JSON) or closed (`None`) a form a
    /// plugin sent. Runs on the global owner.
    pub fn bedrock_form_response(&self, player: u128, form: u32, data: Option<&str>) {
        let kind = abi::event::BEDROCK_FORM_RESPONSE;
        if !self.wants(kind) {
            return;
        }
        let closed = u32::from(data.is_none());
        let data = abi::Str::new(data.unwrap_or_default());
        self.inner.fire_kind(
            kind,
            None,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::BedrockFormEvent {
                            player: id(player),
                            form,
                            closed,
                            data,
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::BEDROCK_FORM_RESPONSE,
                        e2::FormResponseEvent {
                            player: id(player),
                            form,
                            closed,
                            data,
                        }
                    );
                },
            ),
        );
    }

    /// A player completed an advancement; `message` is its chat announcement as a JSON text
    /// component (empty for none). The announcement a plugin set instead.
    pub fn advancement_done(
        &self,
        world: u32,
        player: u128,
        advancement: &str,
        message: &str,
    ) -> Option<NewText> {
        let kind = abi::event::PLAYER_ADVANCEMENT_DONE;
        if !self.wants(kind) {
            return None;
        }
        let advancement = abi::Str::new(advancement);
        let slot = TextSlot::new();
        self.inner.fire_kind(
            kind,
            None,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::AdvancementEvent {
                            world,
                            player: id(player),
                            advancement,
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_ADVANCEMENT_DONE,
                        e2::AdvancementEvent {
                            player: id(player),
                            advancement,
                            message: abi::Str::new(message),
                            message_out: slot.v2(),
                        }
                    );
                },
            ),
        );
        slot.take()
    }

    /// A player sends a chat message: whether a plugin cancelled it, and the text players
    /// see instead (the message's unsigned content). `world` is the player's world, lent by
    /// its owner (handlers read it like Paper's).
    pub fn player_chat(
        &self,
        world: Option<&mut dyn crate::v2::World>,
        player: u128,
        name: &str,
        message: &str,
    ) -> TextDecision {
        self.player_text(abi::event::PLAYER_CHAT, world, player, name, message)
    }

    /// A player runs a command (without `/`): whether a plugin cancelled it, and the command
    /// line to run instead (plain). `world` is the player's world, lent by its owner.
    pub fn player_command(
        &self,
        world: Option<&mut dyn crate::v2::World>,
        player: u128,
        name: &str,
        command: &str,
    ) -> TextDecision {
        self.player_text(abi::event::PLAYER_COMMAND, world, player, name, command)
    }

    fn player_text(
        &self,
        kind: u32,
        world: Option<&mut dyn crate::v2::World>,
        player: u128,
        name: &str,
        text: &str,
    ) -> TextDecision {
        if !self.wants(kind) {
            return TextDecision::default();
        }
        let slot = TextSlot::new();
        let kind2 = kinds::to_v2(kind).unwrap_or_default();
        let (name, text) = (abi::Str::new(name), abi::Str::new(text));
        let cancelled = self.inner.fire_kind(
            kind,
            world,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::PlayerTextEvent {
                            player: id(player),
                            name,
                            text,
                            text_out: slot.v1(),
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind2,
                        e2::PlayerTextEvent {
                            player: id(player),
                            name,
                            text,
                            text_out: slot.v2(),
                        }
                    );
                },
            ),
        );
        let (text, line) = slot.take_line();
        TextDecision {
            cancelled,
            text,
            line,
        }
    }

    /// The players of a world that moved this tick: `(player, from, to)`.
    pub fn players_moved(
        &self,
        world: &mut dyn crate::v2::World,
        moves: &[(u128, [f64; 3], [f64; 3])],
    ) {
        let kind = abi::event::PLAYERS_MOVED;
        if moves.is_empty() || !self.wants(kind) {
            return;
        }
        let v = |[x, y, z]: [f64; 3]| abi::Vec3 { x, y, z };
        let records: Vec<abi::PlayerMove> = moves
            .iter()
            .map(|&(player, from, to)| abi::PlayerMove {
                player: id(player),
                from: v(from),
                to: v(to),
            })
            .collect();
        let index = world.handle().index;
        self.inner.fire_kind(
            kind,
            Some(world),
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::PlayersMovedEvent {
                            world: index,
                            moves: records.as_ptr(),
                            count: records.len(),
                            stride: size_of::<abi::PlayerMove>(),
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    let moves: Vec<e2::PlayerMove> = records
                        .iter()
                        .map(|m| e2::PlayerMove {
                            player: m.player,
                            from: m.from,
                            to: m.to,
                        })
                        .collect();
                    record!(
                        h,
                        c,
                        e2::event::PLAYERS_MOVED,
                        e2::PlayersMovedEvent {
                            world: conv.world(index),
                            moves: abi::v2::Items::new(&moves),
                        }
                    );
                },
            ),
        );
    }

    /// Chunks of a world were handed to storage with changed blocks this tick
    /// (`CHUNKS_SAVED`, ABI 2 only), each packed as `ChunkPos.toLong`.
    pub fn chunks_saved(&self, world: &mut dyn crate::v2::World, chunks: &[i64]) {
        let kind = abi::host_slot::CHUNKS_SAVED;
        if chunks.is_empty() || !self.wants(kind) {
            return;
        }
        let index = world.handle().index;
        self.inner.fire_kind(
            kind,
            Some(world),
            false,
            &mut Both(
                |_: &mut bool, _: bus::Handlers<'_>| {},
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::CHUNKS_SAVED,
                        e2::ChunksSavedEvent {
                            world: conv.world(index),
                            chunks: abi::v2::Items::new(chunks),
                        }
                    );
                },
            ),
        );
    }

    /// An entity is about to take `amount` damage (`protection`: its enchantments' damage
    /// protection against it). Returns the damage to apply, `None` when a plugin cancelled it.
    #[allow(clippy::too_many_arguments, reason = "one parameter per field")]
    pub fn entity_damage(
        &self,
        access: Option<&mut dyn crate::v2::World>,
        world: u32,
        entity: u128,
        entity_type: &str,
        damage_type: &str,
        amount: f32,
        protection: f32,
        attacker: Option<u128>,
        direct: Option<u128>,
    ) -> Option<f32> {
        let kind = abi::event::ENTITY_DAMAGE;
        if !self.wants(kind) {
            return Some(amount);
        }
        let amount = Cell::new(amount);
        let cancelled = self.inner.fire_kind(
            kind,
            access,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    let r = record!(
                        h,
                        c,
                        kind,
                        abi::EntityDamageEvent {
                            world,
                            entity: id(entity),
                            entity_type: abi::Str::new(entity_type),
                            damage_type: abi::Str::new(damage_type),
                            amount: amount.get(),
                            attacker: uuid(attacker),
                            direct: uuid(direct),
                        }
                    );
                    amount.set(r.amount);
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    let r = record!(
                        h,
                        c,
                        e2::event::ENTITY_DAMAGE,
                        e2::EntityDamageEvent {
                            world: conv.world(world),
                            entity: id(entity),
                            kind: Conv::key(entity_type),
                            damage_type: Conv::key(damage_type),
                            amount: amount.get(),
                            attacker: uuid(attacker),
                            direct: uuid(direct),
                            protection,
                        }
                    );
                    amount.set(r.amount);
                },
            ),
        );
        (!cancelled).then(|| amount.get())
    }

    /// A player event about a block (`PLAYER_BED_ENTER`, `PLAYER_BED_LEAVE`,
    /// `PLAYER_SPAWN_CHANGE`). Returns `false` when a plugin cancelled it.
    pub fn player_block(
        &self,
        kind: u32,
        world: u32,
        player: u128,
        pos: [i32; 3],
        state: &str,
    ) -> bool {
        !self.block_event(kind, None, world, player, pos, state, None)
    }

    /// A player is about to break (`placed` `None`) or place a block. Returns `false` when a
    /// plugin cancelled it.
    pub fn block_change(
        &self,
        access: Option<&mut dyn crate::v2::World>,
        placed: Option<&PlaceFacts<'_>>,
        world: u32,
        player: u128,
        pos: [i32; 3],
        state: &str,
    ) -> bool {
        let kind = if placed.is_some() {
            abi::event::BLOCK_PLACE
        } else {
            abi::event::BLOCK_BREAK
        };
        !self.block_event(kind, access, world, player, pos, state, placed)
    }

    /// Fires a [`abi::BlockEvent`]; whether it ended cancelled.
    #[allow(clippy::too_many_arguments, reason = "one parameter per field")]
    fn block_event(
        &self,
        kind: u32,
        access: Option<&mut dyn crate::v2::World>,
        world: u32,
        player: u128,
        pos: [i32; 3],
        state: &str,
        placed: Option<&PlaceFacts<'_>>,
    ) -> bool {
        if !self.wants(kind) {
            return false;
        }
        let kind2 = kinds::to_v2(kind).unwrap_or_default();
        self.inner.fire_kind(
            kind,
            access,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::BlockEvent {
                            world,
                            player: id(player),
                            pos: block_pos(pos),
                            state: abi::Str::new(state),
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind2,
                        e2::PlayerBlockEvent {
                            world: conv.world(world),
                            player: id(player),
                            pos: block_pos(pos),
                            state: conv.state(state),
                            against: block_pos(placed.map_or(pos, |p| p.against)),
                            hand: placed.map_or(0, |p| p.hand),
                            item: conv.item(placed.map_or("", |p| p.item)),
                        }
                    );
                },
            ),
        )
    }
}

use crate::v2::events::convert::Conv;

/// How a player places a block (`BLOCK_PLACE`).
#[derive(Clone, Copy, Debug)]
pub struct PlaceFacts<'a> {
    /// The block it is placed against.
    pub against: [i32; 3],
    /// The hand (0 main, 1 off).
    pub hand: u32,
    /// The item placed as SNBT.
    pub item: &'a str,
}

/// A text a handler put in place of the server's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NewText {
    /// Plain text.
    Plain(String),
    /// A JSON text component.
    Json(String),
}

/// The last text set through a [`TextSlot`], and whether it is a whole chat line
/// ([`e2::chat_format::CHAT_LINE`]).
#[derive(Default)]
struct SlotText {
    text: Option<NewText>,
    line: bool,
}

/// Collects the last text set through a text out record of either ABI.
pub(crate) struct TextSlot {
    record: abi::TextOut,
    record2: abi::v2::TextOut,
    text: Box<SlotText>,
}

impl TextSlot {
    pub(crate) fn new() -> TextSlot {
        let mut text = Box::new(SlotText::default());
        let state = std::ptr::from_mut::<SlotText>(&mut *text).cast();
        TextSlot {
            record: abi::TextOut {
                size: abi::size_of::<abi::TextOut>(),
                state,
                set: set_text,
            },
            record2: abi::v2::TextOut {
                size: abi::size_of::<abi::v2::TextOut>(),
                state,
                set: set_text,
            },
            text,
        }
    }

    /// The record for ABI 1 plugins.
    pub(crate) fn v1(&self) -> *const abi::TextOut {
        &raw const self.record
    }

    /// The record for ABI 2 plugins.
    pub(crate) fn v2(&self) -> *const abi::v2::TextOut {
        &raw const self.record2
    }

    pub(crate) fn take(self) -> Option<NewText> {
        self.take_line().0
    }

    /// The text and whether it is a whole chat line.
    fn take_line(self) -> (Option<NewText>, bool) {
        let TextSlot { text, .. } = self;
        (text.text, text.line)
    }

    /// The text set so far, leaving none.
    pub(crate) fn take_now(&mut self) -> Option<NewText> {
        self.text.line = false;
        self.text.text.take()
    }

    /// Sets the text as a handler would.
    pub(crate) fn set(&mut self, text: NewText) {
        *self.text = SlotText {
            text: Some(text),
            line: false,
        };
    }
}

/// The text set function of a [`TextSlot`].
unsafe extern "C" fn set_text(state: *mut c_void, text: abi::Str, format: u32) {
    let _ = panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the host passes its own slot as state for the dispatch.
        let Some(slot) = (unsafe { state.cast::<SlotText>().as_mut() }) else {
            return;
        };
        // SAFETY: the plugin's string is valid for the call.
        let Some(text) = (unsafe { crate::context::str_checked(text) }) else {
            return;
        };
        let text = match format {
            abi::text_format::PLAIN => NewText::Plain(text.to_owned()),
            abi::text_format::JSON | e2::chat_format::CHAT_LINE => NewText::Json(text.to_owned()),
            _ => return,
        };
        *slot = SlotText {
            text: Some(text),
            line: format == e2::chat_format::CHAT_LINE,
        };
    }));
}

/// What the plugins decided about a chat message or command.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextDecision {
    /// A plugin cancelled it.
    pub cancelled: bool,
    /// The text a plugin put in its place; `None` keeps it.
    pub text: Option<NewText>,
    /// Chat only: `text` is the whole chat line
    /// ([`chat_format::CHAT_LINE`](e2::chat_format::CHAT_LINE)).
    pub line: bool,
}

/// What the plugins decided about a login.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoginOutcome {
    /// Whether the login is refused.
    pub refused: bool,
    /// The refusal message a plugin set; `None` keeps the server's.
    pub message: Option<NewText>,
}

/// What the plugins changed of a player's death.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerDeath {
    /// The death message a plugin set (an empty one shows none); `None` keeps the server's.
    pub message: Option<NewText>,
    /// Whether the player keeps its inventory and experience.
    pub keep_inventory: bool,
}

/// The block of an interaction on a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InteractTarget<'a> {
    /// The block.
    pub pos: [i32; 3],
    /// The clicked face (0 down, 1 up, 2 north, 3 south, 4 west, 5 east).
    pub face: u32,
    /// Its state, e.g. `minecraft:oak_door[...]`.
    pub state: &'a str,
    /// Where the cursor is on it for a use, relative to its corner.
    pub cursor: Option<[f64; 3]>,
}

mod player;

impl Inner {
    /// Fires a plugin event by its ABI 1 kind ([`Inner::fire_custom`]).
    pub(crate) fn fire_custom_kind(
        &self,
        kind: u32,
        source: (u32, &str),
        data: &[u8],
        world: Option<&mut dyn crate::v2::World>,
        cancelled: bool,
    ) -> Result<bool, Status> {
        match Slot::of_v1(kind) {
            Some(Slot::Custom(index)) => self.fire_custom(index, source, data, world, cancelled),
            _ => Err(status::INVALID_ARGUMENT),
        }
    }

    /// Fires a plugin event (`index` of its name) to both ABIs except the firing plugin
    /// (`source.0`, `u32::MAX` for none); returns whether it ended cancelled.
    pub(crate) fn fire_custom(
        &self,
        index: usize,
        source: (u32, &str),
        data: &[u8],
        world: Option<&mut dyn crate::v2::World>,
        cancelled: bool,
    ) -> Result<bool, Status> {
        let name = self
            .events
            .custom_name(index)
            .ok_or(status::INVALID_ARGUMENT)?;
        let index32 = u32::try_from(index).map_err(|_| status::INVALID_ARGUMENT)?;
        let kind = abi::limits::FIRST_CUSTOM_EVENT.saturating_add(index32);
        let kind2 = e2::event::FIRST_CUSTOM.saturating_add(index32);
        let custom = |kind: u32| abi::CustomEvent {
            header: abi::EventHeader {
                size: abi::size_of::<abi::CustomEvent>(),
                kind,
                cancelled: 0,
            },
            name: abi::Str::new(&name),
            source: abi::Str::new(source.1),
            data: abi::Bytes::new(data),
        };
        let except = (source.0 != u32::MAX).then_some(source.0);
        Ok(self.fire(
            Slot::Custom(index),
            kind,
            world,
            except,
            cancelled,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    let mut r = custom(kind);
                    r.header.cancelled = u32::from(*c);
                    h(std::ptr::from_mut(&mut r).cast());
                    *c = r.header.cancelled != 0;
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    let mut r = e2::CustomEvent {
                        header: abi::EventHeader {
                            size: abi::size_of::<e2::CustomEvent>(),
                            kind: kind2,
                            cancelled: u32::from(*c),
                        },
                        name: abi::Str::new(&name),
                        source: abi::Str::new(source.1),
                        data: abi::Bytes::new(data),
                    };
                    h(std::ptr::from_mut(&mut r).cast());
                    *c = r.header.cancelled != 0;
                },
            ),
        ))
    }
}

impl PluginHost {
    /// Fires a plugin event by name to the plugins' handlers (`source` names the firing
    /// side, e.g. a bridge to other plugin APIs); returns whether it ended cancelled, `None`
    /// when no plugin registered the name.
    pub fn fire_event(
        &self,
        name: &str,
        source: &str,
        data: &[u8],
        cancelled: bool,
    ) -> Option<bool> {
        let Slot::Custom(index) = self.inner.events.custom_slot_of(name)? else {
            return None;
        };
        self.inner
            .fire_custom(index, (u32::MAX, source), data, None, cancelled)
            .ok()
    }

    /// The newest service table offered under a name, with its version (for bridges to other
    /// plugin APIs).
    pub fn service(&self, name: &str) -> Option<(u32, *const std::ffi::c_void)> {
        self.inner
            .services
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .rev()
            .find(|s| {
                s.name == name
                    && self
                        .inner
                        .plugin(s.plugin)
                        .is_some_and(|p| p.enabled.load(std::sync::atomic::Ordering::Acquire))
            })
            .map(|s| (s.version, s.table.0.cast_const()))
    }
}
