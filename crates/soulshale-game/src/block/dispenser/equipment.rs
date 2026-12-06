//! Dispensing armor and other equipment onto players, mobs and armor stands
//! (`EquipmentDispenseItemBehavior`).

use super::{SOUND_PLAYERS, Source};
use crate::block::sound_id;
use crate::item::{self, EquipmentSlot, ItemStack};
use crate::level::Level;
use crate::level::game_event::{GameEventContext, events};
use soulshale_base::Aabb;
use soulshale_base::random::RandomSource;
use soulshale_world::entity::EntityId;

/// The equipment slot a player wears the item in, if players can wear it
/// (`canUseSlot(equippable.slot())`; body and saddle slots are for mobs).
fn player_slot(stack: &ItemStack) -> Option<EquipmentSlot> {
    item::equippable(stack)
        .filter(|e| e.can_be_equipped_by(soulshale_data::entity::ids::PLAYER.0))
        .map(|e| e.slot)
        .filter(|s| !matches!(s, EquipmentSlot::Body | EquipmentSlot::Saddle))
}

/// `EquipmentDispenseItemBehavior.dispenseEquipment`: the first living entity in the block in
/// front that can wear the item (`canEquipWithDispenser`) gets one; a mob drops it for sure
/// and no longer despawns.
pub(super) fn dispense_equipment(level: &mut Level, source: Source, stack: &mut ItemStack) -> bool {
    let Some(slot) = item::equippable_slot(stack) else {
        return false;
    };
    let target = source.target();
    let aabb = Aabb::new(
        f64::from(target.x),
        f64::from(target.y),
        f64::from(target.z),
        f64::from(target.x) + 1.0,
        f64::from(target.y) + 1.0,
        f64::from(target.z) + 1.0,
    );
    let mut candidates: Vec<EntityId> = Vec::new();
    level
        .entities
        .store
        .for_each_in(&aabb, false, |id| candidates.push(id));
    let Some(id) = candidates.into_iter().find(|&id| {
        level.entities.player(id).is_some_and(|p| {
            player_slot(stack).is_some()
                && !p.survival.is_dead_or_dying()
                && !p.unseen()
                && p.inventory.equipment(slot).is_empty()
        }) || level.entities.mob(id).is_some_and(|m| {
            crate::decoration::stand::can_dispenser_equip(m, stack).is_some()
                || mob_can_equip(m, stack, slot)
        })
    }) else {
        return false;
    };
    // `BLOCK_DISPENSE_ARMOR` (Bukkit's `BlockDispenseArmorEvent`): cancelled, the dispenser
    // drops the item instead.
    let dispenser = source.pos;
    if !crate::block::hook_events::passes(
        level,
        soulshale_abi::host_slot::BLOCK_DISPENSE_ARMOR,
        || crate::hooks::Event {
            pos: dispenser,
            state: Some(level.block(dispenser)),
            other_item: crate::hooks::item_snbt(stack),
            entity: crate::block::hook_events::uuid(level, Some(id)),
            ..crate::hooks::Event::default()
        },
    ) {
        return false;
    }
    if let Some(m) = level.entities.mob(id)
        && m.kind != crate::mob::Kind::ArmorStand
    {
        equip_mob(level, id, slot, stack.split(1));
        return true;
    }
    if level.entities.mob(id).is_some() {
        let slot = player_slot(stack).unwrap_or(slot);
        // An armor stand: `setItemSlot`, the equip sound and the equipment packet.
        let equip = stack.split(1);
        let sound = sound_id(&equip_sound(&equip));
        let silent = level.entities.mob(id).is_some_and(|m| m.silent);
        if let Some(m) = level.entities.mob_mut(id) {
            m.equipment.set(slot, equip);
        }
        let Some(e) = level.entities.store.get(id) else {
            return true;
        };
        let (at, network_id) = (e.pos(), e.network_id().0);
        let slots = crate::mob::equipment::SLOTS
            .iter()
            .map(|&s| {
                let item = level.entities.mob(id).map(|m| m.equipment.get(s).clone());
                (s.ordinal(), item.unwrap_or_default())
            })
            .collect();
        let packet = soulshale_protocol::SharedPacket::of(
            &soulshale_protocol::packets::play::clientbound::SetEquipment {
                entity_id: network_id,
                slots,
            },
        );
        level.output().nearby_packets.push((at, 160.0, packet));
        if !silent {
            level.play_sound(
                None,
                at.x,
                at.y,
                at.z,
                sound,
                crate::level::SOUND_NEUTRAL,
                1.0,
                1.0,
            );
        }
        level.game_event(events().equip, at, GameEventContext::of(Some(id)));
        return true;
    }
    let equip = stack.split(1);
    let sound = sound_id(&equip_sound(&equip));
    if let Some(player) = level.entities.player_mut(id) {
        let inv = &mut player.inventory;
        match slot {
            EquipmentSlot::Feet => inv.set(36, equip),
            EquipmentSlot::Legs => inv.set(37, equip),
            EquipmentSlot::Chest => inv.set(38, equip),
            EquipmentSlot::Head => inv.set(39, equip),
            EquipmentSlot::OffHand => inv.offhand = equip,
            EquipmentSlot::MainHand => {
                let selected = inv.selected;
                inv.set(selected, equip);
            }
            EquipmentSlot::Body | EquipmentSlot::Saddle => {}
        }
    }
    // `LivingEntity.onEquipItem`: the equip sound and game event at the player.
    if let Some(at) = level.entities.store.get(id).map(|e| e.pos()) {
        level.play_sound(None, at.x, at.y, at.z, sound, SOUND_PLAYERS, 1.0, 1.0);
        level.game_event(events().equip, at, GameEventContext::of(Some(id)));
    }
    true
}

