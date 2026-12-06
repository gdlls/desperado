//! Entities of the world a plugin call runs on: where they are, spawning (`/summon`), removing,
//! teleporting (`/tp`), box queries, NBT (`/data`) and effects (`/effect`).

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "Vanilla's numeric casts: `as` truncates, saturates and rounds like Java's primitive conversions"
)]

use super::ReadWorld;

use soulshale_abi::{effect_flag, status};
use soulshale_data::entity::EntityTypeId;
use soulshale_game::effect::{EffectInstance, MobEffect};
use soulshale_nbt::Compound;
use soulshale_plugin_host::Location;
use soulshale_world::entity::EntityFlags;

use super::PluginWorld;
use super::player_props::{any_entity, env, position, qualified, server_source};
use crate::commands::exec;

type Result<T> = std::result::Result<T, i32>;

pub(super) fn entity_location(w: &impl ReadWorld, entity: u128) -> Result<Location> {
    let entities = w.entities()?;
    let e = entities
        .store
        .get(any_entity(entities, entity)?)
        .ok_or(status::NOT_FOUND)?;
    let (pos, rot) = (e.pos(), e.rot());
    Ok(Location {
        world: w.world_id(),
        pos: [pos.x, pos.y, pos.z],
        yaw: rot.y_rot,
        pitch: rot.x_rot,
    })
}

pub(super) fn entity_type(w: &impl ReadWorld, entity: u128) -> Result<String> {
    let entities = w.entities()?;
    let e = entities
        .store
        .get(any_entity(entities, entity)?)
        .ok_or(status::NOT_FOUND)?;
    Ok(e.kind().name().to_owned())
}

/// `/tp`: within this world at once; players to another world between ticks, as `/tp` moves
/// targets of another world (like through a portal).
pub(super) fn teleport(w: &mut PluginWorld<'_>, entity: u128, to: Location) -> Result<()> {
    let pos = position(to.pos)?;
    if !to.yaw.is_finite() || !to.pitch.is_finite() || !exec::in_spawnable_bounds(pos) {
        return Err(status::INVALID_ARGUMENT);
    }
    let world = w.0.id();
    let id = any_entity(w.0.entities(), entity)?;
    let target =
        crate::commands::local_target(w.0.entities(), world, id).ok_or(status::NOT_FOUND)?;
    if to.world == u32::from(world.0) {
        return exec::teleport_local(
            w.0.level_mut(),
            w.1,
            &target,
            pos,
            0,
            to.yaw,
            to.pitch,
            soulshale_abi::teleport_cause::PLUGIN,
        )
        .map_err(|_| status::INVALID_ARGUMENT);
    }
    let destination = exec::plugin_world(w.1, to.world).ok_or(status::INVALID_ARGUMENT)?;
    if !target.is_player() {
        return Err(status::UNSUPPORTED);
    }
    exec::move_to_world(
        w.1,
        &target,
        destination,
        pos,
        Some((to.yaw, to.pitch)),
        Some(soulshale_abi::teleport_cause::PLUGIN),
    );
    Ok(())
}

/// `setDeltaMovement` with `hurtMarked`: the tracker sends the motion to everyone, the entity
/// itself too.
pub(super) fn set_velocity(w: &mut PluginWorld<'_>, entity: u128, v: [f64; 3]) -> Result<()> {
    let velocity = position(v)?;
    let entities = w.0.entities_mut();
    let id = any_entity(entities, entity)?;
    let mut e = entities.store.get_mut(id).ok_or(status::NOT_FOUND)?;
    e.set_velocity(velocity);
    e.set_flags(EntityFlags::HURT_MARKED, true);
    Ok(())
}

pub(super) fn spawn_entity(
    w: &mut PluginWorld<'_>,
    kind: &str,
    pos: [f64; 3],
    nbt: &Compound,
) -> Result<u128> {
    let pos = position(pos)?;
    let source = server_source(w, pos)?;
    crate::commands::summon_for(
        &mut env(w),
        &source,
        &qualified(kind),
        pos,
        nbt,
        true,
        soulshale_abi::spawn_reason::PLUGIN,
    )
    .map(|target| target.uuid)
    .map_err(|_| status::INVALID_ARGUMENT)
}

