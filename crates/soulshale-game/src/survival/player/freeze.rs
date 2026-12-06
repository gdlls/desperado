//! Players freezing in powder snow (`LivingEntity.canFreeze` and `aiStep`'s freezing).

use soulshale_base::BlockPos;
use soulshale_config::GameMode;
use soulshale_world::entity::EntityMut;

use super::{DamageSource, Env, hurt};
use crate::player::PlayerData;

/// `SPEED_MODIFIER_POWDER_SNOW_ID`.
const POWDER_SNOW_SPEED: &str = "minecraft:powder_snow";

/// `LivingEntity.canFreeze` of a player: not a spectator, no leather armor.
pub(super) fn player_can_freeze(player: &PlayerData) -> bool {
    use crate::item::EquipmentSlot;
    use soulshale_data::item::ids;
    if player.game_mode == GameMode::Spectator {
        return false;
    }
    let leather = [
        ids::LEATHER_BOOTS,
        ids::LEATHER_LEGGINGS,
        ids::LEATHER_CHESTPLATE,
        ids::LEATHER_HELMET,
        ids::LEATHER_HORSE_ARMOR,
    ];
    ![
        EquipmentSlot::Feet,
        EquipmentSlot::Legs,
        EquipmentSlot::Chest,
        EquipmentSlot::Head,
        EquipmentSlot::Body,
    ]
    .into_iter()
    .any(|slot| {
        let id = crate::item::item_id(player.inventory.equipment(slot));
        crate::entity_tags::item_in_tag(id.0, "minecraft:freeze_immune_wearables")
            .unwrap_or_else(|| leather.contains(&id))
    })
}

/// `LivingEntity.aiStep`'s freezing: thawing outside powder snow, the powder snow speed
/// penalty and the freeze damage every two seconds once fully frozen.
pub(super) fn tick_freezing(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
) {
    use crate::effect::attribute::Attribute;
    let freezes = player_can_freeze(player);
    let s = &mut player.survival;
    if (!s.in_powder_snow || !freezes) && !freeze_locked(entity) {
        s.ticks_frozen = (s.ticks_frozen - 2).max(0);
    }
    // `removeFrost`, then `tryAddFrost` on a block that is not air: the speed penalty. It
    // stays dirty until the next sync (the next tick's `tickEffects`), as Vanilla's reaches
    // the client with the next tracker pass (`ServerEntity.sendDirtyEntityData`), which runs
    // before the players' connection tick.
    s.effects
        .modifiers
        .remove(Attribute::MOVEMENT_SPEED, POWDER_SNOW_SPEED);
    let pos = entity.as_ref().pos();
    let on = BlockPos::new(
        soulshale_base::math::floor(pos.x),
        soulshale_base::math::floor(pos.y - f64::from(0.2_f32)),
        soulshale_base::math::floor(pos.z),
    );
    let frozen = s.ticks_frozen;
    if frozen > 0 && env.blocks.block_state(on).is_some_and(|b| !b.is_air()) {
        let max = crate::mob::living::TICKS_TO_FREEZE;
        #[allow(
            clippy::cast_precision_loss,
            reason = "tick counts up to 140 are exact in f32"
        )]
        let percent = frozen.min(max) as f32 / max as f32;
        s.effects.modifiers.set(
            Attribute::MOVEMENT_SPEED,
            POWDER_SNOW_SPEED,
            f64::from(-0.05_f32 * percent),
            crate::effect::Operation::AddValue,
        );
    }
    let s = &mut player.survival;
    if s.tick_count % 40 == 0 && s.ticks_frozen >= crate::mob::living::TICKS_TO_FREEZE && freezes {
        let source = DamageSource::of(env.types.freeze);
        hurt(entity, player, env, source, 1.0);
    }
}

/// Paper's `freezeLocked`: a plugin keeps the game from changing the ticks the entity froze.
pub(super) fn freeze_locked(entity: &EntityMut<'_>) -> bool {
    entity
        .as_ref()
        .flags()
        .contains(soulshale_world::entity::EntityFlags::FREEZE_LOCKED)
}
