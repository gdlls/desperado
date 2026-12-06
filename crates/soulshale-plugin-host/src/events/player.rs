//! Hook points of logins, deaths, world changes, game modes and interactions.

use std::cell::Cell;

use soulshale_abi::v2::events as e2;
use soulshale_abi::{self as abi};

use super::bus::{self, Both, record};
use super::{InteractTarget, LoginOutcome, PlayerDeath, TextSlot, block_pos, id, kinds, uuid};
use crate::PluginHost;
use crate::v2::events::convert::Conv;

impl PluginHost {
    /// A voice chat event of the built-in voice chat (`VOICE_CONNECTED`, `VOICE_DISCONNECTED`,
    /// `VOICE_SPEAK`, ABI 2 kinds of ABI 2 only): whether a handler cancelled it (only
    /// `VOICE_SPEAK` may be). Runs on the calling voice thread, on no owner; no plugin
    /// listening costs one mask check.
    pub fn voice_event(&self, kind: u32, player: u128, whispering: bool) -> bool {
        let slot = kinds::host_kind(kind);
        if !matches!(
            slot,
            kinds::VOICE_CONNECTED | kinds::VOICE_DISCONNECTED | kinds::VOICE_SPEAK
        ) || !self.inner.events.wants(slot)
        {
            return false;
        }
        let cancelled = self.inner.fire_kind(
            slot,
            None,
            false,
            &mut Both(
                |_: &mut bool, _: bus::Handlers<'_>| {},
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        e2::VoiceEvent {
                            player: abi::v2::Uuid::from_u128(player),
                            whispering: u32::from(whispering),
                        }
                    );
                },
            ),
        );
        cancelled && slot == kinds::VOICE_SPEAK
    }

    /// A player who authenticated is about to log in, before the server's checks
    /// (`PLAYER_PRE_LOGIN`, Bukkit's `AsyncPlayerPreLoginEvent`). Runs on the calling login
    /// thread; handlers may block. `None` when no plugin listens.
    pub fn player_pre_login(
        &self,
        player: u128,
        name: &str,
        (address, hostname): (&str, &str),
    ) -> Option<LoginOutcome> {
        let mut event = crate::GameEvent {
            kind: abi::host_slot::PLAYER_PRE_LOGIN,
            player,
            key: name,
            text: address,
            state: hostname,
            ..crate::GameEvent::default()
        };
        if !self.game_event(None, &mut event) {
            return None;
        }
        Some(LoginOutcome {
            refused: event.cancelled,
            message: event.text_out,
        })
    }

    /// A player logs in after the server's checks: `reason` is one of
    /// [`abi::login_reason`], `message` the refusal as JSON (empty when allowed). Runs on the
    /// global owner. `None` when no plugin listens.
    pub fn player_login(
        &self,
        player: u128,
        name: &str,
        (address, hostname): (&str, &str),
        reason: u32,
        message: &str,
    ) -> Option<LoginOutcome> {
        let kind = abi::event::PLAYER_LOGIN;
        if !self.wants(kind) {
            return None;
        }
        let slot = TextSlot::new();
        let (name, address, message) = (
            abi::Str::new(name),
            abi::Str::new(address),
            abi::Str::new(message),
        );
        let refused = self.inner.fire_kind(
            kind,
            None,
            reason != abi::login_reason::ALLOWED,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::LoginEvent {
                            player: id(player),
                            name,
                            address,
                            reason,
                            message,
                            message_out: slot.v1(),
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_LOGIN,
                        e2::LoginEvent {
                            player: id(player),
                            name,
                            address,
                            reason,
                            message,
                            message_out: slot.v2(),
                            hostname: abi::Str::new(hostname),
                        }
                    );
                },
            ),
        );
        Some(LoginOutcome {
            refused,
            message: slot.take(),
        })
    }

    /// A player died; `message` is its death message as JSON (empty when none is shown) and
    /// `access` its world as far as the hook site lends it. `None` when no plugin listens.
    #[allow(clippy::too_many_arguments, reason = "one parameter per field")]
    pub fn player_death(
        &self,
        access: Option<&mut dyn crate::v2::World>,
        world: u32,
        player: u128,
        damage_type: &str,
        killer: Option<u128>,
        message: &str,
        keep_inventory: bool,
    ) -> Option<PlayerDeath> {
        let kind = abi::event::PLAYER_DEATH;
        if !self.wants(kind) {
            return None;
        }
        let slot = TextSlot::new();
        let keep = Cell::new(keep_inventory);
        let message = abi::Str::new(message);
        self.inner.fire_kind(
            kind,
            access,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    let r = record!(
                        h,
                        c,
                        kind,
                        abi::PlayerDeathEvent {
                            world,
                            player: id(player),
                            damage_type: abi::Str::new(damage_type),
                            killer: uuid(killer),
                            message,
                            message_out: slot.v1(),
                            keep_inventory: u32::from(keep.get()),
                        }
                    );
                    keep.set(r.keep_inventory != 0);
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    let r = record!(
                        h,
                        c,
                        e2::event::PLAYER_DEATH,
                        e2::PlayerDeathEvent {
                            world: conv.world(world),
                            player: id(player),
                            damage_type: Conv::key(damage_type),
                            killer: uuid(killer),
                            message,
                            message_out: slot.v2(),
                            keep_inventory: u32::from(keep.get()),
                        }
                    );
                    keep.set(r.keep_inventory != 0);
                },
            ),
        );
        Some(PlayerDeath {
            message: slot.take(),
            keep_inventory: keep.get(),
        })
    }

    /// A mob died; `access` is its world as far as the hook site lends it.
    pub fn entity_death(
        &self,
        access: Option<&mut dyn crate::v2::World>,
        world: u32,
        entity: u128,
        entity_type: &str,
        damage_type: &str,
        killer: Option<u128>,
    ) {
        let kind = abi::event::ENTITY_DEATH;
        if !self.wants(kind) {
            return;
        }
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
                        abi::EntityDeathEvent {
                            world,
                            entity: id(entity),
                            entity_type: abi::Str::new(entity_type),
                            damage_type: abi::Str::new(damage_type),
                            killer: uuid(killer),
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::ENTITY_DEATH,
                        e2::EntityDeathEvent {
                            world: conv.world(world),
                            entity: id(entity),
                            kind: Conv::key(entity_type),
                            damage_type: Conv::key(damage_type),
                            killer: uuid(killer),
                        }
                    );
                },
            ),
        );
    }

    /// A player respawned (`respawn`) or arrived from another world, now in `world` at `pos`
    /// turned to `[yaw, pitch]`.
    pub fn player_world(
        &self,
        respawn: bool,
        world: &mut dyn crate::v2::World,
        player: u128,
        from: u32,
        pos: [f64; 3],
        [yaw, pitch]: [f32; 2],
    ) {
        let kind = if respawn {
            abi::event::PLAYER_RESPAWN
        } else {
            abi::event::PLAYER_CHANGE_WORLD
        };
        if !self.wants(kind) {
            return;
        }
        let index = world.handle().index;
        let kind2 = kinds::to_v2(kind).unwrap_or_default();
        let [x, y, z] = pos;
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
                        abi::PlayerWorldEvent {
                            player: id(player),
                            from,
                            world: index,
                            pos: abi::Vec3 { x, y, z },
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    let to = conv.location(crate::Location {
                        world: index,
                        pos,
                        yaw,
                        pitch,
                    });
                    record!(
                        h,
                        c,
                        kind2,
                        e2::PlayerWorldEvent {
                            player: id(player),
                            from: conv.world(from),
                            to,
                        }
                    );
                },
            ),
        );
    }

    /// A player's game mode is about to change (modes from [`abi::game_mode`]). Returns
    /// `false` when a plugin cancelled it.
    pub fn game_mode_change(&self, world: u32, player: u128, from: u32, to: u32) -> bool {
        let kind = abi::event::PLAYER_GAME_MODE_CHANGE;
        if !self.wants(kind) {
            return true;
        }
        !self.inner.fire_kind(
            kind,
            None,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::GameModeEvent {
                            world,
                            player: id(player),
                            from,
                            to,
                        }
                    );
                },
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_GAME_MODE_CHANGE,
                        e2::GameModeEvent {
                            player: id(player),
                            from,
                            to,
                        }
                    );
                },
            ),
        )
    }

    /// A player uses `item` in `hand` (from [`abi::hand`]) on a block or in the air, hits a
    /// block or the air, or steps on a block; `action` is one of [`abi::interact`]. `stack` is
    /// the whole stack as SNBT (empty: one of `item`). Returns `false` when a plugin cancelled
    /// it.
    #[allow(clippy::too_many_arguments, reason = "one parameter per field")]
    pub fn player_interact(
        &self,
        access: Option<&mut dyn crate::v2::World>,
        world: u32,
        player: u128,
        action: u32,
        hand: u32,
        item: &str,
        stack: &str,
        block: Option<InteractTarget<'_>>,
    ) -> bool {
        let kind = abi::event::PLAYER_INTERACT;
        if !self.wants(kind) {
            return true;
        }
        let pos = block_pos(block.map_or([0; 3], |b| b.pos));
        let face = block.map_or(0, |b| b.face);
        let state = block.map_or("", |b| b.state);
        let cursor = block.and_then(|b| b.cursor);
        let [cx, cy, cz] = cursor.unwrap_or([0.0; 3]);
        !self.inner.fire_kind(
            kind,
            access,
            false,
            &mut Both(
                |c: &mut bool, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        kind,
                        abi::InteractEvent {
                            world,
                            player: id(player),
                            action,
                            hand,
                            item: abi::Str::new(item),
                            pos,
                            face,
                            state: abi::Str::new(state),
                        }
                    );
                },
                |c: &mut bool, conv: &mut Conv, h: bus::Handlers<'_>| {
                    let item = if stack.is_empty() {
                        conv.item_of(item)
                    } else {
                        conv.item(stack)
                    };
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_INTERACT,
                        e2::InteractEvent {
                            world: conv.world(world),
                            player: id(player),
                            action,
                            hand,
                            item,
                            pos,
                            face,
                            state: conv.state(state),
                            cursor: soulshale_abi::v2::Vec3 {
                                x: cx,
                                y: cy,
                                z: cz
                            },
                            has_cursor: u32::from(cursor.is_some())
                        }
                    );
                },
            ),
        )
    }
}

impl PluginHost {
    /// Whether a plugin listens to dialog custom clicks (check before decoding a payload).
    pub fn wants_custom_click(&self) -> bool {
        self.wants(kinds::PLAYER_CUSTOM_CLICK)
    }

    /// A player clicked a dialog button or link with a custom action (`custom_click_action`):
    /// `payload` is its payload as SNBT, empty without one. ABI 2 only.
    pub fn player_custom_click(&self, player: u128, action: &str, payload: &str) {
        let slot = kinds::PLAYER_CUSTOM_CLICK;
        if !self.wants(slot) {
            return;
        }
        self.inner.fire_kind(
            slot,
            None,
            false,
            &mut Both(
                |_: &mut bool, _: bus::Handlers<'_>| {},
                |c: &mut bool, _: &mut Conv, h: bus::Handlers<'_>| {
                    record!(
                        h,
                        c,
                        e2::event::PLAYER_CUSTOM_CLICK,
                        e2::CustomClickEvent {
                            player: id(player),
                            id: abi::Str::new(action),
                            payload: abi::Str::new(payload),
                        }
                    );
                },
            ),
        );
    }
}
