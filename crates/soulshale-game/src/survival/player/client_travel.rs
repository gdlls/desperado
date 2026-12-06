//! The server's own `Player.travel` of a player its client moves (`ServerPlayer.doTick`):
//! the climbable limits, the collision move and the motion it leaves; the position stays the
//! client's.

use soulshale_base::{Aabb, Vec3};
use soulshale_config::GameMode;
use soulshale_world::entity::{EntityFlags, EntityId, EntityMut};

use super::{
    Env, MoveBlocks, block_pos, player_gravity, pos_below_affecting_movement, reset_fall_distance,
};
use crate::player::PlayerData;

/// The vertical collision of the server's own move of a player (`Entity.move`).
#[derive(Clone, Copy, Debug, Default)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the collision flags of `Entity.move`"
)]
pub(super) struct VerticalCollision {
    /// `verticalCollision`: the move hit a block above or below.
    pub(super) any: bool,
    /// `verticalCollisionBelow`.
    pub(super) below: bool,
    /// The move had a vertical part (`movedVertically`): only then does it set `onGround`.
    pub(super) moved: bool,
    /// `xCollision` and `zCollision`: the move hit a block on that axis.
    x: bool,
    z: bool,
}

/// `handleOnClimbable` before the server's own move of a player its client moves
/// (`travelInAir`): on a climbable block the fall distance resets and the motion is limited to
/// 0.15 sideways and downwards, or stops falling while sneaking (not in scaffolding). Returns
/// whether the player is on a climbable block (`onClimbable`) and travels in the air.
pub(super) fn handle_on_climbable(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &Env<'_>,
) -> bool {
    let flags = entity.as_ref().flags();
    let fluids = player.survival.fluids;
    if player.game_mode == GameMode::Spectator || fluids.in_water() || fluids.in_lava() {
        return false;
    }
    let Some(state) = env.blocks.block_state(block_pos(entity.as_ref().pos())) else {
        return false;
    };
    if !env.facts.is_climbable(state.block()) {
        return false;
    }
    reset_fall_distance(player);
    let v = entity.as_ref().velocity();
    // The small motion cut-off of `aiStep` comes first.
    let (x, z) = if v.x * v.x + v.z * v.z < 9.0e-6 {
        (0.0, 0.0)
    } else {
        (v.x, v.z)
    };
    let y = if v.y.abs() < 0.003 { 0.0 } else { v.y };
    let max = f64::from(0.15_f32);
    let mut y = y.max(-max);
    if y < 0.0
        && state.block() != soulshale_data::block::ids::SCAFFOLDING
        && flags.contains(EntityFlags::CROUCHING)
    {
        y = 0.0;
    }
    entity.set_velocity(Vec3::new(x.clamp(-max, max), y, z.clamp(-max, max)));
    true
}

/// The boxes of the entities (boats, shulkers, happy ghasts) the server's own move of the
/// player `id` ([`server_step`]) may collide with (`getEntityCollisions`), into `out`: those
/// around its motion and its step up. Costs a few bit tests in a world without such entities.
pub fn server_step_solids(ents: &crate::entities::Entities, id: EntityId, out: &mut Vec<Aabb>) {
    out.clear();
    if let Some(e) = ents.store.get(id) {
        let v = e.velocity();
        let area = e
            .aabb()
            .expand_towards(v.x, v.y, v.z)
            .expand_towards(0.0, 0.6, 0.0);
        crate::block::piston::solid_entity_boxes(ents, id, area, out);
    }
}

/// The `Entity.move(MoverType.SELF, deltaMovement)` of `Player.travel` for a player its client
/// moves: how far the motion takes it past the blocks and the `solid` entity boxes in the way
/// (after the small motion cut-off of `aiStep`), and its vertical collision.
#[allow(
    clippy::float_cmp,
    reason = "`Entity.move` compares the asked and the collided motion exactly"
)]
pub(super) fn server_step(
    entity: &EntityMut<'_>,
    env: &Env<'_>,
    solid: &[Aabb],
) -> (Vec3, VerticalCollision) {
    let v = entity.as_ref().velocity();
    let (x, z) = if v.x * v.x + v.z * v.z < 9.0e-6 {
        (0.0, 0.0)
    } else {
        (v.x, v.z)
    };
    let y = if v.y.abs() < 0.003 { 0.0 } else { v.y };
    let delta = Vec3::new(x, y, z);
    let blocks = MoveBlocks(env.blocks, env.border);
    let mut scratch = Vec::new();
    let movement = crate::mob::physics::collide_with_entities(
        &blocks,
        entity.as_ref().aabb(),
        delta,
        0.6,
        entity.as_ref().flags().contains(EntityFlags::ON_GROUND),
        &mut scratch,
        false,
        crate::mob::physics::SnowCollision::None,
        false,
        solid,
    );
    let any = delta.y != movement.y;
    // `Mth.equal`.
    let differs = |a: f64, b: f64| (b - a).abs() >= 1.0e-5;
    let vertical = VerticalCollision {
        any,
        below: any && delta.y < 0.0,
        moved: delta.y != 0.0,
        x: differs(delta.x, movement.x),
        z: differs(delta.z, movement.z),
    };
    let length = movement.length_sqr();
    let step = if length > 1.0e-7 || delta.length_sqr() - length < 1.0e-7 {
        movement
    } else {
        Vec3::ZERO
    };
    (step, vertical)
}

