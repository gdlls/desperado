//! Moved out of the parent module to keep it within the file size limit.

#[allow(clippy::wildcard_imports, reason = "moved out of the parent module")]
use super::*;

/// `Player.remove` for a player that leaves or a dead player that respawns: open menus close,
/// the carried stack and the crafting grid drop (`player.drop(stack, false)`).
pub(crate) fn drop_menus_on_leave(level: &mut Level, id: EntityId) {
    let Some((pos, rot)) = level.entities.store.get(id).map(|e| (e.pos(), e.rot())) else {
        return;
    };
    let eye = soulshale_game::player::player_eye_height(&level.entities, id);
    let Some(player) = level.entities.player_mut(id) else {
        return;
    };
    // A vanished player was not counted as a viewer either.
    let spectator = player.unseen();
    let mut inv = std::mem::take(&mut player.inventory);
    let mut drops = Vec::new();
    soulshale_game::menu::container::close_on_leave(&mut inv, level, spectator, &mut drops);
    let Some(player) = level.entities.player_mut(id) else {
        return;
    };
    player.inventory = inv;
    // The entity's random, which the death drops (`Inventory.dropAll`) drew from before.
    let mut state = player.survival.random.state();
    let throws: Vec<_> = drops
        .into_iter()
        .map(|drop| {
            let (from, velocity) = soulshale_game::player::play::throw_motion(
                pos, eye, rot.y_rot, rot.x_rot, &mut state,
            );
            (from, velocity, drop.stack)
        })
        .collect();
    player.survival.random = soulshale_base::random::LegacyRandom::from_state(state);
    for (from, velocity, stack) in throws {
        soulshale_game::block::drops::spawn_item(level, from, stack, velocity, 40, None);
    }
}
