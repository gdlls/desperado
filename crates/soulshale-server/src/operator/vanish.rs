//! Vanish (`/soulshale vanish`): a vanished player's entity is hidden by default (what
//! Bukkit's `isVisibleByDefault` and `canSee` read), it is off the tab lists, the server list's
//! count and sample, and joins and leaves without a message. Players with
//! `soulshale.command.vanish.see` still see it. The vanished players are kept across restarts.
//!
//! Behind a `soulshale-proxy`, the proxy's admins vanish on every server: the proxy vouches for
//! an admin and its vanish at each login (signed with the forwarding secret), the server tells
//! the proxy when the admin's vanish changes here and follows the proxy's changes
//! ([`soulshale_net::PROXY_VANISH_CHANNEL`]).

use soulshale_game::commands::SoulshaleOp;
use soulshale_game::player::Connection;
use soulshale_protocol::packets::play::clientbound::{CustomPayload, PlayerInfoRemove};
use soulshale_protocol::types::{Identifier, RawBytes, Uuid as WireUuid};
use soulshale_world::entity::EntityFlags;

use crate::global::Global;
use crate::player_list::Uuid;

/// Whether a player sees vanished players: the permission plugin's answer, else operators of
/// the node's default level.
pub(crate) fn sees(global: &Global, uuid: u128) -> bool {
    let (node, level) = SoulshaleOp::VANISH_SEE;
    let op_level = global.access.op_level(uuid);
    global
        .plugins
        .permission_answer(uuid, node, op_level.is_some())
        .unwrap_or_else(|| op_level.is_some_and(|l| l >= level))
}

/// Which online players `viewer` may know of (by UUID): all for the console, functions and
/// command blocks (`None`) and for players who see vanished players; else everybody but the
/// vanished players, except itself. For `/list`, name arguments, suggestions and ping.
pub(crate) fn known_to(global: &Global, viewer: Option<u128>) -> impl Fn(u128) -> bool + '_ {
    let all = !global.players.any_vanished() || viewer.is_none_or(|v| sees(global, v));
    move |uuid| all || Some(uuid) == viewer || !global.players.is_vanished(uuid)
}

/// A joining player (in its world, before the tab list goes out): whether it is vanished (it
/// joins without a message). Costs one flag test while nobody is vanished.
pub(crate) fn on_join(global: &Global, uuid: u128, connection: &mut Connection) -> bool {
    let chunks = &mut connection.chunks;
    if !global.players.any_vanished() {
        return false;
    }
    let vanished = global.players.is_vanished(uuid);
    let sees = sees(global, uuid);
    chunks.vanish.vanished = vanished;
    chunks.vanish.sees = sees;
    global.players.set_sees_vanished(Uuid(uuid), sees);
    vanished
}

/// A login, before `canPlayerLogin`: what the proxy in front signed about the player. A proxy
/// admin is an operator while it plays (not saved in `ops.json`) and vanished as on the proxy.
/// Returns the player's UUID.
pub(crate) fn on_login(global: &Global, check: &soulshale_net::LoginCheck) -> u128 {
    let uuid = check.profile.id.0;
    let admin = check.proxy.filter(|s| s.admin);
    global.access.set_proxy_admin(uuid, admin.is_some());
    if let Some(standing) = admin
        && global.players.set_vanished(uuid, standing.vanished)
    {
        global.operator.save(&global.players.vanished());
    }
    uuid
}

/// The proxy asks to vanish its admin `uuid` or show it again (a plugin message of the
/// player's connection). Runs on the global owner; the proxy hears back what holds now.
pub(crate) fn from_proxy(global: &Global, uuid: u128, vanished: bool) {
    if !global.access.is_proxy_admin(uuid) {
        return;
    }
    if set(global, uuid, vanished) != Outcome::Changed {
        report(global, uuid, global.players.is_vanished(uuid));
    }
}

