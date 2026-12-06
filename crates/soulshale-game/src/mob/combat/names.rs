//! Names of mobs and damage sources for death messages and events: custom names, type name
//! keys and the attacker of a damage source.

use soulshale_protocol::text::{Component, HoverEvent};
use soulshale_world::entity::EntityId;

use crate::entities::Entities;
use crate::survival::combat::{AttackerName, SourceNames};
use crate::survival::damage::DamageSource;
use crate::survival::player::Env;

/// `getDisplayName` of a mob without team: its custom name, else its type's name.
pub(crate) fn mob_name(m: &crate::mob::MobData) -> Component {
    if let Some(name) = m.custom_name.as_deref().and_then(nbt_name) {
        return name;
    }
    Component::translatable(type_name_key(m), vec![])
}

/// The translation key of `getTypeName`: a villager's profession, else the type's.
pub fn type_name_key(m: &crate::mob::MobData) -> String {
    crate::mob::fam::village::villager::type_name_key(m)
        .unwrap_or_else(|| m.kind.translation_key().to_owned())
}

/// [`type_name_key`] of a mob whose type name is not its type's (villagers), for the command
/// layer.
pub fn own_type_name_key(ents: &Entities, id: EntityId) -> Option<String> {
    ents.mob(id)
        .and_then(crate::mob::fam::village::villager::type_name_key)
}

/// `Entity.getCustomName` of any entity: a mob's, a decoration's, a boat's or a minecart's.
pub fn custom_name_of(ents: &Entities, id: EntityId) -> Option<Component> {
    ents.mob(id)
        .and_then(|m| m.custom_name.as_deref())
        .or_else(|| crate::decoration::custom_name(ents, id))
        .or_else(|| ents.boat(id).and_then(|b| b.custom_name.as_deref()))
        .or_else(|| ents.minecart(id).and_then(|m| m.custom_name.as_deref()))
        .and_then(nbt_name)
}

/// A custom name as network NBT.
fn nbt_name(bytes: &[u8]) -> Option<Component> {
    let mut input = bytes;
    let mut budget = soulshale_nbt::Budget::file();
    match soulshale_nbt::read::read_network(&mut input, &mut budget) {
        Ok(Some(tag)) => Some(Component::from_nbt(&tag)),
        _ => None,
    }
}

/// `Entity.getDisplayName` (entities that are no players without their team) with the
/// custom-named item in a living entity's main hand, for death messages.
pub fn attacker_name(ents: &Entities, env: &Env<'_>, id: EntityId) -> Option<AttackerName> {
    let e = ents.store.get(id)?;
    if let Some(p) = ents.player(id) {
        return Some(AttackerName {
            name: (env.display_name)(&p.profile.name, e.uuid()),
            item: custom_named_item(p.inventory.selected_item()),
        });
    }
    let type_name = e.kind().name();
    let custom = ents
        .mob(id)
        .and_then(|m| m.custom_name.as_deref())
        .or_else(|| crate::decoration::custom_name(ents, id))
        .and_then(nbt_name);
    // `getName`: the custom name, else the type's name.
    let name = custom.unwrap_or_else(|| {
        Component::translatable(format!("entity.{}", type_name.replace(':', ".")), vec![])
    });
    let display = name
        .clone()
        .hover(HoverEvent::ShowEntity {
            id: type_name.to_owned(),
            uuid: e.uuid(),
            name: Some(name),
        })
        .insertion(soulshale_protocol::types::Uuid(e.uuid()).to_string());
    let item = ents
        .mob(id)
        .and_then(|m| custom_named_item(m.equipment.get(crate::item::EquipmentSlot::MainHand)));
    Some(AttackerName {
        name: display,
        item,
    })
}

/// `ItemStack.getDisplayName` of a stack with a custom name: the italic name in brackets in
/// the rarity colour, showing the item on hover.
pub(crate) fn custom_named_item(stack: &crate::item::ItemStack) -> Option<Component> {
    use soulshale_data::item::Rarity;
    use soulshale_protocol::codec::DecodeLimited as _;
    use soulshale_protocol::text::{Color, NamedColor};
    if stack.is_empty() {
        return None;
    }
    let bytes = stack.component(soulshale_protocol::components::ids::CUSTOM_NAME)?;
    let name = Component::decode_limited(
        &mut soulshale_protocol::codec::Reader::new(bytes),
        bytes.len(),
    )
    .ok()?;
    let enchanted = !crate::item::enchantments(stack).is_empty();
    let color = match (crate::item::item_id(stack).info().rarity, enchanted) {
        (Rarity::Common, false) => NamedColor::White,
        (Rarity::Uncommon, false) => NamedColor::Yellow,
        (Rarity::Common | Rarity::Uncommon | Rarity::Rare, true) | (Rarity::Rare, false) => {
            NamedColor::Aqua
        }
        (Rarity::Epic, _) => NamedColor::LightPurple,
    };
    let name = Component::empty().append(name).italic(true);
    Some(
        Component::translatable("chat.square_brackets", vec![name])
            .color(Color::Named(color))
            .hover(HoverEvent::ShowItem {
                id: soulshale_data::registry::ITEM
                    .name(stack.item)
                    .unwrap_or("minecraft:air")
                    .to_owned(),
                count: stack.count,
                components: None,
            }),
    )
}

/// The names of a damage source's entities for the death message of a player.
pub fn source_names(ents: &Entities, env: &Env<'_>, source: &DamageSource) -> SourceNames {
    let name = |id: Option<EntityId>| id.and_then(|id| attacker_name(ents, env, id));
    let network_id = |id: Option<EntityId>| {
        id.and_then(|id| ents.store.get(id))
            .map(|e| e.network_id().0)
    };
    SourceNames {
        cause: name(source.cause),
        direct: name(source.direct).map(|a| a.name),
        responsible: name(source.responsible_player).map(|a| a.name),
        cause_id: network_id(source.cause),
        direct_id: network_id(source.direct),
        cause_uuid: source
            .cause
            .and_then(|id| ents.store.get(id))
            .map(|e| e.uuid()),
    }
}