/// `Entity.discard`; players cannot be removed.
pub(super) fn remove_entity(w: &mut PluginWorld<'_>, entity: u128) -> Result<()> {
    let entities = w.0.entities_mut();
    let id = any_entity(entities, entity)?;
    if entities.player(id).is_some() {
        return Err(status::INVALID_ARGUMENT);
    }
    entities.despawn(id);
    Ok(())
}

/// The entities whose bounding box intersects the box from `min` to `max`, in section order.
pub(super) fn entities_in_box(
    w: &impl ReadWorld,
    min: [f64; 3],
    max: [f64; 3],
    kind: Option<&str>,
    found: &mut dyn FnMut(EntityInfo),
) {
    let kind = match kind {
        Some(name) => match EntityTypeId::by_name(&qualified(name)) {
            Some(kind) => Some(kind),
            None => return,
        },
        None => None,
    };
    let Ok(entities) = w.entities() else {
        return;
    };
    let store = &entities.store;
    let area = soulshale_base::Aabb::new(min[0], min[1], min[2], max[0], max[1], max[2]);
    store.for_each_in(&area, false, |id| {
        if let Some(e) = store.get(id)
            && kind.is_none_or(|k| e.kind() == k)
        {
            let (pos, rot) = (e.pos(), e.rot());
            found(EntityInfo {
                uuid: e.uuid(),
                pos: [pos.x, pos.y, pos.z],
                yaw: rot.y_rot,
                pitch: rot.x_rot,
                kind: u32::from(e.kind().0),
            });
        }
    });
}

/// The entities whose position lies within `radius` of `center`, nearest first, through the
/// section index; nothing for an unknown type or a radius that is no distance.
pub(super) fn entities_near(
    w: &impl ReadWorld,
    center: [f64; 3],
    radius: f64,
    kind: Option<&str>,
) -> Vec<u128> {
    let Ok(center) = position(center) else {
        return Vec::new();
    };
    if !radius.is_finite() || radius < 0.0 {
        return Vec::new();
    }
    let kind = match kind {
        Some(name) => match EntityTypeId::by_name(&qualified(name)) {
            Some(kind) => Some(kind),
            None => return Vec::new(),
        },
        None => None,
    };
    let Ok(entities) = w.entities() else {
        return Vec::new();
    };
    let store = &entities.store;
    let area = soulshale_base::Aabb::new(
        center.x - radius,
        center.y - radius,
        center.z - radius,
        center.x + radius,
        center.y + radius,
        center.z + radius,
    );
    let mut found = Vec::new();
    store.for_each_in(&area, false, |id| {
        if let Some(e) = store.get(id)
            && kind.is_none_or(|k| e.kind() == k)
        {
            let distance = e.pos().distance_to_sqr(center);
            if distance <= radius * radius {
                found.push((distance, e.uuid()));
            }
        }
    });
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, uuid)| uuid).collect()
}

pub(super) fn entity_nbt(w: &impl ReadWorld, entity: u128) -> Result<Compound> {
    let entities = w.entities()?;
    crate::commands::entity_nbt(entities, any_entity(entities, entity)?).ok_or(status::NOT_FOUND)
}

/// `/data merge entity`; players refuse it as in Vanilla.
pub(super) fn merge_entity_nbt(
    w: &mut PluginWorld<'_>,
    entity: u128,
    nbt: &Compound,
) -> Result<()> {
    let entities = w.0.entities_mut();
    let id = any_entity(entities, entity)?;
    if entities.player(id).is_some() {
        return merge_player_tags(entities, id, nbt);
    }
    let old = crate::commands::entity_nbt(entities, id).ok_or(status::NOT_FOUND)?;
    let mut merged = old.clone();
    crate::commands::merge_compound(&mut merged, nbt);
    if merged == old {
        return Ok(());
    }
    crate::commands::apply_entity_nbt(entities, id, &merged).map_err(|_| status::INVALID_ARGUMENT)
}

