//! The typed records of the events of connections, clients and commands (ABI 2.3 only) that
//! the server fires as a [`GameEvent`] named by its ABI 2 kind: which field of the generic
//! record goes where, and which changes of the handlers go back.
//!
//! - `PLAYER_CLIENT_OPTIONS`: `entity` the player, `key` the language, `value` the view
//!   distance, `cause` the chat visibility, `extra` the skin parts, `pos` the main hand and the
//!   particle status, `flags` 1 chat colors, 2 text filtering, 4 server listings.
//! - `PLAYER_CLIENT_LOADED`: `entity` the player, `flags` timed out.
//! - `PLAYER_INPUT`: `entity` the player, `flags` the keys.
//! - `PLAYER_ARM_SWING`: `entity` the player, `cause` the hand.
//! - `PLAYER_USE_UNKNOWN_ENTITY`: `entity` the player, `value` the entity id, `flags` attack,
//!   `cause` the hand, `to` the clicked point.
//! - `PLAYER_RECIPE_BOOK_SETTINGS`: `entity` the player, `cause` the book, `flags` 1 open,
//!   2 filtering.
//! - `PLAYER_CONNECTION_CLOSE`: `entity` the player, `key` its name, `text` its address.
//! - `PLAYER_SPAWN_LOCATION`: `entity` the player, `key` its name, `flags` new player, `to`
//!   the location (in and out).
//! - `SERVER_COMMAND`: `cause` the sender, `key` the RCON client's address (empty for the
//!   console), `text` the command (a changed one goes back as the text).
//! - `UNKNOWN_COMMAND`: `entity` the player (0 for the console), `key` the command, `text` the
//!   message as JSON (a changed one goes back as the text).

use soulshale_abi::v2::events::{self as e2, event};
use soulshale_abi::v2::{Str, Uuid, Vec3};

use super::convert::{Conv, from_location};
use crate::events::bus::{Handlers, record};
use crate::events::{GameEvent, TextSlot};

/// Builds the ABI 2 record of `e.kind`, runs `h` on it and takes back the handlers' changes.
pub(crate) fn fire(
    e: &mut GameEvent<'_>,
    text: &mut TextSlot,
    c: &mut bool,
    conv: &mut Conv,
    h: Handlers<'_>,
) {
    let player = Uuid::from_u128(e.entity);
    match e.kind {
        event::PLAYER_CLIENT_OPTIONS => {
            record!(
                h,
                c,
                event::PLAYER_CLIENT_OPTIONS,
                e2::ClientOptionsEvent {
                    player,
                    locale: Str::new(e.key),
                    view_distance: i32::try_from(e.value).unwrap_or(0),
                    chat_visibility: e.cause,
                    chat_colors: e.flags & 1,
                    skin_parts: u32::try_from(e.extra).unwrap_or(0),
                    main_hand: u32::try_from(e.pos[0]).unwrap_or(1),
                    text_filtering: (e.flags >> 1) & 1,
                    server_listings: (e.flags >> 2) & 1,
                    particle_status: u32::try_from(e.pos[1]).unwrap_or(0),
                }
            );
        }
        event::PLAYER_CLIENT_LOADED => {
            record!(
                h,
                c,
                event::PLAYER_CLIENT_LOADED,
                e2::ClientLoadedEvent {
                    player,
                    timed_out: e.flags & 1
                }
            );
        }
        event::PLAYER_INPUT => {
            record!(
                h,
                c,
                event::PLAYER_INPUT,
                e2::InputEvent {
                    player,
                    keys: e.flags
                }
            );
        }
        event::PLAYER_ARM_SWING => {
            record!(
                h,
                c,
                event::PLAYER_ARM_SWING,
                e2::ArmSwingEvent {
                    player,
                    hand: e.cause
                }
            );
        }
        event::PLAYER_USE_UNKNOWN_ENTITY => {
            let point = Vec3 {
                x: e.to.pos[0],
                y: e.to.pos[1],
                z: e.to.pos[2],
            };
            record!(
                h,
                c,
                event::PLAYER_USE_UNKNOWN_ENTITY,
                e2::UnknownEntityEvent {
                    player,
                    entity_id: i32::try_from(e.value).unwrap_or(0),
                    attack: e.flags & 1,
                    hand: e.cause,
                    point
                }
            );
        }
        event::PLAYER_RECIPE_BOOK_SETTINGS => {
            record!(
                h,
                c,
                event::PLAYER_RECIPE_BOOK_SETTINGS,
                e2::RecipeBookSettingsEvent {
                    player,
                    book: e.cause,
                    open: e.flags & 1,
                    filtering: (e.flags >> 1) & 1
                }
            );
        }
        event::PLAYER_CONNECTION_CLOSE => {
            record!(
                h,
                c,
                event::PLAYER_CONNECTION_CLOSE,
                e2::ConnectionCloseEvent {
                    player,
                    name: Str::new(e.key),
                    address: Str::new(e.text)
                }
            );
        }
        event::PLAYER_SPAWN_LOCATION => {
            let location = conv.location(e.to);
            let r = record!(
                h,
                c,
                event::PLAYER_SPAWN_LOCATION,
                e2::SpawnLocationEvent {
                    player,
                    name: Str::new(e.key),
                    new_player: e.flags & 1,
                    location
                }
            );
            e.to = from_location(r.location);
        }
        event::SERVER_COMMAND => {
            record!(
                h,
                c,
                event::SERVER_COMMAND,
                e2::ServerCommandEvent {
                    sender: e.cause,
                    command: Str::new(e.text),
                    command_out: text.v2(),
                    address: Str::new(e.key)
                }
            );
        }
        event::UNKNOWN_COMMAND => {
            record!(
                h,
                c,
                event::UNKNOWN_COMMAND,
                e2::UnknownCommandEvent {
                    player,
                    command: Str::new(e.key),
                    message: Str::new(e.text),
                    message_out: text.v2()
                }
            );
        }
        _ => super::gameplay::fire(e, c, conv, h),
    }
}
