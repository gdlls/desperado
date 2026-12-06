//! A player's armour durability, exhaustion events, swimming and body rotation.

#[allow(clippy::wildcard_imports, reason = "moved out of the parent module")]
use super::*;

/// `hurtArmor` → `doHurtEquipment`: each armour piece takes `hurtAndBreak(max(1, damage / 4))`
/// (Unbreaking through the `item_damage` effects, the break event of its slot).
pub(super) fn hurt_armor(
    entity: &EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
    source: &DamageSource,
    damage: f32,
    slots: std::ops::Range<usize>,
) {
    if damage <= 0.0 || player.game_mode == GameMode::Creative {
        return;
    }
    let amount = (damage / 4.0).max(1.0) as i32;
    let owner = crate::gameplay_events::wants_item(env.hooks).then(|| {
        crate::gameplay_events::ItemOwner::player(env.hooks, env.hook_world, entity.as_ref().uuid())
    });
    for index in slots {
        let Some(stack) = player.inventory.get_mut(index) else {
            continue;
        };
        // `doHurtEquipment`: only `equippable` items with `damage_on_hurt` (not elytra) that
        // `canBeHurtBy` the source (`damage_resistant`, e.g. netherite against fire).
        if stack.is_empty()
            || !crate::item::is_damageable(stack)
            || !crate::item::equippable(stack).is_some_and(|e| e.damage_on_hurt)
            || !crate::item::can_be_hurt_by(stack, env.types, source.kind)
        {
            continue;
        }
        let n = crate::durability::change_by(stack, amount, false, env.random, owner);
        if n != 0 {
            let d = crate::item::damage(stack) + n;
            let broke = crate::gameplay_events::apply_damage(owner, stack, |s| {
                crate::advancements::view::apply_damage(
                    Some(&mut player.advancements),
                    Some(&mut player.stats),
                    s,
                    d,
                )
            });
            let slot = match index {
                36 => EquipmentSlot::Feet,
                37 => EquipmentSlot::Legs,
                38 => EquipmentSlot::Chest,
                _ => EquipmentSlot::Head,
            };
            if broke {
                let e = entity.as_ref();
                env.out.push(Effect::Tracking {
                    entity: e.id(),
                    with_self: true,
                    packet: crate::durability::break_packet(e.network_id().0, slot),
                });
            }
        }
    }
}

/// Bukkit's `EntityExhaustionEvent` for the exhaustion a ticking player got since its last
/// tick (kept while plugins listen), before `FoodData.tick` spends it.
pub(super) fn exhaustion_events(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
) {
    let listen = env
        .hooks
        .wants(soulshale_abi::v2::events::event::ENTITY_EXHAUSTION);
    let pending = player.survival.food.take_pending(listen);
    let uuid = entity.as_ref().uuid();
    for (reason, amount) in pending {
        if let Some(amount) = super::event_world(env, entity, player, |hooks, world| {
            crate::gameplay_events::exhaustion(hooks, world, uuid, reason, amount)
        }) {
            player.survival.food.add_exhaustion(amount);
        }
    }
}

/// `updateSwimming`: sprinting under water swims.
pub(super) fn update_swimming(entity: &mut EntityMut<'_>, player: &PlayerData, env: &Env<'_>) {
    let flags = entity.as_ref().flags();
    let fluids = player.survival.fluids;
    let sprinting = flags.contains(EntityFlags::SPRINTING);
    let swimming = if flags.contains(EntityFlags::SWIMMING) {
        sprinting && fluids.in_water()
    } else {
        sprinting && fluids.eye_in_water && fluids.in_water()
    };
    let swimming = swimming && player.game_mode != GameMode::Spectator;
    // Bukkit's `EntityToggleSwimEvent`: cancelled, the player keeps swimming or not.
    if swimming != flags.contains(EntityFlags::SWIMMING)
        && crate::gameplay_events::toggle(
            env.hooks,
            env.hook_world,
            entity.as_ref().uuid(),
            "minecraft:player",
            crate::gameplay_events::toggle_kind::SWIM,
            swimming,
        )
    {
        entity.set_flags(EntityFlags::SWIMMING, swimming);
    }
}

/// `LivingEntity.tick` after `aiStep`: the body turns towards the walk direction
/// (`tickHeadTurn`).
pub(super) fn tick_head_turn(entity: &EntityMut<'_>, s: &mut Survival) {
    let e = entity.as_ref();
    let d = e.pos() - e.old_pos();
    let yaw = e.rot().y_rot;
    let side = (d.x * d.x + d.z * d.z) as f32;
    let mut target = s.y_body_rot;
    if side > 0.002_500_000_2 {
        let walk =
            soulshale_base::math::atan2(d.z, d.x) as f32 * (180.0 / std::f32::consts::PI) - 90.0;
        let diff = (soulshale_base::math::wrap_degrees_f(yaw) - walk).abs();
        target = if 95.0 < diff && diff < 265.0 {
            walk - 180.0
        } else {
            walk
        };
    }
    s.y_body_rot += soulshale_base::math::wrap_degrees_f(target - s.y_body_rot) * 0.3;
    let head = soulshale_base::math::wrap_degrees_f(yaw - s.y_body_rot);
    if head.abs() > 50.0 {
        s.y_body_rot += head - head.signum() * 50.0;
    }
}

/// `ServerPlayer.indicateDamage`: the camera tilts away from the source (`hurtDir`, also what
/// plugins read) and the client is told.
pub(super) fn indicate_damage(
    entity: &EntityMut<'_>,
    s: &mut Survival,
    env: &mut Env<'_>,
    id: EntityId,
    (xd, zd): (f64, f64),
) {
    let yaw = (soulshale_base::math::atan2(zd, xd) * 57.295_776_367_187_5
        - f64::from(entity.as_ref().rot().y_rot)) as f32;
    s.hurt_dir = yaw;
    env.out.push(Effect::To {
        player: id,
        packet: SharedPacket::of(
            &soulshale_protocol::packets::play::clientbound::HurtAnimation {
                entity_id: entity.as_ref().network_id().0,
                yaw,
            },
        ),
    });
}