/// `LivingEntity.aiStep` → `Player.travel` without input for a player its client moves
/// (`canSimulateMovement` is true for players on the server too): only the motion, as the next
/// movement packet replaces the position. Knockback and other impulses decay with friction and
/// gravity like in Vanilla, so the motion sent with a later hurt (`syncVelocity`, e.g. fall
/// damage) and the next knockback start from it instead of from a stale impulse.
#[allow(
    clippy::many_single_char_names,
    reason = "x, y and z of the motion like in Vanilla's travel"
)]
pub(super) fn travel_motion(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
    vertical: VerticalCollision,
    climbing: bool,
) {
    let v = entity.as_ref().velocity();
    // `Entity.restituteMovementAfterCollisions`: a collision on a horizontal axis turns the
    // motion along it around by the player's bounciness (none while sneaking).
    let restitution = if !(vertical.x || vertical.z)
        || entity.as_ref().flags().contains(EntityFlags::CROUCHING)
    {
        0.0
    } else {
        crate::mob::attack::player_data_attribute(player, "minecraft:bounciness", 0.0, 0.0, 1.0)
    };
    let v = Vec3::new(
        if vertical.x { -v.x * restitution } else { v.x },
        v.y,
        if vertical.z { -v.z * restitution } else { v.z },
    );
    let (x, z) = if v.x * v.x + v.z * v.z < 9.0e-6 {
        (0.0, 0.0)
    } else {
        (v.x, v.z)
    };
    let y = if v.y.abs() < 0.003 { 0.0 } else { v.y };
    let v = Vec3::new(x, y, z);
    if player.survival.is_dead_or_dying() {
        entity.set_velocity(v);
        return;
    }
    let flags = entity.as_ref().flags();
    let flying = player.survival.flying;
    let gravity = player_gravity(entity, player);
    let fluids = player.survival.fluids;
    if flags.contains(EntityFlags::FALL_FLYING)
        && !flying
        && !climbing
        && !fluids.in_water()
        && !fluids.in_lava()
    {
        // `travelFallFlying`: the server glides on its own motion and the look the client
        // sent, never on the client's reported moves.
        let rot = entity.as_ref().rot();
        let m = crate::elytra::fall_flying_movement(v, rot.x_rot, rot.y_rot, gravity);
        entity.set_velocity(m);
        return;
    }
    let on_ground = flags.contains(EntityFlags::ON_GROUND);
    // A move into a block above or below stops the vertical motion
    // (`restituteMovementAfterCollisions`); the ground the client reports does not: over the
    // hole of a block it just broke, the server's motion keeps falling.
    let fall = if vertical.any { 0.0 } else { v.y };
    let m = if fluids.in_water() {
        let slow_down = if player
            .survival
            .effects
            .has(crate::effect::MobEffect::DOLPHINS_GRACE)
        {
            0.96_f32
        } else {
            0.8
        };
        Vec3::new(
            v.x * f64::from(slow_down),
            fall * f64::from(0.8_f32) - gravity / 16.0,
            v.z * f64::from(slow_down),
        )
    } else if fluids.in_lava() {
        Vec3::new(v.x * 0.5, fall * 0.5 - gravity / 4.0, v.z * 0.5)
    } else {
        let pos = entity.as_ref().pos();
        let below = env.blocks.block_state(pos_below_affecting_movement(pos));
        let block_friction = match below {
            Some(state) if on_ground => state.block().info().friction,
            _ => 1.0,
        };
        let friction = f64::from(block_friction * 0.91);
        // `handleRelativeFrictionAndCalculateMovement`: against a wall on a climbable block the
        // player climbs.
        let fall = if climbing && (vertical.x || vertical.z) {
            0.2
        } else {
            fall
        };
        let y = if let Some(a) = player
            .survival
            .effects
            .amplifier(crate::effect::MobEffect::LEVITATION)
        {
            fall + (0.05 * f64::from(a + 1) - fall) * 0.2
        } else {
            // `travelInAir`: the server always applies gravity, also below the world.
            fall - gravity
        };
        Vec3::new(v.x * friction, y * f64::from(0.98_f32), v.z * friction)
    };
    // `Player.travel` while flying keeps 60 % of the vertical motion instead.
    let y = if flying { v.y * 0.6 } else { m.y };
    entity.set_velocity(Vec3::new(m.x, y, m.z));
}
