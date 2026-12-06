//! Bukkit's `PlayerVelocityEvent`, moved out of the parent module to keep it within the file
//! size limit.

use soulshale_world::entity::{EntityFlags, EntityMut};

use super::Env;

/// `ServerEntity.sendChanges` of a hurt player (`hurtMarked`): the velocity its client is about
/// to get, which a plugin may change; cancelled, the client keeps its own. `reported`: the
/// velocity the event shows instead of the current one (a player's attack: from before the hit).
/// A player the hit killed gets it after its death's drops and statistics
/// ([`Effect::DyingVelocity`](crate::survival::Effect::DyingVelocity)), as on Paper.
pub(super) fn hurt_marked(
    entity: &mut EntityMut<'_>,
    survival: &super::Survival,
    env: &mut Env<'_>,
    reported: Option<soulshale_base::Vec3>,
) {
    if !entity.as_ref().flags().contains(EntityFlags::HURT_MARKED) {
        return;
    }
    let uuid = entity.as_ref().uuid();
    let velocity = reported.unwrap_or_else(|| entity.as_ref().velocity());
    if survival.is_dead_or_dying() {
        let player = entity.as_ref().id();
        env.out
            .push(crate::survival::Effect::DyingVelocity { player, velocity });
        return;
    }
    match crate::gameplay_actions::player_velocity(env.hooks, env.hook_world, uuid, velocity) {
        None => entity.set_flags(EntityFlags::HURT_MARKED, false),
        Some(v) if v != velocity => entity.set_velocity(v),
        Some(_) => {}
    }
}

/// [`hurt_marked`] of a player that died of the hit, after its death: the event's answer goes
/// to the motion the tracker sends.
pub fn dying_velocity(
    entities: &mut crate::entities::Entities,
    player: soulshale_world::entity::EntityId,
    velocity: soulshale_base::Vec3,
) {
    let kind = crate::gameplay_actions::kind_of(crate::gameplay_actions::action::PLAYER_VELOCITY);
    let (Some(hooks), Some(uuid)) = (
        entities.hooks_for(kind),
        entities.store.get(player).map(|e| e.uuid()),
    ) else {
        return;
    };
    let world = crate::hooks::HookWorld::NONE;
    let answer = crate::gameplay_actions::player_velocity(&*hooks, world, uuid, velocity);
    if let Some(mut e) = entities.store.get_mut(player) {
        match answer {
            None => e.set_flags(EntityFlags::HURT_MARKED, false),
            Some(v) if v != velocity => e.set_velocity(v),
            Some(_) => {}
        }
    }
}
