//! The kinds of the built-in events in both ABIs: an event has the same name in both.

use soulshale_abi::event as v1;
use soulshale_abi::v2::events::event as v2;

macro_rules! kinds {
    ($($name:ident),* $(,)?) => {
        /// Every built-in event as (ABI 1 kind, ABI 2 kind).
        const KINDS: &[(u32, u32)] = &[$((v1::$name, v2::$name)),*];
    };
}

kinds! {
        ANVIL_PREPARE,
        BEDROCK_FORM_RESPONSE,
        BLOCK_BREAK,
        BLOCK_BURN,
        BLOCK_DISPENSE,
        BLOCK_DROP,
        BLOCK_FADE,
        BLOCK_FERTILIZE,
        BLOCK_FLUID_FLOW,
        BLOCK_FORM,
        BLOCK_GROW,
        BLOCK_IGNITE,
        BLOCK_PISTON,
        BLOCK_PLACE,
        BLOCK_SPREAD,
        BREW,
        CHUNK_LOAD,
        CHUNK_UNLOAD,
        CRAFT_ITEM,
        CRAFT_PREPARE,
        ENCHANT_ITEM,
        ENTITY_ATTRIBUTE_CHANGE,
        ENTITY_BREED,
        ENTITY_DAMAGE,
        ENTITY_DEATH,
        ENTITY_DROPS,
        ENTITY_DROP_ITEM,
        ENTITY_EXPLODE,
        ENTITY_PICKUP_ITEM,
        ENTITY_PORTAL,
        ENTITY_RESURRECT,
        ENTITY_SPAWN,
        ENTITY_TAME,
        ENTITY_TARGET,
        ENTITY_TRANSFORM,
        FURNACE_BURN,
        FURNACE_EXTRACT,
        FURNACE_SMELT,
        INVENTORY_CLICK,
        INVENTORY_CLOSE,
        INVENTORY_DRAG,
        INVENTORY_MOVE_ITEM,
        INVENTORY_OPEN,
        LEAVES_DECAY,
        PLAYERS_MOVED,
        PLAYER_ADVANCEMENT_DONE,
        PLAYER_ATTACK_ENTITY,
        PLAYER_BED_ENTER,
        PLAYER_BED_LEAVE,
        PLAYER_CHANGE_WORLD,
        PLAYER_CHAT,
        PLAYER_COMMAND,
        PLAYER_DEATH,
        PLAYER_DROP_ITEM,
        PLAYER_EXP_CHANGE,
        PLAYER_FISH,
        PLAYER_GAME_MODE_CHANGE,
        PLAYER_INTERACT,
        PLAYER_INTERACT_ENTITY,
        PLAYER_ITEM_CONSUME,
        PLAYER_ITEM_HELD,
        PLAYER_JOIN,
        PLAYER_KICK,
        PLAYER_LAUNCH_PROJECTILE,
        PLAYER_LEAVE,
        PLAYER_LOGIN,
        PLAYER_MOVE,
        PLAYER_PLUGIN_MESSAGE,
        PLAYER_RESOURCE_PACK,
        PLAYER_RESPAWN,
        PLAYER_SPAWN_CHANGE,
        PLAYER_STATISTIC,
        PLAYER_SWAP_HANDS,
        PLAYER_TELEPORT,
        PLAYER_TOGGLE_FLIGHT,
        PLAYER_TOGGLE_SNEAK,
        PLAYER_TOGGLE_SPRINT,
        PORTAL_CREATE,
        PROJECTILE_HIT,
        PROJECTILE_LAUNCH,
        SHEEP_DYE_WOOL,
        SIGN_CHANGE,
        STRUCTURE_GROW,
        TIME_SKIP,
        VEHICLE_ENTER,
        VEHICLE_EXIT,
        WEATHER_CHANGE,
        WORLD_LOAD,
        WORLD_OVERLOAD,
        WORLD_SAVE,
        WORLD_UNLOAD,
}

/// The ABI 2 kind of an ABI 1 kind of a built-in event.
pub(crate) fn to_v2(kind: u32) -> Option<u32> {
    KINDS.iter().find(|&&(k1, _)| k1 == kind).map(|&(_, k2)| k2)
}

/// The host's slot of `PLAYER_CUSTOM_CLICK`, an event of ABI 2 only.
pub(crate) const PLAYER_CUSTOM_CLICK: u32 = 160;

/// The host's slots of the voice chat's events (ABI 2 only), which run on no owner.
pub(crate) const VOICE_CONNECTED: u32 = 266;
pub(crate) const VOICE_DISCONNECTED: u32 = 267;
pub(crate) const VOICE_SPEAK: u32 = 268;