/// `LivingEntity.canEquipWithDispenser` of a mob (not an armor stand): alive, the slot of the
/// item's `equippable` usable and empty, the item allows the mob's type and
/// `canDispenserEquipIntoSlot`.
fn mob_can_equip(m: &crate::mob::MobData, stack: &ItemStack, slot: EquipmentSlot) -> bool {
    use crate::mob::Kind as K;
    if m.kind == K::ArmorStand || !m.is_alive() || !crate::mob::animal::can_use_slot(m, slot) {
        return false;
    }
    // `Equippable.allowedEntities`.
    if !item::equippable(stack).is_some_and(|e| e.can_be_equipped_by(m.kind.type_id().0)) {
        return false;
    }
    let empty = if m.kind == K::Pig && slot == EquipmentSlot::Saddle {
        !m.saddled
    } else {
        m.equipment.get(slot).is_empty()
    };
    if !empty {
        return false;
    }
    // `canDispenserEquipIntoSlot`.
    let loot = m.can_pick_up_loot;
    let mount_slot = matches!(slot, EquipmentSlot::Body | EquipmentSlot::Saddle);
    match m.kind {
        K::Allay => false,
        K::Panda | K::Fox | K::Dolphin => slot == EquipmentSlot::MainHand && loot,
        K::HappyGhast | K::SulfurCube => slot == EquipmentSlot::Body,
        K::Pig | K::Strider => slot == EquipmentSlot::Saddle || loot,
        K::Horse
        | K::Donkey
        | K::Mule
        | K::SkeletonHorse
        | K::ZombieHorse
        | K::Llama
        | K::TraderLlama => mount_slot && m.tame || loot,
        K::Nautilus | K::ZombieNautilus | K::Camel | K::CamelHusk => mount_slot || loot,
        _ => loot,
    }
}

/// `setItemSlot` with `onEquipItem` (the equip sound from the mob's random, `EQUIP`), then
/// `setGuaranteedDrop` and `setPersistenceRequired`.
fn equip_mob(level: &mut Level, id: EntityId, slot: EquipmentSlot, equip: ItemStack) {
    use crate::mob::Kind as K;
    let Some(pos) = level.entities.store.get(id).map(|e| e.pos()) else {
        return;
    };
    let Some(m) = level.entities.mob_mut(id) else {
        return;
    };
    let saddle = slot == EquipmentSlot::Saddle;
    let sound = match m.kind {
        K::Pig if saddle => "minecraft:entity.pig.saddle",
        K::Strider if saddle => "minecraft:entity.strider.saddle",
        K::Camel if saddle => "minecraft:entity.camel.saddle",
        K::CamelHusk if saddle => "minecraft:entity.camel_husk.saddle",
        K::Nautilus | K::ZombieNautilus if saddle && m.fluids.eye_in_water => {
            "minecraft:item.nautilus_saddle_underwater_equip"
        }
        K::Nautilus | K::ZombieNautilus if saddle => "minecraft:item.nautilus_saddle_equip",
        _ => "",
    };
    let sound = if sound.is_empty() {
        equip_sound(&equip)
    } else {
        std::borrow::Cow::Borrowed(sound)
    };
    if m.kind == K::Pig && saddle {
        // The pig keeps its saddle as a flag.
        m.saddled = true;
    } else {
        m.equipment.set(slot, equip);
        m.equipment.set_guaranteed_drop(slot);
    }
    m.persistent = true;
    let source = m.kind.sound_source();
    let seed = (!m.silent).then(|| m.random.next_long());
    if let Some(seed) = seed {
        let sound = sound_id(sound.strip_prefix("minecraft:").unwrap_or(&sound));
        level.play_seeded_sound(
            None,
            pos.x,
            pos.y,
            pos.z,
            sound,
            source as u8,
            1.0,
            1.0,
            seed,
        );
    }
    level.game_event(events().equip, pos, GameEventContext::of(Some(id)));
    level.entities.equipment_updates.push(id);
}

/// `equippable.equipSound()` without the `minecraft:` namespace.
pub(crate) fn equip_sound(stack: &ItemStack) -> std::borrow::Cow<'static, str> {
    use std::borrow::Cow;
    match item::equippable(stack).map(|e| e.equip_sound) {
        Some(Cow::Borrowed(s)) => Cow::Borrowed(s.strip_prefix("minecraft:").unwrap_or(s)),
        Some(Cow::Owned(s)) => match s.strip_prefix("minecraft:") {
            Some(path) => Cow::Owned(path.to_owned()),
            None => Cow::Owned(s),
        },
        None => Cow::Borrowed("item.armor.equip_generic"),
    }
}
