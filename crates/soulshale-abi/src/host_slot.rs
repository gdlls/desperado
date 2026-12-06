//! The host's internal slots of the built-in events of ABI 2 only (not part of the ABI): the
//! game fires them as `hooks::Event::kind` and the plugin host keeps their subscribers and mask
//! bits there. ABI 1 kinds take the slots below 192 they had; 192..=255 are ABI 1's plugin
//! events. Each area owns a block of slots.

use crate::v2::events::event as v2;

// World, block, portal, weather, raid and advancement events, and the operator tools' server
// events: slots 384..=447.
/// The slot of [`v2::PLAYER_ADVANCEMENT_CRITERION_REVOKE`].
pub const PLAYER_ADVANCEMENT_CRITERION_REVOKE: u32 = 385;
/// The slot of [`v2::PLAYER_ADVANCEMENT_REVOKE`].
pub const PLAYER_ADVANCEMENT_REVOKE: u32 = 386;
/// The slot of [`v2::ENTITY_PORTAL_ENTER`].
pub const ENTITY_PORTAL_ENTER: u32 = 387;
/// The slot of [`v2::ENTITY_PORTAL_READY`].
pub const ENTITY_PORTAL_READY: u32 = 388;
/// The slot of [`v2::ENTITY_PORTAL_EXIT`].
pub const ENTITY_PORTAL_EXIT: u32 = 389;
/// The slot of [`v2::BLOCK_REDSTONE`].
pub const BLOCK_REDSTONE: u32 = 390;
/// The slot of [`v2::NOTE_PLAY`].
pub const NOTE_PLAY: u32 = 391;
/// The slot of [`v2::BELL_RING`].
pub const BELL_RING: u32 = 392;
/// The slot of [`v2::BELL_RESONATE`].
pub const BELL_RESONATE: u32 = 393;
/// The slot of [`v2::TNT_PRIME`].
pub const TNT_PRIME: u32 = 394;
/// The slot of [`v2::SPONGE_ABSORB`].
pub const SPONGE_ABSORB: u32 = 395;
/// The slot of [`v2::MOISTURE_CHANGE`].
pub const MOISTURE_CHANGE: u32 = 396;
/// The slot of [`v2::CAULDRON_LEVEL_CHANGE`].
pub const CAULDRON_LEVEL_CHANGE: u32 = 397;
/// The slot of [`v2::FLUID_LEVEL_CHANGE`].
pub const FLUID_LEVEL_CHANGE: u32 = 398;
/// The slot of [`v2::BLOCK_PHYSICS`].
pub const BLOCK_PHYSICS: u32 = 399;
/// The slot of [`v2::BLOCK_DAMAGE`].
pub const BLOCK_DAMAGE: u32 = 400;
/// The slot of [`v2::BLOCK_DAMAGE_ABORT`].
pub const BLOCK_DAMAGE_ABORT: u32 = 401;
/// The slot of [`v2::BLOCK_CAN_BUILD`].
pub const BLOCK_CAN_BUILD: u32 = 402;
/// The slot of [`v2::BLOCK_DISPENSE_ARMOR`].
pub const BLOCK_DISPENSE_ARMOR: u32 = 403;
/// The slot of [`v2::BLOCK_SHEAR_ENTITY`].
pub const BLOCK_SHEAR_ENTITY: u32 = 404;
/// The slot of [`v2::BLOCK_DISPENSE_LOOT`].
pub const BLOCK_DISPENSE_LOOT: u32 = 405;
/// The slot of [`v2::ENTITY_BLOCK_FORM`].
pub const ENTITY_BLOCK_FORM: u32 = 407;
/// The slot of [`v2::SCULK_BLOOM`].
pub const SCULK_BLOOM: u32 = 408;
/// The slot of [`v2::VAULT_DISPLAY_ITEM`].
pub const VAULT_DISPLAY_ITEM: u32 = 409;
/// The slot of [`v2::VAULT_CHANGE_STATE`].
pub const VAULT_CHANGE_STATE: u32 = 410;
/// The slot of [`v2::BEACON_ACTIVATE`].
pub const BEACON_ACTIVATE: u32 = 411;
/// The slot of [`v2::BEACON_DEACTIVATE`].
pub const BEACON_DEACTIVATE: u32 = 412;
/// The slot of [`v2::BEACON_APPLY_EFFECT`].
pub const BEACON_APPLY_EFFECT: u32 = 413;
/// The slot of [`v2::BLOCK_BREAK_BLOCK`].
pub const BLOCK_BREAK_BLOCK: u32 = 414;
/// The slot of [`v2::BLOCK_BREAK_PROGRESS`].
pub const BLOCK_BREAK_PROGRESS: u32 = 415;
/// The slot of [`v2::BLOCK_FAILED_DISPENSE`].
pub const BLOCK_FAILED_DISPENSE: u32 = 416;
/// The slot of [`v2::BLOCK_PRE_DISPENSE`].
pub const BLOCK_PRE_DISPENSE: u32 = 417;
/// The slot of [`v2::DRAGON_EGG_FORM`].
pub const DRAGON_EGG_FORM: u32 = 418;
/// The slot of [`v2::PLAYER_SHEAR_BLOCK`].
pub const PLAYER_SHEAR_BLOCK: u32 = 419;
/// The slot of [`v2::TARGET_HIT`].
pub const TARGET_HIT: u32 = 420;
/// The slot of [`v2::BLOCK_DESTROY`].
pub const BLOCK_DESTROY: u32 = 421;
/// The slot of [`v2::COMPOST_ITEM`].
pub const COMPOST_ITEM: u32 = 422;
/// The slot of [`v2::GENERIC_GAME_EVENT`].
pub const GENERIC_GAME_EVENT: u32 = 423;
/// The slot of [`v2::LOOT_GENERATE`].
pub const LOOT_GENERATE: u32 = 424;
/// The slot of [`v2::SPAWN_CHANGE`].
pub const SPAWN_CHANGE: u32 = 425;
/// The slot of [`v2::DIFFICULTY_CHANGE`].
pub const DIFFICULTY_CHANGE: u32 = 426;
/// The slot of [`v2::GAME_RULE_CHANGE`].
pub const GAME_RULE_CHANGE: u32 = 427;
/// The slot of [`v2::BORDER_SIZE_CHANGE`].
pub const BORDER_SIZE_CHANGE: u32 = 428;
/// The slot of [`v2::BORDER_SIZE_FINISH`].
pub const BORDER_SIZE_FINISH: u32 = 429;
/// The slot of [`v2::BORDER_CENTER_CHANGE`].
pub const BORDER_CENTER_CHANGE: u32 = 430;
/// The slot of [`v2::LIGHTNING_STRIKE`].
pub const LIGHTNING_STRIKE: u32 = 431;
/// The slot of [`v2::RAID_TRIGGER`].
pub const RAID_TRIGGER: u32 = 432;
/// The slot of [`v2::RAID_SPAWN_WAVE`].
pub const RAID_SPAWN_WAVE: u32 = 433;
/// The slot of [`v2::RAID_FINISH`].
pub const RAID_FINISH: u32 = 434;
/// The slot of [`v2::RAID_STOP`].
pub const RAID_STOP: u32 = 435;
/// The slot of [`v2::WORLD_PREGEN_START`].
pub const WORLD_PREGEN_START: u32 = 436;
/// The slot of [`v2::WORLD_PREGEN_FINISH`].
pub const WORLD_PREGEN_FINISH: u32 = 437;
/// The slot of [`v2::SERVER_MAINTENANCE`].
pub const SERVER_MAINTENANCE: u32 = 438;
/// The slot of [`v2::SERVER_RESTART_SCHEDULE`].
pub const SERVER_RESTART_SCHEDULE: u32 = 439;
/// The slot of [`v2::SERVER_RESTART_CANCEL`].
pub const SERVER_RESTART_CANCEL: u32 = 440;
/// The slot of [`v2::SERVER_BACKUP_START`].
pub const SERVER_BACKUP_START: u32 = 441;
/// The slot of [`v2::SERVER_BACKUP_FINISH`].
pub const SERVER_BACKUP_FINISH: u32 = 442;
/// The slot of [`v2::PLAYER_VANISH`].
pub const PLAYER_VANISH: u32 = 443;
/// The slot of [`v2::PLAYER_PRE_LOGIN`].
pub const PLAYER_PRE_LOGIN: u32 = 444;
/// The slot of [`v2::CHUNKS_SAVED`].
pub const CHUNKS_SAVED: u32 = 445;