/// A player's data is not merged (as `/data` refuses players), but its `Tags` are set as `/tag`
/// changes them (a plugin's `addScoreboardTag`); any other key is `INVALID_ARGUMENT`.
fn merge_player_tags(
    entities: &mut soulshale_game::entities::Entities,
    id: soulshale_world::entity::EntityId,
    nbt: &Compound,
) -> Result<()> {
    let (Some(soulshale_nbt::Tag::List(list)), 1) = (nbt.get("Tags"), nbt.len()) else {
        return Err(status::INVALID_ARGUMENT);
    };
    let wanted = list
        .0
        .iter()
        .map(|t| {
            t.as_str()
                .map(str::to_owned)
                .ok_or(status::INVALID_ARGUMENT)
        })
        .collect::<Result<Vec<_>>>()?;
    let stale: Vec<String> = entities
        .tags_of(id)
        .iter()
        .filter(|t| !wanted.contains(t))
        .cloned()
        .collect();
    for tag in &stale {
        entities.remove_tag(id, tag);
    }
    for tag in &wanted {
        entities.add_tag(id, tag);
    }
    Ok(())
}

/// A `minecraft:mob_effect` by id.
fn mob_effect(name: &str) -> Result<MobEffect> {
    soulshale_data::registry::MOB_EFFECT
        .id(&qualified(name))
        .and_then(|id| MobEffect::from_id(i32::from(id)))
        .ok_or(status::INVALID_ARGUMENT)
}

/// `/effect give`: `INVALID_ARGUMENT` for an entity that cannot have the effect. A weaker
/// effect than the one it has changes nothing, as in Vanilla.
pub(super) fn add_effect(
    w: &mut PluginWorld<'_>,
    entity: u128,
    effect: &str,
    duration: i32,
    amplifier: i32,
    flags: u32,
) -> Result<()> {
    use soulshale_game::effect::instance::INFINITE;
    let known = effect_flag::AMBIENT | effect_flag::HIDE_PARTICLES | effect_flag::HIDE_ICON;
    if (duration <= 0 && duration != INFINITE)
        || !(0..=255).contains(&amplifier)
        || flags & !known != 0
    {
        return Err(status::INVALID_ARGUMENT);
    }
    let effect = mob_effect(effect)?;
    let entities = w.0.entities_mut();
    let id = any_entity(entities, entity)?;
    let kind = entities.store.get(id).ok_or(status::NOT_FOUND)?.kind();
    if entities.effects(id).is_none()
        || !soulshale_game::effect::can_be_affected(kind, effect)
        || soulshale_game::effect::refuses_all_effects(kind)
    {
        return Err(status::INVALID_ARGUMENT);
    }
    let instance = EffectInstance::with_flags(
        effect,
        duration,
        amplifier,
        flags & effect_flag::AMBIENT != 0,
        flags & effect_flag::HIDE_PARTICLES == 0,
        flags & effect_flag::HIDE_ICON == 0,
    );
    soulshale_game::effect::living::add_queued(entities, id, instance);
    Ok(())
}

/// `/effect clear`: one effect or all of them; removing what the entity does not have is no
/// error.
pub(super) fn remove_effect(
    w: &mut PluginWorld<'_>,
    entity: u128,
    effect: Option<&str>,
) -> Result<()> {
    let only = effect.map(mob_effect).transpose()?;
    let entities = w.0.entities_mut();
    let id = any_entity(entities, entity)?;
    let effects = entities.effects_mut(id).ok_or(status::INVALID_ARGUMENT)?;
    match only {
        Some(effect) => effects.remove(effect),
        None => effects.clear(),
    };
    Ok(())
}

/// An entity as a box query reports it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct EntityInfo {
    /// Its UUID.
    pub(crate) uuid: u128,
    /// Its position.
    pub(crate) pos: [f64; 3],
    /// Yaw in degrees.
    pub(crate) yaw: f32,
    /// Pitch in degrees.
    pub(crate) pitch: f32,
    /// The numeric id of its type.
    pub(crate) kind: u32,
}