/// The built-in events of ABI 2 only as (host slot, ABI 2 kind). Their slots lie between the
/// ABI 1 kinds and ABI 1's plugin events (192 on) and have a bit in the subscription mask; ABI 1
/// cannot subscribe them ([`to_v2`] knows only [`KINDS`]). The server's hook points name them
/// by their ABI 2 kind ([`slot_of_v2_only`]).
const V2_ONLY: &[(u32, u32)] = &[
    (PLAYER_CUSTOM_CLICK, v2::PLAYER_CUSTOM_CLICK),
    (161, v2::PLAYER_FOOD_LEVEL_CHANGE),
    (162, v2::ENTITY_REGAIN_HEALTH),
    (163, v2::ENTITY_COMBUST),
    (164, v2::ENTITY_SHOOT_BOW),
    (165, v2::ENTITY_CHANGE_BLOCK),
    (166, v2::POTION_SPLASH),
    (167, v2::PLAYER_BUCKET),
    (168, v2::PLAYER_LOCALE_CHANGE),
    (169, v2::PLAYER_PICKUP_ARROW),
    (170, v2::PLAYER_EGG_THROW),
    (171, v2::PLAYER_RECIPE_BOOK_CLICK),
    (172, v2::PLAYER_ADVANCEMENT_CRITERION),
    (173, v2::BLOCK_RECEIVE_GAME_EVENT),
    // Connections, clients and commands (2.3): slots 256 to 319.
    (256, v2::PLAYER_CLIENT_OPTIONS),
    (257, v2::PLAYER_CLIENT_LOADED),
    (258, v2::PLAYER_INPUT),
    (259, v2::PLAYER_ARM_SWING),
    (260, v2::PLAYER_USE_UNKNOWN_ENTITY),
    (261, v2::PLAYER_RECIPE_BOOK_SETTINGS),
    (262, v2::PLAYER_CONNECTION_CLOSE),
    (263, v2::PLAYER_SPAWN_LOCATION),
    (264, v2::SERVER_COMMAND),
    (265, v2::UNKNOWN_COMMAND),
    (VOICE_CONNECTED, v2::VOICE_CONNECTED),
    (VOICE_DISCONNECTED, v2::VOICE_DISCONNECTED),
    (VOICE_SPEAK, v2::VOICE_SPEAK),
    // Gameplay and entities: 320 to 383.
    (320, v2::ENTITY_EXHAUSTION),
    (321, v2::ITEM_DAMAGE),
    (322, v2::ITEM_BREAK),
    (323, v2::PLAYER_ITEM_MEND),
    (324, v2::PLAYER_LEVEL_CHANGE),
    (325, v2::ENTITY_TOGGLE),
    (326, v2::ITEM_DESPAWN),
    (327, v2::ENTITY_MERGE),
    (328, v2::PRE_CREATURE_SPAWN),
    (329, v2::ENTITY_POTION_EFFECT),
    (330, v2::GAMEPLAY_ACTION),
    (331, v2::ENTITY_AIR_CHANGE),
    (332, v2::ENTITY_WORLD_CHANGE),
    (333, v2::EQUIPMENT_CHANGE),
    (334, v2::CLIENT_TICK_END),
    (335, v2::ENTITY_MOVE),
    (336, v2::PLAYER_CHUNK_SEND),
    (337, v2::ENTITY_COLLIDE),
    (338, v2::ENTITY_EFFECT_TICK),
    (339, v2::ENTITY_JUMP),
    (340, v2::ENTITY_PATHFIND),
    (341, v2::ENDERMAN_ATTACK_PLAYER),
    (342, v2::ENTITY_INSIDE_BLOCK),
    // Vehicles, inventories and crafting: 448 to 511.
    (448, v2::VEHICLE_CREATE),
    (449, v2::VEHICLE_DAMAGE),
    (450, v2::VEHICLE_DESTROY),
    (451, v2::VEHICLE_MOVE),
    (452, v2::VEHICLE_UPDATE),
    (453, v2::VEHICLE_BLOCK_COLLISION),
    (454, v2::VEHICLE_ENTITY_COLLISION),
    (455, v2::PREPARE_RESULT),
    (456, v2::ENCHANT_PREPARE),
    (457, v2::FURNACE_START_SMELT),
    (458, v2::CAMPFIRE_START),
    (459, v2::BREWING_START),
    (460, v2::CAMPFIRE_COOK),
    (461, v2::BREWING_FUEL),
    (462, v2::INVENTORY_PICKUP_ITEM),
    (463, v2::HOPPER_SEARCH),
    (464, v2::CRAFTER_CRAFT),
    (465, v2::INVENTORY_CREATIVE),
    (466, v2::TRADE_SELECT),
    (467, v2::PLAYER_TRADE),
    (468, v2::VILLAGER_ACQUIRE_TRADE),
    (469, v2::VILLAGER_REPLENISH_TRADE),
    (470, v2::INVENTORY_SLOT_CHANGE),
    (471, v2::ARMOR_CHANGE),
    (473, v2::RECIPE_DISCOVER),
    (474, v2::MENU_SELECT),
    (475, v2::BEACON_EFFECT),
    (476, v2::BUNDLE_SELECT),
    (477, v2::ANVIL_DAMAGE),
    (478, v2::LECTERN_TAKE),
    (479, v2::LECTERN_INSERT),
    (480, v2::LECTERN_PAGE),
];

