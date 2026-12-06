//! Event kinds, subscription records and plugin events.

use crate::v2::prelude::*;

decl! {
    types {
        /// An event handler; `event` points to the record of the event's kind.
        pub type EventFn =
            unsafe extern "C" fn(user: *mut c_void, ctx: Ctx, event: *mut EventHeader) -> Status;
    }
    consts {
        /// Event kinds ([`EventHeader::kind`]) with their records.
        pub mod event: u32 {
            /// A player joined, after the join message ([`PlayerJoinEvent`](crate::v2::events::PlayerJoinEvent)).
            PLAYER_JOIN = 0x101,
            /// A player left ([`PlayerJoinEvent`](crate::v2::events::PlayerJoinEvent)).
            PLAYER_LEAVE = 0x102,
            /// A player logs in, after the server's own checks (bans, whitelist, player limit),
            /// before configuration ([`LoginEvent`](crate::v2::events::LoginEvent)); runs on the global owner. Cancelled means
            /// refused: handlers may refuse with a message or let a refused player in.
            PLAYER_LOGIN = 0x103,
            /// A player sends a chat message ([`PlayerTextEvent`](crate::v2::events::PlayerTextEvent)); cancellable.
            PLAYER_CHAT = 0x104,
            /// A player runs a command ([`PlayerTextEvent`](crate::v2::events::PlayerTextEvent), without `/`); cancellable.
            PLAYER_COMMAND = 0x105,
            /// The players of a world that moved this tick ([`PlayersMovedEvent`](crate::v2::events::PlayersMovedEvent)); batched.
            PLAYERS_MOVED = 0x106,
            /// A player moved or turned ([`PlayerMoveEvent`](crate::v2::events::PlayerMoveEvent)), per movement packet; cancellable:
            /// the player is set back. Read-only context.
            PLAYER_MOVE = 0x107,
            /// A player is about to be teleported ([`PlayerTeleportEvent`](crate::v2::events::PlayerTeleportEvent)); cancellable.
            PLAYER_TELEPORT = 0x108,
            /// A player uses its item on a block or in the air, hits a block or swings, or steps
            /// on a pressure plate ([`InteractEvent`](crate::v2::events::InteractEvent)); cancellable.
            PLAYER_INTERACT = 0x109,
            /// A player uses its item on an entity ([`InteractEntityEvent`](crate::v2::events::InteractEntityEvent)); cancellable.
            PLAYER_INTERACT_ENTITY = 0x10A,
            /// A player is about to attack an entity ([`InteractEntityEvent`](crate::v2::events::InteractEntityEvent)); cancellable.
            PLAYER_ATTACK_ENTITY = 0x10B,
            /// A player drops an item ([`PlayerItemEvent`](crate::v2::events::PlayerItemEvent)); cancellable: the item stays.
            PLAYER_DROP_ITEM = 0x10C,
            /// A player starts or stops sneaking ([`PlayerToggleEvent`](crate::v2::events::PlayerToggleEvent)).
            PLAYER_TOGGLE_SNEAK = 0x10D,
            /// A player starts or stops sprinting ([`PlayerToggleEvent`](crate::v2::events::PlayerToggleEvent)).
            PLAYER_TOGGLE_SPRINT = 0x10E,
            /// A player starts or stops flying ([`PlayerToggleEvent`](crate::v2::events::PlayerToggleEvent)); cancellable.
            PLAYER_TOGGLE_FLIGHT = 0x10F,
            /// A player selects another hotbar slot ([`ItemHeldEvent`](crate::v2::events::ItemHeldEvent)); cancellable.
            PLAYER_ITEM_HELD = 0x110,
            /// A player finishes eating or drinking ([`PlayerItemEvent`](crate::v2::events::PlayerItemEvent)); cancellable.
            PLAYER_ITEM_CONSUME = 0x111,
            /// A player is about to be kicked ([`KickEvent`](crate::v2::events::KickEvent)); cancellable (not for protocol
            /// errors and shutdown).
            PLAYER_KICK = 0x112,
            /// A player's statistic changes ([`StatisticEvent`](crate::v2::events::StatisticEvent)); cancellable.
            PLAYER_STATISTIC = 0x113,
            /// A player's client reports a resource pack status ([`ResourcePackEvent`](crate::v2::events::ResourcePackEvent)).
            PLAYER_RESOURCE_PACK = 0x114,
            /// A player swaps the items of its hands ([`SwapHandsEvent`](crate::v2::events::SwapHandsEvent)); cancellable.
            PLAYER_SWAP_HANDS = 0x115,
            /// A player gains experience from an orb ([`ExpChangeEvent`](crate::v2::events::ExpChangeEvent)).
            PLAYER_EXP_CHANGE = 0x116,
            /// A player is about to throw or shoot a projectile from an item it uses
            /// ([`LaunchProjectileEvent`](crate::v2::events::LaunchProjectileEvent)); cancellable: the item stays.
            PLAYER_LAUNCH_PROJECTILE = 0x117,
            /// A fishing rod action ([`FishEvent`](crate::v2::events::FishEvent)); cancellable.
            PLAYER_FISH = 0x118,
            /// A player is about to fall asleep ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent): the bed's head);
            /// cancellable.
            PLAYER_BED_ENTER = 0x119,
            /// A player left its bed ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent)).
            PLAYER_BED_LEAVE = 0x11A,
            /// A bed or respawn anchor is about to become a player's respawn point
            /// ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent)); cancellable.
            PLAYER_SPAWN_CHANGE = 0x11B,
            /// A player died ([`PlayerDeathEvent`](crate::v2::events::PlayerDeathEvent)).
            PLAYER_DEATH = 0x11C,
            /// A player respawned ([`PlayerWorldEvent`](crate::v2::events::PlayerWorldEvent)).
            PLAYER_RESPAWN = 0x11D,
            /// A player arrived in another world ([`PlayerWorldEvent`](crate::v2::events::PlayerWorldEvent)).
            PLAYER_CHANGE_WORLD = 0x11E,
            /// A player's game mode is about to change ([`GameModeEvent`](crate::v2::events::GameModeEvent)); cancellable.
            PLAYER_GAME_MODE_CHANGE = 0x11F,
            /// A player completed an advancement ([`AdvancementEvent`](crate::v2::events::AdvancementEvent)).
            PLAYER_ADVANCEMENT_DONE = 0x120,
            /// A player sent a message on a channel a plugin registered
            /// ([`PluginMessageEvent`](crate::v2::events::PluginMessageEvent)).
            PLAYER_PLUGIN_MESSAGE = 0x121,
            /// Since 2.1. A player clicked a dialog button or link with a custom action
            /// ([`CustomClickEvent`](crate::v2::events::CustomClickEvent)).
            PLAYER_CUSTOM_CLICK = 0x122,
            /// Since 2.7. A criterion of an advancement was revoked from a player
            /// ([`AdvancementCriterionEvent`](crate::v2::events::AdvancementCriterionEvent)).
            PLAYER_ADVANCEMENT_CRITERION_REVOKE = 0x141,
            /// Since 2.7. A done advancement was revoked from a player, after its last
            /// criterion ([`AdvancementEvent`](crate::v2::events::AdvancementEvent)).
            PLAYER_ADVANCEMENT_REVOKE = 0x142,
            /// Since 2.3. A player's food level is about to change: eating, exhaustion, the
            /// Saturation effect, cake ([`FoodLevelEvent`](crate::v2::events::FoodLevelEvent)); cancellable.
            PLAYER_FOOD_LEVEL_CHANGE = 0x123,
            /// Since 2.3. A player is about to empty or fill a bucket
            /// ([`BucketEvent`](crate::v2::events::BucketEvent)); cancellable.
            PLAYER_BUCKET = 0x124,
            /// Since 2.3. A player's client reported another language
            /// ([`LocaleChangeEvent`](crate::v2::events::LocaleChangeEvent)).
            PLAYER_LOCALE_CHANGE = 0x125,
            /// Since 2.3. A player is about to pick up an arrow or trident from the ground
            /// ([`PickupArrowEvent`](crate::v2::events::PickupArrowEvent)); cancellable.
            PLAYER_PICKUP_ARROW = 0x126,
            /// Since 2.3. An egg a player threw hit something and may hatch
            /// ([`EggThrowEvent`](crate::v2::events::EggThrowEvent)).
            PLAYER_EGG_THROW = 0x127,
            /// Since 2.3. A player clicked a recipe in the recipe book
            /// ([`RecipeBookClickEvent`](crate::v2::events::RecipeBookClickEvent)); cancellable.
            PLAYER_RECIPE_BOOK_CLICK = 0x128,
            /// Since 2.3. A player is about to be granted a criterion of an advancement
            /// ([`AdvancementCriterionEvent`](crate::v2::events::AdvancementCriterionEvent)); cancellable.
            PLAYER_ADVANCEMENT_CRITERION = 0x129,
            /// Since 2.3. A player's client sent its options: language, view distance, chat,
            /// skin parts, main hand ([`ClientOptionsEvent`](crate::v2::events::ClientOptionsEvent)).
            PLAYER_CLIENT_OPTIONS = 0x12A,
            /// Since 2.3. A player's client loaded the world after joining or respawning, or the
            /// server stopped waiting for it ([`ClientLoadedEvent`](crate::v2::events::ClientLoadedEvent)).
            PLAYER_CLIENT_LOADED = 0x12B,
            /// Since 2.3. A player pressed or released movement keys
            /// ([`InputEvent`](crate::v2::events::InputEvent)).
            PLAYER_INPUT = 0x12C,
            /// Since 2.3. A player swings its arm (a left click)
            /// ([`ArmSwingEvent`](crate::v2::events::ArmSwingEvent)); cancellable.
            PLAYER_ARM_SWING = 0x12D,
            /// Since 2.3. A player attacked or used an entity id the server does not know
            /// ([`UnknownEntityEvent`](crate::v2::events::UnknownEntityEvent)).
            PLAYER_USE_UNKNOWN_ENTITY = 0x12E,
            /// Since 2.3. A player opened, closed or filtered a recipe book
            /// ([`RecipeBookSettingsEvent`](crate::v2::events::RecipeBookSettingsEvent)).
            PLAYER_RECIPE_BOOK_SETTINGS = 0x12F,
            /// Since 2.3. A player's connection closed after it joined
            /// ([`ConnectionCloseEvent`](crate::v2::events::ConnectionCloseEvent)), after `PLAYER_LEAVE`.
            PLAYER_CONNECTION_CLOSE = 0x130,
            /// Since 2.3. Where a joining player appears is decided
            /// ([`SpawnLocationEvent`](crate::v2::events::SpawnLocationEvent)); runs on the global owner.
            PLAYER_SPAWN_LOCATION = 0x131,
            /// Since 2.3. The console or RCON is about to run a command
            /// ([`ServerCommandEvent`](crate::v2::events::ServerCommandEvent)); cancellable.
            SERVER_COMMAND = 0x132,
            /// Since 2.3. A player or the console ran a command the server does not know
            /// ([`UnknownCommandEvent`](crate::v2::events::UnknownCommandEvent)).
            UNKNOWN_COMMAND = 0x133,
            /// Since 2.10. A player who authenticated is about to log in, before the server's
            /// own checks (Bukkit's `AsyncPlayerPreLoginEvent`;
            /// [`LoginEvent`](crate::v2::events::LoginEvent), `reason` `ALLOWED`). Runs on a login
            /// thread, not on an owner: handlers may wait (a database, a lookup) and touch no
            /// world. Cancellable: the player is refused with `message_out`, for good.
            PLAYER_PRE_LOGIN = 0x134,
            /// Since 2.13. A player's voice chat connection is up: the built-in voice chat
            /// (`voice.enabled`, Simple Voice Chat clients) authenticated it
            /// ([`VoiceEvent`](crate::v2::events::VoiceEvent)). Runs on the voice thread, not on an
            /// owner: touch no world, keep it short.
            VOICE_CONNECTED = 0x135,
            /// Since 2.13. A player's voice chat connection is gone: timeout, leave or quit
            /// ([`VoiceEvent`](crate::v2::events::VoiceEvent)). Runs on the voice thread.
            VOICE_DISCONNECTED = 0x136,
            /// Since 2.13. A player speaks into the voice chat, per audio frame (about 50 a
            /// second) ([`VoiceEvent`](crate::v2::events::VoiceEvent)); cancellable: the frame
            /// is dropped (muting). Runs on the voice thread; only fired while a handler is
            /// subscribed.
            VOICE_SPEAK = 0x137,
            /// An entity is about to take damage ([`EntityDamageEvent`](crate::v2::events::EntityDamageEvent)); cancellable.
            ENTITY_DAMAGE = 0x201,
            /// A mob died ([`EntityDeathEvent`](crate::v2::events::EntityDeathEvent)).
            ENTITY_DEATH = 0x202,
            /// An entity is about to be added to a world ([`EntitySpawnEvent`](crate::v2::events::EntitySpawnEvent)); cancellable.
            /// Not for players and entities loaded from disk.
            ENTITY_SPAWN = 0x203,
            /// An entity died and is about to drop its loot ([`EntityDropsEvent`](crate::v2::events::EntityDropsEvent)); players too,
            /// before their inventory drops.
            ENTITY_DROPS = 0x204,
            /// A mob is about to change its target ([`EntityTargetEvent`](crate::v2::events::EntityTargetEvent)); cancellable.
            ENTITY_TARGET = 0x205,
            /// An explosion is about to happen ([`ExplodeEvent`](crate::v2::events::ExplodeEvent)); cancellable.
            ENTITY_EXPLODE = 0x206,
            /// An entity picks up an item, arrow or trident ([`PickupEvent`](crate::v2::events::PickupEvent)); cancellable.
            ENTITY_PICKUP_ITEM = 0x207,
            /// An animal is about to be tamed ([`TameEvent`](crate::v2::events::TameEvent)); cancellable.
            ENTITY_TAME = 0x208,
            /// Two animals are about to make a child ([`BreedEvent`](crate::v2::events::BreedEvent)); cancellable.
            ENTITY_BREED = 0x209,
            /// An entity is about to travel through a portal ([`PortalEvent`](crate::v2::events::PortalEvent)); cancellable.
            ENTITY_PORTAL = 0x20A,
            /// An entity is about to turn into another ([`TransformEvent`](crate::v2::events::TransformEvent)); cancellable.
            ENTITY_TRANSFORM = 0x20B,
            /// An entity is about to die of damage a death protection item saves from
            /// ([`EntityEvent`](crate::v2::events::EntityEvent)); cancellable: it dies. Since
            /// 2.15 also without such an item in a hand: then it arrives cancelled, and
            /// uncancelled the entity lives on with one health point and nothing is used up.
            ENTITY_RESURRECT = 0x20C,
            /// A player is about to dye a sheep ([`SheepDyeEvent`](crate::v2::events::SheepDyeEvent)); cancellable.
            SHEEP_DYE_WOOL = 0x20D,
            /// An entity is about to drop an item on its own, e.g. a chicken's egg
            /// ([`EntityDropItemEvent`](crate::v2::events::EntityDropItemEvent)); cancellable.
            ENTITY_DROP_ITEM = 0x20E,
            /// A command is about to change an attribute ([`AttributeChangeEvent`](crate::v2::events::AttributeChangeEvent));
            /// cancellable.
            ENTITY_ATTRIBUTE_CHANGE = 0x20F,
            /// Since 2.7. An entity is inside a portal block ([`PortalEvent`](crate::v2::events::PortalEvent): `to` is the
            /// portal block); cancellable: the portal ignores it.
            ENTITY_PORTAL_ENTER = 0x240,
            /// Since 2.7. An entity waited long enough in a nether portal and is about to look for
            /// its destination ([`PortalEvent`](crate::v2::events::PortalEvent): only `to.world` is set; changeable);
            /// cancellable: it stays.
            ENTITY_PORTAL_READY = 0x241,
            /// Since 2.7. An entity besides players is about to come out of a portal at its
            /// destination ([`PortalEvent`](crate::v2::events::PortalEvent): `to` changeable in the destination world;
            /// not cancellable).
            ENTITY_PORTAL_EXIT = 0x242,
            /// Since 2.8. The equipment of a living entity changed since its last tick
            /// (`LivingEntity.detectEquipmentUpdates`; Paper's `EntityEquipmentChangedEvent`:
            /// [`EquipmentChangeEvent`](crate::v2::events::EquipmentChangeEvent)); not
            /// cancellable. Mobs compare with what they had when a plugin last saw them: one
            /// that held equipment before the first handler was added reports it once as new.
            EQUIPMENT_CHANGE = 0x243,
            /// Since 2.3. A living entity is about to regain health
            /// ([`RegainHealthEvent`](crate::v2::events::RegainHealthEvent)); cancellable.
            ENTITY_REGAIN_HEALTH = 0x210,
            /// Since 2.3. An entity is about to be set on fire
            /// ([`CombustEvent`](crate::v2::events::CombustEvent)); cancellable.
            ENTITY_COMBUST = 0x211,
            /// Since 2.3. An entity is about to shoot a bow or crossbow
            /// ([`ShootBowEvent`](crate::v2::events::ShootBowEvent)); cancellable.
            ENTITY_SHOOT_BOW = 0x212,
            /// Since 2.3. An entity is about to change a block (players only where Bukkit fires it
            /// for them: melting powder snow, trampling farmland)
            /// ([`ChangeBlockEvent`](crate::v2::events::ChangeBlockEvent)); cancellable.
            ENTITY_CHANGE_BLOCK = 0x213,
            /// Since 2.4. A player is about to get exhaustion ([`ExhaustionEvent`](crate::v2::events::ExhaustionEvent));
            /// cancellable.
            ENTITY_EXHAUSTION = 0x214,
            /// Since 2.4. An item of an entity is about to lose durability
            /// ([`ItemDamageEvent`](crate::v2::events::ItemDamageEvent)); cancellable.
            ITEM_DAMAGE = 0x215,
            /// Since 2.4. An item of an entity broke ([`EntityItemEvent`](crate::v2::events::EntityItemEvent)).
            ITEM_BREAK = 0x216,
            /// Since 2.4. An experience orb is about to mend an item of a player
            /// ([`ItemMendEvent`](crate::v2::events::ItemMendEvent)); cancellable.
            PLAYER_ITEM_MEND = 0x217,
            /// Since 2.4. A player's experience level changed ([`LevelChangeEvent`](crate::v2::events::LevelChangeEvent)).
            PLAYER_LEVEL_CHANGE = 0x218,
            /// Since 2.4. An entity is about to start or stop gliding, swimming or sitting
            /// ([`EntityToggleEvent`](crate::v2::events::EntityToggleEvent)); cancellable.
            ENTITY_TOGGLE = 0x219,
            /// Since 2.4. An item entity is about to despawn of age ([`EntityEvent`](crate::v2::events::EntityEvent));
            /// cancellable: its age starts again.
            ITEM_DESPAWN = 0x21A,
            /// Since 2.4. An item or experience orb is about to merge into another
            /// ([`MergeEvent`](crate::v2::events::MergeEvent)); cancellable.
            ENTITY_MERGE = 0x21B,
            /// Since 2.4. A mob is about to be made by natural spawning or a spawner
            /// ([`PreSpawnEvent`](crate::v2::events::PreSpawnEvent)); cancellable.
            PRE_CREATURE_SPAWN = 0x21C,
            /// Since 2.4. A status effect of a living entity is about to be added, changed or
            /// removed ([`PotionEffectEvent`](crate::v2::events::PotionEffectEvent)); cancellable.
            ENTITY_POTION_EFFECT = 0x21D,
            /// Since 2.4. An entity's smaller action ([`ActionEvent`](crate::v2::events::ActionEvent)):
            /// teleports, explosions, leads, shearing, knockback, air and more; cancellable where
            /// its [`gameplay_action`](crate::v2::events::gameplay_action) says so.
            GAMEPLAY_ACTION = 0x21E,
            /// Since 2.4. The air of an entity is about to change
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::AIR_CHANGE`](crate::v2::events::gameplay_action::AIR_CHANGE));
            /// cancellable. Its own kind: it comes every tick while an entity is under water.
            ENTITY_AIR_CHANGE = 0x21F,
            /// Since 2.4. An entity was added to or removed from a world
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ADD_TO_WORLD`](crate::v2::events::gameplay_action::ADD_TO_WORLD)
            /// or [`gameplay_action::REMOVE_FROM_WORLD`](crate::v2::events::gameplay_action::REMOVE_FROM_WORLD)).
            /// Its own kind: it comes for every entity of a chunk that loads or unloads.
            ENTITY_WORLD_CHANGE = 0x220,
            /// Since 2.16. A player's client ended a tick (`client_tick_end`)
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::CLIENT_TICK_END`](crate::v2::events::gameplay_action::CLIENT_TICK_END)).
            /// Its own kind: it comes every tick of every player.
            CLIENT_TICK_END = 0x221,
            /// Since 2.16. A mob moved or turned in its tick
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ENTITY_MOVE`](crate::v2::events::gameplay_action::ENTITY_MOVE));
            /// cancellable. Its own kind: it comes every tick of every moving mob.
            ENTITY_MOVE = 0x222,
            /// Since 2.16. A chunk was sent to a player or forgotten by it
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::PLAYER_CHUNK_LOAD`](crate::v2::events::gameplay_action::PLAYER_CHUNK_LOAD)
            /// or [`gameplay_action::PLAYER_CHUNK_UNLOAD`](crate::v2::events::gameplay_action::PLAYER_CHUNK_UNLOAD)).
            /// Its own kind: it comes for every chunk of a view.
            PLAYER_CHUNK_SEND = 0x223,
            /// Since 2.16. Two entities are about to push each other
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ENTITY_COLLIDE`](crate::v2::events::gameplay_action::ENTITY_COLLIDE));
            /// cancellable. Its own kind: it comes every tick for every crowded mob.
            ENTITY_COLLIDE = 0x224,
            /// Since 2.16. A status effect is about to apply its tick
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::EFFECT_TICK`](crate::v2::events::gameplay_action::EFFECT_TICK));
            /// cancellable. Its own kind: some effects apply every tick.
            ENTITY_EFFECT_TICK = 0x225,
            /// Since 2.16. A mob is about to jump
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ENTITY_JUMP`](crate::v2::events::gameplay_action::ENTITY_JUMP));
            /// cancellable. Its own kind: mobs in water jump every few ticks.
            ENTITY_JUMP = 0x226,
            /// Since 2.16. A mob is about to search a path
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ENTITY_PATHFIND`](crate::v2::events::gameplay_action::ENTITY_PATHFIND));
            /// cancellable. Its own kind: mobs search paths all the time.
            ENTITY_PATHFIND = 0x227,
            /// Since 2.22. An enderman checks whether a player stares at it
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::ENDERMAN_ATTACK_PLAYER`](crate::v2::events::gameplay_action::ENDERMAN_ATTACK_PLAYER));
            /// cancellable. Its own kind: endermen check the players around them often.
            ENDERMAN_ATTACK_PLAYER = 0x228,
            /// Since 2.22. A block is about to act on an entity inside it
            /// ([`ActionEvent`](crate::v2::events::ActionEvent) with
            /// [`gameplay_action::INSIDE_BLOCK`](crate::v2::events::gameplay_action::INSIDE_BLOCK));
            /// cancellable. Its own kind: it comes every tick an entity stays inside.
            ENTITY_INSIDE_BLOCK = 0x229,
            /// A projectile is launched ([`ProjectileLaunchEvent`](crate::v2::events::ProjectileLaunchEvent)); cancellable: it is removed.
            PROJECTILE_LAUNCH = 0x301,
            /// A projectile hits something ([`ProjectileHitEvent`](crate::v2::events::ProjectileHitEvent)); cancellable.
            PROJECTILE_HIT = 0x302,
            /// Since 2.3. A splash potion is about to apply its effects
            /// ([`PotionSplashEvent`](crate::v2::events::PotionSplashEvent)); cancellable.
            POTION_SPLASH = 0x303,
            /// An entity is about to mount a vehicle ([`VehicleEvent`](crate::v2::events::VehicleEvent)); cancellable.
            VEHICLE_ENTER = 0x401,
            /// An entity is about to leave its vehicle ([`VehicleEvent`](crate::v2::events::VehicleEvent)); cancellable where
            /// Vanilla lets it stay.
            VEHICLE_EXIT = 0x402,
            /// Since 2.5. A boat or minecart is about to be placed from its item
            /// ([`VehicleEvent`](crate::v2::events::VehicleEvent): `passenger` is the player who
            /// places it); cancellable: nothing is placed and the item stays.
            VEHICLE_CREATE = 0x403,
            /// Since 2.5. A boat or minecart is about to take damage
            /// ([`VehicleDamageEvent`](crate::v2::events::VehicleDamageEvent)); cancellable.
            VEHICLE_DAMAGE = 0x404,
            /// Since 2.5. A boat or minecart is about to break from damage
            /// ([`VehicleDamageEvent`](crate::v2::events::VehicleDamageEvent)); cancellable: it
            /// stays with its damage.
            VEHICLE_DESTROY = 0x405,
            /// Since 2.5. A boat or minecart moved this tick
            /// ([`VehicleMoveEvent`](crate::v2::events::VehicleMoveEvent)). Read-only context.
            VEHICLE_MOVE = 0x406,
            /// Since 2.5. A boat or minecart ticks ([`VehicleEvent`](crate::v2::events::VehicleEvent),
            /// no passenger). Read-only context.
            VEHICLE_UPDATE = 0x407,
            /// Since 2.5. A boat or minecart ran into a block
            /// ([`VehicleBlockEvent`](crate::v2::events::VehicleBlockEvent)); since 2.22 also
            /// the mobs Bukkit counts as vehicles (pigs, striders, horses and their kin,
            /// camels, happy ghasts, nautiluses). Read-only context.
            VEHICLE_BLOCK_COLLISION = 0x408,
            /// Since 2.5. A boat or minecart is about to push or pick up an entity
            /// ([`VehicleCollisionEvent`](crate::v2::events::VehicleCollisionEvent)); cancellable:
            /// neither happens.
            VEHICLE_ENTITY_COLLISION = 0x409,
            /// A player is about to break a block ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent)); cancellable.
            BLOCK_BREAK = 0x501,
            /// A player is about to place a block ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent)); cancellable.
            BLOCK_PLACE = 0x502,
            /// A broken block is about to drop ([`BlockDropEvent`](crate::v2::events::BlockDropEvent)); cancellable.
            BLOCK_DROP = 0x503,
            /// A crop, stem, cactus, cane, sapling stage or similar grows
            /// ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            BLOCK_GROW = 0x504,
            /// A block forms: snow, ice, concrete, obsidian, cobblestone
            /// ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            BLOCK_FORM = 0x505,
            /// A block spreads: grass, mycelium, vines, fire, sculk ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent));
            /// cancellable.
            BLOCK_SPREAD = 0x506,
            /// A block fades: ice and snow melt, coral dies, fire goes out, farmland dries
            /// ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            BLOCK_FADE = 0x507,
            /// Leaves decay ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            LEAVES_DECAY = 0x508,
            /// A fluid flows into a block ([`FluidFlowEvent`](crate::v2::events::FluidFlowEvent)); cancellable.
            BLOCK_FLUID_FLOW = 0x509,
            /// Fire destroys a block ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            BLOCK_BURN = 0x50A,
            /// A block catches fire ([`IgniteEvent`](crate::v2::events::IgniteEvent)); cancellable.
            BLOCK_IGNITE = 0x50B,
            /// A player uses bone meal ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent)); cancellable.
            BLOCK_FERTILIZE = 0x50C,
            /// A sapling or mushroom grows into a tree or huge mushroom
            /// ([`StructureGrowEvent`](crate::v2::events::StructureGrowEvent)); cancellable.
            STRUCTURE_GROW = 0x50D,
            /// A piston extends or retracts ([`PistonEvent`](crate::v2::events::PistonEvent)); cancellable.
            BLOCK_PISTON = 0x50E,
            /// A player changes a sign's text ([`SignChangeEvent`](crate::v2::events::SignChangeEvent)); cancellable.
            SIGN_CHANGE = 0x50F,
            /// A dispenser or dropper is about to dispense ([`DispenseEvent`](crate::v2::events::DispenseEvent)); cancellable.
            BLOCK_DISPENSE = 0x510,
            /// Since 2.3. A sculk sensor or shrieker is about to receive a game event
            /// ([`BlockGameEvent`](crate::v2::events::BlockGameEvent)); cancellable.
            BLOCK_RECEIVE_GAME_EVENT = 0x511,
            /// Since 2.7. A note block is about to play ([`NotePlayEvent`](crate::v2::events::NotePlayEvent)); cancellable.
            NOTE_PLAY = 0x512,
            /// Since 2.7. A bell is about to ring ([`BellRingEvent`](crate::v2::events::BellRingEvent)); cancellable.
            BELL_RING = 0x513,
            /// Since 2.7. A rung bell is about to reveal raiders ([`BellResonateEvent`](crate::v2::events::BellResonateEvent));
            /// cancellable: none glows.
            BELL_RESONATE = 0x514,
            /// Since 2.7. TNT is about to be primed ([`TntPrimeEvent`](crate::v2::events::TntPrimeEvent)); cancellable: it
            /// stays.
            TNT_PRIME = 0x515,
            /// Since 2.7. A sponge is about to absorb water ([`SpongeAbsorbEvent`](crate::v2::events::SpongeAbsorbEvent));
            /// cancellable: it stays dry.
            SPONGE_ABSORB = 0x516,
            /// Since 2.7. Farmland's moisture changes ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            MOISTURE_CHANGE = 0x517,
            /// Since 2.7. A cauldron's level or content changes ([`CauldronEvent`](crate::v2::events::CauldronEvent));
            /// cancellable.
            CAULDRON_LEVEL_CHANGE = 0x518,
            /// Since 2.7. A flowing fluid's level changes ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent));
            /// cancellable.
            FLUID_LEVEL_CHANGE = 0x519,
            /// Since 2.7. A block is about to react to a change next to it
            /// ([`PhysicsEvent`](crate::v2::events::PhysicsEvent)); cancellable: it keeps its state. Very frequent.
            BLOCK_PHYSICS = 0x51A,
            /// Since 2.7. A player starts to break a block ([`BlockDamageEvent`](crate::v2::events::BlockDamageEvent));
            /// cancellable.
            BLOCK_DAMAGE = 0x51B,
            /// Since 2.7. A player stops breaking a block before it broke
            /// ([`BlockDamageEvent`](crate::v2::events::BlockDamageEvent)).
            BLOCK_DAMAGE_ABORT = 0x51C,
            /// Since 2.7. Whether a block may be placed where a player places it
            /// ([`CanBuildEvent`](crate::v2::events::CanBuildEvent)).
            BLOCK_CAN_BUILD = 0x51D,
            /// Since 2.7. A dispenser is about to put armor on an entity
            /// ([`DispenseEntityEvent`](crate::v2::events::DispenseEntityEvent)); cancellable.
            BLOCK_DISPENSE_ARMOR = 0x51E,
            /// Since 2.7. A dispenser is about to shear an entity
            /// ([`DispenseEntityEvent`](crate::v2::events::DispenseEntityEvent)); cancellable.
            BLOCK_SHEAR_ENTITY = 0x51F,
            /// Since 2.7. A trial spawner or vault is about to eject loot
            /// ([`LootEvent`](crate::v2::events::LootEvent)); cancellable.
            BLOCK_DISPENSE_LOOT = 0x520,
            /// Since 2.7. A redstone component's power changes ([`RedstoneEvent`](crate::v2::events::RedstoneEvent)): wire,
            /// torches, lamps, buttons, levers, pressure plates, tripwire hooks, detector rails.
            BLOCK_REDSTONE = 0x521,
            /// Since 2.7. An entity forms a block: snow golems' snow, frost walker's ice
            /// ([`EntityBlockFormEvent`](crate::v2::events::EntityBlockFormEvent)); cancellable.
            ENTITY_BLOCK_FORM = 0x522,
            /// Since 2.7. A sculk catalyst is about to bloom ([`SculkBloomEvent`](crate::v2::events::SculkBloomEvent));
            /// cancellable.
            SCULK_BLOOM = 0x523,
            /// Since 2.7. A vault is about to show an item ([`BlockItemEvent`](crate::v2::events::BlockItemEvent));
            /// cancellable.
            VAULT_DISPLAY_ITEM = 0x524,
            /// Since 2.7. A vault's state is about to change ([`PlayerBlockChangeEvent`](crate::v2::events::PlayerBlockChangeEvent));
            /// cancellable.
            VAULT_CHANGE_STATE = 0x525,
            /// Since 2.7. A beacon became active ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent), no player).
            BEACON_ACTIVATE = 0x526,
            /// Since 2.7. A beacon became inactive ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent), no player).
            BEACON_DEACTIVATE = 0x527,
            /// Since 2.7. A beacon is about to give a player its effect
            /// ([`BeaconApplyEvent`](crate::v2::events::BeaconApplyEvent)); cancellable.
            BEACON_APPLY_EFFECT = 0x528,
            /// Since 2.7. A block is broken by another block: a fluid or a piston
            /// ([`BlockBreakBlockEvent`](crate::v2::events::BlockBreakBlockEvent)).
            BLOCK_BREAK_BLOCK = 0x529,
            /// Since 2.7. The breaking progress of a block changes
            /// ([`BreakProgressEvent`](crate::v2::events::BreakProgressEvent)).
            BLOCK_BREAK_PROGRESS = 0x52A,
            /// Since 2.7. A dispenser or dropper found nothing to dispense
            /// ([`PlayerBlockEvent`](crate::v2::events::PlayerBlockEvent), no player).
            BLOCK_FAILED_DISPENSE = 0x52B,
            /// Since 2.7. A dispenser or dropper chose the slot it dispenses from
            /// ([`PreDispenseEvent`](crate::v2::events::PreDispenseEvent)); cancellable.
            BLOCK_PRE_DISPENSE = 0x52C,
            /// Since 2.7. A dragon egg is about to appear after a dragon fight
            /// ([`BlockChangeEvent`](crate::v2::events::BlockChangeEvent)); cancellable.
            DRAGON_EGG_FORM = 0x52D,
            /// Since 2.7. A player is about to shear a block: a pumpkin, a beehive
            /// ([`ShearBlockEvent`](crate::v2::events::ShearBlockEvent)); cancellable.
            PLAYER_SHEAR_BLOCK = 0x52E,
            /// Since 2.7. A projectile hit a target block ([`TargetHitEvent`](crate::v2::events::TargetHitEvent));
            /// cancellable: no signal.
            TARGET_HIT = 0x52F,
            /// Since 2.7. A block is about to be destroyed by the world: it lost its support or
            /// was removed with drops ([`BlockDestroyEvent`](crate::v2::events::BlockDestroyEvent)); cancellable.
            BLOCK_DESTROY = 0x530,
            /// Since 2.7. An item is about to be composted by a hopper or a villager
            /// ([`CompostEvent`](crate::v2::events::CompostEvent)); cancellable.
            COMPOST_ITEM = 0x531,
            /// A player's menu opens ([`MenuEvent`](crate::v2::events::MenuEvent)); cancellable: it stays closed.
            INVENTORY_OPEN = 0x601,
            /// A player clicks in its open menu ([`ClickEvent`](crate::v2::events::ClickEvent)); cancellable: nothing changes
            /// and the client is corrected.
            INVENTORY_CLICK = 0x602,
            /// A player drags its cursor stack over slots ([`DragEvent`](crate::v2::events::DragEvent)); cancellable.
            INVENTORY_DRAG = 0x603,
            /// A player's menu closed ([`MenuEvent`](crate::v2::events::MenuEvent)). Since 2.11
            /// also when the player closes its own inventory (container 0,
            /// `minecraft:inventory`, flag `CLIENT`).
            INVENTORY_CLOSE = 0x604,
            /// A crafting grid's result is computed ([`CraftPrepareEvent`](crate::v2::events::CraftPrepareEvent)).
            CRAFT_PREPARE = 0x605,
            /// A player takes a crafting result ([`CraftEvent`](crate::v2::events::CraftEvent)); cancellable.
            CRAFT_ITEM = 0x606,
            /// An anvil's result is computed ([`AnvilPrepareEvent`](crate::v2::events::AnvilPrepareEvent)).
            ANVIL_PREPARE = 0x607,
            /// A furnace, smoker or blast furnace finishes an item ([`SmeltEvent`](crate::v2::events::SmeltEvent));
            /// cancellable.
            FURNACE_SMELT = 0x608,
            /// A furnace starts burning fuel ([`FuelBurnEvent`](crate::v2::events::FuelBurnEvent)); cancellable.
            FURNACE_BURN = 0x609,
            /// A player takes results out of a furnace ([`FurnaceExtractEvent`](crate::v2::events::FurnaceExtractEvent)).
            FURNACE_EXTRACT = 0x60A,
            /// A hopper or hopper minecart moves an item ([`ItemMoveEvent`](crate::v2::events::ItemMoveEvent)); cancellable.
            INVENTORY_MOVE_ITEM = 0x60B,
            /// A player enchants an item at an enchanting table ([`EnchantEvent`](crate::v2::events::EnchantEvent)); cancellable.
            ENCHANT_ITEM = 0x60C,
            /// A brewing stand finishes brewing ([`BrewEvent`](crate::v2::events::BrewEvent)); cancellable.
            BREW = 0x60D,
            /// Since 2.5. A smithing table, grindstone, stonecutter, loom or cartography table
            /// computed its result ([`ResultPrepareEvent`](crate::v2::events::ResultPrepareEvent)).
            PREPARE_RESULT = 0x60E,
            /// Since 2.5. An enchanting table computed its offers for an item
            /// ([`EnchantPrepareEvent`](crate::v2::events::EnchantPrepareEvent)); cancellable: no
            /// offers.
            ENCHANT_PREPARE = 0x60F,
            /// Since 2.5. A furnace, smoker or blast furnace starts cooking an item
            /// ([`CookStartEvent`](crate::v2::events::CookStartEvent)).
            FURNACE_START_SMELT = 0x610,
            /// Since 2.5. A campfire starts cooking an item
            /// ([`CookStartEvent`](crate::v2::events::CookStartEvent)).
            CAMPFIRE_START = 0x611,
            /// Since 2.5. A brewing stand starts brewing
            /// ([`CookStartEvent`](crate::v2::events::CookStartEvent)).
            BREWING_START = 0x612,
            /// Since 2.5. A campfire finishes cooking an item
            /// ([`SmeltEvent`](crate::v2::events::SmeltEvent)); cancellable: the item stays.
            CAMPFIRE_COOK = 0x613,
            /// Since 2.5. A brewing stand is about to take fuel
            /// ([`BrewFuelEvent`](crate::v2::events::BrewFuelEvent)); cancellable.
            BREWING_FUEL = 0x614,
            /// Since 2.5. A hopper or hopper minecart is about to pick up an item entity
            /// ([`ContainerPickupEvent`](crate::v2::events::ContainerPickupEvent)); cancellable.
            INVENTORY_PICKUP_ITEM = 0x615,
            /// Since 2.5. A hopper looks for the container it pulls from or pushes into
            /// ([`HopperSearchEvent`](crate::v2::events::HopperSearchEvent)).
            HOPPER_SEARCH = 0x616,
            /// Since 2.5. A crafter is about to craft
            /// ([`CrafterCraftEvent`](crate::v2::events::CrafterCraftEvent)); cancellable.
            CRAFTER_CRAFT = 0x617,
            /// Since 2.5. A creative player sets a slot of its inventory
            /// ([`CreativeSlotEvent`](crate::v2::events::CreativeSlotEvent)); cancellable.
            INVENTORY_CREATIVE = 0x618,
            /// Since 2.5. A player selects a trade in a merchant menu
            /// ([`TradeSelectEvent`](crate::v2::events::TradeSelectEvent)); cancellable.
            TRADE_SELECT = 0x619,
            /// Since 2.5. A player is about to trade with a villager or wandering trader
            /// ([`PlayerTradeEvent`](crate::v2::events::PlayerTradeEvent)); cancellable.
            PLAYER_TRADE = 0x61A,
            /// Since 2.5. A merchant is about to get a new trade
            /// ([`TradeEvent`](crate::v2::events::TradeEvent)); cancellable.
            VILLAGER_ACQUIRE_TRADE = 0x61B,
            /// Since 2.5. A villager is about to restock a trade
            /// ([`TradeEvent`](crate::v2::events::TradeEvent)); cancellable.
            VILLAGER_REPLENISH_TRADE = 0x61C,
            /// Since 2.5. A slot of a player's inventory changed
            /// ([`SlotChangeEvent`](crate::v2::events::SlotChangeEvent)).
            INVENTORY_SLOT_CHANGE = 0x61D,
            /// Since 2.5. A player's armour changed ([`SlotChangeEvent`](crate::v2::events::SlotChangeEvent)).
            ARMOR_CHANGE = 0x61E,
            /// Since 2.5. A player is about to unlock a recipe
            /// ([`RecipeDiscoverEvent`](crate::v2::events::RecipeDiscoverEvent)); cancellable.
            RECIPE_DISCOVER = 0x620,
            /// Since 2.5. A player selects a stonecutter recipe or a loom pattern
            /// ([`MenuSelectEvent`](crate::v2::events::MenuSelectEvent)); cancellable.
            MENU_SELECT = 0x621,
            /// Since 2.5. A player confirms the effects of a beacon
            /// ([`BeaconEffectEvent`](crate::v2::events::BeaconEffectEvent)); cancellable.
            BEACON_EFFECT = 0x622,
            /// Since 2.5. A player selects an item in a bundle
            /// ([`BundleSelectEvent`](crate::v2::events::BundleSelectEvent)).
            BUNDLE_SELECT = 0x623,
            /// Since 2.5. Using an anvil is about to damage it
            /// ([`AnvilDamageEvent`](crate::v2::events::AnvilDamageEvent)); cancellable.
            ANVIL_DAMAGE = 0x624,
            /// Since 2.5. A player is about to take the book from a lectern
            /// ([`LecternEvent`](crate::v2::events::LecternEvent)); cancellable.
            LECTERN_TAKE = 0x625,
            /// Since 2.5. A player is about to put a book on a lectern
            /// ([`LecternEvent`](crate::v2::events::LecternEvent)); cancellable.
            LECTERN_INSERT = 0x626,
            /// Since 2.5. A player turns a lectern's page
            /// ([`LecternEvent`](crate::v2::events::LecternEvent)); cancellable.
            LECTERN_PAGE = 0x627,
            /// A chunk was loaded ([`ChunkEvent`](crate::v2::events::ChunkEvent)).
            CHUNK_LOAD = 0x701,
            /// A chunk is about to be unloaded ([`ChunkEvent`](crate::v2::events::ChunkEvent)).
            CHUNK_UNLOAD = 0x702,
            /// A world is about to be saved ([`WorldEvent`](crate::v2::events::WorldEvent)).
            WORLD_SAVE = 0x703,
            /// A world's weather is about to change ([`WeatherChangeEvent`](crate::v2::events::WeatherChangeEvent)); cancellable.
            WEATHER_CHANGE = 0x704,
            /// A world's time is about to skip ahead by sleeping ([`TimeSkipEvent`](crate::v2::events::TimeSkipEvent));
            /// cancellable.
            TIME_SKIP = 0x705,
            /// A nether portal is about to be created ([`PortalCreateEvent`](crate::v2::events::PortalCreateEvent)); cancellable.
            PORTAL_CREATE = 0x706,
            /// A world was loaded ([`WorldLoadEvent`](crate::v2::events::WorldLoadEvent)).
            WORLD_LOAD = 0x707,
            /// An extra world is about to be unloaded ([`WorldLoadEvent`](crate::v2::events::WorldLoadEvent)); cancellable: it
            /// stays loaded.
            WORLD_UNLOAD = 0x708,
            /// A world's overload regulator changed its level ([`OverloadEvent`](crate::v2::events::OverloadEvent)).
            WORLD_OVERLOAD = 0x709,
            /// Since 2.7. A game event (vibration) is about to be sent out
            /// ([`GameSignalEvent`](crate::v2::events::GameSignalEvent)); cancellable. Very frequent.
            GENERIC_GAME_EVENT = 0x70A,
            /// Since 2.7. A loot table is about to fill a container
            /// ([`LootEvent`](crate::v2::events::LootEvent)); cancellable: it stays empty.
            LOOT_GENERATE = 0x70B,
            /// Since 2.7. A world's spawn point changed ([`SpawnChangeEvent`](crate::v2::events::SpawnChangeEvent)).
            SPAWN_CHANGE = 0x70C,
            /// Since 2.7. The difficulty changed ([`DifficultyEvent`](crate::v2::events::DifficultyEvent)).
            DIFFICULTY_CHANGE = 0x70D,
            /// Since 2.7. A game rule is about to change ([`GameRuleEvent`](crate::v2::events::GameRuleEvent));
            /// cancellable.
            GAME_RULE_CHANGE = 0x70E,
            /// Since 2.7. A world border's size is about to change ([`BorderEvent`](crate::v2::events::BorderEvent));
            /// cancellable.
            BORDER_SIZE_CHANGE = 0x70F,
            /// Since 2.7. A world border finished changing its size ([`BorderEvent`](crate::v2::events::BorderEvent)).
            BORDER_SIZE_FINISH = 0x710,
            /// Since 2.7. A world border's center is about to move ([`BorderEvent`](crate::v2::events::BorderEvent));
            /// cancellable.
            BORDER_CENTER_CHANGE = 0x711,
            /// Since 2.7. Lightning is about to strike ([`LightningEvent`](crate::v2::events::LightningEvent)); cancellable.
            LIGHTNING_STRIKE = 0x712,
            /// Since 2.9. A chunk pregeneration is about to start in a world
            /// ([`PregenEvent`](crate::v2::events::PregenEvent)); cancellable. Runs on the global owner.
            WORLD_PREGEN_START = 0x713,
            /// Since 2.9. A chunk pregeneration ended: done or cancelled
            /// ([`PregenEvent`](crate::v2::events::PregenEvent)). Runs on the global owner.
            WORLD_PREGEN_FINISH = 0x714,
            /// Since 2.12. Chunks of a world were handed to storage with changed blocks
            /// ([`ChunksSavedEvent`](crate::v2::events::ChunksSavedEvent)): autosave, `/save-all`,
            /// unloading; batched, once per tick for the chunks since the last. For maps and
            /// indexes that follow the world's changes. Runs on the world's owner.
            CHUNKS_SAVED = 0x715,
            /// Since 2.7. A raid is about to start ([`RaidEvent`](crate::v2::events::RaidEvent)); cancellable.
            RAID_TRIGGER = 0x801,
            /// Since 2.7. A raid's wave spawned ([`RaidEvent`](crate::v2::events::RaidEvent)).
            RAID_SPAWN_WAVE = 0x802,
            /// Since 2.7. A raid was won ([`RaidEvent`](crate::v2::events::RaidEvent): the heroes).
            RAID_FINISH = 0x803,
            /// Since 2.7. A raid stopped ([`RaidEvent`](crate::v2::events::RaidEvent)).
            RAID_STOP = 0x804,
            /// A Bedrock player answered or closed a form ([`FormResponseEvent`](crate::v2::events::FormResponseEvent)); runs on the
            /// global owner.
            BEDROCK_FORM_RESPONSE = 0x901,
            /// Since 2.9. Maintenance mode is about to turn on or off
            /// ([`MaintenanceEvent`](crate::v2::events::MaintenanceEvent)); cancellable. Runs on the global owner.
            SERVER_MAINTENANCE = 0xA01,
            /// Since 2.9. A restart is about to be scheduled
            /// ([`RestartEvent`](crate::v2::events::RestartEvent)); cancellable. Runs on the global owner.
            SERVER_RESTART_SCHEDULE = 0xA02,
            /// Since 2.9. A scheduled restart was cancelled ([`RestartEvent`](crate::v2::events::RestartEvent)). Runs
            /// on the global owner.
            SERVER_RESTART_CANCEL = 0xA03,
            /// Since 2.9. A backup is about to start ([`BackupEvent`](crate::v2::events::BackupEvent)); cancellable.
            /// Runs on the global owner.
            SERVER_BACKUP_START = 0xA04,
            /// Since 2.9. A backup ended ([`BackupEvent`](crate::v2::events::BackupEvent)). Runs on the global owner.
            SERVER_BACKUP_FINISH = 0xA05,
            /// Since 2.9. A player is about to vanish or to be shown again
            /// ([`VanishEvent`](crate::v2::events::VanishEvent)); cancellable. Runs on the global owner.
            PLAYER_VANISH = 0xA06,
            /// The first kind `kind_of` hands out to plugin events ([`CustomEvent`](crate::v2::events::CustomEvent)).
            FIRST_CUSTOM = 0x10000,
        }
        /// Flags of [`SubscribeSpec::flags`].
        pub mod subscribe_flag: u32 {
            /// The handler is skipped while the event is cancelled.
            IGNORE_CANCELLED = 1,
            /// The handler may run while its plugin is already in a call on the same thread: an
            /// event its own action fires (spawning, an explosion, damage) reaches it at once,
            /// nested. It gets its own context; the outer call's context is refused until the
            /// handler returns. Without it such a call is dropped.
            NESTED = 2,
            /// Since 2.10. For a `serialized` plugin: the handler of an event that runs on no
            /// owner ([`event::PLAYER_PRE_LOGIN`]; since 2.13 also [`event::VOICE_CONNECTED`],
            /// [`event::VOICE_DISCONNECTED`] and [`event::VOICE_SPEAK`]) runs without the
            /// plugin's lock, at the same time as its other calls; it and what it touches must
            /// be thread-safe. No effect on other kinds.
            CONCURRENT = 4,
        }
    }
    structs {
        /// A handler to add (`subscribe`).
        pub struct SubscribeSpec {
            /// Size of this record in bytes.
            pub size: u32,
            /// The event kind ([`event`]).
            pub kind: u32,
            /// One of [`priority`], or any value between.
            pub priority: i32,
            /// Bits of [`subscribe_flag`].
            pub flags: u32,
            /// The handler.
            pub run: EventFn,
            /// Frees `user` once the handler is removed and no call is running.
            pub drop: Option<DropFn>,
            /// Passed to `run` and `drop`.
            pub user: *mut c_void,
        }
        /// An event of a kind from `kind_of`, fired by a plugin with `fire`.
        pub struct CustomEvent {
            /// Header; cancellable.
            pub header: EventHeader,
            /// The name the kind was registered with.
            pub name: Str,
            /// The id of the plugin that fired it.
            pub source: Str,
            /// The payload, in a format the plugins agree on.
            pub data: Bytes,
        }
    }
}