/// The world and block events as (slot, ABI 2 kind).
pub const WORLD_SLOTS: &[(u32, u32)] = &[
    (
        PLAYER_ADVANCEMENT_CRITERION_REVOKE,
        v2::PLAYER_ADVANCEMENT_CRITERION_REVOKE,
    ),
    (PLAYER_ADVANCEMENT_REVOKE, v2::PLAYER_ADVANCEMENT_REVOKE),
    (ENTITY_PORTAL_ENTER, v2::ENTITY_PORTAL_ENTER),
    (ENTITY_PORTAL_READY, v2::ENTITY_PORTAL_READY),
    (ENTITY_PORTAL_EXIT, v2::ENTITY_PORTAL_EXIT),
    (BLOCK_REDSTONE, v2::BLOCK_REDSTONE),
    (NOTE_PLAY, v2::NOTE_PLAY),
    (BELL_RING, v2::BELL_RING),
    (BELL_RESONATE, v2::BELL_RESONATE),
    (TNT_PRIME, v2::TNT_PRIME),
    (SPONGE_ABSORB, v2::SPONGE_ABSORB),
    (MOISTURE_CHANGE, v2::MOISTURE_CHANGE),
    (CAULDRON_LEVEL_CHANGE, v2::CAULDRON_LEVEL_CHANGE),
    (FLUID_LEVEL_CHANGE, v2::FLUID_LEVEL_CHANGE),
    (BLOCK_PHYSICS, v2::BLOCK_PHYSICS),
    (BLOCK_DAMAGE, v2::BLOCK_DAMAGE),
    (BLOCK_DAMAGE_ABORT, v2::BLOCK_DAMAGE_ABORT),
    (BLOCK_CAN_BUILD, v2::BLOCK_CAN_BUILD),
    (BLOCK_DISPENSE_ARMOR, v2::BLOCK_DISPENSE_ARMOR),
    (BLOCK_SHEAR_ENTITY, v2::BLOCK_SHEAR_ENTITY),
    (BLOCK_DISPENSE_LOOT, v2::BLOCK_DISPENSE_LOOT),
    (ENTITY_BLOCK_FORM, v2::ENTITY_BLOCK_FORM),
    (SCULK_BLOOM, v2::SCULK_BLOOM),
    (VAULT_DISPLAY_ITEM, v2::VAULT_DISPLAY_ITEM),
    (VAULT_CHANGE_STATE, v2::VAULT_CHANGE_STATE),
    (BEACON_ACTIVATE, v2::BEACON_ACTIVATE),
    (BEACON_DEACTIVATE, v2::BEACON_DEACTIVATE),
    (BEACON_APPLY_EFFECT, v2::BEACON_APPLY_EFFECT),
    (BLOCK_BREAK_BLOCK, v2::BLOCK_BREAK_BLOCK),
    (BLOCK_BREAK_PROGRESS, v2::BLOCK_BREAK_PROGRESS),
    (BLOCK_FAILED_DISPENSE, v2::BLOCK_FAILED_DISPENSE),
    (BLOCK_PRE_DISPENSE, v2::BLOCK_PRE_DISPENSE),
    (DRAGON_EGG_FORM, v2::DRAGON_EGG_FORM),
    (PLAYER_SHEAR_BLOCK, v2::PLAYER_SHEAR_BLOCK),
    (TARGET_HIT, v2::TARGET_HIT),
    (BLOCK_DESTROY, v2::BLOCK_DESTROY),
    (COMPOST_ITEM, v2::COMPOST_ITEM),
    (GENERIC_GAME_EVENT, v2::GENERIC_GAME_EVENT),
    (LOOT_GENERATE, v2::LOOT_GENERATE),
    (SPAWN_CHANGE, v2::SPAWN_CHANGE),
    (DIFFICULTY_CHANGE, v2::DIFFICULTY_CHANGE),
    (GAME_RULE_CHANGE, v2::GAME_RULE_CHANGE),
    (BORDER_SIZE_CHANGE, v2::BORDER_SIZE_CHANGE),
    (BORDER_SIZE_FINISH, v2::BORDER_SIZE_FINISH),
    (BORDER_CENTER_CHANGE, v2::BORDER_CENTER_CHANGE),
    (LIGHTNING_STRIKE, v2::LIGHTNING_STRIKE),
    (RAID_TRIGGER, v2::RAID_TRIGGER),
    (RAID_SPAWN_WAVE, v2::RAID_SPAWN_WAVE),
    (RAID_FINISH, v2::RAID_FINISH),
    (RAID_STOP, v2::RAID_STOP),
    (WORLD_PREGEN_START, v2::WORLD_PREGEN_START),
    (WORLD_PREGEN_FINISH, v2::WORLD_PREGEN_FINISH),
    (SERVER_MAINTENANCE, v2::SERVER_MAINTENANCE),
    (SERVER_RESTART_SCHEDULE, v2::SERVER_RESTART_SCHEDULE),
    (SERVER_RESTART_CANCEL, v2::SERVER_RESTART_CANCEL),
    (SERVER_BACKUP_START, v2::SERVER_BACKUP_START),
    (SERVER_BACKUP_FINISH, v2::SERVER_BACKUP_FINISH),
    (PLAYER_VANISH, v2::PLAYER_VANISH),
    (PLAYER_PRE_LOGIN, v2::PLAYER_PRE_LOGIN),
    (CHUNKS_SAVED, v2::CHUNKS_SAVED),
];