/// Tells the proxy in front that its admin `uuid` is vanished or visible now.
fn report(global: &Global, uuid: u128, vanished: bool) {
    if !global.access.is_proxy_admin(uuid) {
        return;
    }
    let (Some((sink, _)), Ok(channel)) = (
        global.players.connection(Uuid(uuid)),
        Identifier::new(soulshale_net::PROXY_VANISH_CHANNEL),
    ) else {
        return;
    };
    sink.send(&CustomPayload {
        channel,
        data: RawBytes(vec![u8::from(vanished)]),
    });
}

/// Restores the vanished players of the state file at the start.
pub(crate) fn restore(global: &Global) {
    for uuid in global.operator.take_restored_vanished() {
        global.players.set_vanished(uuid, true);
    }
}

/// What [`set`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Changed,
    Unchanged,
    /// A plugin cancelled it (`PLAYER_VANISH`).
    Cancelled,
}

/// Vanishes a player (online or not) or shows it again. Runs on the global owner.
pub(crate) fn set(global: &Global, uuid: u128, vanished: bool) -> Outcome {
    if global.players.is_vanished(uuid) == vanished {
        return Outcome::Unchanged;
    }
    if !super::events::vanish(global, uuid, vanished) {
        return Outcome::Cancelled;
    }
    global.players.set_vanished(uuid, vanished);
    global.operator.save(&global.players.vanished());
    refresh(global, uuid, vanished);
    report(global, uuid, vanished);
    Outcome::Changed
}

/// Applies a change of `uuid`: who sees vanished players, its entity's default and the tab
/// lists of the players that do not see it.
fn refresh(global: &Global, uuid: u128, vanished: bool) {
    let players = global.players.snapshot();
    let mut seeing = Vec::with_capacity(players.len());
    for p in &players {
        let sees = sees(global, p.uuid.0);
        global.players.set_sees_vanished(p.uuid, sees);
        seeing.push((p.uuid.0, sees));
    }
    let entry = global
        .players
        .info_entries()
        .into_iter()
        .find(|e| e.uuid == uuid);
    for p in &players {
        if p.uuid.0 == uuid || seeing.iter().any(|&(u, s)| u == p.uuid.0 && s) {
            continue;
        }
        if vanished {
            p.sink.send(&PlayerInfoRemove {
                ids: vec![WireUuid(uuid)],
            });
        } else if let Some(entry) = &entry {
            p.sink
                .send(&soulshale_game::player::join::player_info_add([entry]));
        }
    }
    for world in global.dimensions.worlds() {
        let seeing = seeing.clone();
        global.run_in_world(world, move |w| {
            let entities = w.entities_mut();
            let ids: Vec<(soulshale_world::entity::EntityId, u128)> = entities
                .players
                .iter()
                .filter_map(|(id, _)| entities.store.get(id).map(|e| (id, e.uuid())))
                .collect();
            for (id, player_uuid) in ids {
                let Some(player) = entities.player_mut(id) else {
                    continue;
                };
                let chunks = &mut player.connection.chunks;
                if let Some(&(_, sees)) = seeing.iter().find(|&&(u, _)| u == player_uuid) {
                    chunks.vanish.sees = sees;
                }
                if player_uuid == uuid {
                    chunks.vanish.vanished = vanished;
                }
                // `ChunkMap.updatePlayer` for every entity: the views are checked again.
                player.connection.movement.chunk_move = true;
            }
            if !vanished
                && let Some(id) = entities.player_by_uuid(uuid)
                && let Some(mut e) = entities.store.get_mut(id)
            {
                e.set_flags(EntityFlags::HIDDEN_BY_DEFAULT, false);
            }
        });
    }
}

/// Whether the source may vanish another player (`soulshale.command.vanish.others`).
pub(crate) fn others_requirement() -> soulshale_command::Requirement {
    let (node, level) = SoulshaleOp::VANISH_OTHERS;
    soulshale_command::Requirement {
        level,
        permission: Some(node),
        node_decides: true,
    }
}