/// The ABI 2 kinds of built-in events start here; [`SLOT_OF`] covers this many kinds from it.
const FIRST_V2: u32 = 0x100;
const V2_SPAN: usize = 0x900;

/// The slot of each ABI 2 kind of an event of ABI 2 only (0: none), so that a hook point's
/// [`host_kind`] costs one load, however many such events there are.
static SLOT_OF: [u16; V2_SPAN] = {
    let mut table = [0u16; V2_SPAN];
    let mut i = 0;
    while i < V2_ONLY.len() {
        let (slot, kind) = V2_ONLY[i];
        assert!(slot > 0 && slot < 512 && kind >= FIRST_V2);
        let at = (kind - FIRST_V2) as usize;
        assert!(at < V2_SPAN && table[at] == 0);
        #[allow(clippy::cast_possible_truncation, reason = "asserted below 512")]
        {
            table[at] = slot as u16;
        }
        i += 1;
    }
    // The world and system slots in the span too: a hook point that asks by the ABI 2 kind
    // (the pre-login) finds its slot.
    let world = soulshale_abi::host_slot::WORLD_SLOTS;
    let mut i = 0;
    while i < world.len() {
        let (slot, kind) = world[i];
        assert!(slot > 0 && slot < 512 && kind >= FIRST_V2);
        let at = (kind - FIRST_V2) as usize;
        if at < V2_SPAN {
            assert!(table[at] == 0);
            #[allow(clippy::cast_possible_truncation, reason = "asserted below 512")]
            {
                table[at] = slot as u16;
            }
        }
        i += 1;
    }
    table
};

/// The host's slot of a built-in event of ABI 2 only, by its ABI 2 kind (above the ABI 1
/// kinds, which end below 256).
#[inline]
pub(crate) fn slot_of_v2_only(kind: u32) -> Option<u32> {
    let at = usize::try_from(kind.checked_sub(FIRST_V2)?).ok()?;
    SLOT_OF
        .get(at)
        .filter(|&&slot| slot != 0)
        .map(|&slot| u32::from(slot))
}

/// The kind the subscription mask and the slots use: an ABI 1 kind as it is, an event of ABI
/// 2 only by its slot.
#[inline]
pub(crate) fn host_kind(kind: u32) -> u32 {
    if kind < 0x100 || crate::v2::events::systems::owns(kind) {
        kind
    } else {
        slot_of_v2_only(kind).unwrap_or(u32::MAX)
    }
}

/// The ABI 1 kind (or the host's slot of an event of ABI 2 only) of an ABI 2 kind of a
/// built-in event.
pub(crate) fn to_v1(kind: u32) -> Option<u32> {
    KINDS
        .iter()
        .chain(V2_ONLY)
        .chain(soulshale_abi::host_slot::WORLD_SLOTS)
        .find(|&&(_, k2)| k2 == kind)
        .map(|&(k1, _)| k1)
}

/// The ABI 2 kind of a host slot of an event of ABI 2 only.
pub(crate) fn v2_of_slot(slot: u32) -> Option<u32> {
    V2_ONLY
        .iter()
        .chain(soulshale_abi::host_slot::WORLD_SLOTS)
        .find(|&&(k1, _)| k1 == slot)
        .map(|&(_, k2)| k2)
}

#[cfg(test)]
mod tests {
    use soulshale_abi::host_slot;
    use soulshale_abi::v2::events::event as v2;

    /// The server asks for the pre-login by its ABI 2 kind; subscriptions sit on its slot.
    #[test]
    fn world_slot_events_are_found_by_their_abi2_kind() {
        assert_eq!(
            super::host_kind(v2::PLAYER_PRE_LOGIN),
            host_slot::PLAYER_PRE_LOGIN
        );
        assert_eq!(
            super::host_kind(v2::LIGHTNING_STRIKE),
            host_slot::LIGHTNING_STRIKE
        );
        assert_eq!(super::host_kind(v2::CHUNKS_SAVED), host_slot::CHUNKS_SAVED);
        assert_eq!(super::host_kind(v2::VOICE_SPEAK), super::VOICE_SPEAK);
        assert_eq!(
            super::v2_of_slot(super::VOICE_CONNECTED),
            Some(v2::VOICE_CONNECTED)
        );
        assert_eq!(
            super::to_v1(v2::CHUNKS_SAVED),
            Some(host_slot::CHUNKS_SAVED)
        );
    }

    #[test]
    fn voice_events_cost_a_mask_check_without_listeners() {
        let host = crate::PluginHost::empty();
        assert!(!host.wants(v2::VOICE_SPEAK));
        assert!(!host.voice_event(v2::VOICE_SPEAK, 1, true));
        assert!(!host.voice_event(v2::PLAYER_JOIN, 1, false));
    }
}
