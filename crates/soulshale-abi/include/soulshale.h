/* The Soulshale plugin ABI 2.1, generated from soulshale-abi. Do not edit. */
/* SPDX-License-Identifier: Apache-2.0 */
#ifndef SOULSHALE_H
#define SOULSHALE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SsContext SsContext;
typedef struct SsStr SsStr;
typedef struct SsBytes SsBytes;
typedef struct SsStrBuf SsStrBuf;
typedef struct SsUuid SsUuid;
typedef struct SsBlockPos SsBlockPos;
typedef struct SsVec3 SsVec3;
typedef struct SsBlockBox SsBlockBox;
typedef struct SsAabb SsAabb;
typedef struct SsEventHeader SsEventHeader;
typedef struct SsByteSink SsByteSink;
typedef struct SsWorldHandle SsWorldHandle;
typedef struct SsText SsText;
typedef struct SsLocation SsLocation;
typedef struct SsValue SsValue;
typedef struct SsOwner SsOwner;
typedef struct SsDataValue SsDataValue;
typedef struct SsTextOut SsTextOut;
typedef struct SsItemsOut SsItemsOut;
typedef struct SsPluginInfo SsPluginInfo;
typedef struct SsHostRoot SsHostRoot;
typedef struct SsPluginEntry SsPluginEntry;
typedef struct SsServiceInfo SsServiceInfo;
typedef struct SsRegistryModifierSpec SsRegistryModifierSpec;
typedef struct SsEntityTypeInfo SsEntityTypeInfo;
typedef struct SsAttributeInfo SsAttributeInfo;
typedef struct SsBlockTypeInfo SsBlockTypeInfo;
typedef struct SsItemTypeInfo SsItemTypeInfo;
typedef struct SsBlockStateInfo SsBlockStateInfo;
typedef struct SsSubscribeSpec SsSubscribeSpec;
typedef struct SsCustomEvent SsCustomEvent;
typedef struct SsPlayerJoinEvent SsPlayerJoinEvent;
typedef struct SsLoginEvent SsLoginEvent;
typedef struct SsPlayerTextEvent SsPlayerTextEvent;
typedef struct SsPlayerMove SsPlayerMove;
typedef struct SsPlayersMovedEvent SsPlayersMovedEvent;
typedef struct SsPlayerMoveEvent SsPlayerMoveEvent;
typedef struct SsPlayerTeleportEvent SsPlayerTeleportEvent;
typedef struct SsInteractEvent SsInteractEvent;
typedef struct SsInteractEntityEvent SsInteractEntityEvent;
typedef struct SsPlayerItemEvent SsPlayerItemEvent;
typedef struct SsPlayerToggleEvent SsPlayerToggleEvent;
typedef struct SsItemHeldEvent SsItemHeldEvent;
typedef struct SsKickEvent SsKickEvent;
typedef struct SsStatisticEvent SsStatisticEvent;
typedef struct SsResourcePackEvent SsResourcePackEvent;
typedef struct SsSwapHandsEvent SsSwapHandsEvent;
typedef struct SsExpChangeEvent SsExpChangeEvent;
typedef struct SsLaunchProjectileEvent SsLaunchProjectileEvent;
typedef struct SsFishEvent SsFishEvent;
typedef struct SsPlayerBlockEvent SsPlayerBlockEvent;
typedef struct SsPlayerDeathEvent SsPlayerDeathEvent;
typedef struct SsPlayerWorldEvent SsPlayerWorldEvent;
typedef struct SsGameModeEvent SsGameModeEvent;
typedef struct SsAdvancementEvent SsAdvancementEvent;
typedef struct SsPluginMessageEvent SsPluginMessageEvent;
typedef struct SsCustomClickEvent SsCustomClickEvent;
typedef struct SsFoodLevelEvent SsFoodLevelEvent;
typedef struct SsBucketEvent SsBucketEvent;
typedef struct SsLocaleChangeEvent SsLocaleChangeEvent;
typedef struct SsPickupArrowEvent SsPickupArrowEvent;
typedef struct SsEggThrowEvent SsEggThrowEvent;
typedef struct SsRecipeBookClickEvent SsRecipeBookClickEvent;
typedef struct SsAdvancementCriterionEvent SsAdvancementCriterionEvent;
typedef struct SsEntityDamageEvent SsEntityDamageEvent;
typedef struct SsEntityDeathEvent SsEntityDeathEvent;
typedef struct SsEntitySpawnEvent SsEntitySpawnEvent;
typedef struct SsEntityDropsEvent SsEntityDropsEvent;
typedef struct SsEntityTargetEvent SsEntityTargetEvent;
typedef struct SsExplodeEvent SsExplodeEvent;
typedef struct SsPickupEvent SsPickupEvent;
typedef struct SsTameEvent SsTameEvent;
typedef struct SsBreedEvent SsBreedEvent;
typedef struct SsPortalEvent SsPortalEvent;
typedef struct SsTransformEvent SsTransformEvent;
typedef struct SsEntityEvent SsEntityEvent;
typedef struct SsSheepDyeEvent SsSheepDyeEvent;
typedef struct SsEntityDropItemEvent SsEntityDropItemEvent;
typedef struct SsAttributeChangeEvent SsAttributeChangeEvent;
typedef struct SsProjectileLaunchEvent SsProjectileLaunchEvent;
typedef struct SsProjectileHitEvent SsProjectileHitEvent;
typedef struct SsVehicleEvent SsVehicleEvent;
typedef struct SsRegainHealthEvent SsRegainHealthEvent;
typedef struct SsCombustEvent SsCombustEvent;
typedef struct SsShootBowEvent SsShootBowEvent;
typedef struct SsChangeBlockEvent SsChangeBlockEvent;
typedef struct SsPotionSplashEvent SsPotionSplashEvent;
typedef struct SsEquipmentChange SsEquipmentChange;
typedef struct SsEquipmentChangeEvent SsEquipmentChangeEvent;
typedef struct SsExhaustionEvent SsExhaustionEvent;
typedef struct SsItemDamageEvent SsItemDamageEvent;
typedef struct SsEntityItemEvent SsEntityItemEvent;
typedef struct SsItemMendEvent SsItemMendEvent;
typedef struct SsLevelChangeEvent SsLevelChangeEvent;
typedef struct SsEntityToggleEvent SsEntityToggleEvent;
typedef struct SsMergeEvent SsMergeEvent;
typedef struct SsPreSpawnEvent SsPreSpawnEvent;
typedef struct SsPotionEffectEvent SsPotionEffectEvent;
typedef struct SsActionEvent SsActionEvent;
typedef struct SsBlockDropEvent SsBlockDropEvent;
typedef struct SsBlockChangeEvent SsBlockChangeEvent;
typedef struct SsFluidFlowEvent SsFluidFlowEvent;
typedef struct SsIgniteEvent SsIgniteEvent;
typedef struct SsStructureGrowEvent SsStructureGrowEvent;
typedef struct SsPistonEvent SsPistonEvent;
typedef struct SsSignChangeEvent SsSignChangeEvent;
typedef struct SsDispenseEvent SsDispenseEvent;
typedef struct SsRedstoneEvent SsRedstoneEvent;
typedef struct SsNotePlayEvent SsNotePlayEvent;
typedef struct SsBellRingEvent SsBellRingEvent;
typedef struct SsBellResonateEvent SsBellResonateEvent;
typedef struct SsTntPrimeEvent SsTntPrimeEvent;
typedef struct SsSpongeAbsorbEvent SsSpongeAbsorbEvent;
typedef struct SsCauldronEvent SsCauldronEvent;
typedef struct SsPhysicsEvent SsPhysicsEvent;
typedef struct SsBlockDamageEvent SsBlockDamageEvent;
typedef struct SsCanBuildEvent SsCanBuildEvent;
typedef struct SsDispenseEntityEvent SsDispenseEntityEvent;
typedef struct SsLootEvent SsLootEvent;
typedef struct SsGameSignalEvent SsGameSignalEvent;
typedef struct SsEntityBlockFormEvent SsEntityBlockFormEvent;
typedef struct SsSculkBloomEvent SsSculkBloomEvent;
typedef struct SsBlockItemEvent SsBlockItemEvent;
typedef struct SsPlayerBlockChangeEvent SsPlayerBlockChangeEvent;
typedef struct SsBeaconApplyEvent SsBeaconApplyEvent;
typedef struct SsBlockBreakBlockEvent SsBlockBreakBlockEvent;
typedef struct SsBreakProgressEvent SsBreakProgressEvent;
typedef struct SsPreDispenseEvent SsPreDispenseEvent;
typedef struct SsShearBlockEvent SsShearBlockEvent;
typedef struct SsTargetHitEvent SsTargetHitEvent;
typedef struct SsBlockDestroyEvent SsBlockDestroyEvent;
typedef struct SsCompostEvent SsCompostEvent;
typedef struct SsBlockGameEvent SsBlockGameEvent;
typedef struct SsMenuEvent SsMenuEvent;
typedef struct SsClickEvent SsClickEvent;
typedef struct SsDragEvent SsDragEvent;
typedef struct SsCraftPrepareEvent SsCraftPrepareEvent;
typedef struct SsCraftEvent SsCraftEvent;
typedef struct SsAnvilPrepareEvent SsAnvilPrepareEvent;
typedef struct SsSmeltEvent SsSmeltEvent;
typedef struct SsFuelBurnEvent SsFuelBurnEvent;
typedef struct SsFurnaceExtractEvent SsFurnaceExtractEvent;
typedef struct SsItemMoveEvent SsItemMoveEvent;
typedef struct SsEnchantEvent SsEnchantEvent;
typedef struct SsBrewEvent SsBrewEvent;
typedef struct SsResultPrepareEvent SsResultPrepareEvent;
typedef struct SsEnchantOffer SsEnchantOffer;
typedef struct SsEnchantPrepareEvent SsEnchantPrepareEvent;
typedef struct SsCookStartEvent SsCookStartEvent;
typedef struct SsBrewFuelEvent SsBrewFuelEvent;
typedef struct SsContainerPickupEvent SsContainerPickupEvent;
typedef struct SsHopperSearchEvent SsHopperSearchEvent;
typedef struct SsCrafterCraftEvent SsCrafterCraftEvent;
typedef struct SsCreativeSlotEvent SsCreativeSlotEvent;
typedef struct SsTradeSelectEvent SsTradeSelectEvent;
typedef struct SsPlayerTradeEvent SsPlayerTradeEvent;
typedef struct SsTradeEvent SsTradeEvent;
typedef struct SsSlotChangeEvent SsSlotChangeEvent;
typedef struct SsRecipeDiscoverEvent SsRecipeDiscoverEvent;
typedef struct SsMenuSelectEvent SsMenuSelectEvent;
typedef struct SsBeaconEffectEvent SsBeaconEffectEvent;
typedef struct SsBundleSelectEvent SsBundleSelectEvent;
typedef struct SsAnvilDamageEvent SsAnvilDamageEvent;
typedef struct SsLecternEvent SsLecternEvent;
typedef struct SsVehicleDamageEvent SsVehicleDamageEvent;
typedef struct SsVehicleMoveEvent SsVehicleMoveEvent;
typedef struct SsVehicleBlockEvent SsVehicleBlockEvent;
typedef struct SsVehicleCollisionEvent SsVehicleCollisionEvent;
typedef struct SsChunkEvent SsChunkEvent;
typedef struct SsChunksSavedEvent SsChunksSavedEvent;
typedef struct SsWorldEvent SsWorldEvent;
typedef struct SsWeatherChangeEvent SsWeatherChangeEvent;
typedef struct SsTimeSkipEvent SsTimeSkipEvent;
typedef struct SsPortalCreateEvent SsPortalCreateEvent;
typedef struct SsWorldLoadEvent SsWorldLoadEvent;
typedef struct SsOverloadEvent SsOverloadEvent;
typedef struct SsSpawnChangeEvent SsSpawnChangeEvent;
typedef struct SsDifficultyEvent SsDifficultyEvent;
typedef struct SsGameRuleEvent SsGameRuleEvent;
typedef struct SsBorderEvent SsBorderEvent;
typedef struct SsLightningEvent SsLightningEvent;
typedef struct SsRaidEvent SsRaidEvent;
typedef struct SsFormResponseEvent SsFormResponseEvent;
typedef struct SsVoiceEvent SsVoiceEvent;
typedef struct SsClientOptionsEvent SsClientOptionsEvent;
typedef struct SsClientLoadedEvent SsClientLoadedEvent;
typedef struct SsInputEvent SsInputEvent;
typedef struct SsArmSwingEvent SsArmSwingEvent;
typedef struct SsUnknownEntityEvent SsUnknownEntityEvent;
typedef struct SsRecipeBookSettingsEvent SsRecipeBookSettingsEvent;
typedef struct SsConnectionCloseEvent SsConnectionCloseEvent;
typedef struct SsSpawnLocationEvent SsSpawnLocationEvent;
typedef struct SsServerCommandEvent SsServerCommandEvent;
typedef struct SsUnknownCommandEvent SsUnknownCommandEvent;
typedef struct SsMaintenanceEvent SsMaintenanceEvent;
typedef struct SsRestartEvent SsRestartEvent;
typedef struct SsBackupEvent SsBackupEvent;
typedef struct SsPregenEvent SsPregenEvent;
typedef struct SsVanishEvent SsVanishEvent;
typedef struct SsCommandNode SsCommandNode;
typedef struct SsCommandSpec SsCommandSpec;
typedef struct SsSender SsSender;
typedef struct SsCommandArg SsCommandArg;
typedef struct SsCommandInvocation SsCommandInvocation;
typedef struct SsCommandResult SsCommandResult;
typedef struct SsServerCommand SsServerCommand;
typedef struct SsSuggestRequest SsSuggestRequest;
typedef struct SsTitleSpec SsTitleSpec;
typedef struct SsSoundSpec SsSoundSpec;
typedef struct SsParticleSpec SsParticleSpec;
typedef struct SsPlayerInfo SsPlayerInfo;
typedef struct SsClientInfo SsClientInfo;
typedef struct SsPlayerState SsPlayerState;
typedef struct SsBlockChange SsBlockChange;
typedef struct SsSignSpec SsSignSpec;
typedef struct SsEquipmentItem SsEquipmentItem;
typedef struct SsResourcePackSpec SsResourcePackSpec;
typedef struct SsPlayTimes SsPlayTimes;
typedef struct SsPlayerPosition SsPlayerPosition;
typedef struct SsTeamInfo SsTeamInfo;
typedef struct SsObjectiveInfo SsObjectiveInfo;
typedef struct SsScoreInfo SsScoreInfo;
typedef struct SsBossBarState SsBossBarState;
typedef struct SsBossBarInfo SsBossBarInfo;
typedef struct SsEntityBarState SsEntityBarState;
typedef struct SsEntityBarInfo SsEntityBarInfo;
typedef struct SsServerStats SsServerStats;
typedef struct SsAccessEntry SsAccessEntry;
typedef struct SsDamageSpec SsDamageSpec;
typedef struct SsSpawnSpec SsSpawnSpec;
typedef struct SsEntityInfo SsEntityInfo;
typedef struct SsAttributeValue SsAttributeValue;
typedef struct SsAttributeModifier SsAttributeModifier;
typedef struct SsEffectSpec SsEffectSpec;
typedef struct SsActionSpec SsActionSpec;
typedef struct SsGoalMob SsGoalMob;
typedef struct SsGoalAction SsGoalAction;
typedef struct SsGoalSpec SsGoalSpec;
typedef struct SsNpcSpec SsNpcSpec;
typedef struct SsContextGoalSpec SsContextGoalSpec;
typedef struct SsGoalInfo SsGoalInfo;
typedef struct SsPathPoint SsPathPoint;
typedef struct SsWorldCreate SsWorldCreate;
typedef struct SsWorldInfo SsWorldInfo;
typedef struct SsWeatherInfo SsWeatherInfo;
typedef struct SsBorderInfo SsBorderInfo;
typedef struct SsExplosionSpec SsExplosionSpec;
typedef struct SsRaySpec SsRaySpec;
typedef struct SsRayHit SsRayHit;
typedef struct SsFeatureSpec SsFeatureSpec;
typedef struct SsFeatureBlock SsFeatureBlock;
typedef struct SsStructureHit SsStructureHit;
typedef struct SsDragonFightInfo SsDragonFightInfo;
typedef struct SsMoveQuery SsMoveQuery;
typedef struct SsMoveResult SsMoveResult;
typedef struct SsBiomeSearch SsBiomeSearch;
typedef struct SsBiomeHit SsBiomeHit;
typedef struct SsPoiHit SsPoiHit;
typedef struct SsClockInfo SsClockInfo;
typedef struct SsLight SsLight;
typedef struct SsBlockActionSpec SsBlockActionSpec;
typedef struct SsBellState SsBellState;
typedef struct SsChunkSection SsChunkSection;
typedef struct SsChunkData SsChunkData;
typedef struct SsChunkRequestSpec SsChunkRequestSpec;
typedef struct SsStructureRef SsStructureRef;
typedef struct SsSlotItem SsSlotItem;
typedef struct SsMenuSpec SsMenuSpec;
typedef struct SsMerchantMenuInfo SsMerchantMenuInfo;
typedef struct SsAnvilState SsAnvilState;
typedef struct SsRecipeChoice SsRecipeChoice;
typedef struct SsRecipeIngredient SsRecipeIngredient;
typedef struct SsPatternKey SsPatternKey;
typedef struct SsRecipe SsRecipe;
typedef struct SsAdvancementDisplay SsAdvancementDisplay;
typedef struct SsAdvancementRequirement SsAdvancementRequirement;
typedef struct SsAdvancementInfo SsAdvancementInfo;
typedef struct SsCriterionProgress SsCriterionProgress;
typedef struct SsTaskSpec SsTaskSpec;
typedef struct SsPacketSpec SsPacketSpec;
typedef struct SsPacketOut SsPacketOut;
typedef struct SsPacketEvent SsPacketEvent;
typedef struct SsTransactionSpec SsTransactionSpec;
typedef struct SsTransactionEvent SsTransactionEvent;
typedef struct SsGenWorld SsGenWorld;
typedef struct SsGenStepMask SsGenStepMask;
typedef struct SsGenChunk SsGenChunk;
typedef struct SsGeneratorSpec SsGeneratorSpec;
typedef struct SsPopulatorSpec SsPopulatorSpec;
typedef struct SsHostedPlugin SsHostedPlugin;
typedef struct SsBedrockPlayer SsBedrockPlayer;
typedef struct SsLootParams SsLootParams;
typedef struct SsRaidInfo SsRaidInfo;
typedef struct SsMapInfo SsMapInfo;
typedef struct SsLifecycle SsLifecycle;
typedef struct SsData SsData;
typedef struct SsEvents SsEvents;
typedef struct SsCommands SsCommands;
typedef struct SsPlayers SsPlayers;
typedef struct SsScoreboard SsScoreboard;
typedef struct SsBossBars SsBossBars;
typedef struct SsServer SsServer;
typedef struct SsEntities SsEntities;
typedef struct SsAi SsAi;
typedef struct SsWorlds SsWorlds;
typedef struct SsBlocks SsBlocks;
typedef struct SsChunks SsChunks;
typedef struct SsItems SsItems;
typedef struct SsInventories SsInventories;
typedef struct SsRecipes SsRecipes;
typedef struct SsAdvancements SsAdvancements;
typedef struct SsScheduler SsScheduler;
typedef struct SsNetwork SsNetwork;
typedef struct SsSlots SsSlots;
typedef struct SsHosting SsHosting;
typedef struct SsBedrock SsBedrock;
typedef struct SsLoot SsLoot;
typedef struct SsRaids SsRaids;
typedef struct SsMaps SsMaps;

typedef int32_t SsStatus;
typedef uint32_t SsPluginId;

/**
 * A borrowed UTF-8 string, valid for the call.
 */
struct SsStr {
    /**
     * First byte (may dangle when `len` is 0).
     */
    const uint8_t *ptr;
    /**
     * Length in bytes.
     */
    size_t len;
};

/**
 * Borrowed bytes, valid for the call.
 */
struct SsBytes {
    /**
     * First byte (may dangle when `len` is 0).
     */
    const uint8_t *ptr;
    /**
     * Length in bytes.
     */
    size_t len;
};

/**
 * A caller-owned output buffer for a string. The callee writes up to `cap` bytes and
 * sets `len` to the full length; when `len > cap` the caller retries with more room.
 */
struct SsStrBuf {
    /**
     * The buffer.
     */
    uint8_t *ptr;
    /**
     * Its capacity in bytes.
     */
    size_t cap;
    /**
     * Set by the callee: the full length of the string.
     */
    size_t len;
};

/**
 * A UUID as two big-endian halves (`hi` holds the first 8 bytes). Players and entities
 * are identified by it; a UUID that is no longer present fails with
 * `status::NOT_FOUND`.
 */
struct SsUuid {
    /**
     * Most significant bits.
     */
    uint64_t hi;
    /**
     * Least significant bits.
     */
    uint64_t lo;
};

/**
 * A block position.
 */
struct SsBlockPos {
    /**
     * X.
     */
    int32_t x;
    /**
     * Y.
     */
    int32_t y;
    /**
     * Z.
     */
    int32_t z;
};

/**
 * A position.
 */
struct SsVec3 {
    /**
     * X.
     */
    double x;
    /**
     * Y.
     */
    double y;
    /**
     * Z.
     */
    double z;
};

/**
 * A box of block positions, both corners inclusive (`min` ≤ `max` on every axis).
 * Block arrays over a box are indexed `((y - min.y) * size_z + (z - min.z)) * size_x +
 * (x - min.x)` (as `GenChunk`). Since ABI 1.2.
 */
struct SsBlockBox {
    /**
     * The lowest corner.
     */
    SsBlockPos min;
    /**
     * The highest corner.
     */
    SsBlockPos max;
};

/**
 * An axis-aligned box in world coordinates. Since ABI 1.28.
 */
struct SsAabb {
    /**
     * The lowest corner.
     */
    SsVec3 min;
    /**
     * The highest corner.
     */
    SsVec3 max;
};

/**
 * The start of every event record.
 */
struct SsEventHeader {
    /**
     * Size of the whole event record in bytes.
     */
    uint32_t size;
    /**
     * One of `event`.
     */
    uint32_t kind;
    /**
     * Non-zero when cancelled. Handlers of cancellable events may set or clear it.
     */
    uint32_t cancelled;
};

/**
 * Receives bytes (copied by the receiver before it returns).
 */
typedef void (*SsByteSinkFn)(void *state, SsBytes data);

/**
 * A receiver of bytes.
 */
struct SsByteSink {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Passed to `write`.
     */
    void *state;
    /**
     * Receives a chunk of bytes; may be called several times.
     */
    SsByteSinkFn write;
};

/**
 * A boolean: 0 or 1.
 */
typedef uint32_t SsBool;

/**
 * A run-scoped number for a name of a registry entry (block, item, entity type, effect,
 * attribute, damage type, biome, ...): the same name gives the same key in every
 * plugin until the server stops. 0 is no key (`key::NONE`).
 */
typedef uint32_t SsKey;

/**
 * A run-scoped numeric block state id (`block_state::NONE` for none).
 */
typedef uint32_t SsBlockState;

/**
 * An item stack owned by the host (`item_stack::EMPTY` is the empty stack). Handles
 * a plugin creates or gets as results are its own until it releases them
 * (`items.release`); handles in event records are borrowed for the call.
 */
typedef uint64_t SsItemStack;

/** An array the caller passes. */
typedef struct SsItems_AdvancementRequirement { const SsAdvancementRequirement *ptr; size_t len; } SsItems_AdvancementRequirement;

/** An array the caller passes. */
typedef struct SsItems_BlockChange { const SsBlockChange *ptr; size_t len; } SsItems_BlockChange;

/** An array the caller passes. */
typedef struct SsItems_BlockPos { const SsBlockPos *ptr; size_t len; } SsItems_BlockPos;

/** An array the caller passes. */
typedef struct SsItems_BlockState { const SsBlockState *ptr; size_t len; } SsItems_BlockState;

/** An array the caller passes. */
typedef struct SsItems_CommandArg { const SsCommandArg *ptr; size_t len; } SsItems_CommandArg;

/** An array the caller passes. */
typedef struct SsItems_CommandNode { const SsCommandNode *ptr; size_t len; } SsItems_CommandNode;

/** An array the caller passes. */
typedef struct SsItems_EquipmentChange { const SsEquipmentChange *ptr; size_t len; } SsItems_EquipmentChange;

/** An array the caller passes. */
typedef struct SsItems_EquipmentItem { const SsEquipmentItem *ptr; size_t len; } SsItems_EquipmentItem;

/** An array the caller passes. */
typedef struct SsItems_GenChunk { const SsGenChunk *ptr; size_t len; } SsItems_GenChunk;

/** An array the caller passes. */
typedef struct SsItems_HostedPlugin { const SsHostedPlugin *ptr; size_t len; } SsItems_HostedPlugin;

/** An array the caller passes. */
typedef struct SsItems_ItemStack { const SsItemStack *ptr; size_t len; } SsItems_ItemStack;

/** An array the caller passes. */
typedef struct SsItems_PatternKey { const SsPatternKey *ptr; size_t len; } SsItems_PatternKey;

/** An array the caller passes. */
typedef struct SsItems_PlayerMove { const SsPlayerMove *ptr; size_t len; } SsItems_PlayerMove;

/** An array the caller passes. */
typedef struct SsItems_RecipeChoice { const SsRecipeChoice *ptr; size_t len; } SsItems_RecipeChoice;

/** An array the caller passes. */
typedef struct SsItems_RecipeIngredient { const SsRecipeIngredient *ptr; size_t len; } SsItems_RecipeIngredient;

/** An array the caller passes. */
typedef struct SsItems_SlotItem { const SsSlotItem *ptr; size_t len; } SsItems_SlotItem;

/** An array the caller passes. */
typedef struct SsItems_Str { const SsStr *ptr; size_t len; } SsItems_Str;

/** An array the caller passes. */
typedef struct SsItems_Text { const SsText *ptr; size_t len; } SsItems_Text;

/** An array the caller passes. */
typedef struct SsItems_Uuid { const SsUuid *ptr; size_t len; } SsItems_Uuid;

/** An array the caller passes. */
typedef struct SsItems_i32 { const int32_t *ptr; size_t len; } SsItems_i32;

/** An array the caller passes. */
typedef struct SsItems_i64 { const int64_t *ptr; size_t len; } SsItems_i64;

/** An array the caller passes. */
typedef struct SsItems_u32 { const uint32_t *ptr; size_t len; } SsItems_u32;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_BlockState { SsBlockState *ptr; size_t len; } SsItemsMut_BlockState;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_Bool { SsBool *ptr; size_t len; } SsItemsMut_Bool;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_ChunkSection { SsChunkSection *ptr; size_t len; } SsItemsMut_ChunkSection;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_EnchantOffer { SsEnchantOffer *ptr; size_t len; } SsItemsMut_EnchantOffer;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_f64 { double *ptr; size_t len; } SsItemsMut_f64;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_u16 { uint16_t *ptr; size_t len; } SsItemsMut_u16;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_u32 { uint32_t *ptr; size_t len; } SsItemsMut_u32;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_u64 { uint64_t *ptr; size_t len; } SsItemsMut_u64;

/** A caller-owned array the callee fills. */
typedef struct SsItemsMut_u8 { uint8_t *ptr; size_t len; } SsItemsMut_u8;

/** Receives a list one element after another. */
typedef struct SsListSink_Aabb { uint32_t size; void *state; void (*push)(void *state, const SsAabb *item); } SsListSink_Aabb;

/** Receives a list one element after another. */
typedef struct SsListSink_AdvancementInfo { uint32_t size; void *state; void (*push)(void *state, const SsAdvancementInfo *item); } SsListSink_AdvancementInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_AttributeModifier { uint32_t size; void *state; void (*push)(void *state, const SsAttributeModifier *item); } SsListSink_AttributeModifier;

/** Receives a list one element after another. */
typedef struct SsListSink_BedrockPlayer { uint32_t size; void *state; void (*push)(void *state, const SsBedrockPlayer *item); } SsListSink_BedrockPlayer;

/** Receives a list one element after another. */
typedef struct SsListSink_BossBarInfo { uint32_t size; void *state; void (*push)(void *state, const SsBossBarInfo *item); } SsListSink_BossBarInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_ClientInfo { uint32_t size; void *state; void (*push)(void *state, const SsClientInfo *item); } SsListSink_ClientInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_CriterionProgress { uint32_t size; void *state; void (*push)(void *state, const SsCriterionProgress *item); } SsListSink_CriterionProgress;

/** Receives a list one element after another. */
typedef struct SsListSink_DataValue { uint32_t size; void *state; void (*push)(void *state, const SsDataValue *item); } SsListSink_DataValue;

/** Receives a list one element after another. */
typedef struct SsListSink_EntityBarInfo { uint32_t size; void *state; void (*push)(void *state, const SsEntityBarInfo *item); } SsListSink_EntityBarInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_EntityInfo { uint32_t size; void *state; void (*push)(void *state, const SsEntityInfo *item); } SsListSink_EntityInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_FeatureBlock { uint32_t size; void *state; void (*push)(void *state, const SsFeatureBlock *item); } SsListSink_FeatureBlock;

/** Receives a list one element after another. */
typedef struct SsListSink_GoalInfo { uint32_t size; void *state; void (*push)(void *state, const SsGoalInfo *item); } SsListSink_GoalInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_ItemStack { uint32_t size; void *state; void (*push)(void *state, const SsItemStack *item); } SsListSink_ItemStack;

/** Receives a list one element after another. */
typedef struct SsListSink_ObjectiveInfo { uint32_t size; void *state; void (*push)(void *state, const SsObjectiveInfo *item); } SsListSink_ObjectiveInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_PathPoint { uint32_t size; void *state; void (*push)(void *state, const SsPathPoint *item); } SsListSink_PathPoint;

/** Receives a list one element after another. */
typedef struct SsListSink_PlayerPosition { uint32_t size; void *state; void (*push)(void *state, const SsPlayerPosition *item); } SsListSink_PlayerPosition;

/** Receives a list one element after another. */
typedef struct SsListSink_PluginEntry { uint32_t size; void *state; void (*push)(void *state, const SsPluginEntry *item); } SsListSink_PluginEntry;

/** Receives a list one element after another. */
typedef struct SsListSink_PoiHit { uint32_t size; void *state; void (*push)(void *state, const SsPoiHit *item); } SsListSink_PoiHit;

/** Receives a list one element after another. */
typedef struct SsListSink_RaidInfo { uint32_t size; void *state; void (*push)(void *state, const SsRaidInfo *item); } SsListSink_RaidInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_Recipe { uint32_t size; void *state; void (*push)(void *state, const SsRecipe *item); } SsListSink_Recipe;

/** Receives a list one element after another. */
typedef struct SsListSink_ScoreInfo { uint32_t size; void *state; void (*push)(void *state, const SsScoreInfo *item); } SsListSink_ScoreInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_ServerCommand { uint32_t size; void *state; void (*push)(void *state, const SsServerCommand *item); } SsListSink_ServerCommand;

/** Receives a list one element after another. */
typedef struct SsListSink_Str { uint32_t size; void *state; void (*push)(void *state, const SsStr *item); } SsListSink_Str;

/** Receives a list one element after another. */
typedef struct SsListSink_StructureRef { uint32_t size; void *state; void (*push)(void *state, const SsStructureRef *item); } SsListSink_StructureRef;

/** Receives a list one element after another. */
typedef struct SsListSink_TeamInfo { uint32_t size; void *state; void (*push)(void *state, const SsTeamInfo *item); } SsListSink_TeamInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_Uuid { uint32_t size; void *state; void (*push)(void *state, const SsUuid *item); } SsListSink_Uuid;

/** Receives a list one element after another. */
typedef struct SsListSink_WorldHandle { uint32_t size; void *state; void (*push)(void *state, const SsWorldHandle *item); } SsListSink_WorldHandle;

/** Receives a list one element after another. */
typedef struct SsListSink_WorldInfo { uint32_t size; void *state; void (*push)(void *state, const SsWorldInfo *item); } SsListSink_WorldInfo;

/** Receives a list one element after another. */
typedef struct SsListSink_i64 { uint32_t size; void *state; void (*push)(void *state, const int64_t *item); } SsListSink_i64;

/**
 * The plugin's entry point, exported as `soulshale_plugin_abi`.
 */
typedef const SsPluginInfo * (*SsEntryFn)(void);

/**
 * `PluginInfo::load`: fetch interfaces, register commands, events and providers.
 */
typedef SsStatus (*SsLoadFn)(const SsHostRoot *root, SsPluginId plugin);

/**
 * `PluginInfo::enable` and `PluginInfo::disable`.
 */
typedef SsStatus (*SsLifecycleFn)(SsContext *ctx);

/**
 * `PluginInfo::save_state`: writes the state to keep over a development reload.
 */
typedef SsStatus (*SsSaveStateFn)(const SsByteSink *sink);

/**
 * `PluginInfo::restore_state`: takes over the state written by the previous build.
 */
typedef SsStatus (*SsRestoreStateFn)(SsBytes state);

/**
 * Frees user data once the host no longer needs it.
 */
typedef void (*SsDropFn)(void *user);

/**
 * Replaces a text (copied by the receiver before it returns; `format` from
 * `text_format`).
 */
typedef void (*SsTextSetFn)(void *state, SsStr text, uint32_t format);

/**
 * Replaces a list of item stacks (the host copies the stacks before it returns).
 */
typedef void (*SsItemsSetFn)(void *state, SsItems_ItemStack items);

/**
 * Since 2.7. Changes an entry of a data-driven registry while the server loads its data
 * packs (`modify_registry`): `json` is the entry as merged from every pack; a handler
 * writes its replacement to `out` (an empty text: unchanged). An error status keeps
 * the entry.
 */
typedef SsStatus (*SsRegistryEntryFn)(void *user, SsStr registry, SsStr entry, SsStr json, const SsTextOut *out);

/**
 * An event handler; `event` points to the record of the event's kind.
 */
typedef SsStatus (*SsEventFn)(void *user, SsContext *ctx, SsEventHeader *event);

/**
 * Runs a command; `result` receives the command's result value.
 */
typedef SsStatus (*SsCommandFn)(void *user, SsContext *ctx, const SsCommandInvocation *invocation, int32_t *result);

/**
 * Answers a custom suggestion provider of a command argument.
 */
typedef SsStatus (*SsSuggestFn)(void *user, SsContext *ctx, const SsSuggestRequest *request, const SsListSink_Str *sink);

/**
 * Asks a plugin goal whether it should run (non-zero: yes).
 */
typedef SsBool (*SsGoalCheckFn)(void *user, const SsGoalMob *mob);

/**
 * Starts or stops a plugin goal.
 */
typedef void (*SsGoalFn)(void *user, const SsGoalMob *mob);

/**
 * Ticks a plugin goal: it writes what the mob does to `action`.
 */
typedef void (*SsGoalTickFn)(void *user, const SsGoalMob *mob, SsGoalAction *action);

/**
 * Since 2.1. `GoalCheckFn` of a goal with a context (`ContextGoalSpec`).
 */
typedef SsBool (*SsContextGoalCheckFn)(void *user, SsContext *ctx, const SsGoalMob *mob);

/**
 * Since 2.1. `GoalFn` of a goal with a context.
 */
typedef void (*SsContextGoalFn)(void *user, SsContext *ctx, const SsGoalMob *mob);

/**
 * Since 2.1. `GoalTickFn` of a goal with a context.
 */
typedef void (*SsContextGoalTickFn)(void *user, SsContext *ctx, const SsGoalMob *mob, SsGoalAction *action);

/**
 * A scheduled task.
 */
typedef SsStatus (*SsTaskFn)(void *user, SsContext *ctx);

/**
 * A packet listener; the event is valid for the call.
 */
typedef SsStatus (*SsPacketFn)(void *user, SsContext *ctx, SsPacketEvent *event);

/**
 * Replaces a packet's body (copied by the host before it returns);
 * `status::INVALID_ARGUMENT` for an empty or oversized body.
 */
typedef SsStatus (*SsPacketSetFn)(void *state, SsBytes body);

/**
 * Puts a packet body before or after the packet a listener sees (`packet_place`).
 */
typedef SsStatus (*SsPacketInsertFn)(void *state, uint32_t place, SsBytes body);

/**
 * Puts a transaction before or after the packet a listener sees (`packet_place`) and
 * writes its id.
 */
typedef SsStatus (*SsPacketTransactionFn)(void *state, uint32_t place, int32_t *id);

/**
 * A transaction handler: a client answered a transaction of the plugin.
 */
typedef SsStatus (*SsTransactionFn)(void *user, SsContext *ctx, const SsTransactionEvent *event);

/**
 * Creates the generator of one world; a null instance keeps the built-in generator (a
 * named generator: the world does not start).
 */
typedef SsStatus (*SsGeneratorCreateFn)(void *user, const SsGenWorld *world, void **instance);

/**
 * Destroys a generator instance.
 */
typedef void (*SsGeneratorDestroyFn)(void *instance);

/**
 * Writes the steps of a generator instance to `out`.
 */
typedef SsStatus (*SsGeneratorStepsFn)(void *instance, SsGenStepMask *out);

/**
 * Runs the plugin's part of one generation step (`step`, one of `gen_step`) on a
 * batch of chunks.
 */
typedef SsStatus (*SsGeneratorStepFn)(void *instance, uint32_t step, SsItems_GenChunk chunks);

/**
 * Populates a batch of generated chunks: their blocks are filled in, changes are kept.
 */
typedef SsStatus (*SsPopulateFn)(void *user, const SsGenWorld *world, SsItems_GenChunk chunks);

/**
 * A permission provider: writes one of `commands::permission` to `out`.
 */
typedef SsStatus (*SsPermissionFn)(void *user, SsUuid player, SsStr node, uint32_t *out);

/**
 * A world: its index and the generation of that index. A handle of a world that was
 * unloaded is refused with `status::NOT_FOUND`, also when the index is used again.
 */
struct SsWorldHandle {
    /**
     * The index.
     */
    uint32_t index;
    /**
     * The generation.
     */
    uint32_t generation;
};

/**
 * A text and its format.
 */
struct SsText {
    /**
     * The text.
     */
    SsStr text;
    /**
     * One of `text_format`.
     */
    uint32_t format;
};

/**
 * A place in a world.
 */
struct SsLocation {
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The position.
     */
    SsVec3 pos;
    /**
     * Yaw in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
};

/**
 * A tagged value of a property.
 */
struct SsValue {
    /**
     * One of `value_tag`.
     */
    uint32_t tag;
    /**
     * Booleans and integers.
     */
    int64_t i;
    /**
     * Floats.
     */
    double f;
    /**
     * Vectors.
     */
    SsVec3 v;
    /**
     * UUIDs.
     */
    SsUuid uuid;
    /**
     * Keys.
     */
    SsKey key;
    /**
     * Texts (borrowed for the call).
     */
    SsStr text;
};

/**
 * Where a task runs or who may touch something.
 */
struct SsOwner {
    /**
     * One of `owner`.
     */
    uint32_t kind;
    /**
     * The world (`WORLD`, `REGION`).
     */
    SsWorldHandle world;
    /**
     * The position (`REGION`).
     */
    SsBlockPos pos;
    /**
     * The entity (`ENTITY`).
     */
    SsUuid entity;
};

/**
 * A persistent data value: its type and its bytes.
 */
struct SsDataValue {
    /**
     * One of `data_type`.
     */
    uint32_t kind;
    /**
     * The value.
     */
    SsBytes bytes;
};

/**
 * Where a handler writes a replacement text.
 */
struct SsTextOut {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Passed to `set`.
     */
    void *state;
    /**
     * Replaces the text; the last call wins.
     */
    SsTextSetFn set;
};

/**
 * Where a handler writes a replacement list of item stacks.
 */
struct SsItemsOut {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Passed to `set`.
     */
    void *state;
    /**
     * Replaces the list; the last call wins.
     */
    SsItemsSetFn set;
};

/**
 * What a plugin library reports about itself before any other of its code runs.
 */
struct SsPluginInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * `ABI_MAJOR` (2).
     */
    uint16_t abi_major;
    /**
     * `ABI_MINOR` the plugin was built against (the minimum it needs).
     */
    uint16_t abi_minor;
    /**
     * One of `panic_strategy`; only `UNWIND` is accepted.
     */
    uint32_t panic_strategy;
    /**
     * Data version of the Minecraft release a provider was built for; 0 when the
     * plugin provides no system (providers work with numeric block state ids).
     */
    int32_t data_version;
    /**
     * Version of the SDK that built the plugin.
     */
    SsStr sdk_version;
    /**
     * Target triple the library was built for, e.g. `x86_64-unknown-linux-gnu`.
     */
    SsStr target;
    /**
     * Bits of `plugin_flag`.
     */
    uint32_t flags;
    /**
     * Fetches interfaces, registers commands, events and providers. Registries are
     * writable only here.
     */
    SsLoadFn load;
    /**
     * Starts the plugin after the worlds exist (on the global owner).
     */
    SsLifecycleFn enable;
    /**
     * Stops the plugin at shutdown or before a development reload.
     */
    SsLifecycleFn disable;
    /**
     * Development reload: writes the state the next build takes over.
     */
    SsSaveStateFn save_state;
    /**
     * Development reload: takes over the state of the previous build.
     */
    SsRestoreStateFn restore_state;
};

/**
 * The root table every plugin's `load` receives.
 */
struct SsHostRoot {
    /**
     * Size of this table in bytes.
     */
    uint32_t size;
    /**
     * The host's `ABI_MAJOR`.
     */
    uint16_t abi_major;
    /**
     * The host's `ABI_MINOR`.
     */
    uint16_t abi_minor;
    /**
     * The table of interface `name` (e.g. `soulshale.players`) with major version
     * `major` and at least minor version `min_minor`; writes the host's minor to
     * `minor_out` (may be null). Null when the host has no such interface.
     */
    const void * (*interface)(SsPluginId plugin, SsStr name, uint16_t major, uint16_t min_minor, uint16_t *minor_out);
    /**
     * Logs a message under the plugin's name (`level` from `log_level`).
     */
    void (*log)(SsPluginId plugin, uint32_t level, SsStr message);
    /**
     * The message of this thread's last failed host call, e.g. `unknown block state
     * minecraft:stne`; `status::NOT_FOUND` when the last call succeeded.
     */
    SsStatus (*last_error)(SsStrBuf *out);
};

/**
 * An enabled plugin (`plugins`).
 */
struct SsPluginEntry {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its id.
     */
    SsStr id;
    /**
     * Its version.
     */
    SsStr version;
};

/**
 * A service another plugin offers (`find_service`).
 */
struct SsServiceInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The version it was offered with.
     */
    uint32_t version;
    /**
     * The table (any `repr(C)` record the plugins agree on).
     */
    const void *table;
};

/**
 * Since 2.7. A change of registry entries (`modify_registry`).
 */
struct SsRegistryModifierSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The data-driven registry (`minecraft:enchantment`).
     */
    SsStr registry;
    /**
     * The one entry it changes (`minecraft:sharpness`); empty for every entry.
     */
    SsStr entry;
    /**
     * Called once per entry.
     */
    SsRegistryEntryFn run;
    /**
     * Frees `user` when the plugin is unloaded.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
};

/**
 * Static facts of an entity type (`entity_type`). Since 2.3.
 */
struct SsEntityTypeInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * From `mob_category`.
     */
    uint32_t category;
    /**
     * From `entity_type_flag`.
     */
    uint32_t flags;
    /**
     * The width of its default dimensions.
     */
    float width;
    /**
     * The height of its default dimensions.
     */
    float height;
    /**
     * The eye height of its default dimensions.
     */
    float eye_height;
};

/**
 * Static facts of an attribute (`attribute`). Since 2.3.
 */
struct SsAttributeInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Whether clients get its value (`isClientSyncable`).
     */
    uint32_t syncable;
    /**
     * The attribute's own default (`Attribute.getDefaultValue`).
     */
    double default_value;
    /**
     * The lowest value (`RangedAttribute.minValue`).
     */
    double min;
    /**
     * The highest value (`RangedAttribute.maxValue`).
     */
    double max;
};

/**
 * Static facts of a block type (`block_type`).
 */
struct SsBlockTypeInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its default block state.
     */
    SsBlockState default_state;
    /**
     * The number of its block states.
     */
    uint32_t state_count;
    /**
     * Flags from `block_type_flag` (of the default state).
     */
    uint32_t flags;
    /**
     * Destroy time (`-1` for unbreakable blocks).
     */
    float hardness;
    /**
     * Explosion resistance.
     */
    float blast_resistance;
    /**
     * Friction (slipperiness).
     */
    float friction;
    /**
     * Speed factor of entities on it.
     */
    float speed_factor;
    /**
     * Jump factor of entities on it.
     */
    float jump_factor;
};

/**
 * Static facts of an item type (`item_type`).
 */
struct SsItemTypeInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The default maximum stack size.
     */
    uint32_t max_stack_size;
    /**
     * The default durability, 0 without one.
     */
    uint32_t max_damage;
    /**
     * The default state of the block it places, `block_state::NONE` for none.
     */
    SsBlockState block_state;
    /**
     * Flags from `item_type_flag` (of its default components).
     */
    uint32_t flags;
    /**
     * The default rarity: 0 common, 1 uncommon, 2 rare, 3 epic.
     */
    uint32_t rarity;
    /**
     * The `EquipmentSlot` ordinal of the default `equippable` component (mainhand,
     * offhand, feet, legs, chest, head, body, saddle), `u32::MAX` for none.
     */
    uint32_t equip_slot;
};

/**
 * Static facts of a block state (`block_state_info`), from Vanilla's block data. Since 2.1.
 */
struct SsBlockStateInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Flags from `block_state_flag`.
     */
    uint32_t flags;
    /**
     * Light it emits, 0 to 15.
     */
    uint32_t light_emission;
    /**
     * Its map colour id (`MapColor.id`, 0 to 63).
     */
    uint32_t map_color;
    /**
     * From `push_reaction`.
     */
    uint32_t push_reaction;
    /**
     * Destroy time (`-1` for unbreakable blocks).
     */
    float destroy_speed;
    /**
     * Volume of its sound type (`SoundType.volume`).
     */
    float sound_volume;
    /**
     * Pitch of its sound type (`SoundType.pitch`).
     */
    float sound_pitch;
    /**
     * Its break sound event.
     */
    SsKey break_sound;
    /**
     * Its step sound event.
     */
    SsKey step_sound;
    /**
     * Its place sound event.
     */
    SsKey place_sound;
    /**
     * Its hit sound event.
     */
    SsKey hit_sound;
    /**
     * Its fall sound event.
     */
    SsKey fall_sound;
};

/**
 * A handler to add (`subscribe`).
 */
struct SsSubscribeSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The event kind (`event`).
     */
    uint32_t kind;
    /**
     * One of `priority`, or any value between.
     */
    int32_t priority;
    /**
     * Bits of `subscribe_flag`.
     */
    uint32_t flags;
    /**
     * The handler.
     */
    SsEventFn run;
    /**
     * Frees `user` once the handler is removed and no call is running.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
};

/**
 * An event of a kind from `kind_of`, fired by a plugin with `fire`.
 */
struct SsCustomEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The name the kind was registered with.
     */
    SsStr name;
    /**
     * The id of the plugin that fired it.
     */
    SsStr source;
    /**
     * The payload, in a format the plugins agree on.
     */
    SsBytes data;
};

/**
 * `PLAYER_JOIN` and `PLAYER_LEAVE`.
 */
struct SsPlayerJoinEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Its world.
     */
    SsWorldHandle world;
    /**
     * The join or leave message as a JSON text component (empty for none).
     */
    SsStr message;
    /**
     * Replaces the message; an empty text shows none.
     */
    const SsTextOut *message_out;
};

/**
 * `PLAYER_LOGIN`.
 */
struct SsLoginEvent {
    /**
     * Header; `cancelled` is non-zero while the login is refused.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Its IP address.
     */
    SsStr address;
    /**
     * Why the server refused it, one of `login_reason` (`ALLOWED` when not).
     */
    uint32_t reason;
    /**
     * The refusal message as a JSON text component; empty when not refused.
     */
    SsStr message;
    /**
     * Replaces the refusal message.
     */
    const SsTextOut *message_out;
    /**
     * Since 2.18. The address and port the client connected to, from its handshake
     * (e.g. `mc.example.org:25565`); empty when unknown.
     */
    SsStr hostname;
};

/**
 * `PLAYER_CHAT` and `PLAYER_COMMAND`.
 */
struct SsPlayerTextEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * The message, or the command line without `/`.
     */
    SsStr text;
    /**
     * Replaces the text: for chat what the players see (the message stays signed, the
     * new text is sent as its unsigned content; `chat_format::CHAT_LINE` replaces the
     * whole line), for commands the command line that runs (plain).
     */
    const SsTextOut *text_out;
};

/**
 * One move of `PlayersMovedEvent`.
 */
struct SsPlayerMove {
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Position at the start of the tick.
     */
    SsVec3 from;
    /**
     * Position after its movement packets.
     */
    SsVec3 to;
};

/**
 * `PLAYERS_MOVED`: all moves of one world in one tick.
 */
struct SsPlayersMovedEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The moves.
     */
    SsItems_PlayerMove moves;
};

/**
 * `PLAYER_MOVE`.
 */
struct SsPlayerMoveEvent {
    /**
     * Header; cancellable: the player is set back to `from`.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Where it was.
     */
    SsLocation from;
    /**
     * Where it moves; changeable: the player is teleported there.
     */
    SsLocation to;
    /**
     * What the client's packet claims (`worlds::move_flag`: `ON_GROUND`,
     * `HORIZONTAL_COLLISION`).
     */
    uint32_t flags;
};

/**
 * `PLAYER_TELEPORT`.
 */
struct SsPlayerTeleportEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * One of `teleport_cause`.
     */
    uint32_t cause;
    /**
     * Where it is.
     */
    SsLocation from;
    /**
     * Where it goes; changeable, also its world.
     */
    SsLocation to;
};

/**
 * `PLAYER_INTERACT`.
 */
struct SsInteractEvent {
    /**
     * Header; cancellable: nothing happens and the client is corrected.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * One of `interact`.
     */
    uint32_t action;
    /**
     * One of `hand`.
     */
    uint32_t hand;
    /**
     * The item in that hand.
     */
    SsItemStack item;
    /**
     * The block (`USE_ON_BLOCK`, `LEFT_CLICK_BLOCK`, `PHYSICAL`).
     */
    SsBlockPos pos;
    /**
     * The face clicked, one of `face`.
     */
    uint32_t face;
    /**
     * The block's state (`block_state::NONE` without a block).
     */
    SsBlockState state;
    /**
     * Since 2.11. `USE_ON_BLOCK`: where on the block the cursor is, relative to its
     * corner (Bukkit's `getClickedPosition`).
     */
    SsVec3 cursor;
    /**
     * Since 2.11. Whether `cursor` is set (only `USE_ON_BLOCK`).
     */
    SsBool has_cursor;
};

/**
 * `PLAYER_INTERACT_ENTITY` and `PLAYER_ATTACK_ENTITY`.
 */
struct SsInteractEntityEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * One of `hand` (the main hand for attacks).
     */
    uint32_t hand;
    /**
     * The item in that hand.
     */
    SsItemStack item;
    /**
     * The point clicked on the entity (interactions).
     */
    SsVec3 point;
};

/**
 * `PLAYER_DROP_ITEM` and `PLAYER_ITEM_CONSUME`.
 */
struct SsPlayerItemEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The stack.
     */
    SsItemStack item;
    /**
     * One of `hand` (consuming).
     */
    uint32_t hand;
    /**
     * Since 2.10. `PLAYER_DROP_ITEM`: the item entity, made but not yet in the world
     * (Bukkit's `getItemDrop`); cancelled, it goes again.
     */
    SsUuid entity;
};

/**
 * `PLAYER_TOGGLE_SNEAK`, `PLAYER_TOGGLE_SPRINT` and `PLAYER_TOGGLE_FLIGHT`.
 */
struct SsPlayerToggleEvent {
    /**
     * Header; cancellable for flight: the client is corrected.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Whether it starts.
     */
    SsBool on;
};

/**
 * `PLAYER_ITEM_HELD`.
 */
struct SsItemHeldEvent {
    /**
     * Header; cancellable: the client is set back.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The new hotbar slot.
     */
    uint32_t slot;
    /**
     * The previous one.
     */
    uint32_t previous;
};

/**
 * `PLAYER_KICK`.
 */
struct SsKickEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The reason as a JSON text component.
     */
    SsStr reason;
    /**
     * Replaces the reason.
     */
    const SsTextOut *reason_out;
};

/**
 * `PLAYER_STATISTIC`.
 */
struct SsStatisticEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The statistic as scoreboard criteria name it, e.g.
     * `minecraft.custom:minecraft.jump`.
     */
    SsStr statistic;
    /**
     * The new value.
     */
    int32_t value;
    /**
     * The old value.
     */
    int32_t previous;
};

/**
 * `PLAYER_RESOURCE_PACK`.
 */
struct SsResourcePackEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The pack.
     */
    SsUuid pack;
    /**
     * One of `resource_pack_status`.
     */
    uint32_t status;
};

/**
 * `PLAYER_SWAP_HANDS`.
 */
struct SsSwapHandsEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The main hand's stack.
     */
    SsItemStack main_hand;
    /**
     * The off hand's stack.
     */
    SsItemStack off_hand;
};

/**
 * `PLAYER_EXP_CHANGE`.
 */
struct SsExpChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The orb.
     */
    SsUuid orb;
    /**
     * The points; changeable.
     */
    int32_t amount;
};

/**
 * `PLAYER_LAUNCH_PROJECTILE`.
 */
struct SsLaunchProjectileEvent {
    /**
     * Header; cancellable: the item stays.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The projectile's entity type, e.g. the key of `minecraft:snowball`.
     */
    SsKey projectile;
};

/**
 * `PLAYER_FISH`.
 */
struct SsFishEvent {
    /**
     * Header; cancellable: no cast, or the bobber stays without pulling or loot.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * One of `fish_state`.
     */
    uint32_t state;
    /**
     * Since 2.4. The bobber (`Uuid::NIL` when the rod is cast: it is not made yet).
     */
    SsUuid hook;
    /**
     * Since 2.4. The entity hooked or the item caught (`Uuid::NIL` for none).
     */
    SsUuid caught;
    /**
     * Since 2.4. The hand holding the rod, one of `hand`.
     */
    uint32_t hand;
    /**
     * Since 2.4. The experience a fish drops; changeable.
     */
    int32_t experience;
    /**
     * Since 2.4. The item caught (`fish_state::CAUGHT_FISH`; empty otherwise).
     */
    SsItemStack item;
};

/**
 * `PLAYER_BED_ENTER`, `PLAYER_BED_LEAVE`, `PLAYER_SPAWN_CHANGE`, `BLOCK_BREAK`,
 * `BLOCK_PLACE` and `BLOCK_FERTILIZE`.
 */
struct SsPlayerBlockEvent {
    /**
     * Header; cancellable where the kind says so.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * The state broken, the one to be placed, the bed's.
     */
    SsBlockState state;
    /**
     * Since 2.10. `BLOCK_PLACE`: the block it is placed against.
     */
    SsBlockPos against;
    /**
     * Since 2.10. `BLOCK_PLACE`: the hand, one of `hand`.
     */
    uint32_t hand;
    /**
     * Since 2.10. `BLOCK_PLACE`: the item placed (before it is used up).
     */
    SsItemStack item;
};

/**
 * `PLAYER_DEATH`.
 */
struct SsPlayerDeathEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The damage type that killed it.
     */
    SsKey damage_type;
    /**
     * The entity responsible (`Uuid::NIL` for none).
     */
    SsUuid killer;
    /**
     * The death message as a JSON text component; empty when none is shown.
     */
    SsStr message;
    /**
     * Replaces the death message; an empty text shows none.
     */
    const SsTextOut *message_out;
    /**
     * Whether the player keeps its inventory and experience; changeable.
     */
    SsBool keep_inventory;
};

/**
 * `PLAYER_RESPAWN` and `PLAYER_CHANGE_WORLD`.
 */
struct SsPlayerWorldEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The world it came from.
     */
    SsWorldHandle from;
    /**
     * Where it is now.
     */
    SsLocation to;
};

/**
 * `PLAYER_GAME_MODE_CHANGE`.
 */
struct SsGameModeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its game mode, one of `game_mode`.
     */
    uint32_t from;
    /**
     * The new game mode.
     */
    uint32_t to;
};

/**
 * `PLAYER_ADVANCEMENT_DONE`.
 */
struct SsAdvancementEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The advancement, e.g. `minecraft:story/mine_stone`.
     */
    SsStr advancement;
    /**
     * Since 2.18. `PLAYER_ADVANCEMENT_DONE`: the chat announcement as a JSON text
     * component; empty when none is shown.
     */
    SsStr message;
    /**
     * Since 2.18. `PLAYER_ADVANCEMENT_DONE`: replaces the announcement; an empty text
     * shows none (null for the other kinds).
     */
    const SsTextOut *message_out;
};

/**
 * `PLAYER_PLUGIN_MESSAGE`.
 */
struct SsPluginMessageEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The channel, e.g. `myplugin:sync`.
     */
    SsStr channel;
    /**
     * The payload.
     */
    SsBytes data;
};

/**
 * `PLAYER_CUSTOM_CLICK`. Since 2.1.
 */
struct SsCustomClickEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The action's id, e.g. `myplugin:confirm`.
     */
    SsStr id;
    /**
     * The action's payload as SNBT (a dialog's inputs as a compound); empty without one.
     */
    SsStr payload;
};

/**
 * `PLAYER_FOOD_LEVEL_CHANGE`. Since 2.3.
 */
struct SsFoodLevelEvent {
    /**
     * Header; cancellable: the food level stays.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The new food level (may be above 20 when eating; the server clamps it);
     * changeable.
     */
    int32_t food_level;
    /**
     * The food item eaten; empty for exhaustion, the Saturation effect and cake.
     */
    SsItemStack item;
};

/**
 * `PLAYER_BUCKET`. Since 2.3.
 */
struct SsBucketEvent {
    /**
     * Header; cancellable: nothing changes and the client is corrected.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * One of `bucket_action`.
     */
    uint32_t action;
    /**
     * One of `hand`.
     */
    uint32_t hand;
    /**
     * The block the fluid goes into (`EMPTY`) or comes from (`FILL`).
     */
    SsBlockPos pos;
    /**
     * The block clicked.
     */
    SsBlockPos clicked;
    /**
     * The face clicked, one of `face`.
     */
    uint32_t face;
    /**
     * The bucket in the hand.
     */
    SsItemStack bucket;
    /**
     * What the hand holds afterwards; changeable (write another stack, which the
     * host copies, or change this one).
     */
    SsItemStack result;
};

/**
 * `PLAYER_LOCALE_CHANGE`. Since 2.3.
 */
struct SsLocaleChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The new language, e.g. `en_us`.
     */
    SsStr locale;
};

/**
 * `PLAYER_PICKUP_ARROW`. Since 2.3.
 */
struct SsPickupArrowEvent {
    /**
     * Header; cancellable: the arrow stays.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The arrow or trident.
     */
    SsUuid arrow;
    /**
     * The stack the player gets.
     */
    SsItemStack item;
};

/**
 * `PLAYER_EGG_THROW`. Since 2.3.
 */
struct SsEggThrowEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player who threw it.
     */
    SsUuid player;
    /**
     * The egg.
     */
    SsUuid egg;
    /**
     * Whether mobs hatch; changeable.
     */
    SsBool hatching;
    /**
     * How many hatch; changeable.
     */
    uint32_t hatches;
    /**
     * The entity type that hatches, e.g. the key of `minecraft:chicken`; changeable
     * (another mob hatches as an adult).
     */
    SsKey hatch_type;
};

/**
 * `PLAYER_RECIPE_BOOK_CLICK`. Since 2.3.
 */
struct SsRecipeBookClickEvent {
    /**
     * Header; cancellable: nothing is placed.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The recipe, e.g. `minecraft:oak_planks`.
     */
    SsStr recipe;
    /**
     * Whether as many as possible are placed (shift click); changeable.
     */
    SsBool make_all;
};

/**
 * `PLAYER_ADVANCEMENT_CRITERION`. Since 2.3.
 */
struct SsAdvancementCriterionEvent {
    /**
     * Header; cancellable: the criterion stays open.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The advancement, e.g. `minecraft:story/mine_stone`.
     */
    SsStr advancement;
    /**
     * The criterion's name.
     */
    SsStr criterion;
};

/**
 * `ENTITY_DAMAGE`.
 */
struct SsEntityDamageEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The damage type.
     */
    SsKey damage_type;
    /**
     * The damage after armour-independent scaling; changeable.
     */
    float amount;
    /**
     * The entity responsible (the shooter of a projectile; `Uuid::NIL` for none).
     */
    SsUuid attacker;
    /**
     * The entity that hit directly (the projectile; `Uuid::NIL` for none).
     */
    SsUuid direct;
    /**
     * Since 2.21. The damage protection of the entity's enchanted equipment against
     * this damage (`EnchantmentHelper.getDamageProtection`, before the cap of 20); 0
     * for none or damage that bypasses enchantments. Chance conditions of an
     * enchantment's effect count as met.
     */
    float protection;
};

/**
 * `ENTITY_DEATH`.
 */
struct SsEntityDeathEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The damage type that killed it.
     */
    SsKey damage_type;
    /**
     * The entity responsible (`Uuid::NIL` for none).
     */
    SsUuid killer;
};

/**
 * `ENTITY_SPAWN`.
 */
struct SsEntitySpawnEvent {
    /**
     * Header; cancellable: it is not added.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * One of `spawn_reason`.
     */
    uint32_t reason;
    /**
     * Where.
     */
    SsLocation at;
    /**
     * The parent or spawner entity, `Uuid::NIL` for none.
     */
    SsUuid parent;
};

/**
 * `ENTITY_DROPS`.
 */
struct SsEntityDropsEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The killer (`Uuid::NIL` for none).
     */
    SsUuid killer;
    /**
     * The damage type.
     */
    SsKey damage_type;
    /**
     * The drops (a player's: its inventory).
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the drops (none for no drops).
     */
    const SsItemsOut *drops_out;
    /**
     * The experience; changeable.
     */
    int32_t experience;
};

/**
 * `ENTITY_TARGET`.
 */
struct SsEntityTargetEvent {
    /**
     * Header; cancellable: it keeps its target.
     */
    SsEventHeader header;
    /**
     * The mob.
     */
    SsUuid entity;
    /**
     * The new target, `Uuid::NIL` when it forgets it.
     */
    SsUuid target;
    /**
     * One of `target_reason`.
     */
    uint32_t reason;
};

/**
 * `ENTITY_EXPLODE`.
 */
struct SsExplodeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Its source entity, `Uuid::NIL` for a block.
     */
    SsUuid source;
    /**
     * The block that exploded (a bed or respawn anchor), when the source is no entity.
     */
    SsBlockPos source_pos;
    /**
     * That block's state, `block_state::NONE` for an entity source.
     */
    SsBlockState source_state;
    /**
     * The centre.
     */
    SsVec3 center;
    /**
     * The radius; changeable.
     */
    float radius;
    /**
     * Flags from `worlds::explode_flag`; changeable.
     */
    uint32_t flags;
    /**
     * The blocks (not air) it would blow up.
     */
    SsItems_BlockPos blocks;
    /**
     * One byte per entry of `blocks`, 1 at the start: a handler sets an entry to 0 to
     * keep that block.
     */
    SsItemsMut_u8 destroy;
};

/**
 * `ENTITY_PICKUP_ITEM`.
 */
struct SsPickupEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The entity that picks up (a player or a mob).
     */
    SsUuid entity;
    /**
     * The item, arrow or trident entity.
     */
    SsUuid item_entity;
    /**
     * The stack.
     */
    SsItemStack item;
    /**
     * How many it takes.
     */
    uint32_t count;
};

/**
 * `ENTITY_TAME`.
 */
struct SsTameEvent {
    /**
     * Header; cancellable: the attempt fails.
     */
    SsEventHeader header;
    /**
     * The animal.
     */
    SsUuid entity;
    /**
     * The new owner.
     */
    SsUuid owner;
};

/**
 * `ENTITY_BREED`.
 */
struct SsBreedEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The child (not yet added).
     */
    SsUuid child;
    /**
     * One parent.
     */
    SsUuid mother;
    /**
     * The other parent.
     */
    SsUuid father;
    /**
     * The player who bred them (`Uuid::NIL` for none).
     */
    SsUuid breeder;
    /**
     * The experience; changeable.
     */
    int32_t experience;
};

/**
 * `ENTITY_PORTAL`.
 */
struct SsPortalEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The entity (players too).
     */
    SsUuid entity;
    /**
     * One of `portal_kind`.
     */
    uint32_t portal;
    /**
     * Where it is.
     */
    SsLocation from;
    /**
     * The destination; changeable, also its world.
     */
    SsLocation to;
};

/**
 * `ENTITY_TRANSFORM`.
 */
struct SsTransformEvent {
    /**
     * Header; cancellable: it stays.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The new entity.
     */
    SsUuid new_entity;
    /**
     * The new type.
     */
    SsKey new_kind;
    /**
     * One of `transform_reason`.
     */
    uint32_t reason;
};

/**
 * `ENTITY_RESURRECT`.
 */
struct SsEntityEvent {
    /**
     * Header; cancellable where the kind says so.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
};

/**
 * `SHEEP_DYE_WOOL`.
 */
struct SsSheepDyeEvent {
    /**
     * Header; cancellable: the dye stays.
     */
    SsEventHeader header;
    /**
     * The sheep.
     */
    SsUuid entity;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The dye colour, e.g. `lime`.
     */
    SsStr color;
};

/**
 * `ENTITY_DROP_ITEM`.
 */
struct SsEntityDropItemEvent {
    /**
     * Header; cancellable: nothing drops.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The item type.
     */
    SsKey item;
};

/**
 * `ENTITY_ATTRIBUTE_CHANGE` (not for the transient modifiers of effects and
 * equipment).
 */
struct SsAttributeChangeEvent {
    /**
     * Header; cancellable: the command fails.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The attribute.
     */
    SsKey attribute;
    /**
     * One of `attribute_change`.
     */
    uint32_t change;
    /**
     * The modifier id (empty for the base value).
     */
    SsStr modifier;
    /**
     * The new base value or the modifier's amount.
     */
    double amount;
    /**
     * The modifier's operation (`entities::attribute_op`).
     */
    uint32_t operation;
};

/**
 * `PROJECTILE_LAUNCH`.
 */
struct SsProjectileLaunchEvent {
    /**
     * Header; cancellable: it is removed.
     */
    SsEventHeader header;
    /**
     * The projectile.
     */
    SsUuid projectile;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * Its shooter (`Uuid::NIL` for none).
     */
    SsUuid shooter;
};

/**
 * `PROJECTILE_HIT`.
 */
struct SsProjectileHitEvent {
    /**
     * Header; cancellable: the hit is ignored.
     */
    SsEventHeader header;
    /**
     * The projectile.
     */
    SsUuid projectile;
    /**
     * Its shooter (`Uuid::NIL` for none).
     */
    SsUuid shooter;
    /**
     * The entity hit (`Uuid::NIL` for a block).
     */
    SsUuid entity;
    /**
     * The block hit.
     */
    SsBlockPos pos;
    /**
     * Its state (`block_state::NONE` for an entity hit).
     */
    SsBlockState state;
    /**
     * The face hit, one of `face`.
     */
    uint32_t face;
};

/**
 * `VEHICLE_ENTER` and `VEHICLE_EXIT`.
 */
struct SsVehicleEvent {
    /**
     * Header; cancellable where the kind says so.
     */
    SsEventHeader header;
    /**
     * The passenger.
     */
    SsUuid passenger;
    /**
     * The vehicle.
     */
    SsUuid vehicle;
};

/**
 * `ENTITY_REGAIN_HEALTH`. Since 2.3.
 */
struct SsRegainHealthEvent {
    /**
     * Header; cancellable: no health is regained.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The health regained; changeable.
     */
    float amount;
    /**
     * One of `regain_reason`.
     */
    uint32_t reason;
    /**
     * Since 2.18. `SATIATED`: the fast regeneration of a full food bar with saturation.
     */
    SsBool fast;
};

/**
 * `ENTITY_COMBUST`. Since 2.3.
 */
struct SsCombustEvent {
    /**
     * Header; cancellable: the entity does not catch fire.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * How long it burns, in seconds; changeable.
     */
    float seconds;
    /**
     * One of `combust_cause`.
     */
    uint32_t cause;
    /**
     * The entity that sets it on fire (`Uuid::NIL` unless the cause is an entity).
     */
    SsUuid combuster;
    /**
     * The block that sets it on fire (for the cause block).
     */
    SsBlockPos pos;
};

/**
 * `ENTITY_SHOOT_BOW`. Since 2.3.
 */
struct SsShootBowEvent {
    /**
     * Header; cancellable: no projectile, the ammunition stays.
     */
    SsEventHeader header;
    /**
     * The shooter.
     */
    SsUuid shooter;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The bow or crossbow.
     */
    SsItemStack bow;
    /**
     * The ammunition shot.
     */
    SsItemStack consumable;
    /**
     * The projectile (not in the world yet).
     */
    SsUuid projectile;
    /**
     * Its type.
     */
    SsKey projectile_kind;
    /**
     * The hand holding the bow (`hand`).
     */
    uint32_t hand;
    /**
     * The force: a bow's draw (0 to 1), a crossbow's projectile speed.
     */
    float force;
};

/**
 * `ENTITY_CHANGE_BLOCK`. Since 2.3.
 */
struct SsChangeBlockEvent {
    /**
     * Header; cancellable: the block stays.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * The state the block is about to get.
     */
    SsBlockState state;
};

/**
 * `POTION_SPLASH`. Since 2.3.
 */
struct SsPotionSplashEvent {
    /**
     * Header; cancellable: no effects are applied (the potion breaks anyway).
     */
    SsEventHeader header;
    /**
     * The potion.
     */
    SsUuid potion;
    /**
     * Its thrower (`Uuid::NIL` for none).
     */
    SsUuid shooter;
    /**
     * The entities in reach.
     */
    SsItems_Uuid entities;
    /**
     * Their intensities (0 to 1) in the order of `entities`; changeable (0 leaves the
     * entity out).
     */
    SsItemsMut_f64 intensities;
};

/**
 * Since 2.8. A slot of an `EquipmentChangeEvent`.
 */
struct SsEquipmentChange {
    /**
     * The slot (`equipment_slot`).
     */
    uint32_t slot;
    /**
     * The stack before.
     */
    SsItemStack old_item;
    /**
     * The stack now.
     */
    SsItemStack new_item;
};

/**
 * Since 2.8. `EQUIPMENT_CHANGE`.
 */
struct SsEquipmentChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The living entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The slots that changed, in `EquipmentSlot` order.
     */
    SsItems_EquipmentChange changes;
};

/**
 * `ENTITY_EXHAUSTION`. Since 2.4.
 */
struct SsExhaustionEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * One of `exhaustion_reason`.
     */
    uint32_t reason;
    /**
     * The exhaustion; changeable.
     */
    float amount;
};

/**
 * `ITEM_DAMAGE`. Since 2.4.
 */
struct SsItemDamageEvent {
    /**
     * Header; cancellable: the item keeps its durability.
     */
    SsEventHeader header;
    /**
     * The entity holding or wearing it.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The item.
     */
    SsItemStack item;
    /**
     * The damage after Unbreaking; changeable.
     */
    int32_t damage;
    /**
     * The damage before Unbreaking.
     */
    int32_t original;
};

/**
 * `ITEM_BREAK`. Since 2.4.
 */
struct SsEntityItemEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The item (before it broke).
     */
    SsItemStack item;
};

/**
 * `PLAYER_ITEM_MEND`. Since 2.4.
 */
struct SsItemMendEvent {
    /**
     * Header; cancellable: the experience goes to the player instead.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The item.
     */
    SsItemStack item;
    /**
     * The equipment slot, one of `players::equipment_slot`.
     */
    uint32_t slot;
    /**
     * The orb.
     */
    SsUuid orb;
    /**
     * The durability it repairs; changeable.
     */
    int32_t repair;
    /**
     * The experience it uses for that.
     */
    int32_t experience;
};

/**
 * `PLAYER_LEVEL_CHANGE`. Since 2.4.
 */
struct SsLevelChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The level before.
     */
    int32_t old_level;
    /**
     * The level now.
     */
    int32_t new_level;
};

/**
 * `ENTITY_TOGGLE`. Since 2.4.
 */
struct SsEntityToggleEvent {
    /**
     * Header; cancellable: nothing changes.
     */
    SsEventHeader header;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * One of `toggle_kind`.
     */
    uint32_t toggle;
    /**
     * Whether it starts.
     */
    SsBool on;
};

/**
 * `ENTITY_MERGE`. Since 2.4.
 */
struct SsMergeEvent {
    /**
     * Header; cancellable: both stay.
     */
    SsEventHeader header;
    /**
     * The item or orb that merges into the other and goes.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The one that stays.
     */
    SsUuid target;
};

/**
 * `PRE_CREATURE_SPAWN`. Since 2.4.
 */
struct SsPreSpawnEvent {
    /**
     * Header; cancellable: no mob is made.
     */
    SsEventHeader header;
    /**
     * The mob's type.
     */
    SsKey kind;
    /**
     * Where.
     */
    SsLocation at;
    /**
     * One of `spawn_reason`.
     */
    uint32_t reason;
    /**
     * The spawner (`spawn_reason::SPAWNER` only).
     */
    SsBlockPos spawner;
    /**
     * When cancelled: whether the spawner or the spawn cycle stops trying this tick;
     * changeable.
     */
    SsBool abort;
};

/**
 * `ENTITY_POTION_EFFECT`. Since 2.4.
 */
struct SsPotionEffectEvent {
    /**
     * Header; cancellable: nothing changes.
     */
    SsEventHeader header;
    /**
     * The living entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The effect, e.g. the key of `minecraft:speed`.
     */
    SsKey effect;
    /**
     * One of `effect_action`.
     */
    uint32_t action;
    /**
     * One of `effect_cause`.
     */
    uint32_t cause;
    /**
     * The entity that applies it (`Uuid::NIL` for none).
     */
    SsUuid source;
    /**
     * Whether there was an effect before; the `old_` fields are 0 otherwise.
     */
    SsBool had_old;
    /**
     * Its amplifier (0 is level I).
     */
    int32_t old_amplifier;
    /**
     * Its duration in ticks (-1: infinite).
     */
    int32_t old_duration;
    /**
     * Its bits of `effect_flag`.
     */
    uint32_t old_flags;
    /**
     * Whether there is an effect after; the `new_` fields are 0 otherwise.
     */
    SsBool has_new;
    /**
     * Its amplifier.
     */
    int32_t new_amplifier;
    /**
     * Its duration in ticks.
     */
    int32_t new_duration;
    /**
     * Its bits of `effect_flag`.
     */
    uint32_t new_flags;
    /**
     * `effect_action::CHANGED`: whether the new effect replaces the old one;
     * changeable.
     */
    SsBool replace;
};

/**
 * `GAMEPLAY_ACTION`, `ENTITY_AIR_CHANGE`, `ENTITY_WORLD_CHANGE`. Since 2.4. One record for the smaller actions of entities;
 * `Self::action` says which and which fields it fills (the others are empty).
 */
struct SsActionEvent {
    /**
     * Header; cancellable where the action says so.
     */
    SsEventHeader header;
    /**
     * One of `gameplay_action`.
     */
    uint32_t action;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * A second entity (`Uuid::NIL` for none).
     */
    SsUuid other;
    /**
     * Its type.
     */
    SsKey other_kind;
    /**
     * A third entity (`Uuid::NIL` for none).
     */
    SsUuid holder;
    /**
     * A code of the action.
     */
    uint32_t cause;
    /**
     * An identifier of the action.
     */
    SsKey key;
    /**
     * An item.
     */
    SsItemStack item;
    /**
     * A second item.
     */
    SsItemStack other_item;
    /**
     * A block.
     */
    SsBlockPos pos;
    /**
     * Where from.
     */
    SsLocation from;
    /**
     * Where to, or a vector as its position; changeable where the action says so.
     */
    SsLocation to;
    /**
     * A number; changeable where the action says so.
     */
    double amount;
    /**
     * An integer; changeable where the action says so.
     */
    int32_t value;
    /**
     * A second integer.
     */
    int32_t extra;
    /**
     * Flags; changeable where the action says so.
     */
    uint32_t flags;
};

/**
 * `BLOCK_DROP`.
 */
struct SsBlockDropEvent {
    /**
     * Header; cancellable: nothing drops.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Who broke it (`Uuid::NIL` for none).
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * The broken state.
     */
    SsBlockState state;
    /**
     * The drops.
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the drops.
     */
    const SsItemsOut *drops_out;
    /**
     * The experience; changeable.
     */
    int32_t experience;
};

/**
 * `BLOCK_GROW`, `BLOCK_FORM`, `BLOCK_SPREAD`, `BLOCK_FADE`, `LEAVES_DECAY` and
 * `BLOCK_BURN`.
 */
struct SsBlockChangeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state now.
     */
    SsBlockState old_state;
    /**
     * The state it gets (`block_state::NONE` for leaves that decay and burnt blocks:
     * they become air).
     */
    SsBlockState new_state;
};

/**
 * `BLOCK_FLUID_FLOW`.
 */
struct SsFluidFlowEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block the fluid flows from.
     */
    SsBlockPos from;
    /**
     * The block it flows into.
     */
    SsBlockPos pos;
    /**
     * That block's state now.
     */
    SsBlockState old_state;
    /**
     * The state it gets.
     */
    SsBlockState new_state;
};

/**
 * `BLOCK_IGNITE`.
 */
struct SsIgniteEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The fire's block.
     */
    SsBlockPos pos;
    /**
     * One of `ignite_cause`.
     */
    uint32_t cause;
    /**
     * The entity that caused it (`Uuid::NIL` when unknown).
     */
    SsUuid entity;
    /**
     * The player that caused it (`Uuid::NIL` when unknown).
     */
    SsUuid player;
};

/**
 * `STRUCTURE_GROW`.
 */
struct SsStructureGrowEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The sapling or mushroom.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The player when bone meal did it (`Uuid::NIL` otherwise).
     */
    SsUuid player;
};

/**
 * `BLOCK_PISTON`.
 */
struct SsPistonEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The piston.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * Whether it extends (else it retracts).
     */
    SsBool extending;
    /**
     * Its facing, one of `face`.
     */
    uint32_t facing;
    /**
     * The blocks it moves.
     */
    SsItems_BlockPos moved;
    /**
     * The blocks it breaks.
     */
    SsItems_BlockPos broken;
};

/**
 * `SIGN_CHANGE`.
 */
struct SsSignChangeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The sign.
     */
    SsBlockPos pos;
    /**
     * Whether the front side changes (else the back).
     */
    SsBool front;
    /**
     * The four lines as plain text.
     */
    SsItems_Str lines;
    /**
     * Replaces the lines: a JSON array of four texts (strings or components).
     */
    const SsTextOut *lines_out;
};

/**
 * `BLOCK_DISPENSE`.
 */
struct SsDispenseEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The dispenser or dropper.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The stack it dispenses; changeable.
     */
    SsItemStack item;
};

/**
 * `BLOCK_REDSTONE`.
 */
struct SsRedstoneEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The component.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The power it had (0 to 15).
     */
    int32_t old_power;
    /**
     * The power it gets; changeable (0 to 15).
     */
    int32_t new_power;
};

/**
 * `NOTE_PLAY`.
 */
struct SsNotePlayEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The note block.
     */
    SsBlockPos pos;
    /**
     * Its instrument as the block state names it, e.g. `harp`.
     */
    SsStr instrument;
    /**
     * The note (0 to 24); changeable.
     */
    int32_t note;
};

/**
 * `BELL_RING`.
 */
struct SsBellRingEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The bell.
     */
    SsBlockPos pos;
    /**
     * The side it was hit on, one of `face`.
     */
    uint32_t face;
    /**
     * Who rang it (`Uuid::NIL` for redstone).
     */
    SsUuid entity;
};

/**
 * `BELL_RESONATE`.
 */
struct SsBellResonateEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The bell.
     */
    SsBlockPos pos;
    /**
     * The raiders it reveals.
     */
    SsItems_Uuid raiders;
    /**
     * Per raider: 1 reveals it; a handler sets 0 to keep it hidden.
     */
    SsItemsMut_Bool reveal;
};

/**
 * `TNT_PRIME`.
 */
struct SsTntPrimeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The TNT.
     */
    SsBlockPos pos;
    /**
     * One of `tnt_cause`.
     */
    uint32_t cause;
    /**
     * The entity that primed it (`Uuid::NIL` for none).
     */
    SsUuid entity;
    /**
     * Whether `source` is set.
     */
    SsBool has_source;
    /**
     * The block that primed it: the fire, the redstone source or the dispenser.
     */
    SsBlockPos source;
};

/**
 * `SPONGE_ABSORB`.
 */
struct SsSpongeAbsorbEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The sponge.
     */
    SsBlockPos pos;
    /**
     * The water blocks it takes.
     */
    SsItems_BlockPos blocks;
    /**
     * Per block: 1 takes it; a handler sets 0 to leave it.
     */
    SsItemsMut_Bool keep;
};

/**
 * `CAULDRON_LEVEL_CHANGE`.
 */
struct SsCauldronEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The cauldron.
     */
    SsBlockPos pos;
    /**
     * Its state now.
     */
    SsBlockState old_state;
    /**
     * The state it gets; changeable.
     */
    SsBlockState new_state;
    /**
     * The entity behind it (`Uuid::NIL` for none).
     */
    SsUuid entity;
    /**
     * One of `cauldron_reason`.
     */
    uint32_t reason;
};

/**
 * `BLOCK_PHYSICS`.
 */
struct SsPhysicsEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block that reacts.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The block that changed next to it.
     */
    SsBlockPos source;
    /**
     * That block's state.
     */
    SsBlockState source_state;
};

/**
 * `BLOCK_DAMAGE` and `BLOCK_DAMAGE_ABORT`.
 */
struct SsBlockDamageEvent {
    /**
     * Header; cancellable (`BLOCK_DAMAGE`).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The side it is hit on, one of `face`.
     */
    uint32_t face;
    /**
     * The player's item.
     */
    SsItemStack item;
    /**
     * Whether it breaks at once; changeable (`BLOCK_DAMAGE`).
     */
    SsBool insta_break;
};

/**
 * `BLOCK_CAN_BUILD`.
 */
struct SsCanBuildEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player (`Uuid::NIL` for none).
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * The state to place.
     */
    SsBlockState state;
    /**
     * The hand, one of `hand`.
     */
    uint32_t hand;
    /**
     * Whether it may be placed; changeable.
     */
    SsBool buildable;
};

/**
 * `BLOCK_DISPENSE_ARMOR` and `BLOCK_SHEAR_ENTITY`.
 */
struct SsDispenseEntityEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The dispenser.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The armor or the shears.
     */
    SsItemStack item;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * What shearing drops.
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the drops.
     */
    const SsItemsOut *drops_out;
};

/**
 * `BLOCK_DISPENSE_LOOT` and `LOOT_GENERATE`.
 */
struct SsLootEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block (trial spawner, vault, container).
     */
    SsBlockPos pos;
    /**
     * The container entity, e.g. a chest minecart (`Uuid::NIL` for a block).
     */
    SsUuid entity;
    /**
     * The player behind it (`Uuid::NIL` for none).
     */
    SsUuid player;
    /**
     * The loot table, e.g. `minecraft:chests/simple_dungeon`.
     */
    SsStr loot_table;
    /**
     * The loot.
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the loot.
     */
    const SsItemsOut *drops_out;
};

/**
 * `GENERIC_GAME_EVENT`.
 */
struct SsGameSignalEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The game event, e.g. `minecraft:step`.
     */
    SsKey event;
    /**
     * Where it happened.
     */
    SsVec3 at;
    /**
     * The entity behind it (`Uuid::NIL` for none).
     */
    SsUuid entity;
    /**
     * How far it reaches in blocks; changeable (`GENERIC_GAME_EVENT`).
     */
    int32_t radius;
};

/**
 * `ENTITY_BLOCK_FORM`.
 */
struct SsEntityBlockFormEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state now.
     */
    SsBlockState old_state;
    /**
     * The state it gets.
     */
    SsBlockState new_state;
    /**
     * The entity.
     */
    SsUuid entity;
};

/**
 * `SCULK_BLOOM`.
 */
struct SsSculkBloomEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The catalyst.
     */
    SsBlockPos pos;
    /**
     * The charge it spreads; changeable.
     */
    int32_t charge;
};

/**
 * `VAULT_DISPLAY_ITEM`.
 */
struct SsBlockItemEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The item; changeable.
     */
    SsItemStack item;
};

/**
 * `VAULT_CHANGE_STATE`.
 */
struct SsPlayerBlockChangeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player behind it (`Uuid::NIL` for none).
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state now.
     */
    SsBlockState old_state;
    /**
     * The state it gets.
     */
    SsBlockState new_state;
};

/**
 * `BEACON_APPLY_EFFECT`.
 */
struct SsBeaconApplyEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The beacon.
     */
    SsBlockPos pos;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The effect.
     */
    SsKey effect;
    /**
     * Its amplifier; changeable.
     */
    int32_t amplifier;
    /**
     * Its duration in ticks; changeable.
     */
    int32_t duration;
    /**
     * Whether it is the primary effect.
     */
    SsBool primary;
};

/**
 * `BLOCK_BREAK_BLOCK`.
 */
struct SsBlockBreakBlockEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The broken block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The block that broke it.
     */
    SsBlockPos source;
    /**
     * The drops.
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the drops.
     */
    const SsItemsOut *drops_out;
};

/**
 * `BLOCK_BREAK_PROGRESS`.
 */
struct SsBreakProgressEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Who breaks it.
     */
    SsUuid entity;
    /**
     * The progress (0 to 1).
     */
    float progress;
};

/**
 * `BLOCK_PRE_DISPENSE`.
 */
struct SsPreDispenseEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The dispenser or dropper.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The stack in the slot.
     */
    SsItemStack item;
    /**
     * The slot.
     */
    int32_t slot;
};

/**
 * `PLAYER_SHEAR_BLOCK`.
 */
struct SsShearBlockEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The shears.
     */
    SsItemStack item;
    /**
     * The hand, one of `hand`.
     */
    uint32_t hand;
    /**
     * The drops.
     */
    SsItems_ItemStack drops;
    /**
     * Replaces the drops.
     */
    const SsItemsOut *drops_out;
};

/**
 * `TARGET_HIT`.
 */
struct SsTargetHitEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The target block.
     */
    SsBlockPos pos;
    /**
     * The projectile.
     */
    SsUuid projectile;
    /**
     * The side it hit, one of `face`.
     */
    uint32_t face;
    /**
     * The signal strength (1 to 15); changeable.
     */
    int32_t signal;
};

/**
 * `BLOCK_DESTROY`.
 */
struct SsBlockDestroyEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState old_state;
    /**
     * The state it gets.
     */
    SsBlockState new_state;
    /**
     * Whether it drops; changeable.
     */
    SsBool drops;
    /**
     * Whether the break effect plays; changeable.
     */
    SsBool effect;
};

/**
 * `COMPOST_ITEM`.
 */
struct SsCompostEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The composter.
     */
    SsBlockPos pos;
    /**
     * The villager (`Uuid::NIL` for a hopper).
     */
    SsUuid entity;
    /**
     * The item.
     */
    SsItemStack item;
    /**
     * Whether the level rises; changeable.
     */
    SsBool raise;
};

/**
 * `BLOCK_RECEIVE_GAME_EVENT`. Since 2.3.
 */
struct SsBlockGameEvent {
    /**
     * Header; cancellable: the block ignores the game event.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The listening block.
     */
    SsBlockPos pos;
    /**
     * The game event, e.g. the key of `minecraft:step`.
     */
    SsKey event;
    /**
     * The entity that caused it (zero for none).
     */
    SsUuid source;
};

/**
 * `INVENTORY_OPEN` and `INVENTORY_CLOSE`.
 */
struct SsMenuEvent {
    /**
     * Header; cancellable for opening.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The menu type, e.g. `minecraft:generic_9x3`.
     */
    SsStr menu_type;
    /**
     * The container id.
     */
    uint32_t container;
    /**
     * The title as a JSON text component.
     */
    SsStr title;
    /**
     * The block that opened it.
     */
    SsBlockPos pos;
    /**
     * Whether a block opened it.
     */
    SsBool has_pos;
    /**
     * Bits of `menu_flag`.
     */
    uint32_t flags;
};

/**
 * `INVENTORY_CLICK`.
 */
struct SsClickEvent {
    /**
     * Header; cancellable: nothing changes and the client is corrected.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The menu type (`minecraft:inventory` for its own).
     */
    SsStr menu_type;
    /**
     * The slot (`slot::OUTSIDE` outside).
     */
    int32_t slot;
    /**
     * The button.
     */
    int32_t button;
    /**
     * One of `click`.
     */
    uint32_t click;
    /**
     * The slot's stack.
     */
    SsItemStack item;
    /**
     * The cursor's stack.
     */
    SsItemStack cursor;
    /**
     * Bits of `menu_flag`.
     */
    uint32_t flags;
};

/**
 * `INVENTORY_DRAG`.
 */
struct SsDragEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The menu type.
     */
    SsStr menu_type;
    /**
     * The slots.
     */
    SsItems_i32 slots;
    /**
     * One of `drag_type`.
     */
    uint32_t drag;
    /**
     * The cursor's stack.
     */
    SsItemStack cursor;
    /**
     * Bits of `menu_flag`.
     */
    uint32_t flags;
};

/**
 * `CRAFT_PREPARE`.
 */
struct SsCraftPrepareEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The recipe, empty for none.
     */
    SsStr recipe;
    /**
     * The result; changeable (write another stack, which the host copies, or change
     * this one).
     */
    SsItemStack result;
};

/**
 * `CRAFT_ITEM`.
 */
struct SsCraftEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The recipe.
     */
    SsStr recipe;
    /**
     * The result.
     */
    SsItemStack result;
    /**
     * The click that takes it.
     */
    uint32_t click;
    /**
     * The click's button.
     */
    int32_t button;
};

/**
 * `ANVIL_PREPARE`.
 */
struct SsAnvilPrepareEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The result; changeable.
     */
    SsItemStack result;
    /**
     * The level cost; changeable.
     */
    int32_t cost;
    /**
     * The new name.
     */
    SsStr name;
};

/**
 * `FURNACE_SMELT`.
 */
struct SsSmeltEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The furnace.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The input.
     */
    SsItemStack input;
    /**
     * The result; changeable.
     */
    SsItemStack result;
};

/**
 * `FURNACE_BURN`.
 */
struct SsFuelBurnEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The furnace.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The fuel.
     */
    SsItemStack fuel;
    /**
     * The burn time in ticks; changeable.
     */
    int32_t burn_ticks;
};

/**
 * `FURNACE_EXTRACT`.
 */
struct SsFurnaceExtractEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The furnace.
     */
    SsBlockPos pos;
    /**
     * The stack taken.
     */
    SsItemStack item;
    /**
     * The experience; changeable.
     */
    int32_t experience;
};

/**
 * `INVENTORY_MOVE_ITEM`.
 */
struct SsItemMoveEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The source container's centre.
     */
    SsVec3 from;
    /**
     * The target container's centre.
     */
    SsVec3 to;
    /**
     * The hopper minecart (`Uuid::NIL` for a hopper).
     */
    SsUuid minecart;
    /**
     * The stack moved.
     */
    SsItemStack item;
};

/**
 * `ENCHANT_ITEM`.
 */
struct SsEnchantEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The enchanting table.
     */
    SsBlockPos pos;
    /**
     * The item.
     */
    SsItemStack item;
    /**
     * The level cost.
     */
    int32_t cost;
    /**
     * The enchantments as SNBT.
     */
    SsStr enchantments;
};

/**
 * `BREW`.
 */
struct SsBrewEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The brewing stand.
     */
    SsBlockPos pos;
    /**
     * The results.
     */
    SsItems_ItemStack results;
    /**
     * Replaces the results.
     */
    const SsItemsOut *results_out;
};

/**
 * Since 2.5. `PREPARE_RESULT`.
 */
struct SsResultPrepareEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The menu type, e.g. `minecraft:smithing`.
     */
    SsStr menu_type;
    /**
     * The result; changeable (write another stack, which the host copies, or change
     * this one).
     */
    SsItemStack result;
};

/**
 * One offer of an enchanting table (`EnchantPrepareEvent::offers`).
 */
struct SsEnchantOffer {
    /**
     * The enchantment shown as a hint (`key::NONE` for no offer).
     */
    SsKey enchantment;
    /**
     * Its level.
     */
    int32_t level;
    /**
     * The level cost (0 for no offer).
     */
    int32_t cost;
};

/**
 * Since 2.5. `ENCHANT_PREPARE`.
 */
struct SsEnchantPrepareEvent {
    /**
     * Header; cancellable: no offers.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The enchanting table.
     */
    SsBlockPos pos;
    /**
     * The item.
     */
    SsItemStack item;
    /**
     * The bookshelves around the table (at most 15).
     */
    int32_t bonus;
    /**
     * The three offers; changeable in place.
     */
    SsItemsMut_EnchantOffer offers;
};

/**
 * Since 2.5. `FURNACE_START_SMELT`, `CAMPFIRE_START` and `BREWING_START`.
 */
struct SsCookStartEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The block.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The item it starts on (a brewing stand's ingredient).
     */
    SsItemStack input;
    /**
     * The recipe, empty for brewing.
     */
    SsStr recipe;
    /**
     * The ticks it takes; changeable.
     */
    int32_t ticks;
};

/**
 * Since 2.5. `BREWING_FUEL`.
 */
struct SsBrewFuelEvent {
    /**
     * Header; cancellable: the fuel stays.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The brewing stand.
     */
    SsBlockPos pos;
    /**
     * The fuel.
     */
    SsItemStack fuel;
    /**
     * The brews it gives; changeable.
     */
    int32_t power;
    /**
     * Whether the fuel is used up; changeable.
     */
    SsBool consume;
};

/**
 * Since 2.5. `INVENTORY_PICKUP_ITEM`.
 */
struct SsContainerPickupEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The hopper's centre or the hopper minecart's position.
     */
    SsVec3 pos;
    /**
     * The hopper minecart (`Uuid::NIL` for a hopper).
     */
    SsUuid minecart;
    /**
     * The item entity.
     */
    SsUuid entity;
    /**
     * Its stack.
     */
    SsItemStack item;
};

/**
 * Since 2.5. `HOPPER_SEARCH`.
 */
struct SsHopperSearchEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The hopper.
     */
    SsBlockPos pos;
    /**
     * The block searched; changeable: the container of another block is used.
     */
    SsBlockPos search;
    /**
     * Bits of `hopper_search`; `hopper_search::FOUND` is changeable.
     */
    uint32_t flags;
};

/**
 * Since 2.5. `CRAFTER_CRAFT`.
 */
struct SsCrafterCraftEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The crafter.
     */
    SsBlockPos pos;
    /**
     * The recipe.
     */
    SsStr recipe;
    /**
     * The result; changeable.
     */
    SsItemStack result;
};

/**
 * Since 2.5. `INVENTORY_CREATIVE`.
 */
struct SsCreativeSlotEvent {
    /**
     * Header; cancellable: the client is corrected.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The slot of the inventory menu (-1 drops the stack).
     */
    int32_t slot;
    /**
     * The stack; changeable.
     */
    SsItemStack item;
};

/**
 * Since 2.5. `TRADE_SELECT`.
 */
struct SsTradeSelectEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The merchant (`Uuid::NIL` for a plugin's merchant).
     */
    SsUuid merchant;
    /**
     * The trade's index.
     */
    int32_t index;
};

/**
 * Since 2.5. `PLAYER_TRADE`.
 */
struct SsPlayerTradeEvent {
    /**
     * Header; cancellable: nothing is traded.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The merchant.
     */
    SsUuid merchant;
    /**
     * The trade's index.
     */
    int32_t index;
    /**
     * The trade as Vanilla's offer SNBT (`buy`, `buyB`, `sell`, `uses`, `maxUses`,
     * `rewardExp`, `xp`, `priceMultiplier`, `specialPrice`, `demand`).
     */
    SsStr trade;
    /**
     * Whether the trade gives experience; changeable.
     */
    SsBool reward_exp;
    /**
     * Whether the trade counts as a use; changeable.
     */
    SsBool increase_uses;
};

/**
 * Since 2.5. `VILLAGER_ACQUIRE_TRADE` and `VILLAGER_REPLENISH_TRADE`.
 */
struct SsTradeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The merchant.
     */
    SsUuid merchant;
    /**
     * Its type.
     */
    SsKey kind;
    /**
     * The trade's index (the next one for a new trade).
     */
    int32_t index;
    /**
     * The trade as Vanilla's offer SNBT (`PlayerTradeEvent::trade`).
     */
    SsStr trade;
    /**
     * Replaces the trade (offer SNBT).
     */
    const SsTextOut *trade_out;
};

/**
 * Since 2.5. `INVENTORY_SLOT_CHANGE` and `ARMOR_CHANGE`.
 */
struct SsSlotChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The slot of the inventory menu (armour: 5 head to 8 feet).
     */
    int32_t slot;
    /**
     * The stack before.
     */
    SsItemStack old_item;
    /**
     * The stack now.
     */
    SsItemStack new_item;
    /**
     * Whether the change triggers advancements (`INVENTORY_SLOT_CHANGE`); changeable.
     */
    SsBool advancements;
};

/**
 * Since 2.5. `RECIPE_DISCOVER`.
 */
struct SsRecipeDiscoverEvent {
    /**
     * Header; cancellable: the recipe stays locked.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The recipe.
     */
    SsStr recipe;
    /**
     * Whether the client shows a toast; changeable.
     */
    SsBool notify;
};

/**
 * Since 2.5. `MENU_SELECT`.
 */
struct SsMenuSelectEvent {
    /**
     * Header; cancellable: the selection stays.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The menu type (`minecraft:stonecutter` or `minecraft:loom`).
     */
    SsStr menu_type;
    /**
     * The index selected.
     */
    int32_t index;
    /**
     * The recipe or banner pattern selected.
     */
    SsStr key;
    /**
     * Replaces the selection with another recipe or pattern of the menu's list.
     */
    const SsTextOut *key_out;
};

/**
 * Since 2.5. `BEACON_EFFECT`.
 */
struct SsBeaconEffectEvent {
    /**
     * Header; cancellable: nothing changes and the payment stays.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The beacon.
     */
    SsBlockPos pos;
    /**
     * The primary effect (`key::NONE` for none); changeable.
     */
    SsKey primary;
    /**
     * The secondary effect; changeable.
     */
    SsKey secondary;
    /**
     * Whether the payment item is used up; changeable.
     */
    SsBool consume;
};

/**
 * Since 2.5. `BUNDLE_SELECT`.
 */
struct SsBundleSelectEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The slot of the open menu holding the bundle.
     */
    int32_t slot;
    /**
     * The bundle.
     */
    SsItemStack bundle;
    /**
     * The index selected before (-1 for none).
     */
    int32_t previous;
    /**
     * The index selected (-1 for none); changeable.
     */
    int32_t selected;
};

/**
 * Since 2.5. `ANVIL_DAMAGE`.
 */
struct SsAnvilDamageEvent {
    /**
     * Header; cancellable: the anvil stays as it is.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The anvil.
     */
    SsBlockPos pos;
    /**
     * Its state.
     */
    SsBlockState state;
    /**
     * The state it gets: 0 undamaged, 1 chipped, 2 damaged, 3 breaks; changeable.
     */
    int32_t damage;
};

/**
 * Since 2.5. `LECTERN_TAKE`, `LECTERN_INSERT` and `LECTERN_PAGE`.
 */
struct SsLecternEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The lectern.
     */
    SsBlockPos pos;
    /**
     * The book; changeable for `LECTERN_INSERT`.
     */
    SsItemStack book;
    /**
     * The page shown.
     */
    int32_t page;
    /**
     * The page turned to (`LECTERN_PAGE`); changeable.
     */
    int32_t new_page;
};

/**
 * Since 2.5. `VEHICLE_DAMAGE` and `VEHICLE_DESTROY`.
 */
struct SsVehicleDamageEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The vehicle.
     */
    SsUuid vehicle;
    /**
     * The entity responsible (`Uuid::NIL` for none).
     */
    SsUuid attacker;
    /**
     * The damage type, e.g. `minecraft:player_attack`.
     */
    SsKey damage_type;
    /**
     * The damage; changeable for `VEHICLE_DAMAGE`.
     */
    double damage;
};

/**
 * Since 2.5. `VEHICLE_MOVE`.
 */
struct SsVehicleMoveEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The vehicle.
     */
    SsUuid vehicle;
    /**
     * Where it was at the start of the tick.
     */
    SsLocation from;
    /**
     * Where it is now.
     */
    SsLocation to;
};

/**
 * Since 2.5. `VEHICLE_BLOCK_COLLISION`.
 */
struct SsVehicleBlockEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The vehicle.
     */
    SsUuid vehicle;
    /**
     * The block it ran into.
     */
    SsBlockPos pos;
    /**
     * Its velocity before the collision, in blocks per tick.
     */
    SsVec3 velocity;
};

/**
 * Since 2.5. `VEHICLE_ENTITY_COLLISION`.
 */
struct SsVehicleCollisionEvent {
    /**
     * Header; cancellable: neither push nor pick-up.
     */
    SsEventHeader header;
    /**
     * The vehicle.
     */
    SsUuid vehicle;
    /**
     * The entity.
     */
    SsUuid entity;
    /**
     * Bits of `vehicle_collision`.
     */
    uint32_t flags;
};

/**
 * `CHUNK_LOAD` and `CHUNK_UNLOAD`.
 */
struct SsChunkEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Chunk X.
     */
    int32_t x;
    /**
     * Chunk Z.
     */
    int32_t z;
    /**
     * Whether it was generated now (loading).
     */
    SsBool generated;
};

/**
 * `CHUNKS_SAVED`. Since 2.12.
 */
struct SsChunksSavedEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The chunks, each packed as `x & 0xffffffff | z << 32` (Vanilla's
     * `ChunkPos.toLong`). A capture (`chunks.capture`) taken in the handler reads
     * them at least as new as they were saved.
     */
    SsItems_i64 chunks;
};

/**
 * `WORLD_SAVE`.
 */
struct SsWorldEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
};

/**
 * `WEATHER_CHANGE`.
 */
struct SsWeatherChangeEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The new weather (`worlds::weather`).
     */
    uint32_t to;
    /**
     * The old weather.
     */
    uint32_t from;
    /**
     * Since 2.17. Why, one of `weather_cause`.
     */
    uint32_t cause;
    /**
     * Since 2.17. The thunder flag before and now (`weather_thunder`).
     */
    uint32_t thunder;
};

/**
 * `TIME_SKIP`.
 */
struct SsTimeSkipEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The ticks skipped; changeable.
     */
    int64_t ticks;
    /**
     * Since 2.7. One of `time_skip_reason`.
     */
    uint32_t reason;
};

/**
 * `PORTAL_CREATE`.
 */
struct SsPortalCreateEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The portal's lowest corner.
     */
    SsBlockPos pos;
    /**
     * The entity whose travel created it (`Uuid::NIL` when fire lit it).
     */
    SsUuid entity;
};

/**
 * `WORLD_LOAD` and `WORLD_UNLOAD`.
 */
struct SsWorldLoadEvent {
    /**
     * Header; cancellable for unloading: it stays loaded.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Its dimension key.
     */
    SsStr dimension;
    /**
     * Its folder.
     */
    SsStr folder;
    /**
     * Whether its chunks are saved (unloading).
     */
    SsBool save;
};

/**
 * `WORLD_OVERLOAD`.
 */
struct SsOverloadEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The new level (0: no load shed).
     */
    uint32_t level;
    /**
     * The old level.
     */
    uint32_t previous;
    /**
     * The smoothed tick time in milliseconds.
     */
    double mspt;
    /**
     * What the level sheds.
     */
    SsStr sheds;
};

/**
 * `SPAWN_CHANGE`.
 */
struct SsSpawnChangeEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The old spawn point.
     */
    SsLocation from;
    /**
     * The new spawn point.
     */
    SsLocation to;
};

/**
 * `DIFFICULTY_CHANGE`.
 */
struct SsDifficultyEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The new difficulty (0 peaceful to 3 hard).
     */
    uint32_t difficulty;
    /**
     * The old difficulty.
     */
    uint32_t previous;
    /**
     * Since 2.17. Whether a command (`difficulty`) changed it.
     */
    SsBool by_command;
    /**
     * Since 2.17. The player who ran the command (`Uuid::NIL` for the console and
     * others).
     */
    SsUuid player;
};

/**
 * `GAME_RULE_CHANGE`.
 */
struct SsGameRuleEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The player that changed it (`Uuid::NIL` for the console and others).
     */
    SsUuid player;
    /**
     * The rule, e.g. `minecraft:keep_inventory`.
     */
    SsStr rule;
    /**
     * The new value as text.
     */
    SsStr value;
    /**
     * Replaces the value (plain text).
     */
    const SsTextOut *value_out;
};

/**
 * `BORDER_SIZE_CHANGE`, `BORDER_SIZE_FINISH` and `BORDER_CENTER_CHANGE`.
 */
struct SsBorderEvent {
    /**
     * Header; cancellable where the kind says so.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The size before.
     */
    double old_size;
    /**
     * The size after; changeable (`BORDER_SIZE_CHANGE`).
     */
    double new_size;
    /**
     * How long the change takes in ticks (0: at once); changeable
     * (`BORDER_SIZE_CHANGE`).
     */
    int64_t duration;
    /**
     * The center before (X).
     */
    double old_x;
    /**
     * The center before (Z).
     */
    double old_z;
    /**
     * The center after (X); changeable (`BORDER_CENTER_CHANGE`).
     */
    double new_x;
    /**
     * The center after (Z); changeable (`BORDER_CENTER_CHANGE`).
     */
    double new_z;
};

/**
 * `LIGHTNING_STRIKE`.
 */
struct SsLightningEvent {
    /**
     * Header; cancellable.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The bolt (not in the world yet).
     */
    SsUuid bolt;
    /**
     * Where it strikes.
     */
    SsVec3 pos;
    /**
     * Whether it is only an effect (no fire, no damage).
     */
    SsBool visual;
    /**
     * One of `lightning_cause`.
     */
    uint32_t cause;
};

/**
 * `RAID_TRIGGER`, `RAID_SPAWN_WAVE`, `RAID_FINISH` and `RAID_STOP`.
 */
struct SsRaidEvent {
    /**
     * Header; cancellable for `RAID_TRIGGER`.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * The raid's id.
     */
    int32_t raid;
    /**
     * Its center.
     */
    SsBlockPos center;
    /**
     * The player that triggered it (`RAID_TRIGGER`).
     */
    SsUuid player;
    /**
     * The wave's leader (`RAID_SPAWN_WAVE`; `Uuid::NIL` for none).
     */
    SsUuid leader;
    /**
     * The wave's raiders (`RAID_SPAWN_WAVE`) or the heroes (`RAID_FINISH`).
     */
    SsItems_Uuid entities;
    /**
     * One of `raid_stop_reason` (`RAID_STOP`).
     */
    uint32_t reason;
};

/**
 * `BEDROCK_FORM_RESPONSE`.
 */
struct SsFormResponseEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player (its Java UUID).
     */
    SsUuid player;
    /**
     * The form's id from `bedrock.send_form`.
     */
    uint32_t form;
    /**
     * Whether the player closed the form without an answer (`data` is empty).
     */
    SsBool closed;
    /**
     * The client's answer as JSON text, as the Bedrock form protocol defines it.
     */
    SsStr data;
};

/**
 * `VOICE_CONNECTED`, `VOICE_DISCONNECTED` and `VOICE_SPEAK`. Since 2.13.
 */
struct SsVoiceEvent {
    /**
     * Header; cancellable for `VOICE_SPEAK` only.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * `VOICE_SPEAK`: whether the player whispers (the shorter whisper distance).
     */
    SsBool whispering;
};

/**
 * `PLAYER_CLIENT_OPTIONS`. Since 2.3.
 */
struct SsClientOptionsEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The language, e.g. `en_us`.
     */
    SsStr locale;
    /**
     * The view distance in chunks.
     */
    int32_t view_distance;
    /**
     * The chat visibility, Vanilla's id: 0 full, 1 system messages only, 2 hidden.
     */
    uint32_t chat_visibility;
    /**
     * Whether chat colors are shown.
     */
    SsBool chat_colors;
    /**
     * The shown skin parts, Vanilla's bit mask (cape 1, jacket 2, left sleeve 4,
     * right sleeve 8, left pants 16, right pants 32, hat 64).
     */
    uint32_t skin_parts;
    /**
     * The main hand, Vanilla's id: 0 left, 1 right.
     */
    uint32_t main_hand;
    /**
     * Whether text filtering is on.
     */
    SsBool text_filtering;
    /**
     * Whether the player may be listed in the server list's player sample.
     */
    SsBool server_listings;
    /**
     * The particle status, Vanilla's id: 0 all, 1 decreased, 2 minimal.
     */
    uint32_t particle_status;
};

/**
 * `PLAYER_CLIENT_LOADED`. Since 2.3.
 */
struct SsClientLoadedEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Whether the server stopped waiting for the client (no `player_loaded` in time).
     */
    SsBool timed_out;
};

/**
 * `PLAYER_INPUT`. Since 2.3.
 */
struct SsInputEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The keys held now (`input_key` bits).
     */
    uint32_t keys;
};

/**
 * `PLAYER_ARM_SWING`. Since 2.3.
 */
struct SsArmSwingEvent {
    /**
     * Header; cancellable: nobody sees the swing.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The hand, one of `hand`.
     */
    uint32_t hand;
};

/**
 * `PLAYER_USE_UNKNOWN_ENTITY`. Since 2.3.
 */
struct SsUnknownEntityEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The entity id the client sent (no entity of the server has it, e.g. one a
     * plugin only sent to the client).
     */
    int32_t entity_id;
    /**
     * Whether the player attacked it (else it interacted).
     */
    SsBool attack;
    /**
     * The hand, one of `hand` (the main hand for an attack).
     */
    uint32_t hand;
    /**
     * Where the player clicked, relative to the entity's position; zero for an attack.
     */
    SsVec3 point;
};

/**
 * `PLAYER_RECIPE_BOOK_SETTINGS`. Since 2.3.
 */
struct SsRecipeBookSettingsEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * The book, Vanilla's id: 0 crafting, 1 furnace, 2 blast furnace, 3 smoker.
     */
    uint32_t book;
    /**
     * Whether the book is open.
     */
    SsBool open;
    /**
     * Whether it shows only craftable recipes.
     */
    SsBool filtering;
};

/**
 * `PLAYER_CONNECTION_CLOSE`. Since 2.3.
 */
struct SsConnectionCloseEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Its IP address.
     */
    SsStr address;
};

/**
 * `PLAYER_SPAWN_LOCATION`. Since 2.3.
 */
struct SsSpawnLocationEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Whether the server has no saved data of the player (its first join).
     */
    SsBool new_player;
    /**
     * Where the player appears: its saved place, else the world spawn (a new player
     * then lands around it); changeable (a new player lands exactly there).
     */
    SsLocation location;
};

/**
 * `SERVER_COMMAND`. Since 2.3.
 */
struct SsServerCommandEvent {
    /**
     * Header; cancellable: the command does not run.
     */
    SsEventHeader header;
    /**
     * Who runs it, one of `command_sender`.
     */
    uint32_t sender;
    /**
     * The command line without `/`.
     */
    SsStr command;
    /**
     * Replaces the command line that runs (plain).
     */
    const SsTextOut *command_out;
    /**
     * Since 2.15. The address of the RCON client (`host:port`), empty for the console;
     * read it only when the header's size covers it.
     */
    SsStr address;
};

/**
 * `UNKNOWN_COMMAND`. Since 2.3.
 */
struct SsUnknownCommandEvent {
    /**
     * Header (not cancellable).
     */
    SsEventHeader header;
    /**
     * The player who ran it; nil for the console.
     */
    SsUuid player;
    /**
     * The command line without `/`.
     */
    SsStr command;
    /**
     * The error message as a JSON text component.
     */
    SsStr message;
    /**
     * Replaces the error message; an empty text sends none.
     */
    const SsTextOut *message_out;
};

/**
 * Since 2.9. `SERVER_MAINTENANCE`.
 */
struct SsMaintenanceEvent {
    /**
     * Header; cancellable: the mode stays as it is.
     */
    SsEventHeader header;
    /**
     * Whether maintenance mode turns on (off: false).
     */
    SsBool on;
    /**
     * The reason (plain text; empty for none).
     */
    SsStr reason;
};

/**
 * Since 2.9. `SERVER_RESTART_SCHEDULE` and `SERVER_RESTART_CANCEL`.
 */
struct SsRestartEvent {
    /**
     * Header; cancellable for `SERVER_RESTART_SCHEDULE`: no restart is scheduled.
     */
    SsEventHeader header;
    /**
     * Seconds until the restart (`SERVER_RESTART_CANCEL`: those that were left).
     */
    uint32_t seconds;
    /**
     * The reason (plain text; empty for none).
     */
    SsStr reason;
};

/**
 * Since 2.9. `SERVER_BACKUP_START` and `SERVER_BACKUP_FINISH`.
 */
struct SsBackupEvent {
    /**
     * Header; cancellable for `SERVER_BACKUP_START`: no backup is made.
     */
    SsEventHeader header;
    /**
     * The archive (`SERVER_BACKUP_FINISH`); empty until then and when it failed.
     */
    SsStr path;
    /**
     * Whether the archive was written (`SERVER_BACKUP_FINISH`).
     */
    SsBool ok;
};

/**
 * Since 2.9. `WORLD_PREGEN_START` and `WORLD_PREGEN_FINISH`.
 */
struct SsPregenEvent {
    /**
     * Header; cancellable for `WORLD_PREGEN_START`: nothing is generated.
     */
    SsEventHeader header;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Chunk X of the center.
     */
    int32_t center_x;
    /**
     * Chunk Z of the center.
     */
    int32_t center_z;
    /**
     * Radius in chunks: the square of `2 * radius + 1` chunks on each side.
     */
    int32_t radius;
    /**
     * Chunks done (`WORLD_PREGEN_FINISH`; at the start those done before a restart).
     */
    uint64_t chunks;
    /**
     * Whether every chunk is done (`WORLD_PREGEN_FINISH`; false when cancelled).
     */
    SsBool finished;
};

/**
 * Since 2.9. `PLAYER_VANISH`.
 */
struct SsVanishEvent {
    /**
     * Header; cancellable: the player stays as it is.
     */
    SsEventHeader header;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Whether it vanishes (false: it is shown again).
     */
    SsBool vanished;
};

/**
 * One node of a command tree.
 */
struct SsCommandNode {
    /**
     * Index of the parent in the node array, or `node_index::ROOT`. Parents come
     * first.
     */
    uint32_t parent;
    /**
     * One of `node`.
     */
    uint32_t kind;
    /**
     * The literal, or the argument's name.
     */
    SsStr name;
    /**
     * One of `arg` (arguments only).
     */
    uint32_t arg_type;
    /**
     * Non-zero when `min` applies.
     */
    SsBool has_min;
    /**
     * Lower bound of numeric arguments.
     */
    double min;
    /**
     * Non-zero when `max` applies.
     */
    SsBool has_max;
    /**
     * Upper bound of numeric arguments.
     */
    double max;
    /**
     * Permission level needed (0 = everyone .. 4 = owners).
     */
    uint32_t level;
    /**
     * Permission node needed besides the level; empty for none.
     */
    SsStr permission;
    /**
     * The plugin's number of the command that runs when the input ends here; 0 = none.
     */
    uint32_t executes;
    /**
     * The plugin's number of the suggestion provider of this argument; 0 = none.
     */
    uint32_t suggests;
};

/**
 * A command tree to add to the server's command tree.
 */
struct SsCommandSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The nodes.
     */
    SsItems_CommandNode nodes;
    /**
     * Runs the commands of this tree.
     */
    SsCommandFn execute;
    /**
     * Answers the suggestion providers of this tree.
     */
    SsSuggestFn suggest;
    /**
     * Passed to `execute` and `suggest`; never freed (commands live as long as the
     * server).
     */
    void *user;
};

/**
 * Who runs a command.
 */
struct SsSender {
    /**
     * One of `sender`.
     */
    uint32_t kind;
    /**
     * The player or entity (`PLAYER`, `ENTITY`).
     */
    SsUuid entity;
    /**
     * The sender's world, `WorldHandle::NONE` for the console.
     */
    SsWorldHandle world;
    /**
     * The sender's position.
     */
    SsVec3 pos;
};

/**
 * A parsed command argument.
 */
struct SsCommandArg {
    /**
     * The argument's name.
     */
    SsStr name;
    /**
     * One of `arg`.
     */
    uint32_t kind;
    /**
     * Integer and boolean values.
     */
    int64_t integer;
    /**
     * Float values.
     */
    double number;
    /**
     * String values.
     */
    SsStr text;
    /**
     * Block positions.
     */
    SsBlockPos pos;
    /**
     * Positions and rotations (`VEC3`, `ROTATION`).
     */
    SsVec3 vec;
    /**
     * Players and entities selected (`PLAYER`, `PLAYERS`, `ENTITY`, `ENTITIES`).
     */
    SsItems_Uuid entities;
};

/**
 * A command to run.
 */
struct SsCommandInvocation {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The plugin's number of the command (`CommandNode::executes`).
     */
    uint32_t command;
    /**
     * Who runs it.
     */
    SsSender sender;
    /**
     * The whole command line without `/`.
     */
    SsStr line;
    /**
     * The arguments.
     */
    SsItems_CommandArg args;
};

/**
 * What a command `Commands::run` ran ended with.
 */
struct SsCommandResult {
    /**
     * Non-zero when the line's first word names a command the sender may use.
     */
    SsBool known;
    /**
     * Non-zero when the whole line parsed (else it did not run; the sender got the
     * error).
     */
    SsBool parsed;
    /**
     * The number of its successful results (more than one through `execute` forks).
     */
    int32_t successes;
    /**
     * The sum of its result values (what `execute store result` stores of one result).
     */
    int32_t result;
};

/**
 * (2.2) A top-level command of the server's own tree.
 */
struct SsServerCommand {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name, e.g. `teleport`, `tp` or `minecraft:version`.
     */
    SsStr name;
    /**
     * The permission node a permission provider decides it by, e.g.
     * `minecraft.command.teleport` (also for its alias `tp`); empty for none.
     */
    SsStr permission;
    /**
     * The permission level needed when no provider decides (0 = everyone .. 4 = owners).
     */
    uint32_t level;
    /**
     * Non-zero for an alias that redirects to another command.
     */
    SsBool alias;
};

/**
 * A request for suggestions of a custom provider.
 */
struct SsSuggestRequest {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The plugin's number of the provider (`CommandNode::suggests`).
     */
    uint32_t provider;
    /**
     * Who asks.
     */
    SsSender sender;
    /**
     * The text of the argument typed so far.
     */
    SsStr remaining;
    /**
     * The arguments parsed before this one.
     */
    SsItems_CommandArg args;
};

/**
 * A title for `send_title`.
 */
struct SsTitleSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The title; empty for none.
     */
    SsText title;
    /**
     * The subtitle; empty for none.
     */
    SsText subtitle;
    /**
     * Ticks to fade in.
     */
    int32_t fade_in_ticks;
    /**
     * Ticks to stay.
     */
    int32_t stay_ticks;
    /**
     * Ticks to fade out.
     */
    int32_t fade_out_ticks;
};

/**
 * A sound for `play_sound`.
 */
struct SsSoundSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The sound event, e.g. `minecraft:entity.experience_orb.pickup` (also sounds of
     * resource packs).
     */
    SsStr sound;
    /**
     * One of `sound_source`.
     */
    uint32_t source;
    /**
     * Where it plays.
     */
    SsVec3 pos;
    /**
     * Volume (1 is normal; above 1 widens its range).
     */
    float volume;
    /**
     * Pitch, 0.5 to 2.
     */
    float pitch;
    /**
     * Seed of the sound's variant choice.
     */
    int64_t seed;
};

/**
 * Particles for `spawn_particle`.
 */
struct SsParticleSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The particle as `/particle` takes it: its id with options as SNBT, e.g.
     * `minecraft:dust{color:[1.0,0.0,0.0],scale:1.0}`.
     */
    SsStr particle;
    /**
     * Where they appear.
     */
    SsVec3 pos;
    /**
     * The spread on each axis (with `count` 0: the direction of motion).
     */
    SsVec3 delta;
    /**
     * Speed.
     */
    float speed;
    /**
     * Count (0: one particle moving along `delta`).
     */
    int32_t count;
    /**
     * Non-zero to show them up to 512 blocks away (`force`), else 32.
     */
    SsBool force;
};

/**
 * What the server knows about an online player (`info`).
 */
struct SsPlayerInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its world.
     */
    SsWorldHandle world;
    /**
     * Its game mode, one of `game_mode`.
     */
    uint32_t game_mode;
    /**
     * Its operator level, 0 for none.
     */
    uint32_t op_level;
    /**
     * Its latency in milliseconds, as the player list shows it.
     */
    int32_t ping;
};

/**
 * What the server knows about an online player's client (`client`).
 */
struct SsClientInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `client_edition`.
     */
    uint32_t edition;
    /**
     * The Java protocol version the client speaks (older ones through the multi-version
     * layer); for Bedrock clients the server's own, which the frontend speaks for them.
     */
    int32_t protocol;
    /**
     * `client_flag` bits.
     */
    uint32_t flags;
    /**
     * One of `input_mode` (Bedrock clients only).
     */
    uint32_t input_mode;
    /**
     * The Bedrock client's `DeviceOS` number, 0 for Java clients.
     */
    int32_t device_os;
    /**
     * Its game version's name, e.g. `1.20.4` or a Bedrock version such as `1.26.60`.
     */
    SsStr version;
    /**
     * The brand it sent (`minecraft:brand`, e.g. `vanilla`); empty when it sent none.
     */
    SsStr brand;
    /**
     * Its address (`ip:port`, an IPv6 address in brackets; behind a forwarding proxy
     * the forwarded one).
     */
    SsStr address;
    /**
     * Since 2.8. The host and port the client connected to as its handshake named
     * them (`host:port`, Paper's `getVirtualHost`), empty when unknown; present when
     * `size` covers it.
     */
    SsStr virtual_host;
};

/**
 * A player's movement state as the server holds it (`state`). Fields marked
 * "detailed" are only filled with `player_flag::DETAILED`.
 */
struct SsPlayerState {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * `player_flag` bits.
     */
    uint32_t flags;
    /**
     * Position of the feet.
     */
    SsVec3 pos;
    /**
     * The bounding box at `pos` in its current pose.
     */
    SsAabb bounds;
    /**
     * Motion in blocks per tick (`getDeltaMovement`).
     */
    SsVec3 velocity;
    /**
     * Yaw in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
    /**
     * Detailed: the distance fallen since it last stood on the ground.
     */
    double fall_distance;
    /**
     * Detailed: the attack strength an attack would have now, 0 to 1
     * (`getAttackStrengthScale(0.5)`).
     */
    float attack_strength;
    /**
     * Detailed: `input_key` bits of the client's last `player_input`.
     */
    uint32_t input;
    /**
     * Detailed: the id of the teleport the client has not confirmed yet, -1 for none.
     */
    int32_t teleport_id;
};

/**
 * Since 2.4. A block one player sees instead of the world's (`send_block_changes`).
 */
struct SsBlockChange {
    /**
     * Where.
     */
    SsBlockPos pos;
    /**
     * The state it shows.
     */
    SsBlockState state;
};

/**
 * Since 2.4. A sign one player sees (`send_sign`).
 */
struct SsSignSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The lines of the front, up to four (missing ones are empty).
     */
    SsItems_Text front;
    /**
     * The lines of the back, up to four.
     */
    SsItems_Text back;
    /**
     * The dye colour of the text of both sides, e.g. `red`; empty for `black`.
     */
    SsStr color;
    /**
     * `sign_flag` bits.
     */
    uint32_t flags;
};

/**
 * Since 2.4. An equipment slot as one player sees it (`send_equipment`).
 */
struct SsEquipmentItem {
    /**
     * One of `equipment_slot`.
     */
    uint32_t slot;
    /**
     * The stack it shows (the host copies it).
     */
    SsItemStack stack;
};

/**
 * Since 2.4. A resource pack the client loads (`push_resource_pack`).
 */
struct SsResourcePackSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The pack's id: a pack with the same id replaces it.
     */
    SsUuid id;
    /**
     * Where the client downloads it.
     */
    SsStr url;
    /**
     * Its SHA-1 as 40 hexadecimal digits; empty for none.
     */
    SsStr hash;
    /**
     * The text of the prompt; empty for the client's own.
     */
    SsText prompt;
    /**
     * Non-zero when the player must accept it (declining disconnects).
     */
    SsBool required;
};

/**
 * Since 2.5. When a player played (`play_times`), in milliseconds since the Unix
 * epoch, 0 for unknown; kept in its saved data as Bukkit servers keep them.
 */
struct SsPlayTimes {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Non-zero when the server had saved data of the player before its current (for an
     * offline player: last) join (`hasPlayedBefore`).
     */
    SsBool played_before;
    /**
     * Its first join; for a new player its current join.
     */
    int64_t first_played;
    /**
     * The last save of its data before its current join (for an offline player: the
     * last one).
     */
    int64_t last_played;
    /**
     * Its current (for an offline player: last) join.
     */
    int64_t last_login;
    /**
     * The last time it was online: now for an online player, when it left for an
     * offline one.
     */
    int64_t last_seen;
};

/**
 * Since 2.9. Where an online player is (`position`, `positions`), as its world
 * published it at the end of its last tick.
 */
struct SsPlayerPosition {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Its world.
     */
    SsWorldHandle world;
    /**
     * Its position (feet).
     */
    SsVec3 pos;
    /**
     * Its eye position.
     */
    SsVec3 eye;
    /**
     * Yaw in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
    /**
     * Bits of `position_flag`.
     */
    uint32_t flags;
};

/**
 * A team of the main scoreboard (`team`): its options as `/team modify` takes them.
 */
struct SsTeamInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * The display name as JSON text.
     */
    SsStr display_name;
    /**
     * The prefix as JSON text.
     */
    SsStr prefix;
    /**
     * The suffix as JSON text.
     */
    SsStr suffix;
    /**
     * The colour name, or `reset`.
     */
    SsStr color;
    /**
     * Friendly fire.
     */
    SsBool friendly_fire;
    /**
     * Members see invisible members.
     */
    SsBool see_friendly_invisibles;
    /**
     * `nametagVisibility`.
     */
    SsStr nametag_visibility;
    /**
     * `deathMessageVisibility`.
     */
    SsStr death_message_visibility;
    /**
     * `collisionRule`.
     */
    SsStr collision_rule;
    /**
     * The members in join order (names, or entity UUIDs as text).
     */
    SsItems_Str members;
};

/**
 * An objective of the main scoreboard (`objectives`). Since 2.1.
 */
struct SsObjectiveInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Its criterion, e.g. `dummy`.
     */
    SsStr criterion;
    /**
     * The display name as JSON text.
     */
    SsStr display;
    /**
     * One of `render_type`.
     */
    uint32_t render_type;
    /**
     * One of `number_format`.
     */
    uint32_t number_format;
    /**
     * The number format's value as JSON text; empty for none.
     */
    SsStr format_value;
    /**
     * The display slots (`display_slot`) that show it.
     */
    SsItems_u32 slots;
};

/**
 * A score of an objective (`scores`). Since 2.1.
 */
struct SsScoreInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The holder.
     */
    SsStr holder;
    /**
     * The value.
     */
    int32_t value;
    /**
     * Locked (`trigger` objectives).
     */
    SsBool locked;
    /**
     * The display name override as JSON text; empty for none.
     */
    SsStr display;
    /**
     * One of `number_format`.
     */
    uint32_t number_format;
    /**
     * The number format's value as JSON text; empty for none.
     */
    SsStr format_value;
};

/**
 * A boss bar's state (`get`, `set`).
 */
struct SsBossBarState {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The value, 0 to `max`.
     */
    int32_t value;
    /**
     * The maximum, at least 1.
     */
    int32_t max;
    /**
     * One of `bossbar_color`.
     */
    uint32_t color;
    /**
     * One of `bossbar_style`.
     */
    uint32_t style;
    /**
     * Visible.
     */
    SsBool visible;
};

/**
 * A boss bar with its name and players (`info`).
 */
struct SsBossBarInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its key.
     */
    SsStr key;
    /**
     * Its name as JSON text.
     */
    SsStr name;
    /**
     * Its state.
     */
    SsBossBarState state;
    /**
     * The players it is shown to.
     */
    SsItems_Uuid players;
};

/**
 * The boss bar of an entity (`entity_bar`, `set_entity_bar`). Since 2.1.
 */
struct SsEntityBarState {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its progress, 0 to 1.
     */
    float progress;
    /**
     * One of `bossbar_color`.
     */
    uint32_t color;
    /**
     * One of `bossbar_style`.
     */
    uint32_t style;
    /**
     * `bossbar_flag` bits.
     */
    uint32_t flags;
    /**
     * Visible.
     */
    SsBool visible;
};

/**
 * The boss bar of an entity with its name and players (`entity_bar`). Since 2.1.
 */
struct SsEntityBarInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name as JSON text.
     */
    SsStr name;
    /**
     * Its state.
     */
    SsEntityBarState state;
    /**
     * The players it is shown to.
     */
    SsItems_Uuid players;
};

/**
 * What `stats` reports.
 */
struct SsServerStats {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The server's tick count.
     */
    uint64_t tick;
    /**
     * Average milliseconds per tick over the last 100 ticks.
     */
    double mspt;
    /**
     * Ticks per second over the last 100 ticks (at most the tick rate).
     */
    double tps;
    /**
     * The tick rate (20 unless changed with `/tick rate`).
     */
    double tick_rate;
    /**
     * Online players.
     */
    uint32_t online;
    /**
     * The player limit.
     */
    uint32_t max_players;
};

/**
 * An entry of an access list (`access_set`).
 */
struct SsAccessEntry {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `access_list`.
     */
    uint32_t list;
    /**
     * The player (`Uuid::NIL` for `IP_BAN`).
     */
    SsUuid player;
    /**
     * The player's name, or the IP address for `IP_BAN`.
     */
    SsStr name;
    /**
     * The reason of a ban; empty for none.
     */
    SsStr reason;
};

/**
 * Where `damage` comes from (Vanilla's `DamageSource`). Since 2.3.
 */
struct SsDamageSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The damage type (`minecraft:damage_type`); `key::NONE`: `minecraft:generic`.
     */
    SsKey kind;
    /**
     * The responsible entity (`causingEntity`), nil for none.
     */
    SsUuid causing;
    /**
     * The entity that hit (`directEntity`), nil for none.
     */
    SsUuid direct;
    /**
     * Whether `pos` is set.
     */
    uint32_t has_pos;
    /**
     * Where it came from (`sourcePosition`), else the direct entity's position.
     */
    SsVec3 pos;
};

/**
 * An entity to spawn (`spawn`).
 */
struct SsSpawnSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its type, e.g. the key of `minecraft:zombie`.
     */
    SsKey kind;
    /**
     * Where.
     */
    SsVec3 pos;
    /**
     * Yaw in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
    /**
     * Data as `/summon` takes it (SNBT); empty for none.
     */
    SsStr nbt;
};

/**
 * An entity as `in_box` reports it.
 */
struct SsEntityInfo {
    /**
     * Its UUID.
     */
    SsUuid uuid;
    /**
     * Its position.
     */
    SsVec3 pos;
    /**
     * Yaw in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
    /**
     * Its type.
     */
    SsKey kind;
};

/**
 * An attribute's base and its value with modifiers.
 */
struct SsAttributeValue {
    /**
     * The base value.
     */
    double base;
    /**
     * The value with every modifier.
     */
    double value;
};

/**
 * An attribute modifier.
 */
struct SsAttributeModifier {
    /**
     * Its id (`namespace:path`; without a namespace the plugin's id).
     */
    SsStr id;
    /**
     * Its amount.
     */
    double amount;
    /**
     * One of `attribute_op`.
     */
    uint32_t operation;
};

/**
 * An effect to give (`add_effect`).
 */
struct SsEffectSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The effect, e.g. the key of `minecraft:speed`.
     */
    SsKey effect;
    /**
     * Duration in ticks (-1: infinite).
     */
    int32_t duration_ticks;
    /**
     * Amplifier (0 is level I).
     */
    int32_t amplifier;
    /**
     * Bits of `effect_flag`.
     */
    uint32_t flags;
};

/**
 * Since 2.2. An action of an entity (`Entities::act`).
 */
struct SsActionSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `entity_action`.
     */
    uint32_t action;
    /**
     * The number the action takes, 0 otherwise.
     */
    int64_t arg;
    /**
     * The entity the action is aimed at, `Uuid::NIL` otherwise.
     */
    SsUuid target;
    /**
     * The block the action is aimed at.
     */
    SsBlockPos pos;
    /**
     * Since 2.11. Text the action takes (SNBT), empty otherwise; read only when
     * `size` covers it.
     */
    SsStr data;
};

/**
 * What a plugin goal sees of its mob.
 */
struct SsGoalMob {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The mob.
     */
    SsUuid mob;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * Its position.
     */
    SsVec3 pos;
    /**
     * Its yaw.
     */
    float yaw;
    /**
     * Its pitch.
     */
    float pitch;
    /**
     * Its health.
     */
    float health;
    /**
     * On the ground.
     */
    SsBool on_ground;
    /**
     * Its navigation follows a path.
     */
    SsBool navigating;
    /**
     * Its target (`Uuid::NIL` for none).
     */
    SsUuid target;
    /**
     * The target's position.
     */
    SsVec3 target_pos;
    /**
     * The world's game time.
     */
    int64_t game_time;
};

/**
 * What a plugin goal's tick makes its mob do.
 */
struct SsGoalAction {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Bits of `goal_action`.
     */
    uint32_t actions;
    /**
     * Where to walk (`MOVE`).
     */
    SsVec3 move_to;
    /**
     * Speed modifier of the walk (1 is the mob's normal speed).
     */
    double speed;
    /**
     * Where to look (`LOOK`).
     */
    SsVec3 look_at;
    /**
     * The new target (`TARGET`).
     */
    SsUuid target;
};

/**
 * A goal a plugin adds to one mob (`add_goal`). Its functions run on the mob's owner
 * during its AI tick, without a context.
 */
struct SsGoalSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Priority as Vanilla's goals have it: lower runs first and may interrupt higher.
     */
    int32_t priority;
    /**
     * Bits of `goal_flag` the goal controls.
     */
    uint32_t flags;
    /**
     * Non-zero for the target selector, zero for the goal selector.
     */
    SsBool target;
    /**
     * Whether it should start.
     */
    SsGoalCheckFn can_use;
    /**
     * Whether it should go on (none: `can_use`).
     */
    SsGoalCheckFn can_continue;
    /**
     * Called when it starts.
     */
    SsGoalFn start;
    /**
     * Called when it stops.
     */
    SsGoalFn stop;
    /**
     * Called every tick while it runs.
     */
    SsGoalTickFn tick;
    /**
     * Frees `user` when the goal or the mob is gone.
     */
    SsDropFn drop;
    /**
     * Passed to the functions.
     */
    void *user;
};

/**
 * An NPC to spawn (`spawn_npc`): an entity a plugin controls, which is never saved and
 * never despawns.
 */
struct SsNpcSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The entity type: `minecraft:player` for a player NPC (clients see a player with
     * the profile below; the server keeps a mannequin), else a living entity's type.
     */
    SsKey kind;
    /**
     * Where it spawns.
     */
    SsVec3 pos;
    /**
     * Yaw (also of its head and body) in degrees.
     */
    float yaw;
    /**
     * Pitch in degrees.
     */
    float pitch;
    /**
     * Its UUID; `Uuid::NIL` for a random one.
     */
    SsUuid uuid;
    /**
     * A player NPC's profile name (1 to 16 characters).
     */
    SsStr name;
    /**
     * A player NPC's profile properties as a JSON array of `{"name", "value",
     * "signature"}` (`textures` carries the skin); empty for none.
     */
    SsStr properties;
    /**
     * Bits of `npc_flag`.
     */
    uint32_t flags;
};

/**
 * Since 2.1. A goal a plugin adds to one mob whose functions get a context
 * (`add_context_goal`), as Paper's `Goal` calls the API in `shouldActivate` and `tick`.
 * The context reads the mob's world as events fired during its tick do (`[read]`
 * functions); of the `[write]` functions it answers this interface's on the goal's own
 * mob (`set_target`, `navigate`, `move_to`, `attack`, `find_path`, `look_at`,
 * `set_nav_flags`) at once, others with `status::WRONG_OWNER` (schedule a task).
 */
struct SsContextGoalSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Priority as Vanilla's goals have it: lower runs first and may interrupt higher.
     */
    int32_t priority;
    /**
     * Bits of `goal_flag` the goal controls.
     */
    uint32_t flags;
    /**
     * Non-zero for the target selector, zero for the goal selector.
     */
    SsBool target;
    /**
     * The goal's key (Paper's `GoalKey`), listed by `goals`.
     */
    SsKey key;
    /**
     * Whether it should start.
     */
    SsContextGoalCheckFn can_use;
    /**
     * Whether it should go on (none: `can_use`).
     */
    SsContextGoalCheckFn can_continue;
    /**
     * Called when it starts.
     */
    SsContextGoalFn start;
    /**
     * Called when it stops.
     */
    SsContextGoalFn stop;
    /**
     * Called every tick while it runs; what it writes to `action` happens after it.
     */
    SsContextGoalTickFn tick;
    /**
     * Frees `user` when the goal or the mob is gone.
     */
    SsDropFn drop;
    /**
     * Passed to the functions.
     */
    void *user;
};

/**
 * Since 2.1. A goal of a mob (`goals`).
 */
struct SsGoalInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its key: a Vanilla goal's class name in snake case without `Goal`
     * (`minecraft:melee_attack`), a plugin goal's own key or `soulshale:plugin` for one
     * without.
     */
    SsKey key;
    /**
     * A plugin goal's id; 0 for a Vanilla goal.
     */
    uint64_t id;
    /**
     * Its priority.
     */
    int32_t priority;
    /**
     * Bits of `goal_flag` it controls.
     */
    uint32_t flags;
    /**
     * It runs now.
     */
    SsBool running;
    /**
     * It belongs to the target selector.
     */
    SsBool target;
};

/**
 * Since 2.1. A point of a path (`find_path`, `path`).
 */
struct SsPathPoint {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Bits of `path_point`.
     */
    uint32_t flags;
    /**
     * The block the point stands in.
     */
    SsBlockPos pos;
};

/**
 * A new extra world for `create`.
 */
struct SsWorldCreate {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name and folder (letters, digits, `_`, `-`, `.`); the dimension key is
     * `minecraft:<name in lower case>`. Since 2.7 also a namespaced key of another
     * namespace (`iris:name`, a Bukkit `WorldCreator` key): the dimension key itself, a
     * dimension of the default world (`<level>/dimensions/<namespace>/<path>/`), as
     * Paper keeps such worlds.
     */
    SsStr name;
    /**
     * One of `environment` (not `CUSTOM`).
     */
    uint32_t environment;
    /**
     * `normal`, `flat`, `void`, `amplified`, `large_biomes`, the key of a dimension
     * whose generator it takes, or a named plugin generator (`plugin:<name>[:<id>]`);
     * empty for `normal`.
     */
    SsStr generator;
    /**
     * The seed with `world_create_flag::SEED`.
     */
    int64_t seed;
    /**
     * Flags from `world_create_flag`.
     */
    uint32_t flags;
    /**
     * Since 2.7. The dimension type of a new world, a data pack's key (e.g. one of a
     * world generator plugin, which needs its own heights); empty for the type of
     * `environment`. A world created before keeps its type.
     */
    SsStr dimension_type;
    /**
     * Since 2.9. The spawn of a new world with `world_create_flag::SPAWN` (its block
     * is the one that contains it).
     */
    SsVec3 spawn;
    /**
     * Since 2.9. The spawn's yaw in degrees with `world_create_flag::SPAWN`.
     */
    float spawn_yaw;
};

/**
 * What `info` tells about a world.
 */
struct SsWorldInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The world.
     */
    SsWorldHandle world;
    /**
     * One of `environment`.
     */
    uint32_t environment;
    /**
     * Flags from `world_flag`.
     */
    uint32_t flags;
    /**
     * Its seed.
     */
    int64_t seed;
    /**
     * Its dimension key, e.g. `minecraft:overworld`.
     */
    SsStr dimension;
    /**
     * Its folder name (the default world's `level-name` for its dimensions).
     */
    SsStr folder;
    /**
     * Lowest block Y.
     */
    int32_t min_y;
    /**
     * Height in blocks.
     */
    uint32_t height;
    /**
     * Since 2.7. Its dimension type key, e.g. `minecraft:overworld`.
     */
    SsStr dimension_type;
};

/**
 * A world's weather as `level.dat` keeps it: times in ticks, 0 when not set (Vanilla
 * then rolls a new one).
 */
struct SsWeatherInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The weather now, one of `weather`.
     */
    uint32_t weather;
    /**
     * Ticks until the rain starts or stops (`rainTime`).
     */
    int32_t rain_time;
    /**
     * Ticks until the thunder starts or stops (`thunderTime`).
     */
    int32_t thunder_time;
    /**
     * Ticks of clear weather left that `/weather clear` set (`clearWeatherTime`).
     */
    int32_t clear_time;
    /**
     * Since 2.12. The rain flag (`isRaining`).
     */
    SsBool raining;
    /**
     * Since 2.12. The thunder flag (`isThundering`), kept also while it does not rain
     * (`weather` is then `weather::CLEAR`).
     */
    SsBool thundering;
};

/**
 * A world border, as `/worldborder` shows it.
 */
struct SsBorderInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Centre X.
     */
    double center_x;
    /**
     * Centre Z.
     */
    double center_z;
    /**
     * The diameter now.
     */
    double diameter;
    /**
     * The diameter it grows or shrinks to (`set`: equal to `diameter` for none).
     */
    double target;
    /**
     * Ticks until it reaches `target`.
     */
    int64_t lerp_ticks;
    /**
     * Damage per block outside the safe zone per second.
     */
    double damage_per_block;
    /**
     * Blocks outside the border without damage.
     */
    double safe_zone;
    /**
     * Warning distance in blocks.
     */
    int32_t warning_blocks;
    /**
     * Warning time in seconds.
     */
    int32_t warning_time;
};

/**
 * An explosion (`explode`).
 */
struct SsExplosionSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its centre.
     */
    SsVec3 center;
    /**
     * Its radius (power).
     */
    float radius;
    /**
     * Bits of `explode_flag`.
     */
    uint32_t flags;
    /**
     * Its source entity, `Uuid::NIL` for none.
     */
    SsUuid source;
};

/**
 * A ray (`raytrace`).
 */
struct SsRaySpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where it starts.
     */
    SsVec3 from;
    /**
     * Where it ends.
     */
    SsVec3 to;
    /**
     * Bits of `raytrace_flag`.
     */
    uint32_t flags;
    /**
     * An entity it passes through, `Uuid::NIL` for none.
     */
    SsUuid ignore;
};

/**
 * What a ray hit.
 */
struct SsRayHit {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `ray_hit`.
     */
    uint32_t kind;
    /**
     * The point hit.
     */
    SsVec3 pos;
    /**
     * The block hit (`BLOCK`).
     */
    SsBlockPos block;
    /**
     * The face hit (`BLOCK`), one of `face`.
     */
    uint32_t face;
    /**
     * The entity hit (`ENTITY`).
     */
    SsUuid entity;
};

/**
 * A configured feature to place (`place_feature`).
 */
struct SsFeatureSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The configured feature's key (`minecraft:worldgen/feature`), e.g.
     * `minecraft:fancy_oak`.
     */
    SsStr feature;
    /**
     * Where it grows from, as a sapling's position.
     */
    SsBlockPos origin;
    /**
     * Bits of `feature_flag`.
     */
    uint32_t flags;
    /**
     * The random's seed with `feature_flag::SEEDED`.
     */
    int64_t seed;
};

/**
 * A block a feature set (`place_feature`).
 */
struct SsFeatureBlock {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where.
     */
    SsBlockPos pos;
    /**
     * Its numeric block state after the feature.
     */
    SsBlockState state;
};

/**
 * Since 2.5. A structure `locate_structure` found.
 */
struct SsStructureHit {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where it is (`/locate`'s position: the start chunk's, at y 64 for most).
     */
    SsBlockPos pos;
    /**
     * The structure (`minecraft:worldgen/structure`).
     */
    SsKey structure;
};

/**
 * Since 2.5. The state of a world's dragon fight (`dragon_fight`).
 */
struct SsDragonFightInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The fight's dragon, `Uuid::NIL` when there is none.
     */
    SsUuid dragon;
    /**
     * Where the exit portal is (valid with `has_portal`).
     */
    SsBlockPos portal;
    /**
     * Whether the fight knows its exit portal.
     */
    SsBool has_portal;
    /**
     * Whether the dragon was killed before (`previouslyKilled`).
     */
    SsBool previously_killed;
    /**
     * Whether the dragon is dead now (`dragonKilled`).
     */
    SsBool dragon_killed;
    /**
     * The respawn stage (`DragonRespawnStage`: 0 start, 1 preparing to summon the
     * pillars, 2 summoning the pillars, 3 summoning the dragon, 4 end), -1 without a
     * respawn.
     */
    int32_t respawn_phase;
    /**
     * The end gateways still to place (of twenty).
     */
    uint32_t gateways_left;
    /**
     * The crystals alive on the pillars (as the fight last counted them).
     */
    uint32_t crystals;
};

/**
 * A movement to collide (`collide_move`).
 */
struct SsMoveQuery {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * `move_flag::ON_GROUND` when the box stands on the ground.
     */
    uint32_t flags;
    /**
     * The moving box, e.g. a player's bounding box.
     */
    SsAabb bounds;
    /**
     * The movement in blocks, at most `query_limits::MAX_EXTENT` along each axis.
     */
    SsVec3 movement;
    /**
     * How high the box steps up onto blocks (0.6 for players), 0 for no step.
     */
    float step_height;
};

/**
 * What `collide_move` answers.
 */
struct SsMoveResult {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * `move_flag` bits.
     */
    uint32_t flags;
    /**
     * The movement that is left after the collisions, including a step up.
     */
    SsVec3 movement;
};

/**
 * Since 2.6. A biome search (`locate_biome`).
 */
struct SsBiomeSearch {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where the search starts.
     */
    SsBlockPos from;
    /**
     * The biomes to find: ids or `#tag`s (`minecraft:worldgen/biome`), separated by
     * spaces.
     */
    SsStr biomes;
    /**
     * How far to search, in blocks (at most 6400, `/locate biome`'s radius).
     */
    int32_t radius;
    /**
     * Blocks between two sampled columns (`/locate biome`: 32); at least 1.
     */
    int32_t horizontal_step;
    /**
     * Blocks between two sampled heights (`/locate biome`: 64); at least 1.
     */
    int32_t vertical_step;
};

/**
 * Since 2.6. A biome `locate_biome` found.
 */
struct SsBiomeHit {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where it is (the sampled position).
     */
    SsBlockPos pos;
    /**
     * The biome (`minecraft:worldgen/biome`).
     */
    SsKey biome;
};

/**
 * Since 2.10. A point of interest `poi` found.
 */
struct SsPoiHit {
    /**
     * Its block.
     */
    SsBlockPos pos;
    /**
     * Its type (`minecraft:point_of_interest_type`).
     */
    SsKey kind;
};

/**
 * Since 2.10. A world clock of a world (`clock`, `set_clock`).
 */
struct SsClockInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The ticks the clock has run (`WorldClock` total ticks).
     */
    int64_t total_ticks;
    /**
     * The clock ticks per game tick (its rate).
     */
    float rate;
    /**
     * Non-zero while the clock is paused.
     */
    SsBool paused;
};

/**
 * The light at a position.
 */
struct SsLight {
    /**
     * Sky light, 0 to 15.
     */
    uint32_t sky;
    /**
     * Block light, 0 to 15.
     */
    uint32_t block;
};

/**
 * Since 2.7. An action of `Blocks::act`.
 */
struct SsBlockActionSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `block_action`.
     */
    uint32_t action;
    /**
     * The number the action takes, 0 otherwise.
     */
    int64_t arg;
    /**
     * The entity the action is aimed at, `Uuid::NIL` otherwise.
     */
    SsUuid target;
    /**
     * A second position the action takes.
     */
    SsBlockPos at;
    /**
     * Text the action takes, empty otherwise.
     */
    SsStr data;
};

/**
 * Since 2.3. A bell's state (`BellBlockEntity`).
 */
struct SsBellState {
    /**
     * 1 while it swings (`shaking`).
     */
    uint32_t shaking;
    /**
     * Ticks since it was rung while it swings (`ticks`).
     */
    int32_t shaking_ticks;
    /**
     * 1 while raiders near it make it resonate (`resonating`).
     */
    uint32_t resonating;
    /**
     * Ticks it resonated (`resonationTicks`).
     */
    int32_t resonating_ticks;
};

/**
 * One 16×16×16 section of a `ChunkData`: block states as a palette with 4096
 * indices, and the 64 biomes.
 */
struct SsChunkSection {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Section Y (block Y >> 4), inside the world's height.
     */
    int32_t y;
    /**
     * Numeric block states. Reads: room for 4096 entries, `palette_len` set to the
     * entries written. Writes: an entry of `block_state::NONE` keeps the block that
     * is there.
     */
    SsItemsMut_BlockState palette;
    /**
     * Entries of `palette` written by a read.
     */
    uint32_t palette_len;
    /**
     * 4096 indices into `palette`, at `(y * 16 + z) * 16 + x` in section coordinates.
     * Empty in a write that changes only biomes; reads always need it.
     */
    SsItemsMut_u16 indices;
    /**
     * 64 numeric biome ids (the order of `data.registry_entries` for
     * `minecraft:worldgen/biome`) at `(y * 4 + z) * 4 + x` in quart coordinates; empty
     * to skip them. In writes an entry of `u32::MAX` keeps the biome that is there.
     */
    SsItemsMut_u32 biomes;
};

/**
 * A batch of whole sections of one chunk for `read` and `write`.
 */
struct SsChunkData {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Chunk X.
     */
    int32_t x;
    /**
     * Chunk Z.
     */
    int32_t z;
    /**
     * Flags from `batch_flag`.
     */
    uint32_t flags;
    /**
     * The sections.
     */
    SsItemsMut_ChunkSection sections;
    /**
     * Reads: receives the chunk's block entities as `/data get block` shows them (with
     * `x`, `y`, `z` and `id`) as binary NBT: an uncompressed compound with an empty name
     * holding the list `block_entities`; null to skip them.
     */
    const SsByteSink *block_entities_out;
    /**
     * Writes: block entity data in the same binary form, compounds with absolute `x`,
     * `y`, `z`, merged after the blocks are written as `/data merge block`; empty for
     * none.
     */
    SsBytes block_entities_in;
    /**
     * Writes: set to the number of blocks that changed.
     */
    uint32_t changed;
};

/**
 * What runs when a chunk `request` ended.
 */
struct SsChunkRequestSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Runs once on the owner of the chunk when the request ended, while the chunk is
     * held loaded: `state` tells whether it is loaded (not when it was never generated
     * and the request did not generate it, or it could not be read).
     */
    SsTaskFn run;
    /**
     * Frees `user` after `run`, or when the request is dropped with its plugin.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
};

/**
 * Since 2.3. A structure that reaches into a chunk (`structures`).
 */
struct SsStructureRef {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The structure (`minecraft:worldgen/structure`).
     */
    SsKey structure;
    /**
     * The lowest corner of the box around its pieces.
     */
    SsBlockPos min;
    /**
     * The highest corner of the box around its pieces (inclusive).
     */
    SsBlockPos max;
};

/**
 * A stack in a slot of a menu.
 */
struct SsSlotItem {
    /**
     * The slot.
     */
    uint32_t slot;
    /**
     * The stack (the host copies it).
     */
    SsItemStack stack;
};

/**
 * A menu a plugin opens for a player (`open_menu`).
 */
struct SsMenuSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The menu type: `minecraft:generic_9x1` to `generic_9x6`, `generic_3x3`,
     * `crafter_3x3`, `hopper`, `shulker_box`; since 2.2 also the workstations
     * `anvil`, `crafting`, `grindstone`, `stonecutter`, `smithing`, `loom` and
     * `cartography_table`, which work as at their block (without a `container`).
     */
    SsStr menu_type;
    /**
     * The title.
     */
    SsText title;
    /**
     * The items (ignored with a `container`).
     */
    SsItems_SlotItem items;
    /**
     * Since 2.1. A container of `create_container` whose slots the menu shows and
     * changes, shared with every other menu over it; 0: the menu's own `items`.
     */
    uint64_t container;
    /**
     * Since 2.3. The menu belongs to the workstation at `block` in the player's world
     * (the workstations above and `minecraft:enchantment`): it works as one the block
     * opened (the anvil wears and breaks with use, the enchanting table counts the
     * bookshelves around it, the menu closes when the block is gone or the player
     * walks away, as Vanilla's `stillValid`). Records before 2.3 end before it.
     */
    SsBool bound;
    /**
     * Since 2.3. The workstation's position with `bound`.
     */
    SsBlockPos block;
    /**
     * Since 2.3. With `menu_type` `minecraft:merchant`: a plugin's merchant (Bukkit's
     * `Server.createMerchant`) trading these offers, an SNBT list of Vanilla's
     * `MerchantOffer` compounds (`[{buy:{id:"minecraft:emerald",count:3},sell:{...},
     * maxUses:12,uses:0}, ...]`). Trades work as Vanilla's and count the offers' uses;
     * no levels or experience as a villager has (`menu_offers` reads them back).
     */
    SsStr offers;
};

/**
 * Since 2.3. The player's open merchant menu (`merchant`).
 */
struct SsMerchantMenuInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The villager or wandering trader it trades with, `Uuid::NIL` for a plugin's
     * merchant.
     */
    SsUuid entity;
    /**
     * The offer the player picked (`selectionHint`), -1 for none.
     */
    int32_t selected;
};

/**
 * Since 2.2. The anvil fields of a player's open anvil menu beyond its data slot.
 */
struct SsAnvilState {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The items of the repair material the result uses (`repairItemCountCost`).
     */
    int32_t repair_item_count_cost;
    /**
     * The level cost from which the anvil gives no result outside creative mode
     * (40 in Vanilla).
     */
    int32_t maximum_repair_cost;
    /**
     * Whether combined enchantments may exceed their maximum level.
     */
    SsBool bypass_enchantment_level_restriction;
};

/**
 * One item or item tag an ingredient accepts.
 */
struct SsRecipeChoice {
    /**
     * One of `choice_kind`.
     */
    uint32_t kind;
    /**
     * The item or tag id.
     */
    SsStr key;
};

/**
 * An ingredient: any of its choices (one tag, or items).
 */
struct SsRecipeIngredient {
    /**
     * The choices.
     */
    SsItems_RecipeChoice choices;
};

/**
 * A symbol of a shaped recipe's pattern with its ingredient.
 */
struct SsPatternKey {
    /**
     * The symbol, a Unicode code point.
     */
    uint32_t symbol;
    /**
     * The ingredient.
     */
    SsRecipeIngredient ingredient;
};

/**
 * A recipe (`add`, `info`). The fields a type does not use are empty or zero.
 */
struct SsRecipe {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its id, `namespace:path`; a plugin's recipes have its id as namespace.
     */
    SsStr key;
    /**
     * One of `recipe_type`.
     */
    uint32_t recipe_type;
    /**
     * One of `recipe_category`.
     */
    uint32_t category;
    /**
     * The recipe book group; empty for none.
     */
    SsStr group;
    /**
     * The result (the host copies it).
     */
    SsItemStack result;
    /**
     * The rows of a shaped recipe, at most 3 of at most 3 symbols (space: empty).
     */
    SsItems_Str pattern;
    /**
     * The symbols of a shaped recipe's pattern.
     */
    SsItems_PatternKey keys;
    /**
     * The ingredients of the other types, in the order `recipe_type` gives.
     */
    SsItems_RecipeIngredient ingredients;
    /**
     * Experience of a cooking recipe.
     */
    float experience;
    /**
     * Ticks of a cooking recipe.
     */
    int32_t cooking_time;
    /**
     * The toast when a player discovers it.
     */
    SsBool show_notification;
    /**
     * The trim pattern of a smithing trim recipe, e.g. `minecraft:coast`.
     */
    SsStr trim_pattern;
};

/**
 * How an advancement shows in the advancement screen.
 */
struct SsAdvancementDisplay {
    /**
     * The title as JSON text.
     */
    SsStr title;
    /**
     * The description as JSON text.
     */
    SsStr description;
    /**
     * The icon (a new handle the caller releases).
     */
    SsItemStack icon;
    /**
     * The background texture of a root; empty for none.
     */
    SsStr background;
    /**
     * One of `advancement_frame`.
     */
    uint32_t frame;
    /**
     * A toast when it is completed.
     */
    SsBool show_toast;
    /**
     * A chat message when it is completed.
     */
    SsBool announce_to_chat;
    /**
     * Hidden until it is completed.
     */
    SsBool hidden;
    /**
     * Its column in the screen.
     */
    float x;
    /**
     * Its row in the screen.
     */
    float y;
};

/**
 * One list of `requirements`: any of its criteria completes the list.
 */
struct SsAdvancementRequirement {
    /**
     * The criteria names.
     */
    SsItems_Str criteria;
};

/**
 * An advancement (`info`).
 */
struct SsAdvancementInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its id.
     */
    SsStr key;
    /**
     * Its parent's id; empty for a root.
     */
    SsStr parent;
    /**
     * The id of the root of its tree.
     */
    SsStr root;
    /**
     * Its children's ids.
     */
    SsItems_Str children;
    /**
     * Its criteria names.
     */
    SsItems_Str criteria;
    /**
     * All lists must be completed.
     */
    SsItems_AdvancementRequirement requirements;
    /**
     * Its name as JSON text (the decorated title, or the id).
     */
    SsStr name;
    /**
     * It shows in the advancement screen; `display` is filled.
     */
    SsBool has_display;
    /**
     * How it shows.
     */
    SsAdvancementDisplay display;
    /**
     * Experience its rewards give.
     */
    int32_t reward_experience;
};

/**
 * A criterion of a player's progress.
 */
struct SsCriterionProgress {
    /**
     * Its name.
     */
    SsStr criterion;
    /**
     * It is obtained.
     */
    SsBool done;
    /**
     * When it was obtained (epoch milliseconds; 0 while it is not).
     */
    int64_t obtained;
};

/**
 * A task to schedule.
 */
struct SsTaskSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Where it runs.
     */
    SsOwner owner;
    /**
     * Ticks before the first run (0 = the owner's next turn).
     */
    uint64_t delay_ticks;
    /**
     * Ticks between runs; 0 runs it once. Background tasks repeat on a background
     * thread.
     */
    uint64_t period_ticks;
    /**
     * The task.
     */
    SsTaskFn run;
    /**
     * Frees `user` when the task is finished or cancelled.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
    /**
     * `owner::ENTITY` tasks: runs once instead of `run` when the task is due and its
     * entity is gone (removed, dead or unloaded), on the owner it was on, then `drop`.
     */
    SsTaskFn retired;
};

/**
 * A packet listener for `subscribe`.
 */
struct SsPacketSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `packet_direction`.
     */
    uint32_t direction;
    /**
     * One of `packet_state`.
     */
    uint32_t state;
    /**
     * The packet id in that state and direction (`packet_id` resolves a name), or
     * `packet_id::ANY`.
     */
    int32_t id;
    /**
     * One of `priority`, or any value between.
     */
    int32_t priority;
    /**
     * `packet_listen` bits.
     */
    uint32_t flags;
    /**
     * The listener. It runs where packets are written and read: on network threads, for
     * many connections at once, with a context that owns no world. The packets of one
     * connection arrive in order.
     */
    SsPacketFn run;
    /**
     * Frees `user` once the listener is removed and no call is running.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
};

/**
 * Where a packet listener writes a replacement body or extra packets.
 */
struct SsPacketOut {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Passed to the functions.
     */
    void *state;
    /**
     * Replaces the body (`id` + fields; the id may differ); the last call wins.
     */
    SsPacketSetFn set;
    /**
     * Sends another play packet body right before or after this packet, to this
     * connection only and past the packet listeners; in call order, also when the
     * packet is cancelled. Only in the receiver stage of a clientbound play packet:
     * `status::WRONG_PHASE` in a broadcast or serverbound call.
     */
    SsPacketInsertFn insert;
    /**
     * Puts a transaction right before or after this packet and writes its id. The same
     * rules as `insert`; `status::WRONG_PHASE` without a transaction handler.
     */
    SsPacketTransactionFn transaction;
};

/**
 * What a packet listener sees.
 */
struct SsPacketEvent {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `packet_direction`.
     */
    uint32_t direction;
    /**
     * One of `packet_state`.
     */
    uint32_t state;
    /**
     * The packet id the body starts with.
     */
    int32_t id;
    /**
     * Non-zero when cancelled: a clientbound packet is not sent, a serverbound one not
     * handled. Listeners may set or clear it.
     */
    SsBool cancelled;
    /**
     * `packet_event` bits.
     */
    uint32_t flags;
    /**
     * The protocol version the body is encoded for (the server's own; clients of other
     * versions are translated behind the listeners).
     */
    int32_t protocol;
    /**
     * The connection, a number unique in this server run (0 in a broadcast call).
     */
    uint64_t connection;
    /**
     * The player the packet goes to or comes from; nil before its login finished and in
     * a broadcast call.
     */
    SsUuid player;
    /**
     * The packet body: the id as a `VarInt`, then the fields.
     */
    SsBytes body;
    /**
     * Replaces the body. Monitors must not use it.
     */
    const SsPacketOut *out;
    /**
     * The connection's remote address; empty in a broadcast call.
     */
    SsStr address;
};

/**
 * A transaction handler for `subscribe_transactions`.
 */
struct SsTransactionSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The handler. It runs on the network thread that reads the answer, before the
     * client's packets after it are handled, with a context that owns no world.
     */
    SsTransactionFn run;
    /**
     * Frees `user` once the handler is removed and no call is running.
     */
    SsDropFn drop;
    /**
     * Passed to `run` and `drop`.
     */
    void *user;
};

/**
 * A client answered a transaction.
 */
struct SsTransactionEvent {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The transaction's id.
     */
    int32_t id;
    /**
     * The connection, as `PacketEvent::connection`.
     */
    uint64_t connection;
    /**
     * The player.
     */
    SsUuid player;
    /**
     * Nanoseconds from when the server wrote the transaction to the connection until
     * the answer arrived.
     */
    uint64_t round_trip;
};

/**
 * The world a generator is created for.
 */
struct SsGenWorld {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Dimension key, e.g. `minecraft:overworld`.
     */
    SsStr dimension;
    /**
     * Lowest block Y.
     */
    int32_t min_y;
    /**
     * Height in blocks.
     */
    uint32_t height;
    /**
     * World seed.
     */
    int64_t seed;
    /**
     * The world's name: the folder of an extra world, `level-name` for the default
     * world's dimensions.
     */
    SsStr name;
    /**
     * The id a world passes to a named generator (`plugin:<name>:<id>`); empty without
     * one.
     */
    SsStr generator_id;
    /**
     * The world's biome keys by numeric biome id (registry order).
     */
    SsItems_Str biomes;
};

/**
 * The steps of a generator instance: `gen_step` flags.
 */
struct SsGenStepMask {
    /**
     * Size of this record in bytes (set by the host).
     */
    uint32_t size;
    /**
     * The built-in parts that run.
     */
    uint32_t built_in;
    /**
     * The plugin's parts `run_step` is called for.
     */
    uint32_t plugin;
};

/**
 * One chunk of a generator batch, or with `radius` > 0 the area around it: dense block
 * and biome arrays, pre-filled with what the chunks hold (air before the terrain).
 * Generators run on many world generation threads at once; records and arrays are
 * valid only during the call.
 */
struct SsGenChunk {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Chunk X (the centre with `radius` > 0).
     */
    int32_t x;
    /**
     * Chunk Z (the centre with `radius` > 0).
     */
    int32_t z;
    /**
     * Chunks around the centre the arrays cover: 1 in the populate step (the 3×3 area,
     * the host's write radius: nothing outside it is kept), 0 otherwise.
     */
    uint32_t radius;
    /**
     * Lowest block Y.
     */
    int32_t min_y;
    /**
     * Height in blocks.
     */
    uint32_t height;
    /**
     * Numeric block state ids, index `((y - min_y) * w + z) * w + x` with
     * `w = 16 * (2 * radius + 1)` and `x`, `z` in `0..w` from the area's lowest corner;
     * changed entries are kept, ids that name no block state are ignored. Empty in the
     * biome step.
     */
    SsItemsMut_u32 blocks;
    /**
     * Numeric biome ids (`GenWorld::biomes`) of the 4×4×4 cells, index
     * `((qy * q) + qz) * q + qx` with `q = 4 * (2 * radius + 1)`,
     * `qy = (y - min_y) / 4`. Changes are kept in the biome step, in terrain steps
     * without a built-in terrain part and in the populate step. Empty when the call
     * has none.
     */
    SsItemsMut_u32 biomes;
};

/**
 * A chunk generator.
 */
struct SsGeneratorSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its name (letters, digits, `_`, `-`, `.`); worlds choose it with
     * `generator = "plugin:<name>[:<id>]"`. Ignored with `generator_flag::REPLACE`.
     */
    SsStr name;
    /**
     * Bits of `generator_flag`.
     */
    uint32_t flags;
    /**
     * Passed to `create`; never freed.
     */
    void *user;
    /**
     * Creates the generator of a world.
     */
    SsGeneratorCreateFn create;
    /**
     * Destroys an instance.
     */
    SsGeneratorDestroyFn destroy;
    /**
     * The steps of an instance, asked once after `create`.
     */
    SsGeneratorStepsFn steps;
    /**
     * Runs the plugin's part of a step right after its built-in part (in its place
     * when that does not run). Called from many threads at once.
     */
    SsGeneratorStepFn run_step;
};

/**
 * A chunk populator: runs on generated chunks after a stage of the built-in
 * generation, from many threads at once.
 */
struct SsPopulatorSpec {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * One of `gen_stage`.
     */
    uint32_t stage;
    /**
     * Passed to `populate`; never freed.
     */
    void *user;
    /**
     * Populates a batch of chunks.
     */
    SsPopulateFn populate;
};

/**
 * A plugin another plugin hosts, for `/plugins`, `/version <plugin>` and Query. The host
 * copies every string; names, versions, groups and websites are at most 256 bytes,
 * descriptions and authors 4 KiB.
 */
struct SsHostedPlugin {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * 1 when the hosted plugin is enabled.
     */
    SsBool enabled;
    /**
     * The section `/plugins` lists it under.
     */
    SsStr group;
    /**
     * Its name.
     */
    SsStr name;
    /**
     * Its version.
     */
    SsStr version;
    /**
     * Its description; may be empty.
     */
    SsStr description;
    /**
     * Its authors, separated by `, `; may be empty.
     */
    SsStr authors;
    /**
     * Its website; may be empty.
     */
    SsStr website;
};

/**
 * What the Bedrock frontend knows about a player (`player`).
 */
struct SsBedrockPlayer {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The Xbox user id; empty when not authenticated.
     */
    SsStr xuid;
    /**
     * The gamertag.
     */
    SsStr username;
    /**
     * The name the player has on the Java side.
     */
    SsStr java_name;
    /**
     * The game version, e.g. `1.26.60`.
     */
    SsStr version;
    /**
     * The language, e.g. `en_US`.
     */
    SsStr language;
    /**
     * The device model.
     */
    SsStr device_model;
    /**
     * The client's `DeviceOS` number.
     */
    int32_t device_os;
    /**
     * The client's `UIProfile` number.
     */
    int32_t ui_profile;
    /**
     * The client's `CurrentInputMode` number.
     */
    int32_t input_mode;
};

/**
 * The context of a roll (`LootParams`): a chest-like context at `origin`, an entity's
 * with `loot_flag::ENTITY`.
 */
struct SsLootParams {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * The set fields, from `loot_flag`.
     */
    uint32_t flags;
    /**
     * `origin`.
     */
    SsVec3 origin;
    /**
     * The looted entity (`loot_flag::ENTITY`).
     */
    SsUuid entity;
    /**
     * The killing player (`loot_flag::KILLER`).
     */
    SsUuid killer;
    /**
     * `LootParams.getLuck`.
     */
    float luck;
    /**
     * The seed (`loot_flag::SEED`); every value is a valid seed.
     */
    int64_t seed;
};

/**
 * One raid (`list`).
 */
struct SsRaidInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Its id in the world.
     */
    uint32_t id;
    /**
     * The center (`getCenter`).
     */
    SsBlockPos center;
    /**
     * One of `raid_status`.
     */
    uint32_t status;
    /**
     * `raidOmenLevel`.
     */
    uint32_t bad_omen_level;
    /**
     * `groupsSpawned`.
     */
    uint32_t groups_spawned;
    /**
     * `numGroups` (without the bonus wave).
     */
    uint32_t total_groups;
    /**
     * Whether the first wave has been announced (`isStarted`).
     */
    SsBool started;
    /**
     * `ticksActive`.
     */
    int64_t active_ticks;
    /**
     * `getHealthOfLivingRaiders`.
     */
    float total_health;
};

/**
 * The state of a map.
 */
struct SsMapInfo {
    /**
     * Size of this record in bytes.
     */
    uint32_t size;
    /**
     * Flags from `map_flag`.
     */
    uint32_t flags;
    /**
     * Its scale, 0 (1:1) to `map_limits::MAX_SCALE` (1:16).
     */
    uint32_t scale;
    /**
     * The block X of its centre.
     */
    int32_t center_x;
    /**
     * The block Z of its centre.
     */
    int32_t center_z;
    /**
     * The dimension it shows (`minecraft:overworld`).
     */
    SsKey dimension;
};

/**
 * The plugin's folder, the other plugins and services.
 */
#define SS_LIFECYCLE_NAME "soulshale.lifecycle"
#define SS_LIFECYCLE_MAJOR 2
#define SS_LIFECYCLE_MINOR 0
struct SsLifecycle {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The plugin's data folder (`plugins/<id>/`), created by the host.
     */
    SsStatus (*data_dir)(SsPluginId plugin, SsStrBuf *out);
    /**
     * The enabled plugins in load order.
     */
    SsStatus (*plugins)(SsPluginId plugin, const SsListSink_PluginEntry *out);
    /**
     * Offers a service to other plugins: a table of functions (any `repr(C)` record,
     * static or alive until withdrawn) under a name and version; replaces the plugin's
     * earlier offer of that name.
     */
    SsStatus (*provide_service)(SsPluginId plugin, SsStr name, uint32_t version, const void *table);
    /**
     * Withdraws a service of the plugin.
     */
    SsStatus (*withdraw_service)(SsPluginId plugin, SsStr name);
    /**
     * The newest table offered under a name; `status::NOT_FOUND` when nobody offers it.
     */
    SsStatus (*find_service)(SsPluginId plugin, SsStr name, SsServiceInfo *out);
};

/**
 * Configuration, rules, registries, tags, keys and data packs.
 */
#define SS_DATA_NAME "soulshale.data"
#define SS_DATA_MAJOR 2
#define SS_DATA_MINOR 7
struct SsData {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Loads `config.toml` from the data folder; writes `defaults` there first when the
     * file does not exist. Keys are read with the `config_*` functions.
     */
    SsStatus (*config_load)(SsPluginId plugin, SsStr defaults);
    /**
     * A string value (dotted key, e.g. `messages.join`).
     */
    SsStatus (*config_string)(SsPluginId plugin, SsStr key, SsStrBuf *out);
    /**
     * An integer value.
     */
    SsStatus (*config_int)(SsPluginId plugin, SsStr key, int64_t *out);
    /**
     * A float value (integers are converted).
     */
    SsStatus (*config_float)(SsPluginId plugin, SsStr key, double *out);
    /**
     * A boolean value (0 or 1).
     */
    SsStatus (*config_bool)(SsPluginId plugin, SsStr key, SsBool *out);
    /**
     * A value as TOML text (also lists and tables).
     */
    SsStatus (*config_toml)(SsPluginId plugin, SsStr key, SsStrBuf *out);
    /**
     * Sets a key to a value in TOML (`5`, `"text"`, `[1, 2]`); dotted keys create tables.
     */
    SsStatus (*config_set)(SsPluginId plugin, SsStr key, SsStr toml);
    /**
     * Writes the loaded configuration to `config.toml`.
     */
    SsStatus (*config_save)(SsPluginId plugin);
    /**
     * The value of a `soulshale.toml` rule as TOML text (e.g.
     * `chat.max-pending-messages`).
     */
    SsStatus (*server_rule)(SsPluginId plugin, SsStr name, SsStrBuf *out);
    /**
     * The key of a name (`minecraft:stone`; without a namespace `minecraft`): the same key
     * for the same name until the server stops. Any well-formed name has a key, known to the
     * game or not.
     */
    SsStatus (*key)(SsPluginId plugin, SsStr name, SsKey *out);
    /**
     * The name of a key.
     */
    SsStatus (*key_name)(SsPluginId plugin, SsKey key, SsStrBuf *out);
    /**
     * The entry names of a registry (e.g. `minecraft:enchantment`), static or loaded from
     * the data packs, in protocol id order; `status::NOT_FOUND` for an unknown registry.
     */
    SsStatus (*registry_entries)(SsPluginId plugin, SsStr registry, const SsListSink_Str *out);
    /**
     * The data of an entry of a data-driven registry as loaded from the data packs, as
     * JSON; `status::NOT_FOUND` for an unknown registry or entry. Since 2.5 also the
     * static facts of entries of three built-in registries: `minecraft:game_rule`
     * (`{"type": "bool" | "int", "default", "min", "max"}`, the bounds for numbers),
     * `minecraft:mob_effect` (`{"category": "beneficial" | "harmful" | "neutral",
     * "color", "instantaneous", "attribute_modifiers": [{"attribute", "id", "amount",
     * "operation": "add_value" | "add_multiplied_base" | "add_multiplied_total"}]}`, the
     * amounts for amplifier 0) and `minecraft:game_event` (`{"notification_radius",
     * "vibration_frequency"}`, 0 for events without one). Since 2.6 also
     * `minecraft:attribute` (`{"default", "min", "max", "sentiment": "positive" |
     * "neutral" | "negative"}`), `minecraft:point_of_interest_type` (`{"states": [block
     * state texts], "max_tickets", "valid_range"}`), `minecraft:item`
     * (`{"crafting_remainder"}`: the item key, missing for none), `minecraft:block`
     * (`{"instrument"}`: the note block instrument of its default state, e.g. `"harp"`)
     * and `minecraft:data_component_type` (`{"persistent"}`: saved with item stacks).
     */
    SsStatus (*registry_entry)(SsPluginId plugin, SsStr registry, SsStr entry, SsStrBuf *out);
    /**
     * The tag names of a registry loaded from the data packs.
     */
    SsStatus (*registry_tags)(SsPluginId plugin, SsStr registry, const SsListSink_Str *out);
    /**
     * The entries of a tag of a registry (resolved); `status::NOT_FOUND` for an unknown
     * registry or tag.
     */
    SsStatus (*tag_entries)(SsPluginId plugin, SsStr registry, SsStr tag, const SsListSink_Str *out);
    /**
     * The world's `datapacks` folder.
     */
    SsStatus (*data_pack_dir)(SsPluginId plugin, SsStrBuf *out);
    /**
     * The selected data packs in load order (`vanilla`, a feature pack's name,
     * `file/<name>` for a pack in the folder), as in `level.dat`.
     */
    SsStatus (*data_packs)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * Static facts of a block type; `status::NOT_FOUND` for an unknown block.
     */
    SsStatus (*block_type)(SsPluginId plugin, SsKey block, SsBlockTypeInfo *out);
    /**
     * Static facts of an item type; `status::NOT_FOUND` for an unknown item.
     */
    SsStatus (*item_type)(SsPluginId plugin, SsKey item, SsItemTypeInfo *out);
    /**
     * Since 2.1. Static facts of a block state (light, map colour, piston reaction,
     * sounds, flags), as `BlockData` reports them.
     */
    SsStatus (*block_state_info)(SsPluginId plugin, SsBlockState state, SsBlockStateInfo *out);
    /**
     * Since 2.3. Static facts of an entity type (`minecraft:entity_type`);
     * `status::NOT_FOUND` for an unknown type.
     */
    SsStatus (*entity_type)(SsPluginId plugin, SsKey kind, SsEntityTypeInfo *out);
    /**
     * Since 2.3. Static facts of an attribute (`minecraft:attribute`);
     * `status::NOT_FOUND` for an unknown attribute.
     */
    SsStatus (*attribute)(SsPluginId plugin, SsKey attribute, SsAttributeInfo *out);
    /**
     * Since 2.7. Changes entries of a data-driven registry before it is frozen (Paper's
     * `RegistryEntryAddEvent`); in `load` only. Once per server start, after the data
     * packs (with the plugins' own) are merged, the host calls `run` for the entry (or
     * every entry) on the starting thread, plugins in load order, each seeing the change
     * of the one before. A replacement is read like a pack file (broken JSON: a warning,
     * the entry stays) and its whole data is sent to clients. `/reload` keeps the
     * registries, like Vanilla, so `run` never runs again. `status::NOT_FOUND` for a
     * registry that is not data-driven.
     */
    SsStatus (*modify_registry)(SsPluginId plugin, const SsRegistryModifierSpec *spec);
};

/**
 * Subscribing to events, and plugin events.
 */
#define SS_EVENTS_NAME "soulshale.events"
#define SS_EVENTS_MAJOR 2
#define SS_EVENTS_MINOR 22
struct SsEvents {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Adds a handler; writes its handle. In `load`, and since 2.14 also while the plugin
     * is enabled, from any thread: a dispatch that is running keeps its handlers, the
     * next one of the kind calls the new handler too.
     */
    SsStatus (*subscribe)(SsPluginId plugin, const SsSubscribeSpec *spec, uint64_t *out);
    /**
     * Removes a handler by its handle, at any time; calls that are running finish first.
     */
    SsStatus (*unsubscribe)(SsPluginId plugin, uint64_t handler);
    /**
     * The event kind of a plugin event name (e.g. `economy:balance_change`): the same kind
     * for the same name in every plugin, from `event::FIRST_CUSTOM` on.
     */
    SsStatus (*kind_of)(SsPluginId plugin, SsStr name, uint32_t *out);
    /**
     * Fires a plugin event (`CustomEvent`) to the handlers of its kind on the calling
     * thread (not to the firing plugin's own); `ctx` (may be null) is the caller's
     * context, whose subjects the handlers may touch. Writes whether a handler cancelled
     * it.
     */
    SsStatus (*fire)(SsPluginId plugin, SsContext *ctx, uint32_t kind, SsBytes data, SsBool *out);
};

/**
 * Command trees, running commands and permissions.
 */
#define SS_COMMANDS_NAME "soulshale.commands"
#define SS_COMMANDS_MAJOR 2
#define SS_COMMANDS_MINOR 2
struct SsCommands {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Adds a command tree, also after `load`: the server adds the trees registered during
     * a tick at its next tick and sends every player its command tree again. A top-level
     * name of a server command replaces it (the server's stays as `minecraft:<name>`), one
     * of an earlier plugin is skipped; trees cannot be removed (hide them with a node
     * permission the permission provider denies).
     */
    SsStatus (*add)(SsPluginId plugin, const SsCommandSpec *spec);
    /**
     * Runs a command line (without `/`) as the console in the next global phase.
     */
    SsStatus (*run_console)(SsPluginId plugin, SsStr line);
    /**
     * Sends an online player its command tree again (after its permissions changed);
     * `status::NOT_FOUND` for a player who is offline.
     */
    SsStatus (*update)(SsPluginId plugin, SsUuid player);
    /**
     * Registers a permission node with who has it when no provider decides (from
     * `permission_default`); `node.*` patterns are not expanded.
     */
    SsStatus (*register_permission)(SsPluginId plugin, SsStr node, uint32_t fallback);
    /**
     * Whether a player has a permission node (0 or 1): the permission provider's answer,
     * else the node's default.
     */
    SsStatus (*has_permission)(SsPluginId plugin, SsUuid player, SsStr node, SsBool *out);
    /**
     * (2.1) Runs a command line (without `/`) now, in the calling context, on `world` as
     * `sender` and answers how it ended, like Paper's `dispatchCommand`. The console
     * (`world` the overworld) runs at the world spawn with level 4, a player with its own
     * level, another entity with level 0, a command block with level 2 at its position.
     * The line runs on `world` only: what `execute in` sends to another world continues
     * there in that world's next tick. The sender's feedback goes out as usual; no
     * `ServerCommandEvent` fires. Commands plugins added during this tick exist already;
     * a command of the calling plugin the line runs (`execute as @a run <its command>`)
     * reaches it nested, with its own context. A command run from inside a running
     * command nests at most 16 deep, then `status::ERROR`. `status::WRONG_OWNER` when the context
     * does not own `world` (e.g. the read-only view of an event while the world ticks:
     * queue the line for the world's owner with the same sender, never as the console);
     * `status::NOT_FOUND` for a player or entity sender that is not in `world`.
     */
    SsStatus (*run)(SsContext *ctx, SsWorldHandle world, const SsSender *sender, SsStr line, SsCommandResult *out);
    /**
     * (2.2) The top-level commands of the server's command tree (Vanilla's, the
     * server's and the plugins' added so far) in registration order, with the permission
     * nodes they are checked by (Bukkit's `minecraft.command.<name>` for Vanilla's).
     */
    SsStatus (*server_commands)(SsPluginId plugin, const SsListSink_ServerCommand *out);
};

/**
 * Online players.
 */
#define SS_PLAYERS_NAME "soulshale.players"
#define SS_PLAYERS_MAJOR 2
#define SS_PLAYERS_MINOR 9
struct SsPlayers {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The online players.
     */
    SsStatus (*online)(SsPluginId plugin, const SsListSink_Uuid *out);
    /**
     * The UUID of an online player by name (case-insensitive); `status::NOT_FOUND` for
     * none.
     */
    SsStatus (*find)(SsPluginId plugin, SsStr name, SsUuid *out);
    /**
     * A player's name.
     */
    SsStatus (*name)(SsPluginId plugin, SsUuid player, SsStrBuf *out);
    /**
     * What the server knows about an online player.
     */
    SsStatus (*info)(SsPluginId plugin, SsUuid player, SsPlayerInfo *out);
    /**
     * What the server knows about an online player's client (one element).
     */
    SsStatus (*client)(SsPluginId plugin, SsUuid player, const SsListSink_ClientInfo *out);
    /**
     * Sends a system message.
     */
    SsStatus (*send_message)(SsPluginId plugin, SsUuid player, SsText message);
    /**
     * Shows a text above the player's hotbar.
     */
    SsStatus (*send_action_bar)(SsPluginId plugin, SsUuid player, SsText text);
    /**
     * Shows a title and subtitle.
     */
    SsStatus (*send_title)(SsPluginId plugin, SsUuid player, const SsTitleSpec *title);
    /**
     * Sets the header and footer of the player's player list; empty texts remove them.
     */
    SsStatus (*set_tab_list)(SsPluginId plugin, SsUuid player, SsText header, SsText footer);
    /**
     * Plays a sound to the player.
     */
    SsStatus (*play_sound)(SsPluginId plugin, SsUuid player, const SsSoundSpec *sound);
    /**
     * Stops a sound (empty: all) of a category (`sound_source`, `ANY` for all).
     */
    SsStatus (*stop_sound)(SsPluginId plugin, SsUuid player, SsStr sound, uint32_t source);
    /**
     * Shows particles to the player.
     */
    SsStatus (*spawn_particle)(SsPluginId plugin, SsUuid player, const SsParticleSpec *particles);
    /**
     * Disconnects the player with a reason.
     */
    SsStatus (*kick)(SsPluginId plugin, SsUuid player, SsText reason);
    /**
     * Sends the player to another server (host and port); the server must accept
     * transfers.
     */
    SsStatus (*transfer)(SsPluginId plugin, SsUuid player, SsStr host, uint32_t port);
    /**
     * Moves the player to a place in any loaded world, from any thread (between the ticks
     * of its world; to another world like `/tp`, with the teleport event).
     */
    SsStatus (*move_to)(SsPluginId plugin, SsUuid player, const SsLocation *to);
    /**
     * The saved data of a player (`players/data/<uuid>.dat`, or `.dat_old` when that is
     * missing or damaged), upgraded to this version's format, after the server's queued
     * writes of it: uncompressed NBT with a named root compound. For an online player it
     * is the last save, not the live state. `status::NOT_FOUND` when the player has
     * none. Reads the file on the calling thread.
     */
    SsStatus (*saved_data)(SsPluginId plugin, SsUuid player, const SsByteSink *out);
    /**
     * Changes the saved data of an offline player: the top-level keys of `nbt`
     * (uncompressed, a named root compound in this version's format) replace those of the
     * file. `status::WRONG_PHASE` while the player is online or joining.
     */
    SsStatus (*save_data)(SsPluginId plugin, SsUuid player, SsBytes nbt);
    /**
     * The player's movement state.
     */
    SsStatus (*state)(SsContext *ctx, SsUuid player, SsPlayerState *out);
    /**
     * A statistic by its scoreboard criteria name (e.g.
     * `minecraft.custom:minecraft.play_time`); 0 for one it never counted,
     * `status::NOT_FOUND` for an unknown statistic.
     */
    SsStatus (*statistic)(SsContext *ctx, SsUuid player, SsStr name, int32_t *out);
    /**
     * Sets a statistic (0 or more), as Vanilla's `setValue`.
     */
    SsStatus (*set_statistic)(SsContext *ctx, SsUuid player, SsStr name, int32_t value);
    /**
     * Whether the player has completed an advancement (0 or 1).
     */
    SsStatus (*advancement_done)(SsContext *ctx, SsUuid player, SsStr advancement, SsBool *out);
    /**
     * Grants (non-zero) or revokes an advancement's criterion (empty: all of it), as
     * `/advancement only`.
     */
    SsStatus (*set_advancement)(SsContext *ctx, SsUuid player, SsStr advancement, SsStr criterion, SsBool granted);
    /**
     * Since 2.1. Hides an entity from the player (non-zero) or shows it again
     * (`Player.hideEntity` / `showEntity`), in any world, also one whose
     * `super::entities::prop::VISIBLE_BY_DEFAULT` is off. Kept with the player while it
     * is online; the entity leaves or enters the player's view with the next tick. Since
     * 2.4 a hidden player also leaves the viewer's player list, also when it joins later.
     */
    SsStatus (*set_entity_hidden)(SsContext *ctx, SsUuid player, SsUuid entity, SsBool hidden);
    /**
     * Since 2.2. Shows the player a dialog, as `/dialog show`: a registered dialog's id
     * (e.g. `minecraft:server_links`) or an inline dialog definition as SNBT (a compound,
     * as `/dialog show` takes it); `status::NOT_FOUND` for an unknown id,
     * `status::INVALID` for SNBT that does not parse.
     */
    SsStatus (*show_dialog)(SsContext *ctx, SsUuid player, SsStr dialog);
    /**
     * Since 2.2. Closes the player's dialog, as `/dialog clear`.
     */
    SsStatus (*clear_dialog)(SsContext *ctx, SsUuid player);
    /**
     * Since 2.3. The player says `text` in chat (Bukkit's `Player.chat`) as an unsigned
     * message: the chat event, then everyone sees it like the player's own. Not for
     * commands; at most 256 characters, without illegal characters.
     */
    SsStatus (*chat)(SsContext *ctx, SsUuid player, SsStr text);
    /**
     * Since 2.4. Shows the player other block states than the world's
     * (`Player.sendBlockChange(s)`), at most 4096 per call; the next real change of a
     * block, or the chunk sent again, shows the world's again.
     */
    SsStatus (*send_block_changes)(SsPluginId plugin, SsUuid player, SsItems_BlockChange changes);
    /**
     * Since 2.4. Shows the player a sign's text at a block (`Player.sendSignChange`); its
     * client shows it only where it sees a sign of that kind.
     */
    SsStatus (*send_sign)(SsPluginId plugin, SsUuid player, SsBlockPos pos, const SsSignSpec *sign);
    /**
     * Since 2.4. Shows the player other equipment of an entity by its network id
     * (`super::entities::prop::NETWORK_ID`; `Player.sendEquipmentChange`), until the
     * entity's equipment changes or it comes into view again.
     */
    SsStatus (*send_equipment)(SsPluginId plugin, SsUuid player, int32_t entity, SsItems_EquipmentItem items);
    /**
     * Since 2.4. Asks the client to load a resource pack (`Player.addResourcePack`); its
     * answers come as `PLAYER_RESOURCE_PACK` events.
     */
    SsStatus (*push_resource_pack)(SsPluginId plugin, SsUuid player, const SsResourcePackSpec *pack);
    /**
     * Since 2.4. Unloads a resource pack by its id from the client, or every one with
     * `all` non-zero (`Player.removeResourcePack(s)`).
     */
    SsStatus (*pop_resource_pack)(SsPluginId plugin, SsUuid player, SsUuid id, SsBool all);
    /**
     * Since 2.4. The name the player list shows for the player (`setPlayerListName`), for
     * every player and those that join later; an empty text shows its name again.
     */
    SsStatus (*set_list_name)(SsPluginId plugin, SsUuid player, SsText name);
    /**
     * Since 2.4. The player's place in the player list (`setPlayerListOrder`): higher
     * numbers come first, 0 by default.
     */
    SsStatus (*set_list_order)(SsPluginId plugin, SsUuid player, int32_t order);
    /**
     * Since 2.4. The ticks left of an item cooldown group (`use_cooldown` group or item id,
     * e.g. `minecraft:ender_pearl`); 0 for none.
     */
    SsStatus (*cooldown)(SsContext *ctx, SsUuid player, SsStr group, int32_t *out);
    /**
     * Since 2.4. Starts an item cooldown of a group for that many ticks, or ends it with 0
     * (`Player.setCooldown`); the client shows it.
     */
    SsStatus (*set_cooldown)(SsContext *ctx, SsUuid player, SsStr group, int32_t ticks);
    /**
     * Since 2.4. Opens a written or writable book's screen (`Player.openBook`) without
     * changing the player's items: the client is shown the book in the main hand for the
     * moment it opens. A written book's texts are resolved for the player first.
     */
    SsStatus (*open_book)(SsContext *ctx, SsUuid player, SsItemStack book);
    /**
     * Since 2.4. Opens the sign editor at a block for a side (`Player.openSign`). A sign
     * of the world there accepts the player's edit (with the `SIGN_CHANGE` event);
     * at a block that is no sign the client only shows its editor (a sign sent with
     * `send_block_changes` and `send_sign`) and the edit comes only to packet listeners.
     */
    SsStatus (*open_sign)(SsContext *ctx, SsUuid player, SsBlockPos pos, SsBool front);
    /**
     * Since 2.5. When a player played, online or offline (from its saved data, read on
     * the calling thread); `status::NOT_FOUND` for an offline player without saved data
     * (one that never played).
     */
    SsStatus (*play_times)(SsPluginId plugin, SsUuid player, SsPlayTimes *out);
    /**
     * Since 2.6. Changes the player's profile name and properties (Paper's
     * `setPlayerProfile`; `properties` a JSON array of `{"name", "value", "signature"}`,
     * `textures` carries the skin, as for NPCs): everyone gets the player's tab list entry
     * again and the players that see it see it spawn again with the new skin. Its own
     * client keeps the skin it shows the player in third person until it changes worlds
     * or joins again. Not saved; the UUID stays.
     */
    SsStatus (*set_profile)(SsContext *ctx, SsUuid player, SsStr name, SsStr properties);
    /**
     * Since 2.7. Opens the trading screen of the villager or wandering trader `merchant`
     * of the player's world for the player with its offers (Paper's
     * `HumanEntity.openMerchant(villager, force)`): it trades as at the villager, without
     * the interaction's checks, statistic and special prices. With `force` a player
     * trading with it now leaves its screen first. `status::NOT_FOUND` for an unknown
     * player or entity, `status::INVALID_ARGUMENT` for an entity that is no villager or
     * wandering trader, `status::DENIED` when it trades already and `force` is not set.
     */
    SsStatus (*open_merchant)(SsContext *ctx, SsUuid player, SsUuid merchant, SsBool force);
    /**
     * Since 2.8. The chunks the player's client has now (sent and not forgotten since),
     * each as `x & 0xffffffff | z << 32` (Paper's `getSentChunkKeys`).
     */
    SsStatus (*sent_chunks)(SsContext *ctx, SsUuid player, const SsListSink_i64 *out);
    /**
     * Since 2.9. Where an online player is, from any thread and without waiting for its
     * world: what the world published at the end of its last tick (at most one tick
     * old). For threads off the tick such as a voice chat's audio or a web map's HTTP
     * threads. `status::NOT_FOUND` for a player that is not online or not in a world
     * yet.
     */
    SsStatus (*position)(SsPluginId plugin, SsUuid player, SsPlayerPosition *out);
    /**
     * Since 2.9. `position` of every online player that is in a world, in one call.
     */
    SsStatus (*positions)(SsPluginId plugin, const SsListSink_PlayerPosition *out);
};

/**
 * Objectives, scores and teams of the main scoreboard. A holder is a player name or an
 * entity UUID as text. From any thread.
 */
#define SS_SCOREBOARD_NAME "soulshale.scoreboard"
#define SS_SCOREBOARD_MAJOR 2
#define SS_SCOREBOARD_MINOR 1
struct SsScoreboard {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Adds an objective: name, criterion (e.g. `dummy`), display name.
     * `status::INVALID_ARGUMENT` when it exists.
     */
    SsStatus (*objective_add)(SsPluginId plugin, SsStr name, SsStr criterion, SsText display);
    /**
     * Removes an objective.
     */
    SsStatus (*objective_remove)(SsPluginId plugin, SsStr name);
    /**
     * Shows an objective in a display slot (`display_slot`); an empty name clears it.
     */
    SsStatus (*objective_display)(SsPluginId plugin, uint32_t slot, SsStr name);
    /**
     * A score of a holder in an objective; `status::NOT_FOUND` when it has none.
     */
    SsStatus (*score)(SsPluginId plugin, SsStr objective, SsStr holder, int32_t *out);
    /**
     * Sets a score.
     */
    SsStatus (*score_set)(SsPluginId plugin, SsStr objective, SsStr holder, int32_t value);
    /**
     * Resets a holder's score in an objective (empty: in all).
     */
    SsStatus (*score_reset)(SsPluginId plugin, SsStr objective, SsStr holder);
    /**
     * Adds a team.
     */
    SsStatus (*team_add)(SsPluginId plugin, SsStr name);
    /**
     * Removes a team.
     */
    SsStatus (*team_remove)(SsPluginId plugin, SsStr name);
    /**
     * Puts a holder into a team (leaving its old one).
     */
    SsStatus (*team_join)(SsPluginId plugin, SsStr team, SsStr holder);
    /**
     * Takes a holder out of its team.
     */
    SsStatus (*team_leave)(SsPluginId plugin, SsStr holder);
    /**
     * Changes a team option (`team_option`): texts as JSON text or plain, the others
     * in their `/team modify` form.
     */
    SsStatus (*team_set)(SsPluginId plugin, SsStr team, uint32_t option, SsStr value);
    /**
     * The team of a holder; `status::NOT_FOUND` for none.
     */
    SsStatus (*team_of)(SsPluginId plugin, SsStr holder, SsStrBuf *out);
    /**
     * The teams' names in creation order.
     */
    SsStatus (*teams)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * A team (one element); `status::NOT_FOUND` for an unknown team.
     */
    SsStatus (*team)(SsPluginId plugin, SsStr name, const SsListSink_TeamInfo *out);
    /**
     * Every objective. Since 2.1.
     */
    SsStatus (*objectives)(SsPluginId plugin, const SsListSink_ObjectiveInfo *out);
    /**
     * Changes an objective's display name and `render_type`, as `/scoreboard
     * objectives modify`. Since 2.1.
     */
    SsStatus (*objective_set)(SsPluginId plugin, SsStr name, SsText display, uint32_t render_type);
    /**
     * Sets an objective's `number_format` with its value (JSON text). Since 2.1.
     */
    SsStatus (*objective_set_format)(SsPluginId plugin, SsStr name, uint32_t format, SsText value);
    /**
     * The scores of an objective. Since 2.1.
     */
    SsStatus (*scores)(SsPluginId plugin, SsStr objective, const SsListSink_ScoreInfo *out);
    /**
     * Every holder with a score. Since 2.1.
     */
    SsStatus (*holders)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * Locks or unlocks a score (creating it), as `/scoreboard players enable`. Since 2.1.
     */
    SsStatus (*score_set_locked)(SsPluginId plugin, SsStr objective, SsStr holder, SsBool locked);
    /**
     * Sets a score's display name (empty: none), creating it. Since 2.1.
     */
    SsStatus (*score_set_display)(SsPluginId plugin, SsStr objective, SsStr holder, SsText display);
    /**
     * Sets a score's `number_format` with its value (JSON text). Since 2.1.
     */
    SsStatus (*score_set_format)(SsPluginId plugin, SsStr objective, SsStr holder, uint32_t format, SsText value);
};

/**
 * Custom boss bars. A key is `namespace:path`; without a namespace the plugin's id. From
 * any thread.
 */
#define SS_BOSS_BARS_NAME "soulshale.bossbars"
#define SS_BOSS_BARS_MAJOR 2
#define SS_BOSS_BARS_MINOR 1
struct SsBossBars {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Creates a boss bar with a name.
     */
    SsStatus (*create)(SsPluginId plugin, SsStr key, SsText name);
    /**
     * Removes a boss bar.
     */
    SsStatus (*remove)(SsPluginId plugin, SsStr key);
    /**
     * A boss bar's state.
     */
    SsStatus (*get)(SsPluginId plugin, SsStr key, SsBossBarState *out);
    /**
     * Changes a boss bar's state.
     */
    SsStatus (*set)(SsPluginId plugin, SsStr key, const SsBossBarState *state);
    /**
     * Renames a boss bar.
     */
    SsStatus (*set_name)(SsPluginId plugin, SsStr key, SsText name);
    /**
     * Shows (non-zero) or hides a boss bar for a player.
     */
    SsStatus (*show)(SsPluginId plugin, SsStr key, SsUuid player, SsBool shown);
    /**
     * The keys of all custom boss bars (also those of `/bossbar` and of other plugins).
     */
    SsStatus (*list)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * A boss bar with its name and players (one element); `status::NOT_FOUND` for an
     * unknown key.
     */
    SsStatus (*info)(SsPluginId plugin, SsStr key, const SsListSink_BossBarInfo *out);
    /**
     * Since 2.1. The boss bar of an entity (a wither's, the ender dragon's of its fight)
     * with its name and players (one element); `status::NOT_FOUND` for an entity
     * without one.
     */
    SsStatus (*entity_bar)(SsContext *ctx, SsUuid entity, const SsListSink_EntityBarInfo *out);
    /**
     * Since 2.1. Changes the boss bar of an entity. The game changes it on as Vanilla
     * does: the progress follows the entity's health, the players those near it.
     */
    SsStatus (*set_entity_bar)(SsContext *ctx, SsUuid entity, const SsEntityBarState *state);
    /**
     * Since 2.1. Renames the boss bar of an entity (until the entity is renamed).
     */
    SsStatus (*set_entity_bar_name)(SsContext *ctx, SsUuid entity, SsText name);
    /**
     * Since 2.1. Shows (non-zero) or hides the boss bar of an entity for a player.
     */
    SsStatus (*show_entity_bar)(SsContext *ctx, SsUuid entity, SsUuid player, SsBool shown);
};

/**
 * The server as a whole.
 */
#define SS_SERVER_NAME "soulshale.server"
#define SS_SERVER_MAJOR 2
#define SS_SERVER_MINOR 5
struct SsServer {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Tick statistics and player counts.
     */
    SsStatus (*stats)(SsPluginId plugin, SsServerStats *out);
    /**
     * Replaces the server list's message of the day.
     */
    SsStatus (*set_motd)(SsPluginId plugin, SsText motd);
    /**
     * Sends a system message to every player and the log.
     */
    SsStatus (*broadcast)(SsPluginId plugin, SsText message);
    /**
     * Adds an entry to an access list (non-zero `add`) or removes it.
     */
    SsStatus (*access_set)(SsPluginId plugin, const SsAccessEntry *entry, SsBool add);
    /**
     * Whether a player (or address) is on an access list (0 or 1).
     */
    SsStatus (*access_get)(SsPluginId plugin, uint32_t list, SsUuid player, SsStr name, SsBool *out);
    /**
     * The players on an access list (not `IP_BAN` and `WHITELIST_ON`).
     */
    SsStatus (*access_list)(SsPluginId plugin, uint32_t list, const SsListSink_Uuid *out);
    /**
     * Since 2.1. The state of `/tick`: `tick_flag` bits.
     */
    SsStatus (*tick_state)(SsPluginId plugin, uint32_t *out);
    /**
     * Since 2.1. Whether the plugin lets the empty server pause
     * (`pause-when-empty-seconds`, Paper's `allowPausing`): it pauses only while no plugin
     * forbids it. Every plugin allows it until it says otherwise.
     */
    SsStatus (*set_pause_allowed)(SsPluginId plugin, SsBool allowed);
    /**
     * Since 2.1. Writes every online player's data file (`PlayerList.saveAll`, Bukkit's
     * `savePlayers`); the writes finish in the players' worlds' next phase.
     */
    SsStatus (*save_players)(SsPluginId plugin);
    /**
     * Since 2.1. Whether players who are not whitelisted are kicked when the whitelist
     * changes (`enforce-whitelist`).
     */
    SsStatus (*whitelist_enforced)(SsPluginId plugin, SsBool *out);
    /**
     * Since 2.1. Sets `enforce-whitelist` until the server stops; turned on, players who
     * are not whitelisted are kicked at once while the whitelist is on.
     */
    SsStatus (*set_whitelist_enforced)(SsPluginId plugin, SsBool enforced);
    /**
     * Since 2.1. The spawn protection radius in blocks (`spawn-protection`).
     */
    SsStatus (*spawn_protection)(SsPluginId plugin, int32_t *out);
    /**
     * Since 2.1. Sets the spawn protection radius (Bukkit's `setSpawnRadius`) until the
     * server stops; 0 turns it off. `status::INVALID_ARGUMENT` when negative.
     */
    SsStatus (*set_spawn_protection)(SsPluginId plugin, int32_t radius);
    /**
     * Since 2.1. The world players respawn in without a bed or anchor
     * (`MinecraftServer.findRespawnDimension`: the world of the respawn data when it is
     * loaded, else the overworld).
     */
    SsStatus (*respawn_world)(SsPluginId plugin, SsWorldHandle *out);
    /**
     * Since 2.2. Whether maintenance mode is on (`/soulshale maintenance`).
     */
    SsStatus (*maintenance)(SsPluginId plugin, SsBool *out);
    /**
     * Since 2.2. Turns maintenance mode on (with a plain text reason, may be empty) or
     * off, as `/soulshale maintenance on|off`: only players with
     * `soulshale.command.maintenance.bypass` may join, players online stay. Applies with
     * the next tick (after `SERVER_MAINTENANCE`, which may cancel it).
     */
    SsStatus (*set_maintenance)(SsPluginId plugin, SsBool on, SsStr reason);
    /**
     * Since 2.2. Schedules a restart in `seconds` with a countdown for the players, as
     * `/soulshale restart`: the server saves and exits with `restart.exit-code`. Replaces
     * a scheduled one. Applies with the next tick (after `SERVER_RESTART_SCHEDULE`).
     */
    SsStatus (*schedule_restart)(SsPluginId plugin, uint32_t seconds, SsStr reason);
    /**
     * Since 2.2. Cancels a scheduled restart; whether one was scheduled.
     */
    SsStatus (*cancel_restart)(SsPluginId plugin, SsBool *out);
    /**
     * Since 2.2. Starts a backup of the worlds (`backup.*`), as `/soulshale backup now`;
     * `SERVER_BACKUP_FINISH` tells when it is written. Does nothing while one runs.
     */
    SsStatus (*start_backup)(SsPluginId plugin);
    /**
     * Since 2.2. Starts generating every chunk of the square of `2 * radius + 1` chunks
     * around chunk `center_x`, `center_z` of a world, as `/soulshale pregen`, in the
     * background without lag. `status::INVALID_ARGUMENT` for a radius below 1 or above
     * 1875000, `status::LIMIT` when the world has one running.
     */
    SsStatus (*start_pregen)(SsPluginId plugin, SsWorldHandle world, int32_t center_x, int32_t center_z, int32_t radius);
    /**
     * Since 2.2. Cancels the chunk pregeneration of a world; whether one ran.
     */
    SsStatus (*cancel_pregen)(SsPluginId plugin, SsWorldHandle world, SsBool *out);
    /**
     * Since 2.2. Whether a player is vanished (`/soulshale vanish`), online or not.
     */
    SsStatus (*vanished)(SsPluginId plugin, SsUuid player, SsBool *out);
    /**
     * Since 2.2. Vanishes a player or shows it again, as `/soulshale vanish`: hidden
     * from players without `soulshale.command.vanish.see` (world, tab list, server list,
     * join and quit messages); kept across restarts. Applies with the next tick (after
     * `PLAYER_VANISH`).
     */
    SsStatus (*set_vanished)(SsPluginId plugin, SsUuid player, SsBool vanished);
    /**
     * Since 2.3. The durations of the last 100 ticks in nanoseconds
     * (`MinecraftServer.tickTimesNanos`, Paper's `getTickTimes`): entry `tick % 100` is
     * that tick's, 0 for a tick that has not run yet.
     */
    SsStatus (*tick_times)(SsPluginId plugin, const SsListSink_i64 *out);
    /**
     * Since 2.4. Sets how many players may be online (`max-players`, Bukkit's
     * `setMaxPlayers`) until the server stops; the server list shows it.
     * `status::INVALID_ARGUMENT` when negative.
     */
    SsStatus (*set_max_players)(SsPluginId plugin, int32_t max);
    /**
     * Since 2.4. Sets the seconds without players after which the server pauses
     * (`pause-when-empty-seconds`) until it stops; 0 or less never pauses.
     */
    SsStatus (*set_pause_when_empty)(SsPluginId plugin, int32_t seconds);
    /**
     * Since 2.4. Makes `world` the world players respawn in without a bed or anchor
     * (`Server::respawn_world`): the dimension of the respawn data, saved with it.
     */
    SsStatus (*set_respawn_world)(SsPluginId plugin, SsWorldHandle world);
    /**
     * Since 2.4. Sends every player the recipes, tags and advancements anew
     * (Bukkit's `updateResources`).
     */
    SsStatus (*update_resources)(SsPluginId plugin);
    /**
     * Since 2.5. Takes the next network id of the server's entity id counter (the one
     * its entities get), for entities a plugin shows with its own packets.
     */
    SsStatus (*next_entity_id)(SsPluginId plugin, int32_t *out);
    /**
     * Since 2.5. The ticks `/tick step` still runs while the game is frozen
     * (`frozenTicksToRun`).
     */
    SsStatus (*frozen_ticks_to_run)(SsPluginId plugin, int32_t *out);
};

/**
 * Entities on their owner.
 */
#define SS_ENTITIES_NAME "soulshale.entities"
#define SS_ENTITIES_MAJOR 2
#define SS_ENTITIES_MINOR 14
struct SsEntities {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Where the entity is.
     */
    SsStatus (*location)(SsContext *ctx, SsUuid entity, SsLocation *out);
    /**
     * Its type.
     */
    SsStatus (*kind)(SsContext *ctx, SsUuid entity, SsKey *out);
    /**
     * Teleports the entity; players may go to another world, other entities only within
     * theirs.
     */
    SsStatus (*teleport)(SsContext *ctx, SsUuid entity, const SsLocation *to);
    /**
     * Sets the entity's motion in blocks per tick (at most 10 per axis).
     */
    SsStatus (*set_velocity)(SsContext *ctx, SsUuid entity, SsVec3 velocity);
    /**
     * Spawns an entity as `/summon` does; writes its UUID.
     */
    SsStatus (*spawn)(SsContext *ctx, SsWorldHandle world, const SsSpawnSpec *spec, SsUuid *out);
    /**
     * Removes an entity (not a player).
     */
    SsStatus (*remove)(SsContext *ctx, SsUuid entity);
    /**
     * The entities within a radius of a position, nearest first, of one type
     * (`key::NONE`: any).
     */
    SsStatus (*near)(SsContext *ctx, SsWorldHandle world, SsVec3 center, double radius, SsKey kind, const SsListSink_Uuid *out);
    /**
     * The entities whose bounding box intersects a box (each side at most
     * `entity_limits::MAX_BOX_SIDE`), in the order of the world's entity sections, of
     * one type (`key::NONE`: any).
     */
    SsStatus (*in_box)(SsContext *ctx, SsWorldHandle world, SsAabb area, SsKey kind, const SsListSink_EntityInfo *out);
    /**
     * A property (`prop`).
     */
    SsStatus (*get)(SsContext *ctx, SsUuid entity, uint32_t prop, SsValue *out);
    /**
     * Changes a property (`prop`).
     */
    SsStatus (*set)(SsContext *ctx, SsUuid entity, uint32_t prop, const SsValue *value);
    /**
     * The custom name as JSON text; `status::NOT_FOUND` without one.
     */
    SsStatus (*name)(SsContext *ctx, SsUuid entity, SsStrBuf *out);
    /**
     * Sets the custom name; an empty text removes it.
     */
    SsStatus (*set_name)(SsContext *ctx, SsUuid entity, SsText name);
    /**
     * The passengers, first the controlling one.
     */
    SsStatus (*passengers)(SsContext *ctx, SsUuid entity, const SsListSink_Uuid *out);
    /**
     * The vehicle; `status::NOT_FOUND` when it rides nothing.
     */
    SsStatus (*vehicle)(SsContext *ctx, SsUuid entity, SsUuid *out);
    /**
     * Mounts the entity on a vehicle as `/ride mount` (it leaves its old vehicle); a
     * player may be the vehicle too.
     */
    SsStatus (*mount)(SsContext *ctx, SsUuid entity, SsUuid vehicle);
    /**
     * Dismounts the entity as `/ride dismount`.
     */
    SsStatus (*dismount)(SsContext *ctx, SsUuid entity);
    /**
     * An attribute of a living entity, e.g. the key of `minecraft:movement_speed`.
     */
    SsStatus (*attribute)(SsContext *ctx, SsUuid entity, SsKey attribute, SsAttributeValue *out);
    /**
     * Sets an attribute's base value as `/attribute ... base set`.
     */
    SsStatus (*set_attribute_base)(SsContext *ctx, SsUuid entity, SsKey attribute, double base);
    /**
     * The modifiers of an attribute, its own then those of a player's equipment.
     */
    SsStatus (*modifiers)(SsContext *ctx, SsUuid entity, SsKey attribute, const SsListSink_AttributeModifier *out);
    /**
     * Adds an attribute modifier as `/attribute ... modifier add`.
     */
    SsStatus (*add_modifier)(SsContext *ctx, SsUuid entity, SsKey attribute, const SsAttributeModifier *modifier);
    /**
     * Removes an attribute modifier by its id.
     */
    SsStatus (*remove_modifier)(SsContext *ctx, SsUuid entity, SsKey attribute, SsStr id);
    /**
     * Gives a living entity an effect.
     */
    SsStatus (*add_effect)(SsContext *ctx, SsUuid entity, const SsEffectSpec *effect);
    /**
     * Removes an effect (`key::NONE`: all).
     */
    SsStatus (*remove_effect)(SsContext *ctx, SsUuid entity, SsKey effect);
    /**
     * The entity's data as `/data get entity` shows it, as SNBT.
     */
    SsStatus (*nbt)(SsContext *ctx, SsUuid entity, SsStrBuf *out);
    /**
     * Merges SNBT into the entity's data as `/data merge entity` (not players).
     */
    SsStatus (*merge_nbt)(SsContext *ctx, SsUuid entity, SsStr snbt);
    /**
     * A persistent data value (one element); `status::NOT_FOUND` when there is none.
     * Keys are `namespace:path`; without a namespace the plugin's id. Saved with the
     * entity.
     */
    SsStatus (*data)(SsContext *ctx, SsUuid entity, SsStr key, const SsListSink_DataValue *out);
    /**
     * Sets a persistent data value (at most `data_limits::MAX_VALUE` bytes and
     * `data_limits::MAX_KEYS` keys).
     */
    SsStatus (*set_data)(SsContext *ctx, SsUuid entity, SsStr key, const SsDataValue *value);
    /**
     * Removes a persistent data value; OK when there is none.
     */
    SsStatus (*remove_data)(SsContext *ctx, SsUuid entity, SsStr key);
    /**
     * The persistent data keys.
     */
    SsStatus (*data_keys)(SsContext *ctx, SsUuid entity, const SsListSink_Str *out);
    /**
     * The players the entity is shown to.
     */
    SsStatus (*viewers)(SsContext *ctx, SsUuid entity, const SsListSink_Uuid *out);
    /**
     * Since 2.1. Gives a living entity an attribute its type does not have
     * (`Attributable.registerAttribute`) at the attribute's default; writes true, also
     * when it has the attribute already. `status::INVALID_ARGUMENT` for a key that is no
     * attribute.
     */
    SsStatus (*register_attribute)(SsContext *ctx, SsUuid entity, SsKey attribute, SsBool *out);
    /**
     * Since 2.2. The entity does an action (`entity_action`); writes what the action
     * says. `status::INVALID_ARGUMENT` for an entity the action is not for.
     */
    SsStatus (*act)(SsContext *ctx, SsUuid entity, const SsActionSpec *spec, SsValue *out);
    /**
     * Since 2.3. Hurts the entity as `hurtServer` (Bukkit's `Damageable.damage`): armour,
     * effects, invulnerability and the hurt events as for any damage. Writes whether it
     * was hurt. The causing and direct entities must be in the same world.
     */
    SsStatus (*damage)(SsContext *ctx, SsUuid entity, float amount, const SsDamageSpec *source, SsBool *out);
    /**
     * Since 2.11. An action that writes a text (the `entity_action`s marked "for
     * `act_text`"); `status::INVALID_ARGUMENT` for an entity the action is not for.
     */
    SsStatus (*act_text)(SsContext *ctx, SsUuid entity, const SsActionSpec *spec, SsStrBuf *out);
};

/**
 * Mobs' AI and NPCs.
 */
#define SS_AI_NAME "soulshale.ai"
#define SS_AI_MAJOR 2
#define SS_AI_MINOR 1
struct SsAi {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The mob's target; `status::NOT_FOUND` for none.
     */
    SsStatus (*target)(SsContext *ctx, SsUuid mob, SsUuid *out);
    /**
     * Sets the mob's target (`Uuid::NIL` forgets it), with the target event.
     */
    SsStatus (*set_target)(SsContext *ctx, SsUuid mob, SsUuid target);
    /**
     * Lets the mob walk to a position with a speed modifier (1 normal) by its own path
     * finding; a speed of 0 or less stops it. `status::NOT_FOUND` when no path is found.
     */
    SsStatus (*navigate)(SsContext *ctx, SsUuid mob, SsVec3 to, double speed);
    /**
     * Makes the mob walk straight towards a point at a speed modifier, for one AI tick,
     * without path finding; a plugin that finds its own paths calls it every tick.
     */
    SsStatus (*move_to)(SsContext *ctx, SsUuid mob, SsVec3 to, double speed);
    /**
     * The mob's melee attack on an entity (`Mob.doHurtTarget`: its attack damage with its
     * weapon, knockback and enchantments, the attack event), with the swing of its arm;
     * writes whether it hit.
     */
    SsStatus (*attack)(SsContext *ctx, SsUuid mob, SsUuid target, SsBool *out);
    /**
     * Adds a plugin goal to the mob; writes its id. Mobs without plugin goals keep
     * Vanilla's goals and random sequence unchanged.
     */
    SsStatus (*add_goal)(SsContext *ctx, SsUuid mob, const SsGoalSpec *goal, uint64_t *out);
    /**
     * Removes a plugin goal; its `drop` runs.
     */
    SsStatus (*remove_goal)(SsContext *ctx, SsUuid mob, uint64_t goal);
    /**
     * Removes the mob's Vanilla goals (`goal_clear` bits).
     */
    SsStatus (*clear_goals)(SsContext *ctx, SsUuid mob, uint32_t which);
    /**
     * Spawns an NPC and writes its UUID: a mob, or a player NPC that clients see as a
     * player with the spec's profile and tab list entry. It moves with the server's
     * physics; `navigate`, `move_to`, `attack` and entity properties control it. It is
     * never saved and never despawns. `status::INVALID_ARGUMENT` for an unknown or
     * non-living type, a bad name or properties, a UUID in use.
     */
    SsStatus (*spawn_npc)(SsContext *ctx, SsWorldHandle world, const SsNpcSpec *spec, SsUuid *out);
    /**
     * Changes a player NPC's profile (name and properties as in `NpcSpec`); its viewers
     * get the player again.
     */
    SsStatus (*set_npc_profile)(SsContext *ctx, SsUuid npc, SsStr name, SsStr properties);
    /**
     * Since 2.1. Adds a plugin goal whose functions get a context (`ContextGoalSpec`);
     * writes its id. `remove_goal` removes it.
     */
    SsStatus (*add_context_goal)(SsContext *ctx, SsUuid mob, const SsContextGoalSpec *goal, uint64_t *out);
    /**
     * Since 2.1. The mob's goals (`MobGoals.getAllGoals`): the goal selector's, then the
     * target selector's, each with its Vanilla goals before its plugin goals.
     * `status::UNSUPPORTED` for brain mobs (villagers, piglins, ...), which act through
     * their brain.
     */
    SsStatus (*goals)(SsContext *ctx, SsUuid mob, const SsListSink_GoalInfo *out);
    /**
     * Since 2.1. Removes the mob's Vanilla goals with a key from both selectors
     * (`MobGoals.removeGoal(mob, key)`), with its next AI tick (a running one stops then).
     * `status::NOT_FOUND` when it has none with that key.
     */
    SsStatus (*remove_vanilla_goals)(SsContext *ctx, SsUuid mob, SsKey key);
    /**
     * Since 2.1. Finds a path of the mob to a position with its own navigation
     * (`Pathfinder.findPath(location, radius)`: `createPath` with `reach` as its reach
     * range, 0 to 256) without following it; writes its points. `status::NOT_FOUND` when
     * there is none.
     */
    SsStatus (*find_path)(SsContext *ctx, SsUuid mob, SsVec3 to, int32_t reach, const SsListSink_PathPoint *out);
    /**
     * Since 2.1. The path the mob follows (`Pathfinder.getCurrentPath`);
     * `status::NOT_FOUND` when it follows none.
     */
    SsStatus (*path)(SsContext *ctx, SsUuid mob, const SsListSink_PathPoint *out);
    /**
     * Since 2.1. Bits of `nav_flag` of the mob's navigation.
     */
    SsStatus (*nav_flags)(SsContext *ctx, SsUuid mob, uint32_t *out);
    /**
     * Since 2.1. Sets the bits of `nav_flag` of the mob's navigation.
     */
    SsStatus (*set_nav_flags)(SsContext *ctx, SsUuid mob, uint32_t flags);
    /**
     * Since 2.1. Turns the mob's head towards a point through its look control
     * (`Mob.lookAt(x, y, z, headRotationSpeed, maxHeadPitch)`), for its next tick. A
     * negative speed or pitch takes the mob's own (`getHeadRotSpeed`, `getMaxHeadXRot`).
     */
    SsStatus (*look_at)(SsContext *ctx, SsUuid mob, SsVec3 at, float yaw_speed, float pitch_max);
};

/**
 * The worlds.
 */
#define SS_WORLDS_NAME "soulshale.worlds"
#define SS_WORLDS_MAJOR 2
#define SS_WORLDS_MINOR 12
struct SsWorlds {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The worlds, loaded or not, in index order.
     */
    SsStatus (*list)(SsPluginId plugin, const SsListSink_WorldHandle *out);
    /**
     * What a world is (one element).
     */
    SsStatus (*info)(SsPluginId plugin, SsWorldHandle world, const SsListSink_WorldInfo *out);
    /**
     * The world of a dimension key or folder name; `status::NOT_FOUND` for none.
     */
    SsStatus (*find)(SsPluginId plugin, SsStr name, SsWorldHandle *out);
    /**
     * Creates an extra world, or loads it when its folder holds one (which keeps its seed
     * and generator), and writes its handle. It loads in the next global phase (the event
     * `WORLD_LOAD`); until then it is not usable.
     */
    SsStatus (*create)(SsPluginId plugin, const SsWorldCreate *spec, SsWorldHandle *out);
    /**
     * `create` that opens the world before it returns: an exclusive context can use it at
     * once. Its `WORLD_LOAD` follows in the next global phase.
     */
    SsStatus (*open)(SsContext *ctx, const SsWorldCreate *spec, SsWorldHandle *out);
    /**
     * Unloads an extra world in the next global phase, its chunks saved when `save` is
     * non-zero. `status::DENIED` for the default world's dimensions,
     * `status::INVALID_ARGUMENT` while players are in it.
     */
    SsStatus (*unload)(SsPluginId plugin, SsWorldHandle world, SsBool save);
    /**
     * The time of day in ticks (`/time query daytime` without the modulo).
     */
    SsStatus (*time)(SsPluginId plugin, SsWorldHandle world, int64_t *out);
    /**
     * Sets the time of day (`/time set`).
     */
    SsStatus (*set_time)(SsPluginId plugin, SsWorldHandle world, int64_t time);
    /**
     * The weather. The weather is the server's (Vanilla keeps one for all dimensions), so
     * every world reports the same.
     */
    SsStatus (*weather)(SsPluginId plugin, SsWorldHandle world, SsWeatherInfo *out);
    /**
     * Sets the weather (`weather`) for a duration in ticks (-1: Vanilla's random
     * duration), as `/weather`.
     */
    SsStatus (*set_weather)(SsPluginId plugin, SsWorldHandle world, uint32_t weather, int32_t duration_ticks);
    /**
     * A game rule's value as `/gamerule` shows it, by its name (e.g. `keep_inventory`).
     */
    SsStatus (*game_rule)(SsPluginId plugin, SsWorldHandle world, SsStr rule, SsStrBuf *out);
    /**
     * Sets a game rule (`true`, `false` or a number).
     */
    SsStatus (*set_game_rule)(SsPluginId plugin, SsWorldHandle world, SsStr rule, SsStr value);
    /**
     * The world's spawn: where players without a respawn point appear in it.
     */
    SsStatus (*spawn)(SsContext *ctx, SsWorldHandle world, SsLocation *out);
    /**
     * Sets the world's spawn (`to.world` is ignored), as `/setworldspawn` there.
     */
    SsStatus (*set_spawn)(SsContext *ctx, SsWorldHandle world, const SsLocation *to);
    /**
     * The world border.
     */
    SsStatus (*border)(SsContext *ctx, SsWorldHandle world, SsBorderInfo *out);
    /**
     * Changes the world border as `/worldborder` (clients are told).
     */
    SsStatus (*set_border)(SsContext *ctx, SsWorldHandle world, const SsBorderInfo *border);
    /**
     * An explosion as TNT makes it.
     */
    SsStatus (*explode)(SsContext *ctx, SsWorldHandle world, const SsExplosionSpec *spec);
    /**
     * Traces a ray and writes the nearest hit (`kind` `ray_hit::MISS` for none).
     */
    SsStatus (*raytrace)(SsContext *ctx, SsWorldHandle world, const SsRaySpec *ray, SsRayHit *out);
    /**
     * The collision boxes of the blocks that intersect `area`, as entities collide with
     * them (Vanilla's `getBlockCollisions`; flags from `collide_flag`: the world
     * border's too, cut to the area). Chunks that are not loaded have none.
     * `status::INVALID_ARGUMENT` for a side longer than `query_limits::MAX_EXTENT`.
     */
    SsStatus (*collision_boxes)(SsContext *ctx, SsWorldHandle world, SsAabb area, uint32_t flags, const SsListSink_Aabb *out);
    /**
     * What a box overlaps (`box_hit` bits; flags from `collide_flag`).
     */
    SsStatus (*box_check)(SsContext *ctx, SsWorldHandle world, SsAabb area, uint32_t flags, uint32_t *out);
    /**
     * Collides a movement of a box as Vanilla's `Entity.collide` does (blocks, the world
     * border, the step up), the same physics the server's own movement check uses.
     */
    SsStatus (*collide_move)(SsContext *ctx, SsWorldHandle world, const SsMoveQuery *query, SsMoveResult *out);
    /**
     * Since 2.1. Strikes a lightning bolt at `pos` (`flags` from `lightning_flag`); writes
     * the bolt's UUID.
     */
    SsStatus (*strike_lightning)(SsContext *ctx, SsWorldHandle world, SsVec3 pos, uint32_t flags, SsUuid *out);
    /**
     * Since 2.2. The game time (`Level.getGameTime`): ticks the world has run, which
     * `set_time` does not change.
     */
    SsStatus (*game_time)(SsContext *ctx, SsWorldHandle world, int64_t *out);
    /**
     * Since 2.2. How much this tick darkens the sky light (`skyDarken`, 0 to 11: the time
     * of day and the weather).
     */
    SsStatus (*sky_darken)(SsContext *ctx, SsWorldHandle world, int32_t *out);
    /**
     * Since 2.3. The world's view distance in chunks (`World.getViewDistance`): its
     * configured one or the last a plugin set; memory pressure
     * (`performance.overload.memory-percent`) may send less for a while.
     * `status::NOT_FOUND` for a world that is not loaded.
     */
    SsStatus (*view_distance)(SsPluginId plugin, SsWorldHandle world, int32_t *out);
    /**
     * Since 2.3. Sets the world's view distance in chunks, `distance_limits::MIN` to
     * `distance_limits::MAX` (`World.setViewDistance`): the players' chunks follow in
     * the world's next tick and their clients learn it. `status::INVALID_ARGUMENT`
     * outside the limits, `status::NOT_FOUND` for a world that is not loaded.
     */
    SsStatus (*set_view_distance)(SsPluginId plugin, SsWorldHandle world, int32_t distance);
    /**
     * Since 2.3. The world's simulation distance in chunks (`World.getSimulationDistance`):
     * its configured one or the last a plugin set; the overload regulator
     * (`performance.overload`) may tick less for a while. `status::NOT_FOUND` for a
     * world that is not loaded.
     */
    SsStatus (*simulation_distance)(SsPluginId plugin, SsWorldHandle world, int32_t *out);
    /**
     * Since 2.3. Sets the world's simulation distance in chunks, `distance_limits::MIN`
     * to `distance_limits::MAX` (`World.setSimulationDistance`), in the world's next
     * tick. `status::INVALID_ARGUMENT` outside the limits, `status::NOT_FOUND` for a
     * world that is not loaded.
     */
    SsStatus (*set_simulation_distance)(SsPluginId plugin, SsWorldHandle world, int32_t distance);
    /**
     * Since 2.4. Places a tree-like configured feature of the data packs (types `tree`,
     * `huge_fungus`, `huge_red_mushroom`, `huge_brown_mushroom` and `chorus_plant`) at
     * `origin` as a growing sapling does (`ConfiguredFeature.place` on the live world, its
     * blocks set with neighbour updates); `feature_flag::CAPTURE` only answers what it
     * would set. The result lists each block it set once, in order, with its state after;
     * none when it did not place (no soil or room, or a chunk of the 3 × 3 around `origin`
     * is not loaded). `status::NOT_FOUND` for another feature,
     * `status::INVALID_ARGUMENT` for an origin outside the world.
     */
    SsStatus (*place_feature)(SsContext *ctx, SsWorldHandle world, const SsFeatureSpec *spec, const SsListSink_FeatureBlock *out);
    /**
     * Since 2.5. The mob cap of a `spawn_category` in a world (Bukkit's
     * `getSpawnLimit`): a plugin's, else the configured one.
     */
    SsStatus (*spawn_limit)(SsContext *ctx, SsWorldHandle world, uint32_t category, int32_t *out);
    /**
     * Since 2.5. Sets the mob cap of a `spawn_category` (Bukkit's `setSpawnLimit`, not
     * saved); a negative limit goes back to the configured one.
     */
    SsStatus (*set_spawn_limit)(SsContext *ctx, SsWorldHandle world, uint32_t category, int32_t limit);
    /**
     * Since 2.5. Ticks between the natural spawn rounds of a `spawn_category` (Bukkit's
     * `getTicksPerSpawns`): a plugin's, else the configured interval; 0 when a plugin
     * turned the category off.
     */
    SsStatus (*ticks_per_spawn)(SsContext *ctx, SsWorldHandle world, uint32_t category, int32_t *out);
    /**
     * Since 2.5. Sets the ticks between natural spawn rounds of a `spawn_category`
     * (Bukkit's `setTicksPerSpawns`, not saved): 0 spawns none of it, a negative value
     * goes back to the configured interval.
     */
    SsStatus (*set_ticks_per_spawn)(SsContext *ctx, SsWorldHandle world, uint32_t category, int32_t ticks);
    /**
     * Since 2.5. The `spawn_flag` bits of what natural spawning spawns in a world.
     */
    SsStatus (*spawn_flags)(SsContext *ctx, SsWorldHandle world, uint32_t *out);
    /**
     * Since 2.5. Sets what natural spawning spawns (Bukkit's `setSpawnFlags`, not saved);
     * the difficulty and the game rules still apply.
     */
    SsStatus (*set_spawn_flags)(SsContext *ctx, SsWorldHandle world, uint32_t flags);
    /**
     * Since 2.5. Whether the world's generation settings ask for a bonus chest
     * (`world_gen_settings.dat`'s `bonus_chest`).
     */
    SsStatus (*bonus_chest)(SsContext *ctx, SsWorldHandle world, SsBool *out);
    /**
     * Since 2.5. A game event at `pos` (`Level.gameEvent`: vibrations, sculk, wardens),
     * caused by the entity `source` of this world (`Uuid::NIL`: none).
     * `status::NOT_FOUND` for an unknown event (`minecraft:game_event`).
     */
    SsStatus (*game_event)(SsContext *ctx, SsWorldHandle world, SsKey event, SsVec3 pos, SsUuid source);
    /**
     * Since 2.5. The nearest structure of `structure` (a structure id or `#tag`) within
     * `radius` chunks of `from`, as `/locate structure` finds it; `skip_known` skips
     * structures found before and marks the one found (an explorer map's search).
     * `status::NOT_FOUND` when there is none, the world generates no structures or the
     * structure is unknown.
     */
    SsStatus (*locate_structure)(SsContext *ctx, SsWorldHandle world, SsBlockPos from, SsStr structure, int32_t radius, SsBool skip_known, SsStructureHit *out);
    /**
     * Since 2.5. The state of the world's dragon fight; `status::NOT_FOUND` in a world
     * without one.
     */
    SsStatus (*dragon_fight)(SsContext *ctx, SsWorldHandle world, SsDragonFightInfo *out);
    /**
     * Since 2.5. An action of the world's dragon fight (`dragon_fight_action`);
     * `status::NOT_FOUND` in a world without one.
     */
    SsStatus (*dragon_fight_act)(SsContext *ctx, SsWorldHandle world, uint32_t action, int64_t arg, SsBool *out);
    /**
     * Since 2.6. The nearest of the biomes of `search` around its start, as `/locate biome`
     * finds it (`BiomeSource.findClosestBiome3d`; Paper's `locateNearestBiome`).
     * `status::NOT_FOUND` when there is none in reach or the world has no generator;
     * `status::INVALID_ARGUMENT` for a start beyond the world's 30 million blocks.
     */
    SsStatus (*locate_biome)(SsContext *ctx, SsWorldHandle world, const SsBiomeSearch *search, SsBiomeHit *out);
    /**
     * Since 2.8. A property of the world (`world_prop`).
     */
    SsStatus (*prop)(SsContext *ctx, SsWorldHandle world, uint32_t prop, SsValue *out);
    /**
     * Since 2.8. Sets a property of the world (`world_prop`).
     */
    SsStatus (*set_prop)(SsContext *ctx, SsWorldHandle world, uint32_t prop, const SsValue *value);
    /**
     * Since 2.8. Where lightning near `pos` strikes (`findLightningTargetAround`: a
     * lightning rod in reach, else a living entity under the open sky in reach, else the
     * top of the column), a `value_tag::VEC3` block position; with `rod_only` only a
     * rod, none without one. Uses the world's random.
     */
    SsStatus (*lightning_target)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBool rod_only, SsValue *out);
    /**
     * Since 2.8. The plugin data of the world or of the loaded chunk `x`, `z`
     * (`data_scope`): uncompressed NBT with a named root compound, empty without any.
     * `status::NOT_FOUND` for a chunk that is not loaded.
     */
    SsStatus (*plugin_data)(SsContext *ctx, SsWorldHandle world, uint32_t scope, int32_t x, int32_t z, const SsByteSink *out);
    /**
     * Since 2.8. Replaces that plugin data (an empty compound removes it); saved with the
     * world or the chunk.
     */
    SsStatus (*set_plugin_data)(SsContext *ctx, SsWorldHandle world, uint32_t scope, int32_t x, int32_t z, SsBytes nbt);
    /**
     * Since 2.8. Where a player with the respawn point `at` (its block position, yaw and
     * pitch; `forced` as `/spawnpoint` sets it) respawns in this world
     * (`findRespawnAndUseSpawnBlock` without using an anchor charge): beside a usable bed
     * or charged anchor, or on a free forced position. `status::NOT_FOUND` when the
     * bed or anchor is gone or the forced position is blocked. Loads the chunks there.
     */
    SsStatus (*respawn_position)(SsContext *ctx, SsWorldHandle world, const SsLocation *at, SsBool forced, SsLocation *out);
    /**
     * Since 2.10. The points of interest within `radius` blocks of `center` (at most
     * `query_limits::MAX_POI_RADIUS`; a square of loaded POI sections, then the
     * distance) that `occupancy` (`poi_occupancy`) accepts, nearest first. Only loaded
     * chunks are searched; no chunk is loaded.
     */
    SsStatus (*poi)(SsContext *ctx, SsWorldHandle world, SsBlockPos center, int32_t radius, uint32_t occupancy, const SsListSink_PoiHit *out);
    /**
     * Since 2.10. A world clock (`minecraft:world_clock`) as the world sees it;
     * `status::NOT_FOUND` for an unknown clock.
     */
    SsStatus (*clock)(SsContext *ctx, SsWorldHandle world, SsKey clock, SsClockInfo *out);
    /**
     * Since 2.10. Sets a world clock's ticks, rate (above 0) and pause as `/time` does;
     * the players get the clock anew. `status::NOT_FOUND` for an unknown clock,
     * `status::INVALID_ARGUMENT` for a rate of 0 or less.
     */
    SsStatus (*set_clock)(SsContext *ctx, SsWorldHandle world, SsKey clock, const SsClockInfo *info);
    /**
     * Since 2.10. Whether a naturally generated `structure` (`minecraft:worldgen/structure`)
     * covers `pos` (`StructureManager.getStructureWithPieceAt`: inside one of its
     * pieces), from the structure starts of the loaded chunks (no chunk is loaded or
     * generated); `status::NOT_LOADED` when the chunk at `pos` is not loaded,
     * `status::NOT_FOUND` for an unknown structure.
     */
    SsStatus (*structure_at)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsStr structure, SsBool *out);
};

/**
 * Blocks on their owner. States are numeric (`BlockState`); `parse_state` and
 * `state_text` convert them from and to text. Block arrays over a `BlockBox` are indexed
 * `((y - min.y) * size_z + (z - min.z)) * size_x + (x - min.x)`.
 */
#define SS_BLOCKS_NAME "soulshale.blocks"
#define SS_BLOCKS_MAJOR 2
#define SS_BLOCKS_MINOR 7
struct SsBlocks {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The state of a text (`minecraft:stone`, `minecraft:oak_log[axis=x]`).
     */
    SsStatus (*parse_state)(SsPluginId plugin, SsStr text, SsBlockState *out);
    /**
     * The text of a state, e.g. `minecraft:oak_log[axis=y]`.
     */
    SsStatus (*state_text)(SsPluginId plugin, SsBlockState state, SsStrBuf *out);
    /**
     * The block type of a state.
     */
    SsStatus (*state_type)(SsPluginId plugin, SsBlockState state, SsKey *out);
    /**
     * The state at a position; `status::NOT_LOADED` outside loaded chunks.
     */
    SsStatus (*get)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBlockState *out);
    /**
     * Sets a state (`mode` from `set_mode`); writes whether the block changed.
     */
    SsStatus (*set)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBlockState state, uint32_t mode, SsBool *out);
    /**
     * The states of a box into `out` (its volume, at most
     * `block_limits::MAX_BOX_VOLUME`); `block_state::NONE` outside loaded chunks.
     */
    SsStatus (*get_box)(SsContext *ctx, SsWorldHandle world, SsBlockBox area, SsItemsMut_BlockState out);
    /**
     * Sets the states of a box (its volume, in array order); entries of
     * `block_state::NONE` and positions outside loaded chunks are skipped. Writes how
     * many blocks changed.
     */
    SsStatus (*set_box)(SsContext *ctx, SsWorldHandle world, SsBlockBox area, SsItems_BlockState states, uint32_t mode, uint64_t *out);
    /**
     * The block entity as `/data get block` shows it, as SNBT; `status::NOT_FOUND`
     * without one.
     */
    SsStatus (*entity_nbt)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsStrBuf *out);
    /**
     * Merges SNBT into a block entity as `/data merge block`; persistent data
     * (`PublicBukkitValues`) and other servers' keys replace the old value instead (an
     * empty compound removes it). Since 2.5 a beacon reads Paper's `Paper.Range` (its
     * effect range in blocks; negative: Vanilla's) and a beehive Paper's
     * `Bukkit.MaxEntities` (how many bees it holds, 3 in Vanilla) from these keys.
     */
    SsStatus (*merge_entity_nbt)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsStr snbt);
    /**
     * The biome at a position.
     */
    SsStatus (*biome)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsKey *out);
    /**
     * Sets the biome of a box as `/fillbiome` (loaded chunks; clients get the chunks
     * again).
     */
    SsStatus (*set_biome)(SsContext *ctx, SsWorldHandle world, SsBlockBox area, SsKey biome);
    /**
     * The sky and block light at a position.
     */
    SsStatus (*light)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsLight *out);
    /**
     * Since 2.1. Destroys the block as Vanilla's `destroyBlock`: it becomes the fluid it
     * holds; `flags` from `destroy_flag`. The loot is rolled with `tool`
     * (`item_stack::EMPTY`: none) and `breaker` (nil: none), without a drop event.
     * Writes whether the block changed; air does not.
     */
    SsStatus (*destroy)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsItemStack tool, SsUuid breaker, uint32_t flags, SsBool *out);
    /**
     * Since 2.1. The loot the block would drop when broken with `tool` by `breaker`
     * (`Block.getDrops`), rolled once with a random of its own; nothing changes.
     */
    SsStatus (*drops)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsItemStack tool, SsUuid breaker, const SsListSink_ItemStack *out);
    /**
     * Since 2.1. A redstone signal at `pos` (`signal_kind`; `face` from `face`,
     * ignored by `DIRECT_TO` and `NEIGHBOR`), 0 to 15.
     */
    SsStatus (*signal)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, uint32_t face, uint32_t kind, uint32_t *out);
    /**
     * Since 2.1. Bone meal on the block (`BoneMealItem.applyBonemeal` without an item or a
     * player; `face` from `face` for water plants): writes whether it was used.
     */
    SsStatus (*bone_meal)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, uint32_t face, SsBool *out);
    /**
     * Since 2.1. Runs one tick of the block now (`tick_kind`).
     */
    SsStatus (*tick_block)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, uint32_t kind);
    /**
     * Since 2.2. Whether `state` could stay at `pos` (`BlockState.canSurvive`: its
     * support), as Bukkit's `Block.canPlace` asks; nothing changes.
     */
    SsStatus (*can_survive)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBlockState state, SsBool *out);
    /**
     * Since 2.2. Rings the bell at `pos` (`BellBlock.attemptToRing`): `entity` rings it
     * (nil: none), `face` from `face` is the side it is hit on (any other value: the
     * bell's facing). Writes whether it rang; a block that is no bell does not.
     */
    SsStatus (*ring_bell)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsUuid entity, uint32_t face, SsBool *out);
    /**
     * Since 2.3. The state of the bell at `pos`; `status::NOT_FOUND` for a block that is
     * no bell.
     */
    SsStatus (*bell)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBellState *out);
    /**
     * Since 2.3. Releases the bees of the beehive or bee nest at `pos` as Paper's
     * `releaseBees(state, BEE_RELEASED, true)`: `releaseOccupant` also at night, in rain
     * and with a blocked front. Writes the bees that came out;
     * `status::NOT_FOUND` for a block that is no hive.
     */
    SsStatus (*release_bees)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, const SsListSink_Uuid *out);
    /**
     * Since 2.3. The bee `bee` of the same world enters the hive at `pos` as `addOccupant`
     * (it leaves its vehicle, passengers and lead and is saved into the hive). Writes
     * false when the hive is full; `status::NOT_FOUND` for a block that is no hive,
     * `status::INVALID_ARGUMENT` for an entity that is no bee.
     */
    SsStatus (*add_bee)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsUuid bee, SsBool *out);
    /**
     * Since 2.4. Whether a face of a state gives a support (`isFaceSturdy` on an empty
     * level; `face` from `face`, `support` from `support_type`).
     */
    SsStatus (*face_sturdy)(SsPluginId plugin, SsBlockState state, uint32_t face, uint32_t support, SsBool *out);
    /**
     * Since 2.4. The collision boxes of a state at `pos` without an entity
     * (`getCollisionShape`), relative to the block's corner: the random offset of bamboo
     * and pointed dripstone at `pos` included.
     */
    SsStatus (*state_shape)(SsPluginId plugin, SsBlockState state, SsBlockPos pos, const SsListSink_Aabb *out);
    /**
     * Since 2.5. A dispenser or dropper dispenses once as on a redstone pulse
     * (`dispenseFrom`, Bukkit's `Dispenser.dispense` and `Dropper.drop`); false for
     * another block.
     */
    SsStatus (*dispense)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBool *out);
    /**
     * Since 2.5. The song of the jukebox at `pos` stops (`JukeboxSongPlayer.stop`); its
     * disc stays in. False for another block or a jukebox that plays nothing.
     */
    SsStatus (*stop_jukebox)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBool *out);
    /**
     * Since 2.5. The part of the block at `pos` the player `player` of this world breaks
     * per tick (`getDestroyProgress`, Bukkit's `Block.getBreakSpeed`): its main hand,
     * equipment, mining attributes, effects, water and ground.
     */
    SsStatus (*destroy_progress)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsUuid player, float *out);
    /**
     * Since 2.5. Whether the block at `pos` suffocates entities in it
     * (`BlockState.isSuffocating`).
     */
    SsStatus (*is_suffocating)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, SsBool *out);
    /**
     * Since 2.6. A property of the block position (`block_prop`);
     * `status::INVALID_ARGUMENT` where the block has none.
     */
    SsStatus (*prop)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, uint32_t prop, SsValue *out);
    /**
     * Since 2.6. Sets a property of the block position (`block_prop`).
     */
    SsStatus (*set_prop)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, uint32_t prop, const SsValue *value);
    /**
     * Since 2.7. Runs an action of the block at `pos` (`block_action`); the
     * `Value` it wrote. `status::NOT_LOADED` outside loaded chunks.
     */
    SsStatus (*act)(SsContext *ctx, SsWorldHandle world, SsBlockPos pos, const SsBlockActionSpec *spec, SsValue *out);
};

/**
 * Chunks of a world.
 */
#define SS_CHUNKS_NAME "soulshale.chunks"
#define SS_CHUNKS_MAJOR 2
#define SS_CHUNKS_MINOR 4
struct SsChunks {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * How far a chunk is loaded (`chunk_state`).
     */
    SsStatus (*state)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, uint32_t *out);
    /**
     * Loads a chunk now, generating it when it never was: the owner waits. It stays loaded
     * only as long as the world keeps it (a ticket keeps it longer).
     */
    SsStatus (*load)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z);
    /**
     * Force-loads (non-zero) a chunk or ends it, as `/forceload` (saved with the world).
     */
    SsStatus (*set_force_loaded)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, SsBool loaded);
    /**
     * Adds (non-zero) or removes the plugin's ticket on a chunk: it stays loaded and
     * ticking while a plugin holds one (not saved; dropped when the plugin is disabled).
     */
    SsStatus (*set_ticket)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, SsBool held);
    /**
     * Captures a chunk for `capture_nbt`: a full chunk in memory as it is now (a shared
     * copy, cheap), any other its saved record. Writes the capture's handle.
     * `status::INVALID_ARGUMENT` outside the world's coordinate limits.
     */
    SsStatus (*capture)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, uint64_t *out);
    /**
     * Completes a capture: the chunk as Vanilla's chunk NBT, as a region file holds it (a
     * named root with an empty name, uncompressed); `status::NOT_FOUND` for a chunk
     * that was never saved or an unknown handle. Frees the handle, also on failure. From
     * any thread but a world's owner: it may wait for storage.
     */
    SsStatus (*capture_nbt)(SsPluginId plugin, uint64_t capture, const SsByteSink *out);
    /**
     * Reads whole sections of a chunk (`ChunkData`: blocks as palette and indices,
     * biomes, block entities). `status::NOT_LOADED` for a chunk that is not loaded (see
     * `batch_flag::LOAD`), `status::INVALID_ARGUMENT` for a section outside the
     * world's height. A read-only context (an event fired while the world ticks, such as a
     * chunk's load event) reads a chunk that is loaded too; one that `LOAD` would
     * have to load first is `status::WRONG_OWNER` there.
     */
    SsStatus (*read)(SsContext *ctx, SsWorldHandle world, SsChunkData *data);
    /**
     * Writes whole sections of a chunk (`ChunkData`): blocks, biomes and block entity
     * data. Light and heightmaps are recomputed; players get each changed section once.
     * `status::INVALID_ARGUMENT` for an unknown block state or biome id, a palette index
     * out of range or a section outside the world's height; nothing is written then.
     */
    SsStatus (*write)(SsContext *ctx, SsWorldHandle world, SsChunkData *data);
    /**
     * `read` from a thread that runs no plugin callback (the plugin's own threads): it is
     * queued to the world's owner, runs between the world's ticks and the call waits.
     * `status::WRONG_OWNER` from a callback (waiting there could deadlock).
     */
    SsStatus (*read_queued)(SsPluginId plugin, SsWorldHandle world, SsChunkData *data);
    /**
     * `write` from a thread that runs no plugin callback, as `read_queued`.
     */
    SsStatus (*write_queued)(SsPluginId plugin, SsWorldHandle world, SsChunkData *data);
    /**
     * Loads a chunk without waiting, from any thread (2.1): the world loads it, or
     * generates it with `chunk_request_flag::GENERATE`, in its parallel chunk pipeline
     * like the chunks of its players, and `spec.run` runs on the chunk's owner once the
     * request ended. Writes the request's id. `status::INVALID_ARGUMENT` outside the
     * world's coordinate limits; when refused, `spec.drop` does not run.
     */
    SsStatus (*request)(SsPluginId plugin, SsWorldHandle world, int32_t x, int32_t z, uint32_t flags, const SsChunkRequestSpec *spec, uint64_t *out);
    /**
     * Since 2.2. Unloads a chunk soon (`World.unloadChunk`): one that no ticket keeps
     * loaded (no player sees it, not force-loaded, no plugin ticket) unloads within the
     * next two ticks instead of after the world's unload delay, its entities and block
     * entities written back first; without `save` its block changes since the last save
     * are not saved. Answers 0 when a ticket keeps it loaded, non-zero otherwise (also for
     * a chunk that is not loaded).
     */
    SsStatus (*unload)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, SsBool save, SsBool *out);
    /**
     * Since 2.2. Whether a chunk is force-loaded (`/forceload`, `set_force_loaded`).
     */
    SsStatus (*is_force_loaded)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, SsBool *out);
    /**
     * Since 2.2. The force-loaded chunks, each packed as Vanilla's `ChunkPos.toLong`: x in
     * the low 32 bits, z in the high ones.
     */
    SsStatus (*force_loaded)(SsContext *ctx, SsWorldHandle world, const SsListSink_i64 *out);
    /**
     * Since 2.2. Sends a chunk again to the players that see it (`World.refreshChunk`),
     * with their next chunk batch. Answers whether the chunk is loaded.
     */
    SsStatus (*refresh)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, SsBool *out);
    /**
     * Since 2.3. The structures whose starts reach into a chunk (Bukkit's
     * `Chunk.getStructures`: the chunk's structure references), each with the box of its
     * pieces; only starts in loaded chunks. `status::NOT_LOADED` for a chunk that is not
     * loaded.
     */
    SsStatus (*structures)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, const SsListSink_StructureRef *out);
    /**
     * Since 2.3. Sets the ticks players spent in a loaded chunk (`InhabitedTime`, which
     * makes local difficulty grow); saved with the chunk. `status::NOT_LOADED` for a
     * chunk that is not loaded, `status::INVALID_ARGUMENT` for a negative time.
     */
    SsStatus (*set_inhabited_time)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, int64_t ticks);
    /**
     * Since 2.3. The light of a loaded chunk: for each section from the bottom up 2048
     * bytes of sky light, then for each section 2048 bytes of block light, as Vanilla's
     * `DataLayer` packs them (index `y << 8 | z << 4 | x`, the low nibble first). Sky
     * light reads as the client reads it (full light above the highest data, none in a
     * world without sky). `status::NOT_LOADED` for a chunk that is not loaded.
     */
    SsStatus (*light)(SsContext *ctx, SsWorldHandle world, int32_t x, int32_t z, const SsByteSink *out);
    /**
     * Since 2.3. The loaded (full) chunks, packed as `Chunks::force_loaded` packs them.
     */
    SsStatus (*loaded)(SsContext *ctx, SsWorldHandle world, const SsListSink_i64 *out);
    /**
     * Since 2.4. `capture` of many chunks from a thread that runs no plugin callback (a
     * map renderer's threads): one task on the world's owner captures every chunk of
     * `chunks` (packed as `Chunks::force_loaded` packs them) between its ticks, the
     * call waits and writes one capture handle per chunk to `out`, which has the same
     * length. Complete each with `capture_nbt` (on any thread, in parallel) or free it
     * with `release_capture`. At most `chunk_limits::MAX_CAPTURE_BATCH` chunks
     * (`status::LIMIT`); `status::INVALID_ARGUMENT` for a chunk outside the world's
     * coordinate limits or `out` of another length; `status::WRONG_OWNER` from a
     * callback (waiting there could deadlock). Nothing is captured when it fails.
     */
    SsStatus (*capture_queued)(SsPluginId plugin, SsWorldHandle world, SsItems_i64 chunks, SsItemsMut_u64 out);
    /**
     * Since 2.4. Frees a capture without completing it; nothing for an unknown handle.
     */
    SsStatus (*release_capture)(SsPluginId plugin, uint64_t capture);
};

/**
 * Item stacks.
 */
#define SS_ITEMS_NAME "soulshale.items"
#define SS_ITEMS_MAJOR 2
#define SS_ITEMS_MINOR 1
struct SsItems {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * A new stack of an item type; `status::NOT_FOUND` for an unknown item.
     */
    SsStatus (*create)(SsPluginId plugin, SsKey kind, uint32_t count, SsItemStack *out);
    /**
     * A stack from SNBT as `/give` writes it (`{id:"minecraft:stone",count:3}`); checked
     * as Vanilla's codec reads it.
     */
    SsStatus (*from_snbt)(SsPluginId plugin, SsStr snbt, SsItemStack *out);
    /**
     * A stack as SNBT.
     */
    SsStatus (*to_snbt)(SsPluginId plugin, SsItemStack stack, SsStrBuf *out);
    /**
     * A stack from binary NBT (an uncompressed compound with an empty name, as Vanilla
     * saves stacks).
     */
    SsStatus (*from_nbt)(SsPluginId plugin, SsBytes nbt, SsItemStack *out);
    /**
     * A stack as binary NBT.
     */
    SsStatus (*to_nbt)(SsPluginId plugin, SsItemStack stack, const SsByteSink *out);
    /**
     * An independent copy of a stack.
     */
    SsStatus (*copy)(SsPluginId plugin, SsItemStack stack, SsItemStack *out);
    /**
     * Releases a stack the plugin owns.
     */
    SsStatus (*release)(SsPluginId plugin, SsItemStack stack);
    /**
     * The item type (`key::NONE` for the empty stack).
     */
    SsStatus (*kind)(SsPluginId plugin, SsItemStack stack, SsKey *out);
    /**
     * The count (0 for the empty stack).
     */
    SsStatus (*count)(SsPluginId plugin, SsItemStack stack, uint32_t *out);
    /**
     * Sets the count; 0 empties the stack.
     */
    SsStatus (*set_count)(SsPluginId plugin, SsItemStack stack, uint32_t count);
    /**
     * Whether two stacks are of the same item with the same components (counts aside).
     */
    SsStatus (*same)(SsPluginId plugin, SsItemStack a, SsItemStack b, SsBool *out);
    /**
     * A data component as SNBT, e.g. `minecraft:custom_name`, defaults of the item type
     * included; `status::NOT_FOUND` when the stack has none.
     */
    SsStatus (*component)(SsPluginId plugin, SsItemStack stack, SsStr name, SsStrBuf *out);
    /**
     * Sets a data component from SNBT (empty removes it, also a default); the value is
     * checked as Vanilla's codec reads it.
     */
    SsStatus (*set_component)(SsPluginId plugin, SsItemStack stack, SsStr name, SsStr snbt);
    /**
     * A persistent data value (one element), stored in `minecraft:custom_data`
     * (`PublicBukkitValues`); `status::NOT_FOUND` when there is none. Keys as for
     * entities.
     */
    SsStatus (*data)(SsPluginId plugin, SsItemStack stack, SsStr key, const SsListSink_DataValue *out);
    /**
     * Sets a persistent data value.
     */
    SsStatus (*set_data)(SsPluginId plugin, SsItemStack stack, SsStr key, const SsDataValue *value);
    /**
     * Removes a persistent data value; OK when there is none.
     */
    SsStatus (*remove_data)(SsPluginId plugin, SsItemStack stack, SsStr key);
    /**
     * The persistent data keys.
     */
    SsStatus (*data_keys)(SsPluginId plugin, SsItemStack stack, const SsListSink_Str *out);
    /**
     * Since 2.1. A copy of `stack` enchanted as an enchanting table at `levels` levels
     * does (`EnchantmentHelper.enchantItem`: a book becomes an enchanted book) with a
     * random of `seed`; `treasure` draws from every enchantment, else from
     * `#minecraft:in_enchanting_table`. An item that takes no enchantment stays as it is.
     */
    SsStatus (*enchant_with_levels)(SsPluginId plugin, SsItemStack stack, int32_t levels, SsBool treasure, int64_t seed, SsItemStack *out);
    /**
     * Since 2.1. A copy of `stack` damaged by `amount` as `hurtAndBreak` damages it: the
     * enchantments' `item_damage` effects (Unbreaking) first, the empty stack when it
     * breaks; `infinite` for an owner with infinite materials (creative players), which
     * damages nothing.
     */
    SsStatus (*damage_item)(SsPluginId plugin, SsItemStack stack, int32_t amount, SsBool infinite, SsItemStack *out);
    /**
     * Since 2.1. The ticks a furnace burns the stack as fuel (`FuelValues.burnDuration`),
     * 0 for no fuel.
     */
    SsStatus (*fuel_ticks)(SsPluginId plugin, SsItemStack stack, int32_t *out);
};

/**
 * Items of entities and menus. Slots of entities are named as `/item` names them
 * (`container.0`, `weapon.mainhand`, `armor.head`, `enderchest.3`, ...); slots of menus
 * are numbered as click events report them.
 */
#define SS_INVENTORIES_NAME "soulshale.inventories"
#define SS_INVENTORIES_MAJOR 2
#define SS_INVENTORIES_MINOR 3
struct SsInventories {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * A copy of the stack in a slot of an entity (the empty stack for an empty slot).
     */
    SsStatus (*slot)(SsContext *ctx, SsUuid holder, SsStr slot, SsItemStack *out);
    /**
     * Puts a copy of a stack into a slot of an entity (`item_stack::EMPTY` clears it).
     */
    SsStatus (*set_slot)(SsContext *ctx, SsUuid holder, SsStr slot, SsItemStack stack);
    /**
     * Gives a player a copy of a stack as `/give` does (what does not fit drops).
     */
    SsStatus (*give)(SsContext *ctx, SsUuid player, SsItemStack stack);
    /**
     * Opens a plugin menu for a player (its old menu closes) and writes the container id.
     * Clicks fire `INVENTORY_CLICK` marked as a plugin menu; uncancelled clicks move items
     * as in a chest.
     */
    SsStatus (*open_menu)(SsContext *ctx, SsUuid player, const SsMenuSpec *spec, uint32_t *out);
    /**
     * A copy of the stack in a slot of the player's open menu (any menu).
     */
    SsStatus (*menu_slot)(SsContext *ctx, SsUuid player, uint32_t slot, SsItemStack *out);
    /**
     * Puts a copy of a stack into a slot of the player's open menu.
     */
    SsStatus (*set_menu_slot)(SsContext *ctx, SsUuid player, uint32_t slot, SsItemStack stack);
    /**
     * Closes the player's open menu.
     */
    SsStatus (*close_menu)(SsContext *ctx, SsUuid player);
    /**
     * Since 2.1. Creates a container of `size` empty slots (at most 54) that plugin menus
     * show (`MenuSpec::container`): every viewer's menu shows and changes the same slots,
     * and they stay when the menus close. Returns its handle; it lives until released.
     */
    SsStatus (*create_container)(SsPluginId plugin, uint32_t size, uint64_t *out);
    /**
     * Since 2.1. Releases a container: menus open over it keep it until they close.
     */
    SsStatus (*release_container)(SsPluginId plugin, uint64_t container);
    /**
     * Since 2.1. A copy of the stack in a slot of a container.
     */
    SsStatus (*container_slot)(SsPluginId plugin, uint64_t container, uint32_t slot, SsItemStack *out);
    /**
     * Since 2.1. Puts a copy of a stack into a slot of a container; the menus over it show
     * it with their next tick. Callable from any thread and inside events.
     */
    SsStatus (*set_container_slot)(SsPluginId plugin, uint64_t container, uint32_t slot, SsItemStack stack);
    /**
     * Since 2.1. The version of a container's slots: it changes with every change, by
     * plugins or by clicks.
     */
    SsStatus (*container_version)(SsPluginId plugin, uint64_t container, uint64_t *out);
    /**
     * Since 2.1. Changes the title of the player's open menu (`InventoryView.setTitle`):
     * the screen opens again with it and keeps its slots and cursor.
     */
    SsStatus (*set_menu_title)(SsContext *ctx, SsUuid player, SsText title);
    /**
     * Since 2.1. A copy of the stack on the player's cursor (in its open menu or its own
     * inventory).
     */
    SsStatus (*menu_cursor)(SsContext *ctx, SsUuid player, SsItemStack *out);
    /**
     * Since 2.1. Puts a copy of a stack on the player's cursor and sends it.
     */
    SsStatus (*set_menu_cursor)(SsContext *ctx, SsUuid player, SsItemStack stack);
    /**
     * Since 2.2. A data slot of the player's open menu as its screen shows it
     * (`ContainerData`: a furnace's burn and cook times, an anvil's level cost, an
     * enchanting table's costs and seed, a beacon's levels and powers, ...).
     */
    SsStatus (*menu_data)(SsContext *ctx, SsUuid player, uint32_t index, int32_t *out);
    /**
     * Since 2.2. Changes a data slot of the player's open menu as `ContainerData.set`
     * does (a furnace's or brewing stand's times, a lectern's page, ... go to the block)
     * and sends it with the next tick.
     */
    SsStatus (*set_menu_data)(SsContext *ctx, SsUuid player, uint32_t index, int32_t value);
    /**
     * Since 2.2. The name typed into the player's open anvil menu.
     */
    SsStatus (*anvil_text)(SsContext *ctx, SsUuid player, SsStrBuf *out);
    /**
     * Since 2.2. The anvil fields of the player's open anvil menu.
     */
    SsStatus (*anvil)(SsContext *ctx, SsUuid player, SsAnvilState *out);
    /**
     * Since 2.2. Changes the anvil fields of the player's open anvil menu; they count from
     * its next result.
     */
    SsStatus (*set_anvil)(SsContext *ctx, SsUuid player, const SsAnvilState *state);
    /**
     * Since 2.3. The recipe the result of the player's open crafting table, smithing
     * table or stonecutter comes from (Bukkit's `CraftingInventory.getRecipe`);
     * `status::NOT_FOUND` without one.
     */
    SsStatus (*menu_recipe)(SsContext *ctx, SsUuid player, SsKey *out);
    /**
     * Since 2.3. The player's open merchant menu; `status::NOT_FOUND` without one.
     */
    SsStatus (*merchant)(SsContext *ctx, SsUuid player, SsMerchantMenuInfo *out);
    /**
     * Since 2.3. The offers of the player's open plugin merchant (`MenuSpec::offers`) as
     * they are now, uses included, as an SNBT list; `status::NOT_FOUND` without one.
     */
    SsStatus (*menu_offers)(SsContext *ctx, SsUuid player, SsStrBuf *out);
};

/**
 * Recipes of the data packs and of plugins. Plugin recipes go through the same recipe
 * manager; after a change every player gets the recipes and the recipe book again
 * (changes are applied together at the next tick). A plugin's recipes go when it is
 * disabled. From any thread.
 */
#define SS_RECIPES_NAME "soulshale.recipes"
#define SS_RECIPES_MAJOR 2
#define SS_RECIPES_MINOR 2
struct SsRecipes {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The ids of all loaded recipes.
     */
    SsStatus (*list)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * A recipe (one element); `status::NOT_FOUND` for an unknown id. Special recipes
     * report `recipe_type::UNKNOWN` with their result only.
     */
    SsStatus (*info)(SsPluginId plugin, SsStr key, const SsListSink_Recipe *out);
    /**
     * Adds a recipe of the plugin (a key without a namespace gets the plugin's id); false
     * when a recipe of that id exists. `status::INVALID_ARGUMENT` for a recipe the
     * recipe manager rejects.
     */
    SsStatus (*add)(SsPluginId plugin, const SsRecipe *recipe, SsBool *out);
    /**
     * Removes a recipe a plugin added; false when there is none of that id. Since 2.1 also
     * a data pack's recipe (Bukkit's `removeRecipe`), until the server stops; a key
     * without a namespace names the plugin's recipe first, then the `minecraft` one.
     */
    SsStatus (*remove)(SsPluginId plugin, SsStr key, SsBool *out);
    /**
     * Discovers (non-zero) or forgets a recipe for a player, as `/recipe give` and
     * `/recipe take`; false when it changed nothing.
     */
    SsStatus (*discover)(SsContext *ctx, SsUuid player, SsStr key, SsBool discovered, SsBool *out);
    /**
     * The ids of the recipes a player has discovered.
     */
    SsStatus (*discovered)(SsContext *ctx, SsUuid player, const SsListSink_Str *out);
    /**
     * Since 2.1. Removes every recipe, the data packs' and the plugins' (Bukkit's
     * `clearRecipes`), until the server stops; recipes added after it stay.
     */
    SsStatus (*clear)(SsPluginId plugin);
    /**
     * Since 2.2. Crafts the items of a crafting grid (3 by 3 for 9 items, 2 by 2 for 4, row
     * by row; empty slots as `item_stack::EMPTY`) as a crafting table would in the world
     * (Bukkit's `craftItemResult`): nothing when no recipe matches, else first the result
     * (`assemble`), then for each slot of the grid what stays there after the craft
     * (`getRemainingItems`, e.g. empty buckets). `status::INVALID_ARGUMENT` for a grid of
     * another size. The grid's stacks stay the caller's.
     */
    SsStatus (*craft)(SsContext *ctx, SsWorldHandle world, SsItems_ItemStack grid, const SsListSink_ItemStack *out);
    /**
     * Since 2.2. The id of the recipe `Recipes::craft` would use for the grid;
     * `status::NOT_FOUND` when none matches.
     */
    SsStatus (*craft_recipe)(SsContext *ctx, SsWorldHandle world, SsItems_ItemStack grid, SsStrBuf *out);
};

/**
 * The advancements of the data packs and the progress of players.
 */
#define SS_ADVANCEMENTS_NAME "soulshale.advancements"
#define SS_ADVANCEMENTS_MAJOR 2
#define SS_ADVANCEMENTS_MINOR 1
struct SsAdvancements {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The ids of all advancements.
     */
    SsStatus (*list)(SsPluginId plugin, const SsListSink_Str *out);
    /**
     * An advancement (one element); `status::NOT_FOUND` for an unknown id.
     */
    SsStatus (*info)(SsPluginId plugin, SsStr key, const SsListSink_AdvancementInfo *out);
    /**
     * A player's progress of an advancement: every criterion.
     */
    SsStatus (*progress)(SsContext *ctx, SsUuid player, SsStr key, const SsListSink_CriterionProgress *out);
    /**
     * Since 2.1. Adds an advancement from its JSON (as a data pack's advancement file,
     * read by the same parser); false when one of this id exists, `status::INVALID` for
     * JSON the parser rejects. It stays over `/reload` until `remove`; every online
     * player gets the new tree.
     */
    SsStatus (*load)(SsPluginId plugin, SsStr key, SsStr json, SsBool *out);
    /**
     * Since 2.1. Removes an advancement `load` added (false for others and unknown ids);
     * its children leave the tree with it.
     */
    SsStatus (*remove)(SsPluginId plugin, SsStr key, SsBool *out);
};

/**
 * Tasks on owners.
 */
#define SS_SCHEDULER_NAME "soulshale.scheduler"
#define SS_SCHEDULER_MAJOR 2
#define SS_SCHEDULER_MINOR 0
struct SsScheduler {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Schedules a task; writes its id. From any thread.
     */
    SsStatus (*schedule)(SsPluginId plugin, const SsTaskSpec *spec, uint64_t *out);
    /**
     * Cancels a task; its `drop` runs.
     */
    SsStatus (*cancel)(SsPluginId plugin, uint64_t task);
    /**
     * The owner of the calling context (`owner::BACKGROUND` outside of game owners).
     */
    SsStatus (*current)(SsContext *ctx, SsOwner *out);
    /**
     * The owner of an entity now: a task on it may touch the entity.
     */
    SsStatus (*of_entity)(SsPluginId plugin, SsUuid entity, SsOwner *out);
};

/**
 * Packets, plugin channels and transactions.
 */
#define SS_NETWORK_NAME "soulshale.network"
#define SS_NETWORK_MAJOR 2
#define SS_NETWORK_MINOR 3
struct SsNetwork {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Adds a packet listener; writes its handle. At any time and from any thread. Packet
     * types without a listener cost the server nothing.
     */
    SsStatus (*subscribe)(SsPluginId plugin, const SsPacketSpec *spec, uint64_t *out);
    /**
     * Removes a packet listener by its handle; calls that are running finish first.
     */
    SsStatus (*unsubscribe)(SsPluginId plugin, uint64_t listener);
    /**
     * The id of a packet by its name in a state (`packet_state`) and direction
     * (`packet_direction`), e.g. `set_entity_data`. Ids change between Minecraft
     * versions, names rarely.
     */
    SsStatus (*packet_id)(SsPluginId plugin, uint32_t state, uint32_t direction, SsStr name, int32_t *out);
    /**
     * The name of a packet by its id.
     */
    SsStatus (*packet_name)(SsPluginId plugin, uint32_t state, uint32_t direction, int32_t id, SsStrBuf *out);
    /**
     * The protocol version packet bodies are encoded for.
     */
    SsStatus (*protocol_version)(SsPluginId plugin, int32_t *out);
    /**
     * Sends a play packet body (`id` + fields, the server's protocol version) to a player,
     * in order with the server's packets from this thread; flags from `packet_send`.
     */
    SsStatus (*send)(SsPluginId plugin, SsUuid player, SsBytes body, uint32_t flags);
    /**
     * Feeds a serverbound play packet body into a player's connection as if the client
     * sent it: it passes the packet listeners (unless `packet_send::SKIP_LISTENERS`),
     * the validating decoder and the player's rate limits. `status::INVALID_ARGUMENT`
     * for a body that does not decode, `status::LIMIT` while too many fed packets wait.
     */
    SsStatus (*receive)(SsPluginId plugin, SsUuid player, SsBytes body, uint32_t flags);
    /**
     * Registers a channel the plugin receives plugin messages on, e.g. `myplugin:sync`
     * (at most `network_limits::MAX_CHANNELS`).
     */
    SsStatus (*register_channel)(SsPluginId plugin, SsStr channel);
    /**
     * Sends a plugin message (custom payload) to a player (at most 1 MiB).
     */
    SsStatus (*send_plugin_message)(SsPluginId plugin, SsUuid player, SsStr channel, SsBytes data);
    /**
     * Adds a transaction handler; writes its handle. A transaction is a `ping` with an id
     * from `transaction_id::FIRST` up; its answer reaches the handlers of the plugin that
     * sent it, never the packet listeners or the server.
     */
    SsStatus (*subscribe_transactions)(SsPluginId plugin, const SsTransactionSpec *spec, uint64_t *out);
    /**
     * Removes a transaction handler by its handle; calls that are running finish first.
     */
    SsStatus (*unsubscribe_transactions)(SsPluginId plugin, uint64_t handler);
    /**
     * Sends a transaction to a player, in order with the packets sent from this thread, and
     * writes its id. `status::WRONG_PHASE` without a transaction handler.
     */
    SsStatus (*send_transaction)(SsPluginId plugin, SsUuid player, int32_t *out);
    /**
     * Since 2.1. Sends a packet body (`id` + fields, the server's protocol version, of the
     * connection's current `packet_state`) to a connection (`PacketEvent::connection`)
     * in any state from the handshake on, in order with the connection's packets and past
     * the packet listeners: a plugin that answers in the server's place before the login
     * (a protocol translator). `status::NOT_FOUND` for a closed connection,
     * `status::INVALID_ARGUMENT` for an empty or oversized body.
     */
    SsStatus (*send_connection)(SsPluginId plugin, uint64_t connection, SsBytes body, uint32_t flags);
    /**
     * Since 2.1. Feeds a serverbound packet body into a connection as if the client sent
     * it, in the connection's current state (login and configuration included): the server
     * handles it like the client's own, after the packets read before it; past the packet
     * listeners. `status::NOT_FOUND` for a closed connection, `status::LIMIT` while too
     * many fed packets wait.
     */
    SsStatus (*receive_connection)(SsPluginId plugin, uint64_t connection, SsBytes body, uint32_t flags);
    /**
     * Since 2.1. Keeps a connection in the configuration state: the server sends
     * `finish_configuration` only once every hold on it is released (Paper's
     * configuration tasks), at the latest when the configuration times out. A plugin holds
     * a connection at most once. `status::WRONG_PHASE` once the connection has left
     * configuration, `status::NOT_FOUND` for a closed connection.
     */
    SsStatus (*hold_configuration)(SsPluginId plugin, uint64_t connection);
    /**
     * Since 2.1. Releases the plugin's hold on a connection; nothing when it holds none.
     */
    SsStatus (*release_configuration)(SsPluginId plugin, uint64_t connection);
    /**
     * Since 2.2. Sends a player in play back to configuration (`start_configuration`,
     * as Paper's `reenterConfiguration`); the plugin holds the connection there as with
     * `hold_configuration` until it releases it. `status::WRONG_PHASE` for a player not
     * in play, `status::NOT_FOUND` for one not online.
     */
    SsStatus (*reconfigure)(SsPluginId plugin, SsUuid player);
    /**
     * Since 2.3. Gives a logging-in connection the profile it joins with (an identity
     * plugin such as Floodgate, from a serverbound handshake or login packet listener):
     * the server takes `uuid`, `name` (1 to 16 characters) and `properties` (a JSON array
     * of objects with `name`, `value` and optionally `signature`; empty for none) and
     * sends no encryption request. The profile bypasses Mojang's authentication: the
     * plugin is responsible for checking whom it vouches for. Whitelist, bans and the
     * login event apply as usual. A second call replaces the first.
     * `status::WRONG_PHASE` once the server has handled the login hello, and always
     * while proxy forwarding (Velocity, `BungeeCord`) gives identities;
     * `status::INVALID_ARGUMENT` for a bad name or properties; `status::NOT_FOUND`
     * for a closed connection.
     */
    SsStatus (*set_login_profile)(SsPluginId plugin, uint64_t connection, SsUuid uuid, SsStr name, SsStr properties);
};

/**
 * Providers of replaceable systems.
 */
#define SS_SLOTS_NAME "soulshale.slots"
#define SS_SLOTS_MAJOR 2
#define SS_SLOTS_MINOR 0
struct SsSlots {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Adds a chunk generator (`load` only); `status::ERROR` when the name or the slot is
     * taken.
     */
    SsStatus (*generator)(SsPluginId plugin, const SsGeneratorSpec *spec);
    /**
     * Adds a chunk populator (`load` only; several per server, in load order).
     */
    SsStatus (*populator)(SsPluginId plugin, const SsPopulatorSpec *spec);
    /**
     * Becomes the permission provider (`load` only; one per server).
     */
    SsStatus (*permissions)(SsPluginId plugin, SsPermissionFn provider, const void *user);
};

/**
 * For plugins that host other plugins.
 */
#define SS_HOSTING_NAME "soulshale.hosting"
#define SS_HOSTING_MAJOR 2
#define SS_HOSTING_MINOR 0
struct SsHosting {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * Replaces the plugins this plugin hosts (at most
     * `hosting_limits::MAX_HOSTED_PLUGINS`; none clears them), from any thread. On
     * `status::INVALID_ARGUMENT` (bad UTF-8, too long, too many) the previous list stays.
     */
    SsStatus (*set_hosted)(SsPluginId plugin, SsItems_HostedPlugin plugins);
    /**
     * The path of Mojang's server jar of this Minecraft version, checked against the
     * pinned SHA-1; downloaded into the server's cache first when needed, which blocks
     * (call it from `load` or a background thread, never from a tick).
     * `status::ERROR` when the jar cannot be had.
     */
    SsStatus (*vanilla_server_jar)(SsPluginId plugin, SsStrBuf *out);
    /**
     * Reserves `count` (1 to 2^20) consecutive network entity ids from the server's
     * counter and writes the first: ids for entities that exist only in packets a plugin
     * sends, so they never collide with the server's own. From any thread.
     */
    SsStatus (*reserve_entity_ids)(SsPluginId plugin, uint32_t count, int32_t *out);
};

/**
 * Bedrock players and forms.
 */
#define SS_BEDROCK_NAME "soulshale.bedrock"
#define SS_BEDROCK_MAJOR 2
#define SS_BEDROCK_MINOR 0
struct SsBedrock {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * What the frontend knows about a player who joined through it (one element);
     * `status::NOT_FOUND` for a Java player or one not online. From any thread.
     */
    SsStatus (*player)(SsPluginId plugin, SsUuid player, const SsListSink_BedrockPlayer *out);
    /**
     * Sends a form (its JSON as the Bedrock form protocol defines it, with `type` `form`,
     * `modal` or `custom_form`, at most `form_limits::MAX_FORM_JSON` bytes) and writes
     * its id; the answer comes as the event `BEDROCK_FORM_RESPONSE`.
     * `status::NOT_FOUND` for a Java player, `status::INVALID_ARGUMENT` for invalid
     * JSON, `status::LIMIT` when the player has too many open forms. From any thread.
     */
    SsStatus (*send_form)(SsPluginId plugin, SsUuid player, SsStr json, uint32_t *out);
};

/**
 * Loot tables of the loaded data packs (Vanilla's and those of other packs).
 */
#define SS_LOOT_NAME "soulshale.loot"
#define SS_LOOT_MAJOR 2
#define SS_LOOT_MINOR 0
struct SsLoot {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * `LootTable.getRandomItems`: the stacks of a roll of the table `table` (e.g.
     * `minecraft:chests/simple_dungeon`) in a world, split by max stack size; the handles
     * are the plugin's. `status::NOT_FOUND` for an unknown table, an entity of
     * `loot_flag::ENTITY` that is not in the world.
     */
    SsStatus (*roll)(SsContext *ctx, SsWorldHandle world, SsKey table, const SsLootParams *params, const SsListSink_ItemStack *out);
};

/**
 * The raids of a world.
 */
#define SS_RAIDS_NAME "soulshale.raids"
#define SS_RAIDS_MAJOR 2
#define SS_RAIDS_MINOR 0
struct SsRaids {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The raids of a world.
     */
    SsStatus (*list)(SsContext *ctx, SsWorldHandle world, const SsListSink_RaidInfo *out);
    /**
     * The raiders of a raid, every wave; `status::NOT_FOUND` for an unknown raid.
     */
    SsStatus (*raiders)(SsContext *ctx, SsWorldHandle world, uint32_t id, const SsListSink_Uuid *out);
    /**
     * The heroes of a raid (players who fought in it); `status::NOT_FOUND` for an
     * unknown raid.
     */
    SsStatus (*heroes)(SsContext *ctx, SsWorldHandle world, uint32_t id, const SsListSink_Uuid *out);
    /**
     * Sets a raid's bad omen level (0 to 5); whether the raid exists.
     */
    SsStatus (*set_bad_omen)(SsContext *ctx, SsWorldHandle world, uint32_t id, uint32_t level, SsBool *out);
};

/**
 * The server's maps (`filled_map` items name them by their `map_id`).
 */
#define SS_MAPS_NAME "soulshale.maps"
#define SS_MAPS_MAJOR 2
#define SS_MAPS_MINOR 0
struct SsMaps {
    uint32_t size;
    uint16_t major;
    uint16_t minor;
    /**
     * The state of a map; `status::NOT_FOUND` for an id without map data.
     */
    SsStatus (*info)(SsPluginId plugin, int32_t id, SsMapInfo *out);
    /**
     * Changes a map's state; its holders get the whole map again.
     */
    SsStatus (*set_info)(SsPluginId plugin, int32_t id, const SsMapInfo *info);
    /**
     * A new map of a dimension around a block position as `MapItem.createNewSavedData`
     * (the centre snaps to the scale's grid; `flags`: `map_flag::TRACKING_POSITION`,
     * `map_flag::UNLIMITED_TRACKING`); writes its id.
     */
    SsStatus (*create)(SsPluginId plugin, SsKey dimension, int32_t x, int32_t z, uint32_t scale, uint32_t flags, int32_t *out);
    /**
     * The map's colours (`map_limits::COLORS` map colour ids, row by row) into `out`.
     */
    SsStatus (*colors)(SsPluginId plugin, int32_t id, SsItemsMut_u8 out);
    /**
     * The players the map's updates go to now (carrying it or seeing it in a frame).
     */
    SsStatus (*holders)(SsPluginId plugin, int32_t id, const SsListSink_Uuid *out);
    /**
     * Whether a plugin draws the map (Bukkit's `MapRenderer`s): the server then sends its
     * holders no colours of its own (markers still), the plugin sends its pixels.
     */
    SsStatus (*set_plugin_drawn)(SsPluginId plugin, int32_t id, SsBool drawn);
};

/**
 * Result codes (`Status`).
 */
#define SS_STATUS_OK 0
#define SS_STATUS_ERROR 1
#define SS_STATUS_UNSUPPORTED 2
#define SS_STATUS_NOT_FOUND 3
#define SS_STATUS_WRONG_OWNER 4
#define SS_STATUS_INVALID_ARGUMENT 5
#define SS_STATUS_PANICKED 6
#define SS_STATUS_WRONG_PHASE 7
#define SS_STATUS_DISABLED 8
#define SS_STATUS_NOT_LOADED 9
#define SS_STATUS_LIMIT 10
#define SS_STATUS_BUFFER_TOO_SMALL 11
#define SS_STATUS_DENIED 12

/**
 * Panic strategies (`PluginInfo::panic_strategy`).
 */
#define SS_PANIC_STRATEGY_UNWIND 0u
#define SS_PANIC_STRATEGY_ABORT 1u

/**
 * Flags of `PluginInfo::flags`.
 */
#define SS_PLUGIN_FLAG_EXCLUSIVE_LIFECYCLE 1u
#define SS_PLUGIN_FLAG_REGION_SAFE 2u

/**
 * Log levels.
 */
#define SS_LOG_LEVEL_ERROR 1u
#define SS_LOG_LEVEL_WARN 2u
#define SS_LOG_LEVEL_INFO 3u
#define SS_LOG_LEVEL_DEBUG 4u
#define SS_LOG_LEVEL_TRACE 5u

/**
 * Text formats (`Text::format`).
 */
#define SS_TEXT_FORMAT_PLAIN 0u
#define SS_TEXT_FORMAT_JSON 1u

/**
 * Special keys.
 */
#define SS_KEY_NONE 0u

/**
 * Special block states.
 */
#define SS_BLOCK_STATE_NONE 4294967295u

/**
 * Special item stacks.
 */
#define SS_ITEM_STACK_EMPTY 0ull

/**
 * Tags of `Value`.
 */
#define SS_VALUE_TAG_NONE 0u
#define SS_VALUE_TAG_BOOL 1u
#define SS_VALUE_TAG_INT 2u
#define SS_VALUE_TAG_FLOAT 3u
#define SS_VALUE_TAG_VEC3 4u
#define SS_VALUE_TAG_UUID 5u
#define SS_VALUE_TAG_KEY 6u
#define SS_VALUE_TAG_TEXT 7u

/**
 * Owners: who may touch what (`Owner::kind`).
 */
#define SS_OWNER_GLOBAL 0u
#define SS_OWNER_WORLD 1u
#define SS_OWNER_REGION 2u
#define SS_OWNER_ENTITY 3u
#define SS_OWNER_BACKGROUND 4u
#define SS_OWNER_EXCLUSIVE 5u

/**
 * Event priorities: handlers run from the lowest to the highest value, then monitors.
 */
#define SS_PRIORITY_LOWEST -200
#define SS_PRIORITY_LOW -100
#define SS_PRIORITY_NORMAL 0
#define SS_PRIORITY_HIGH 100
#define SS_PRIORITY_HIGHEST 200
#define SS_PRIORITY_MONITOR 1000

/**
 * Game modes.
 */
#define SS_GAME_MODE_SURVIVAL 0u
#define SS_GAME_MODE_CREATIVE 1u
#define SS_GAME_MODE_ADVENTURE 2u
#define SS_GAME_MODE_SPECTATOR 3u

/**
 * Hands.
 */
#define SS_HAND_MAIN 0u
#define SS_HAND_OFF 1u

/**
 * Block faces and directions, Vanilla's `Direction` order.
 */
#define SS_FACE_DOWN 0u
#define SS_FACE_UP 1u
#define SS_FACE_NORTH 2u
#define SS_FACE_SOUTH 3u
#define SS_FACE_WEST 4u
#define SS_FACE_EAST 5u

/**
 * Value types of persistent data (`DataValue::kind`), the NBT tag ids they are
 * stored as. Numbers and arrays are little-endian, strings UTF-8.
 */
#define SS_DATA_TYPE_BYTE 1u
#define SS_DATA_TYPE_SHORT 2u
#define SS_DATA_TYPE_INT 3u
#define SS_DATA_TYPE_LONG 4u
#define SS_DATA_TYPE_FLOAT 5u
#define SS_DATA_TYPE_DOUBLE 6u
#define SS_DATA_TYPE_BYTE_ARRAY 7u
#define SS_DATA_TYPE_STRING 8u
#define SS_DATA_TYPE_LIST 9u
#define SS_DATA_TYPE_COMPOUND 10u
#define SS_DATA_TYPE_INT_ARRAY 11u
#define SS_DATA_TYPE_LONG_ARRAY 12u

/**
 * Limits of persistent data.
 */
#define SS_DATA_LIMITS_MAX_VALUE 65536u
#define SS_DATA_LIMITS_MAX_KEYS 256u
#define SS_DATA_LIMITS_MAX_KEY 256u

/**
 * Limits of the root.
 */
#define SS_LIMITS_MAX_CALL_DEPTH 8u
#define SS_LIMITS_MAX_SNBT 2097152u

/**
 * Flags of `BlockTypeInfo`.
 */
#define SS_BLOCK_TYPE_FLAG_AIR 1u
#define SS_BLOCK_TYPE_FLAG_SOLID 2u
#define SS_BLOCK_TYPE_FLAG_OCCLUDING 4u
#define SS_BLOCK_TYPE_FLAG_FLAMMABLE 8u
#define SS_BLOCK_TYPE_FLAG_BURNABLE 16u
#define SS_BLOCK_TYPE_FLAG_GRAVITY 32u
#define SS_BLOCK_TYPE_FLAG_BLOCK_ENTITY 64u
#define SS_BLOCK_TYPE_FLAG_REPLACEABLE 128u
#define SS_BLOCK_TYPE_FLAG_LIQUID 256u
#define SS_BLOCK_TYPE_FLAG_ITEM 512u
#define SS_BLOCK_TYPE_FLAG_COLLISION 1024u
#define SS_BLOCK_TYPE_FLAG_INTERACTABLE 2048u

/**
 * Flags of `ItemTypeInfo`.
 */
#define SS_ITEM_TYPE_FLAG_EDIBLE 1u
#define SS_ITEM_TYPE_FLAG_RECORD 2u
#define SS_ITEM_TYPE_FLAG_COMPOSTABLE 4u

/**
 * Flags of `BlockStateInfo`. Since 2.1.
 */
#define SS_BLOCK_STATE_FLAG_RANDOM_TICKS 1u
#define SS_BLOCK_STATE_FLAG_REQUIRES_TOOL 2u
#define SS_BLOCK_STATE_FLAG_OCCLUDING 4u
#define SS_BLOCK_STATE_FLAG_SIGNAL_SOURCE 8u
#define SS_BLOCK_STATE_FLAG_ANALOG_OUTPUT 16u
#define SS_BLOCK_STATE_FLAG_REDSTONE_CONDUCTOR 32u

/**
 * How pistons treat a block state (`PushReaction`). Since 2.1.
 */
#define SS_PUSH_REACTION_NORMAL 0u
#define SS_PUSH_REACTION_DESTROY 1u
#define SS_PUSH_REACTION_BLOCK 2u
#define SS_PUSH_REACTION_PUSH_ONLY 3u

/**
 * Vanilla's `MobCategory`, in its order. Since 2.3.
 */
#define SS_MOB_CATEGORY_MONSTER 0u
#define SS_MOB_CATEGORY_CREATURE 1u
#define SS_MOB_CATEGORY_AMBIENT 2u
#define SS_MOB_CATEGORY_AXOLOTLS 3u
#define SS_MOB_CATEGORY_UNDERGROUND_WATER_CREATURE 4u
#define SS_MOB_CATEGORY_WATER_CREATURE 5u
#define SS_MOB_CATEGORY_WATER_AMBIENT 6u
#define SS_MOB_CATEGORY_MISC 7u

/**
 * Flags of `EntityTypeInfo`. Since 2.3.
 */
#define SS_ENTITY_TYPE_FLAG_FIRE_IMMUNE 1u
#define SS_ENTITY_TYPE_FLAG_SUMMONABLE 2u
#define SS_ENTITY_TYPE_FLAG_FIXED_SIZE 4u
#define SS_ENTITY_TYPE_FLAG_SPAWNS_FAR 8u

/**
 * Event kinds (`EventHeader::kind`) with their records.
 */
#define SS_EVENT_PLAYER_JOIN 257u
#define SS_EVENT_PLAYER_LEAVE 258u
#define SS_EVENT_PLAYER_LOGIN 259u
#define SS_EVENT_PLAYER_CHAT 260u
#define SS_EVENT_PLAYER_COMMAND 261u
#define SS_EVENT_PLAYERS_MOVED 262u
#define SS_EVENT_PLAYER_MOVE 263u
#define SS_EVENT_PLAYER_TELEPORT 264u
#define SS_EVENT_PLAYER_INTERACT 265u
#define SS_EVENT_PLAYER_INTERACT_ENTITY 266u
#define SS_EVENT_PLAYER_ATTACK_ENTITY 267u
#define SS_EVENT_PLAYER_DROP_ITEM 268u
#define SS_EVENT_PLAYER_TOGGLE_SNEAK 269u
#define SS_EVENT_PLAYER_TOGGLE_SPRINT 270u
#define SS_EVENT_PLAYER_TOGGLE_FLIGHT 271u
#define SS_EVENT_PLAYER_ITEM_HELD 272u
#define SS_EVENT_PLAYER_ITEM_CONSUME 273u
#define SS_EVENT_PLAYER_KICK 274u
#define SS_EVENT_PLAYER_STATISTIC 275u
#define SS_EVENT_PLAYER_RESOURCE_PACK 276u
#define SS_EVENT_PLAYER_SWAP_HANDS 277u
#define SS_EVENT_PLAYER_EXP_CHANGE 278u
#define SS_EVENT_PLAYER_LAUNCH_PROJECTILE 279u
#define SS_EVENT_PLAYER_FISH 280u
#define SS_EVENT_PLAYER_BED_ENTER 281u
#define SS_EVENT_PLAYER_BED_LEAVE 282u
#define SS_EVENT_PLAYER_SPAWN_CHANGE 283u
#define SS_EVENT_PLAYER_DEATH 284u
#define SS_EVENT_PLAYER_RESPAWN 285u
#define SS_EVENT_PLAYER_CHANGE_WORLD 286u
#define SS_EVENT_PLAYER_GAME_MODE_CHANGE 287u
#define SS_EVENT_PLAYER_ADVANCEMENT_DONE 288u
#define SS_EVENT_PLAYER_PLUGIN_MESSAGE 289u
#define SS_EVENT_PLAYER_CUSTOM_CLICK 290u
#define SS_EVENT_PLAYER_ADVANCEMENT_CRITERION_REVOKE 321u
#define SS_EVENT_PLAYER_ADVANCEMENT_REVOKE 322u
#define SS_EVENT_PLAYER_FOOD_LEVEL_CHANGE 291u
#define SS_EVENT_PLAYER_BUCKET 292u
#define SS_EVENT_PLAYER_LOCALE_CHANGE 293u
#define SS_EVENT_PLAYER_PICKUP_ARROW 294u
#define SS_EVENT_PLAYER_EGG_THROW 295u
#define SS_EVENT_PLAYER_RECIPE_BOOK_CLICK 296u
#define SS_EVENT_PLAYER_ADVANCEMENT_CRITERION 297u
#define SS_EVENT_PLAYER_CLIENT_OPTIONS 298u
#define SS_EVENT_PLAYER_CLIENT_LOADED 299u
#define SS_EVENT_PLAYER_INPUT 300u
#define SS_EVENT_PLAYER_ARM_SWING 301u
#define SS_EVENT_PLAYER_USE_UNKNOWN_ENTITY 302u
#define SS_EVENT_PLAYER_RECIPE_BOOK_SETTINGS 303u
#define SS_EVENT_PLAYER_CONNECTION_CLOSE 304u
#define SS_EVENT_PLAYER_SPAWN_LOCATION 305u
#define SS_EVENT_SERVER_COMMAND 306u
#define SS_EVENT_UNKNOWN_COMMAND 307u
#define SS_EVENT_PLAYER_PRE_LOGIN 308u
#define SS_EVENT_VOICE_CONNECTED 309u
#define SS_EVENT_VOICE_DISCONNECTED 310u
#define SS_EVENT_VOICE_SPEAK 311u
#define SS_EVENT_ENTITY_DAMAGE 513u
#define SS_EVENT_ENTITY_DEATH 514u
#define SS_EVENT_ENTITY_SPAWN 515u
#define SS_EVENT_ENTITY_DROPS 516u
#define SS_EVENT_ENTITY_TARGET 517u
#define SS_EVENT_ENTITY_EXPLODE 518u
#define SS_EVENT_ENTITY_PICKUP_ITEM 519u
#define SS_EVENT_ENTITY_TAME 520u
#define SS_EVENT_ENTITY_BREED 521u
#define SS_EVENT_ENTITY_PORTAL 522u
#define SS_EVENT_ENTITY_TRANSFORM 523u
#define SS_EVENT_ENTITY_RESURRECT 524u
#define SS_EVENT_SHEEP_DYE_WOOL 525u
#define SS_EVENT_ENTITY_DROP_ITEM 526u
#define SS_EVENT_ENTITY_ATTRIBUTE_CHANGE 527u
#define SS_EVENT_ENTITY_PORTAL_ENTER 576u
#define SS_EVENT_ENTITY_PORTAL_READY 577u
#define SS_EVENT_ENTITY_PORTAL_EXIT 578u
#define SS_EVENT_EQUIPMENT_CHANGE 579u
#define SS_EVENT_ENTITY_REGAIN_HEALTH 528u
#define SS_EVENT_ENTITY_COMBUST 529u
#define SS_EVENT_ENTITY_SHOOT_BOW 530u
#define SS_EVENT_ENTITY_CHANGE_BLOCK 531u
#define SS_EVENT_ENTITY_EXHAUSTION 532u
#define SS_EVENT_ITEM_DAMAGE 533u
#define SS_EVENT_ITEM_BREAK 534u
#define SS_EVENT_PLAYER_ITEM_MEND 535u
#define SS_EVENT_PLAYER_LEVEL_CHANGE 536u
#define SS_EVENT_ENTITY_TOGGLE 537u
#define SS_EVENT_ITEM_DESPAWN 538u
#define SS_EVENT_ENTITY_MERGE 539u
#define SS_EVENT_PRE_CREATURE_SPAWN 540u
#define SS_EVENT_ENTITY_POTION_EFFECT 541u
#define SS_EVENT_GAMEPLAY_ACTION 542u
#define SS_EVENT_ENTITY_AIR_CHANGE 543u
#define SS_EVENT_ENTITY_WORLD_CHANGE 544u
#define SS_EVENT_CLIENT_TICK_END 545u
#define SS_EVENT_ENTITY_MOVE 546u
#define SS_EVENT_PLAYER_CHUNK_SEND 547u
#define SS_EVENT_ENTITY_COLLIDE 548u
#define SS_EVENT_ENTITY_EFFECT_TICK 549u
#define SS_EVENT_ENTITY_JUMP 550u
#define SS_EVENT_ENTITY_PATHFIND 551u
#define SS_EVENT_ENDERMAN_ATTACK_PLAYER 552u
#define SS_EVENT_ENTITY_INSIDE_BLOCK 553u
#define SS_EVENT_PROJECTILE_LAUNCH 769u
#define SS_EVENT_PROJECTILE_HIT 770u
#define SS_EVENT_POTION_SPLASH 771u
#define SS_EVENT_VEHICLE_ENTER 1025u
#define SS_EVENT_VEHICLE_EXIT 1026u
#define SS_EVENT_VEHICLE_CREATE 1027u
#define SS_EVENT_VEHICLE_DAMAGE 1028u
#define SS_EVENT_VEHICLE_DESTROY 1029u
#define SS_EVENT_VEHICLE_MOVE 1030u
#define SS_EVENT_VEHICLE_UPDATE 1031u
#define SS_EVENT_VEHICLE_BLOCK_COLLISION 1032u
#define SS_EVENT_VEHICLE_ENTITY_COLLISION 1033u
#define SS_EVENT_BLOCK_BREAK 1281u
#define SS_EVENT_BLOCK_PLACE 1282u
#define SS_EVENT_BLOCK_DROP 1283u
#define SS_EVENT_BLOCK_GROW 1284u
#define SS_EVENT_BLOCK_FORM 1285u
#define SS_EVENT_BLOCK_SPREAD 1286u
#define SS_EVENT_BLOCK_FADE 1287u
#define SS_EVENT_LEAVES_DECAY 1288u
#define SS_EVENT_BLOCK_FLUID_FLOW 1289u
#define SS_EVENT_BLOCK_BURN 1290u
#define SS_EVENT_BLOCK_IGNITE 1291u
#define SS_EVENT_BLOCK_FERTILIZE 1292u
#define SS_EVENT_STRUCTURE_GROW 1293u
#define SS_EVENT_BLOCK_PISTON 1294u
#define SS_EVENT_SIGN_CHANGE 1295u
#define SS_EVENT_BLOCK_DISPENSE 1296u
#define SS_EVENT_BLOCK_RECEIVE_GAME_EVENT 1297u
#define SS_EVENT_NOTE_PLAY 1298u
#define SS_EVENT_BELL_RING 1299u
#define SS_EVENT_BELL_RESONATE 1300u
#define SS_EVENT_TNT_PRIME 1301u
#define SS_EVENT_SPONGE_ABSORB 1302u
#define SS_EVENT_MOISTURE_CHANGE 1303u
#define SS_EVENT_CAULDRON_LEVEL_CHANGE 1304u
#define SS_EVENT_FLUID_LEVEL_CHANGE 1305u
#define SS_EVENT_BLOCK_PHYSICS 1306u
#define SS_EVENT_BLOCK_DAMAGE 1307u
#define SS_EVENT_BLOCK_DAMAGE_ABORT 1308u
#define SS_EVENT_BLOCK_CAN_BUILD 1309u
#define SS_EVENT_BLOCK_DISPENSE_ARMOR 1310u
#define SS_EVENT_BLOCK_SHEAR_ENTITY 1311u
#define SS_EVENT_BLOCK_DISPENSE_LOOT 1312u
#define SS_EVENT_BLOCK_REDSTONE 1313u
#define SS_EVENT_ENTITY_BLOCK_FORM 1314u
#define SS_EVENT_SCULK_BLOOM 1315u
#define SS_EVENT_VAULT_DISPLAY_ITEM 1316u
#define SS_EVENT_VAULT_CHANGE_STATE 1317u
#define SS_EVENT_BEACON_ACTIVATE 1318u
#define SS_EVENT_BEACON_DEACTIVATE 1319u
#define SS_EVENT_BEACON_APPLY_EFFECT 1320u
#define SS_EVENT_BLOCK_BREAK_BLOCK 1321u
#define SS_EVENT_BLOCK_BREAK_PROGRESS 1322u
#define SS_EVENT_BLOCK_FAILED_DISPENSE 1323u
#define SS_EVENT_BLOCK_PRE_DISPENSE 1324u
#define SS_EVENT_DRAGON_EGG_FORM 1325u
#define SS_EVENT_PLAYER_SHEAR_BLOCK 1326u
#define SS_EVENT_TARGET_HIT 1327u
#define SS_EVENT_BLOCK_DESTROY 1328u
#define SS_EVENT_COMPOST_ITEM 1329u
#define SS_EVENT_INVENTORY_OPEN 1537u
#define SS_EVENT_INVENTORY_CLICK 1538u
#define SS_EVENT_INVENTORY_DRAG 1539u
#define SS_EVENT_INVENTORY_CLOSE 1540u
#define SS_EVENT_CRAFT_PREPARE 1541u
#define SS_EVENT_CRAFT_ITEM 1542u
#define SS_EVENT_ANVIL_PREPARE 1543u
#define SS_EVENT_FURNACE_SMELT 1544u
#define SS_EVENT_FURNACE_BURN 1545u
#define SS_EVENT_FURNACE_EXTRACT 1546u
#define SS_EVENT_INVENTORY_MOVE_ITEM 1547u
#define SS_EVENT_ENCHANT_ITEM 1548u
#define SS_EVENT_BREW 1549u
#define SS_EVENT_PREPARE_RESULT 1550u
#define SS_EVENT_ENCHANT_PREPARE 1551u
#define SS_EVENT_FURNACE_START_SMELT 1552u
#define SS_EVENT_CAMPFIRE_START 1553u
#define SS_EVENT_BREWING_START 1554u
#define SS_EVENT_CAMPFIRE_COOK 1555u
#define SS_EVENT_BREWING_FUEL 1556u
#define SS_EVENT_INVENTORY_PICKUP_ITEM 1557u
#define SS_EVENT_HOPPER_SEARCH 1558u
#define SS_EVENT_CRAFTER_CRAFT 1559u
#define SS_EVENT_INVENTORY_CREATIVE 1560u
#define SS_EVENT_TRADE_SELECT 1561u
#define SS_EVENT_PLAYER_TRADE 1562u
#define SS_EVENT_VILLAGER_ACQUIRE_TRADE 1563u
#define SS_EVENT_VILLAGER_REPLENISH_TRADE 1564u
#define SS_EVENT_INVENTORY_SLOT_CHANGE 1565u
#define SS_EVENT_ARMOR_CHANGE 1566u
#define SS_EVENT_RECIPE_DISCOVER 1568u
#define SS_EVENT_MENU_SELECT 1569u
#define SS_EVENT_BEACON_EFFECT 1570u
#define SS_EVENT_BUNDLE_SELECT 1571u
#define SS_EVENT_ANVIL_DAMAGE 1572u
#define SS_EVENT_LECTERN_TAKE 1573u
#define SS_EVENT_LECTERN_INSERT 1574u
#define SS_EVENT_LECTERN_PAGE 1575u
#define SS_EVENT_CHUNK_LOAD 1793u
#define SS_EVENT_CHUNK_UNLOAD 1794u
#define SS_EVENT_WORLD_SAVE 1795u
#define SS_EVENT_WEATHER_CHANGE 1796u
#define SS_EVENT_TIME_SKIP 1797u
#define SS_EVENT_PORTAL_CREATE 1798u
#define SS_EVENT_WORLD_LOAD 1799u
#define SS_EVENT_WORLD_UNLOAD 1800u
#define SS_EVENT_WORLD_OVERLOAD 1801u
#define SS_EVENT_GENERIC_GAME_EVENT 1802u
#define SS_EVENT_LOOT_GENERATE 1803u
#define SS_EVENT_SPAWN_CHANGE 1804u
#define SS_EVENT_DIFFICULTY_CHANGE 1805u
#define SS_EVENT_GAME_RULE_CHANGE 1806u
#define SS_EVENT_BORDER_SIZE_CHANGE 1807u
#define SS_EVENT_BORDER_SIZE_FINISH 1808u
#define SS_EVENT_BORDER_CENTER_CHANGE 1809u
#define SS_EVENT_LIGHTNING_STRIKE 1810u
#define SS_EVENT_WORLD_PREGEN_START 1811u
#define SS_EVENT_WORLD_PREGEN_FINISH 1812u
#define SS_EVENT_CHUNKS_SAVED 1813u
#define SS_EVENT_RAID_TRIGGER 2049u
#define SS_EVENT_RAID_SPAWN_WAVE 2050u
#define SS_EVENT_RAID_FINISH 2051u
#define SS_EVENT_RAID_STOP 2052u
#define SS_EVENT_BEDROCK_FORM_RESPONSE 2305u
#define SS_EVENT_SERVER_MAINTENANCE 2561u
#define SS_EVENT_SERVER_RESTART_SCHEDULE 2562u
#define SS_EVENT_SERVER_RESTART_CANCEL 2563u
#define SS_EVENT_SERVER_BACKUP_START 2564u
#define SS_EVENT_SERVER_BACKUP_FINISH 2565u
#define SS_EVENT_PLAYER_VANISH 2566u
#define SS_EVENT_FIRST_CUSTOM 65536u

/**
 * Flags of `SubscribeSpec::flags`.
 */
#define SS_SUBSCRIBE_FLAG_IGNORE_CANCELLED 1u
#define SS_SUBSCRIBE_FLAG_NESTED 2u
#define SS_SUBSCRIBE_FLAG_CONCURRENT 4u

/**
 * What a player does with a bucket (`BucketEvent::action`). Since 2.3.
 */
#define SS_BUCKET_ACTION_EMPTY 0u
#define SS_BUCKET_ACTION_FILL 1u

/**
 * Why a login was refused (`LoginEvent::reason`).
 */
#define SS_LOGIN_REASON_ALLOWED 0u
#define SS_LOGIN_REASON_BANNED 1u
#define SS_LOGIN_REASON_NOT_WHITELISTED 2u
#define SS_LOGIN_REASON_FULL 3u
#define SS_LOGIN_REASON_PLUGIN 4u
#define SS_LOGIN_REASON_MAINTENANCE 5u

/**
 * What a player does (`InteractEvent::action`).
 */
#define SS_INTERACT_USE_ON_BLOCK 0u
#define SS_INTERACT_USE_ITEM 1u
#define SS_INTERACT_LEFT_CLICK_BLOCK 2u
#define SS_INTERACT_LEFT_CLICK_AIR 3u
#define SS_INTERACT_PHYSICAL 4u

/**
 * Why a player is teleported (`PlayerTeleportEvent::cause`).
 */
#define SS_TELEPORT_CAUSE_UNKNOWN 0u
#define SS_TELEPORT_CAUSE_COMMAND 1u
#define SS_TELEPORT_CAUSE_PLUGIN 2u
#define SS_TELEPORT_CAUSE_ENDER_PEARL 3u
#define SS_TELEPORT_CAUSE_CONSUMABLE 4u
#define SS_TELEPORT_CAUSE_SPECTATE 5u
#define SS_TELEPORT_CAUSE_END_GATEWAY 6u
#define SS_TELEPORT_CAUSE_DISMOUNT 7u

/**
 * Resource pack statuses (`ResourcePackEvent::status`), Vanilla's action ids.
 */
#define SS_RESOURCE_PACK_STATUS_SUCCESSFULLY_LOADED 0u
#define SS_RESOURCE_PACK_STATUS_DECLINED 1u
#define SS_RESOURCE_PACK_STATUS_FAILED_DOWNLOAD 2u
#define SS_RESOURCE_PACK_STATUS_ACCEPTED 3u
#define SS_RESOURCE_PACK_STATUS_DOWNLOADED 4u
#define SS_RESOURCE_PACK_STATUS_INVALID_URL 5u
#define SS_RESOURCE_PACK_STATUS_FAILED_RELOAD 6u
#define SS_RESOURCE_PACK_STATUS_DISCARDED 7u

/**
 * What a player does with a fishing rod (`FishEvent::state`).
 */
#define SS_FISH_STATE_FISHING 0u
#define SS_FISH_STATE_CAUGHT_ENTITY 1u
#define SS_FISH_STATE_CAUGHT_FISH 2u
#define SS_FISH_STATE_IN_GROUND 3u
#define SS_FISH_STATE_REEL_IN 4u

/**
 * Since 2.2. Formats of `PlayerTextEvent::text_out` beyond `text_format`, for
 * `PLAYER_CHAT` only; hosts before 2.2 ignore them.
 */
#define SS_CHAT_FORMAT_CHAT_LINE 2u

/**
 * Why an entity spawns (`EntitySpawnEvent::reason`): Vanilla's `EntitySpawnReason`
 * from 1 on.
 */
#define SS_SPAWN_REASON_DEFAULT 0u
#define SS_SPAWN_REASON_NATURAL 1u
#define SS_SPAWN_REASON_CHUNK_GENERATION 2u
#define SS_SPAWN_REASON_SPAWNER 3u
#define SS_SPAWN_REASON_STRUCTURE 4u
#define SS_SPAWN_REASON_BREEDING 5u
#define SS_SPAWN_REASON_MOB_SUMMONED 6u
#define SS_SPAWN_REASON_JOCKEY 7u
#define SS_SPAWN_REASON_EVENT 8u
#define SS_SPAWN_REASON_CONVERSION 9u
#define SS_SPAWN_REASON_REINFORCEMENT 10u
#define SS_SPAWN_REASON_TRIGGERED 11u
#define SS_SPAWN_REASON_BUCKET 12u
#define SS_SPAWN_REASON_SPAWN_ITEM_USE 13u
#define SS_SPAWN_REASON_COMMAND 14u
#define SS_SPAWN_REASON_DISPENSER 15u
#define SS_SPAWN_REASON_PATROL 16u
#define SS_SPAWN_REASON_TRIAL_SPAWNER 17u
#define SS_SPAWN_REASON_DIMENSION_TRAVEL 18u
#define SS_SPAWN_REASON_PLUGIN 19u

/**
 * Why a mob changes its target (`EntityTargetEvent::reason`).
 */
#define SS_TARGET_REASON_UNKNOWN 0u
#define SS_TARGET_REASON_CLOSEST_PLAYER 1u
#define SS_TARGET_REASON_CLOSEST_ENTITY 2u
#define SS_TARGET_REASON_RETALIATE 3u
#define SS_TARGET_REASON_OWNER 4u
#define SS_TARGET_REASON_DEFEND_VILLAGE 5u
#define SS_TARGET_REASON_FORGET 6u
#define SS_TARGET_REASON_ANGER 7u
#define SS_TARGET_REASON_PLUGIN 8u

/**
 * Portals (`PortalEvent::portal`).
 */
#define SS_PORTAL_KIND_NETHER 0u
#define SS_PORTAL_KIND_END 1u
#define SS_PORTAL_KIND_END_GATEWAY 2u

/**
 * Why an entity turns into another (`TransformEvent::reason`).
 */
#define SS_TRANSFORM_REASON_UNKNOWN 0u
#define SS_TRANSFORM_REASON_CURED 1u
#define SS_TRANSFORM_REASON_INFECTION 2u
#define SS_TRANSFORM_REASON_DROWNED 3u
#define SS_TRANSFORM_REASON_FROZEN 4u
#define SS_TRANSFORM_REASON_LIGHTNING 5u
#define SS_TRANSFORM_REASON_PIGLIN_ZOMBIFIED 6u
#define SS_TRANSFORM_REASON_SHEARED 7u
#define SS_TRANSFORM_REASON_SPLIT 8u
#define SS_TRANSFORM_REASON_METAMORPHOSIS 9u

/**
 * What `AttributeChangeEvent::change` changes.
 */
#define SS_ATTRIBUTE_CHANGE_BASE 0u
#define SS_ATTRIBUTE_CHANGE_MODIFIER_ADD 1u
#define SS_ATTRIBUTE_CHANGE_MODIFIER_REMOVE 2u

/**
 * Why a living entity regains health (`RegainHealthEvent::reason`).
 */
#define SS_REGAIN_REASON_REGEN 0u
#define SS_REGAIN_REASON_SATIATED 1u
#define SS_REGAIN_REASON_EATING 2u
#define SS_REGAIN_REASON_ENDER_CRYSTAL 3u
#define SS_REGAIN_REASON_MAGIC 4u
#define SS_REGAIN_REASON_MAGIC_REGEN 5u
#define SS_REGAIN_REASON_WITHER_SPAWN 6u
#define SS_REGAIN_REASON_WITHER 7u
#define SS_REGAIN_REASON_CUSTOM 8u

/**
 * What sets an entity on fire (`CombustEvent::cause`).
 */
#define SS_COMBUST_CAUSE_OTHER 0u
#define SS_COMBUST_CAUSE_ENTITY 1u
#define SS_COMBUST_CAUSE_BLOCK 2u

/**
 * Since 2.4. What makes a player exhausted (`ExhaustionEvent::reason`).
 */
#define SS_EXHAUSTION_REASON_UNKNOWN 0u
#define SS_EXHAUSTION_REASON_BLOCK_MINED 1u
#define SS_EXHAUSTION_REASON_HUNGER_EFFECT 2u
#define SS_EXHAUSTION_REASON_DAMAGED 3u
#define SS_EXHAUSTION_REASON_ATTACK 4u
#define SS_EXHAUSTION_REASON_JUMP_SPRINT 5u
#define SS_EXHAUSTION_REASON_JUMP 6u
#define SS_EXHAUSTION_REASON_SWIM 7u
#define SS_EXHAUSTION_REASON_WALK_UNDERWATER 8u
#define SS_EXHAUSTION_REASON_WALK_ON_WATER 9u
#define SS_EXHAUSTION_REASON_CROUCH 10u
#define SS_EXHAUSTION_REASON_WALK 11u
#define SS_EXHAUSTION_REASON_REGEN 12u
#define SS_EXHAUSTION_REASON_SPRINT 13u

/**
 * Since 2.4. What `EntityToggleEvent::toggle` toggles.
 */
#define SS_TOGGLE_KIND_GLIDE 0u
#define SS_TOGGLE_KIND_SWIM 1u
#define SS_TOGGLE_KIND_SIT 2u

/**
 * Since 2.4. What happens to a status effect (`PotionEffectEvent::action`).
 */
#define SS_EFFECT_ACTION_ADDED 0u
#define SS_EFFECT_ACTION_CHANGED 1u
#define SS_EFFECT_ACTION_CLEARED 2u
#define SS_EFFECT_ACTION_REMOVED 3u

/**
 * Since 2.4. Why a status effect changes (`PotionEffectEvent::cause`).
 */
#define SS_EFFECT_CAUSE_UNKNOWN 0u
#define SS_EFFECT_CAUSE_AREA_EFFECT_CLOUD 1u
#define SS_EFFECT_CAUSE_ARROW 2u
#define SS_EFFECT_CAUSE_ATTACK 3u
#define SS_EFFECT_CAUSE_AXOLOTL 4u
#define SS_EFFECT_CAUSE_BEACON 5u
#define SS_EFFECT_CAUSE_COMMAND 6u
#define SS_EFFECT_CAUSE_CONDUIT 7u
#define SS_EFFECT_CAUSE_CONVERSION 8u
#define SS_EFFECT_CAUSE_DEATH 9u
#define SS_EFFECT_CAUSE_DOLPHIN 10u
#define SS_EFFECT_CAUSE_EXPIRATION 11u
#define SS_EFFECT_CAUSE_FOOD 12u
#define SS_EFFECT_CAUSE_ILLUSION 13u
#define SS_EFFECT_CAUSE_MILK 14u
#define SS_EFFECT_CAUSE_POTION_DRINK 15u
#define SS_EFFECT_CAUSE_POTION_SPLASH 16u
#define SS_EFFECT_CAUSE_SPIDER_SPAWN 17u
#define SS_EFFECT_CAUSE_TOTEM 18u
#define SS_EFFECT_CAUSE_TURTLE_HELMET 19u
#define SS_EFFECT_CAUSE_VILLAGER_TRADE 20u
#define SS_EFFECT_CAUSE_WARDEN 21u
#define SS_EFFECT_CAUSE_WITHER_ROSE 22u
#define SS_EFFECT_CAUSE_NAUTILUS 23u
#define SS_EFFECT_CAUSE_PATROL_CAPTAIN 24u
#define SS_EFFECT_CAUSE_PLUGIN 25u

/**
 * Since 2.4. What an `ActionEvent` is; each names the fields it fills. The kind is
 * `GAMEPLAY_ACTION` but for `AIR_CHANGE` (`ENTITY_AIR_CHANGE`) and `ADD_TO_WORLD` /
 * `REMOVE_FROM_WORLD` (`ENTITY_WORLD_CHANGE`).
 */
#define SS_GAMEPLAY_ACTION_EXPLOSION_PRIME 0u
#define SS_GAMEPLAY_ACTION_ENTITY_TELEPORT 1u
#define SS_GAMEPLAY_ACTION_CREEPER_POWER 2u
#define SS_GAMEPLAY_ACTION_SLIME_SPLIT 3u
#define SS_GAMEPLAY_ACTION_ENTER_LOVE_MODE 4u
#define SS_GAMEPLAY_ACTION_SHEAR_ENTITY 5u
#define SS_GAMEPLAY_ACTION_LEASH_ENTITY 6u
#define SS_GAMEPLAY_ACTION_UNLEASH_ENTITY 7u
#define SS_GAMEPLAY_ACTION_EXP_BOTTLE 8u
#define SS_GAMEPLAY_ACTION_FIREWORK_EXPLODE 9u
#define SS_GAMEPLAY_ACTION_PICKUP_EXPERIENCE 10u
#define SS_GAMEPLAY_ACTION_ARMOR_CHANGE 11u
#define SS_GAMEPLAY_ACTION_ITEM_COOLDOWN 12u
#define SS_GAMEPLAY_ACTION_KNOCKBACK 13u
#define SS_GAMEPLAY_ACTION_AIR_CHANGE 14u
#define SS_GAMEPLAY_ACTION_ELYTRA_BOOST 15u
#define SS_GAMEPLAY_ACTION_RIPTIDE 16u
#define SS_GAMEPLAY_ACTION_BREAK_DOOR 17u
#define SS_GAMEPLAY_ACTION_SHEEP_REGROW_WOOL 18u
#define SS_GAMEPLAY_ACTION_BAT_TOGGLE_SLEEP 19u
#define SS_GAMEPLAY_ACTION_ADD_TO_WORLD 20u
#define SS_GAMEPLAY_ACTION_REMOVE_FROM_WORLD 21u
#define SS_GAMEPLAY_ACTION_DRAGON_PHASE 22u
#define SS_GAMEPLAY_ACTION_NAME_ENTITY 23u
#define SS_GAMEPLAY_ACTION_STOP_USING_ITEM 24u
#define SS_GAMEPLAY_ACTION_ENDERMAN_ESCAPE 25u
#define SS_GAMEPLAY_ACTION_CREEPER_IGNITE 26u
#define SS_GAMEPLAY_ACTION_EGG_HATCH 27u
#define SS_GAMEPLAY_ACTION_PLAYER_JUMP 28u
#define SS_GAMEPLAY_ACTION_HANGING_PLACE 29u
#define SS_GAMEPLAY_ACTION_HANGING_BREAK 30u
#define SS_GAMEPLAY_ACTION_ENTITY_PLACE 31u
#define SS_GAMEPLAY_ACTION_ARMOR_STAND_MANIPULATE 32u
#define SS_GAMEPLAY_ACTION_BUCKET_ENTITY 33u
#define SS_GAMEPLAY_ACTION_OPEN_SIGN 34u
#define SS_GAMEPLAY_ACTION_LINGERING_SPLASH 35u
#define SS_GAMEPLAY_ACTION_ATTACK_COOLDOWN_RESET 36u
#define SS_GAMEPLAY_ACTION_ENTITY_LAND 37u
#define SS_GAMEPLAY_ACTION_POSE_CHANGE 38u
#define SS_GAMEPLAY_ACTION_CLIENT_TICK_END 39u
#define SS_GAMEPLAY_ACTION_ENTITY_MOVE 40u
#define SS_GAMEPLAY_ACTION_PLAYER_CHUNK_LOAD 41u
#define SS_GAMEPLAY_ACTION_PLAYER_CHUNK_UNLOAD 42u
#define SS_GAMEPLAY_ACTION_ENTITY_COLLIDE 43u
#define SS_GAMEPLAY_ACTION_EFFECT_TICK 44u
#define SS_GAMEPLAY_ACTION_ENTITY_JUMP 45u
#define SS_GAMEPLAY_ACTION_ENTITY_PATHFIND 46u
#define SS_GAMEPLAY_ACTION_PLAYER_VELOCITY 47u
#define SS_GAMEPLAY_ACTION_FAIL_MOVE 48u
#define SS_GAMEPLAY_ACTION_ENDERMAN_ATTACK_PLAYER 49u
#define SS_GAMEPLAY_ACTION_SPIN_ATTACK 50u
#define SS_GAMEPLAY_ACTION_INSIDE_BLOCK 51u

/**
 * Since 2.10. Why a hanging entity breaks (`gameplay_action::HANGING_BREAK`),
 * Bukkit's `HangingBreakEvent.RemoveCause`.
 */
#define SS_HANGING_CAUSE_DEFAULT 0u
#define SS_HANGING_CAUSE_ENTITY 1u
#define SS_HANGING_CAUSE_EXPLOSION 2u
#define SS_HANGING_CAUSE_OBSTRUCTION 3u
#define SS_HANGING_CAUSE_PHYSICS 4u

/**
 * Since 2.4. Why a creeper is charged (`gameplay_action::CREEPER_POWER`).
 */
#define SS_POWER_CAUSE_LIGHTNING 0u
#define SS_POWER_CAUSE_SET_ON 1u
#define SS_POWER_CAUSE_SET_OFF 2u

/**
 * Since 2.4. Why a lead comes off (`gameplay_action::UNLEASH_ENTITY`).
 */
#define SS_UNLEASH_REASON_HOLDER_GONE 0u
#define SS_UNLEASH_REASON_PLAYER_UNLEASH 1u
#define SS_UNLEASH_REASON_DISTANCE 2u
#define SS_UNLEASH_REASON_LEASHED_GONE 3u
#define SS_UNLEASH_REASON_UNKNOWN 4u

/**
 * Since 2.4. Why an entity is pushed (`gameplay_action::KNOCKBACK`).
 */
#define SS_KNOCKBACK_CAUSE_DAMAGE 0u
#define SS_KNOCKBACK_CAUSE_ENTITY_ATTACK 1u
#define SS_KNOCKBACK_CAUSE_EXPLOSION 2u
#define SS_KNOCKBACK_CAUSE_SHIELD_BLOCK 3u
#define SS_KNOCKBACK_CAUSE_SWEEP_ATTACK 4u
#define SS_KNOCKBACK_CAUSE_PUSH 5u
#define SS_KNOCKBACK_CAUSE_UNKNOWN 6u

/**
 * Since 2.4. Why an entity leaves the world (`gameplay_action::REMOVE_FROM_WORLD`).
 */
#define SS_REMOVE_CAUSE_DEATH 0u
#define SS_REMOVE_CAUSE_DESPAWN 1u
#define SS_REMOVE_CAUSE_DROP 2u
#define SS_REMOVE_CAUSE_ENTER_BLOCK 3u
#define SS_REMOVE_CAUSE_EXPLODE 4u
#define SS_REMOVE_CAUSE_HIT 5u
#define SS_REMOVE_CAUSE_MERGE 6u
#define SS_REMOVE_CAUSE_OUT_OF_WORLD 7u
#define SS_REMOVE_CAUSE_PICKUP 8u
#define SS_REMOVE_CAUSE_PLAYER_QUIT 9u
#define SS_REMOVE_CAUSE_PLUGIN 10u
#define SS_REMOVE_CAUSE_TRANSFORMATION 11u
#define SS_REMOVE_CAUSE_UNLOAD 12u
#define SS_REMOVE_CAUSE_DISCARD 13u

/**
 * Since 2.4. Why an enderman teleports away (`gameplay_action::ENDERMAN_ESCAPE`).
 */
#define SS_ESCAPE_REASON_RUNAWAY 0u
#define SS_ESCAPE_REASON_INDIRECT 1u
#define SS_ESCAPE_REASON_CRITICAL_HIT 2u
#define SS_ESCAPE_REASON_STARE 3u
#define SS_ESCAPE_REASON_DROWN 4u

/**
 * What set a block on fire (`IgniteEvent::cause`).
 */
#define SS_IGNITE_CAUSE_UNKNOWN 0u
#define SS_IGNITE_CAUSE_FLINT_AND_STEEL 1u
#define SS_IGNITE_CAUSE_LAVA 2u
#define SS_IGNITE_CAUSE_LIGHTNING 3u
#define SS_IGNITE_CAUSE_SPREAD 4u
#define SS_IGNITE_CAUSE_FIREBALL 5u
#define SS_IGNITE_CAUSE_EXPLOSION 6u
#define SS_IGNITE_CAUSE_ARROW 7u

/**
 * What primed TNT (`TntPrimeEvent::cause`).
 */
#define SS_TNT_CAUSE_FIRE 0u
#define SS_TNT_CAUSE_REDSTONE 1u
#define SS_TNT_CAUSE_PLAYER 2u
#define SS_TNT_CAUSE_EXPLOSION 3u
#define SS_TNT_CAUSE_PROJECTILE 4u
#define SS_TNT_CAUSE_BLOCK_BREAK 5u
#define SS_TNT_CAUSE_DISPENSER 6u

/**
 * Why a cauldron changes (`CauldronEvent::reason`).
 */
#define SS_CAULDRON_REASON_UNKNOWN 0u
#define SS_CAULDRON_REASON_BUCKET_FILL 1u
#define SS_CAULDRON_REASON_BUCKET_EMPTY 2u
#define SS_CAULDRON_REASON_BOTTLE_FILL 3u
#define SS_CAULDRON_REASON_BOTTLE_EMPTY 4u
#define SS_CAULDRON_REASON_BANNER_WASH 5u
#define SS_CAULDRON_REASON_ARMOR_WASH 6u
#define SS_CAULDRON_REASON_SHULKER_WASH 7u
#define SS_CAULDRON_REASON_EXTINGUISH 8u
#define SS_CAULDRON_REASON_EVAPORATE 9u
#define SS_CAULDRON_REASON_NATURAL_FILL 10u

/**
 * Click types of menus (`ClickEvent::click`), Vanilla's ids.
 */
#define SS_CLICK_PICKUP 0u
#define SS_CLICK_QUICK_MOVE 1u
#define SS_CLICK_SWAP 2u
#define SS_CLICK_CLONE 3u
#define SS_CLICK_THROW 4u
#define SS_CLICK_QUICK_CRAFT 5u
#define SS_CLICK_PICKUP_ALL 6u

/**
 * Drag types (`DragEvent::drag`).
 */
#define SS_DRAG_TYPE_SPLIT 0u
#define SS_DRAG_TYPE_ONE_EACH 1u
#define SS_DRAG_TYPE_CLONE 2u

/**
 * Flags of menu events.
 */
#define SS_MENU_FLAG_PLUGIN 1u
#define SS_MENU_FLAG_CLIENT 2u

/**
 * Recipe books, Vanilla's `RecipeBookType` ids.
 */
#define SS_RECIPE_BOOK_CRAFTING 0u
#define SS_RECIPE_BOOK_FURNACE 1u
#define SS_RECIPE_BOOK_BLAST_FURNACE 2u
#define SS_RECIPE_BOOK_SMOKER 3u

/**
 * Which container a hopper looks for (`HopperSearchEvent::flags`).
 */
#define SS_HOPPER_SEARCH_DESTINATION 1u
#define SS_HOPPER_SEARCH_FOUND 2u

/**
 * Special slots.
 */
#define SS_SLOT_OUTSIDE -999

/**
 * Flags of `VehicleCollisionEvent::flags`.
 */
#define SS_VEHICLE_COLLISION_NO_PICKUP 1u
#define SS_VEHICLE_COLLISION_NO_COLLISION 2u

/**
 * What caused lightning (`LightningEvent::cause`).
 */
#define SS_LIGHTNING_CAUSE_UNKNOWN 0u
#define SS_LIGHTNING_CAUSE_WEATHER 1u
#define SS_LIGHTNING_CAUSE_TRIDENT 2u
#define SS_LIGHTNING_CAUSE_COMMAND 3u
#define SS_LIGHTNING_CAUSE_TRAP 4u
#define SS_LIGHTNING_CAUSE_CUSTOM 5u

/**
 * Since 2.17. Why the weather changes (`WeatherChangeEvent::cause`).
 */
#define SS_WEATHER_CAUSE_NATURAL 0u
#define SS_WEATHER_CAUSE_COMMAND 1u

/**
 * Since 2.17. Bits of `WeatherChangeEvent::thunder`: the thunder flag, also while it
 * does not rain.
 */
#define SS_WEATHER_THUNDER_BEFORE 1u
#define SS_WEATHER_THUNDER_NOW 2u

/**
 * Why a raid stopped (`RaidEvent::reason` of `RAID_STOP`).
 */
#define SS_RAID_STOP_REASON_PEACE 0u
#define SS_RAID_STOP_REASON_TIMEOUT 1u
#define SS_RAID_STOP_REASON_FINISHED 2u
#define SS_RAID_STOP_REASON_UNSPAWNABLE 3u
#define SS_RAID_STOP_REASON_NOT_IN_VILLAGE 4u

/**
 * Why time skips (`TimeSkipEvent::reason`).
 */
#define SS_TIME_SKIP_REASON_NIGHT_SKIP 0u
#define SS_TIME_SKIP_REASON_COMMAND 1u
#define SS_TIME_SKIP_REASON_CUSTOM 2u

/**
 * The keys a player holds (`InputEvent::keys`), as the client's `player_input`
 * reports them. Since 2.3.
 */
#define SS_INPUT_KEY_FORWARD 1u
#define SS_INPUT_KEY_BACKWARD 2u
#define SS_INPUT_KEY_LEFT 4u
#define SS_INPUT_KEY_RIGHT 8u
#define SS_INPUT_KEY_JUMP 16u
#define SS_INPUT_KEY_SNEAK 32u
#define SS_INPUT_KEY_SPRINT 64u

/**
 * Who runs a server command (`ServerCommandEvent::sender`). Since 2.3.
 */
#define SS_COMMAND_SENDER_CONSOLE 0u
#define SS_COMMAND_SENDER_RCON 1u

/**
 * Command node kinds (`CommandNode::kind`).
 */
#define SS_NODE_LITERAL 0u
#define SS_NODE_ARGUMENT 1u

/**
 * Special node indices.
 */
#define SS_NODE_INDEX_ROOT 4294967295u

/**
 * Command argument types (`CommandNode::arg_type`, `CommandArg::kind`).
 */
#define SS_ARG_BOOL 0u
#define SS_ARG_INTEGER 1u
#define SS_ARG_LONG 2u
#define SS_ARG_FLOAT 3u
#define SS_ARG_DOUBLE 4u
#define SS_ARG_WORD 5u
#define SS_ARG_STRING 6u
#define SS_ARG_GREEDY_STRING 7u
#define SS_ARG_PLAYER 8u
#define SS_ARG_PLAYERS 9u
#define SS_ARG_BLOCK_POS 10u
#define SS_ARG_ENTITY 11u
#define SS_ARG_ENTITIES 12u
#define SS_ARG_VEC3 13u
#define SS_ARG_ROTATION 14u
#define SS_ARG_IDENTIFIER 15u
#define SS_ARG_BLOCK_STATE 16u
#define SS_ARG_ITEM_STACK 17u
#define SS_ARG_COMPONENT 18u
#define SS_ARG_NBT_COMPOUND 19u
#define SS_ARG_GAME_MODE 20u
#define SS_ARG_TIME 21u
#define SS_ARG_UUID 22u

/**
 * Command senders (`Sender::kind`).
 */
#define SS_SENDER_CONSOLE 0u
#define SS_SENDER_PLAYER 1u
#define SS_SENDER_COMMAND_BLOCK 2u
#define SS_SENDER_ENTITY 3u

/**
 * Answers of a permission provider and of `has_permission`.
 */
#define SS_PERMISSION_DENY 0u
#define SS_PERMISSION_ALLOW 1u
#define SS_PERMISSION_UNDEFINED 2u

/**
 * Who has a registered permission node when no provider decides.
 */
#define SS_PERMISSION_DEFAULT_FALSE 0u
#define SS_PERMISSION_DEFAULT_TRUE 1u
#define SS_PERMISSION_DEFAULT_OP 2u
#define SS_PERMISSION_DEFAULT_NOT_OP 3u

/**
 * Sound categories (`SoundSpec::source`, `stop_sound`), as `/playsound`'s sources.
 */
#define SS_SOUND_SOURCE_MASTER 0u
#define SS_SOUND_SOURCE_MUSIC 1u
#define SS_SOUND_SOURCE_RECORD 2u
#define SS_SOUND_SOURCE_WEATHER 3u
#define SS_SOUND_SOURCE_BLOCK 4u
#define SS_SOUND_SOURCE_HOSTILE 5u
#define SS_SOUND_SOURCE_NEUTRAL 6u
#define SS_SOUND_SOURCE_PLAYER 7u
#define SS_SOUND_SOURCE_AMBIENT 8u
#define SS_SOUND_SOURCE_VOICE 9u
#define SS_SOUND_SOURCE_UI 10u
#define SS_SOUND_SOURCE_ANY 4294967295u

/**
 * Bits of `PlayerState::flags`.
 */
#define SS_PLAYER_FLAG_ON_GROUND 1u
#define SS_PLAYER_FLAG_SPRINTING 2u
#define SS_PLAYER_FLAG_SNEAKING 4u
#define SS_PLAYER_FLAG_SWIMMING 8u
#define SS_PLAYER_FLAG_FALL_FLYING 16u
#define SS_PLAYER_FLAG_PASSENGER 32u
#define SS_PLAYER_FLAG_DETAILED 65536u
#define SS_PLAYER_FLAG_FLYING 131072u
#define SS_PLAYER_FLAG_AWAITING_TELEPORT 262144u
#define SS_PLAYER_FLAG_CLIENT_LOADED 524288u

/**
 * Bits of `PlayerState::input`: the keys of the client's last `player_input`.
 */
#define SS_INPUT_KEY_FORWARD 1u
#define SS_INPUT_KEY_BACKWARD 2u
#define SS_INPUT_KEY_LEFT 4u
#define SS_INPUT_KEY_RIGHT 8u
#define SS_INPUT_KEY_JUMP 16u
#define SS_INPUT_KEY_SHIFT 32u
#define SS_INPUT_KEY_SPRINT 64u

/**
 * The edition of a player's client (`ClientInfo::edition`).
 */
#define SS_CLIENT_EDITION_JAVA 0u
#define SS_CLIENT_EDITION_BEDROCK 1u

/**
 * Bits of `ClientInfo::flags`.
 */
#define SS_CLIENT_FLAG_TRANSLATED 1u
#define SS_CLIENT_FLAG_VIRTUAL 2u

/**
 * The input mode of a Bedrock client (`ClientInfo::input_mode`).
 */
#define SS_INPUT_MODE_UNKNOWN 0u
#define SS_INPUT_MODE_MOUSE 1u
#define SS_INPUT_MODE_TOUCH 2u
#define SS_INPUT_MODE_GAMEPAD 3u
#define SS_INPUT_MODE_MOTION_CONTROLLER 4u

/**
 * Since 2.9. Bits of `PlayerPosition::flags`.
 */
#define SS_POSITION_FLAG_ALIVE 1u
#define SS_POSITION_FLAG_SPECTATOR 2u

/**
 * Since 2.4. Bits of `SignSpec::flags`.
 */
#define SS_SIGN_FLAG_GLOWING 1u
#define SS_SIGN_FLAG_HANGING 2u

/**
 * Since 2.4. Equipment slots (`EquipmentItem::slot`), as `EquipmentSlot` numbers
 * them.
 */
#define SS_EQUIPMENT_SLOT_MAINHAND 0u
#define SS_EQUIPMENT_SLOT_OFFHAND 1u
#define SS_EQUIPMENT_SLOT_FEET 2u
#define SS_EQUIPMENT_SLOT_LEGS 3u
#define SS_EQUIPMENT_SLOT_CHEST 4u
#define SS_EQUIPMENT_SLOT_HEAD 5u
#define SS_EQUIPMENT_SLOT_BODY 6u
#define SS_EQUIPMENT_SLOT_SADDLE 7u

/**
 * Scoreboard display slots, Vanilla's `DisplaySlot` ids; the team sidebars follow as
 * `SIDEBAR_TEAM_BLACK + colour index`.
 */
#define SS_DISPLAY_SLOT_LIST 0u
#define SS_DISPLAY_SLOT_SIDEBAR 1u
#define SS_DISPLAY_SLOT_BELOW_NAME 2u
#define SS_DISPLAY_SLOT_SIDEBAR_TEAM_BLACK 3u

/**
 * How an objective shows its scores (`RenderType`). Since 2.1.
 */
#define SS_RENDER_TYPE_INTEGER 0u
#define SS_RENDER_TYPE_HEARTS 1u

/**
 * A number format (`NumberFormat`) and what its value is. Since 2.1.
 */
#define SS_NUMBER_FORMAT_NONE 0u
#define SS_NUMBER_FORMAT_BLANK 1u
#define SS_NUMBER_FORMAT_STYLED 2u
#define SS_NUMBER_FORMAT_FIXED 3u

/**
 * Team options (`team_set`), as `/team modify` names them.
 */
#define SS_TEAM_OPTION_DISPLAY_NAME 0u
#define SS_TEAM_OPTION_COLOR 1u
#define SS_TEAM_OPTION_PREFIX 2u
#define SS_TEAM_OPTION_SUFFIX 3u
#define SS_TEAM_OPTION_FRIENDLY_FIRE 4u
#define SS_TEAM_OPTION_SEE_FRIENDLY_INVISIBLES 5u
#define SS_TEAM_OPTION_NAMETAG_VISIBILITY 6u
#define SS_TEAM_OPTION_DEATH_MESSAGE_VISIBILITY 7u
#define SS_TEAM_OPTION_COLLISION_RULE 8u

/**
 * Boss bar colours.
 */
#define SS_BOSSBAR_COLOR_PINK 0u
#define SS_BOSSBAR_COLOR_BLUE 1u
#define SS_BOSSBAR_COLOR_RED 2u
#define SS_BOSSBAR_COLOR_GREEN 3u
#define SS_BOSSBAR_COLOR_YELLOW 4u
#define SS_BOSSBAR_COLOR_PURPLE 5u
#define SS_BOSSBAR_COLOR_WHITE 6u

/**
 * Boss bar styles.
 */
#define SS_BOSSBAR_STYLE_PROGRESS 0u
#define SS_BOSSBAR_STYLE_NOTCHED_6 1u
#define SS_BOSSBAR_STYLE_NOTCHED_10 2u
#define SS_BOSSBAR_STYLE_NOTCHED_12 3u
#define SS_BOSSBAR_STYLE_NOTCHED_20 4u

/**
 * Flags of an entity's boss bar (`EntityBarState::flags`). Since 2.1.
 */
#define SS_BOSSBAR_FLAG_DARKEN_SCREEN 1u
#define SS_BOSSBAR_FLAG_PLAY_MUSIC 2u
#define SS_BOSSBAR_FLAG_CREATE_FOG 4u

/**
 * Since 2.1. Bits of `tick_state`.
 */
#define SS_TICK_FLAG_FROZEN 1u
#define SS_TICK_FLAG_SPRINTING 2u
#define SS_TICK_FLAG_STEPPING 4u

/**
 * The server's access lists (`access_set`, `access_get`).
 */
#define SS_ACCESS_LIST_OPERATOR 0u
#define SS_ACCESS_LIST_WHITELIST 1u
#define SS_ACCESS_LIST_BAN 2u
#define SS_ACCESS_LIST_IP_BAN 3u
#define SS_ACCESS_LIST_WHITELIST_ON 4u

/**
 * Properties of entities for `get` and `set` (players too; the `PLAYER_*` ones only
 * players). Flags are `value_tag::BOOL`, counts `value_tag::INT`, the others
 * `value_tag::FLOAT` unless they say otherwise; `set` converts numbers.
 */
#define SS_PROP_HEALTH 1u
#define SS_PROP_MAX_HEALTH 2u
#define SS_PROP_ABSORPTION 3u
#define SS_PROP_FIRE_TICKS 4u
#define SS_PROP_FREEZE_TICKS 5u
#define SS_PROP_AIR 6u
#define SS_PROP_FALL_DISTANCE 7u
#define SS_PROP_NO_GRAVITY 8u
#define SS_PROP_SILENT 9u
#define SS_PROP_GLOWING 10u
#define SS_PROP_INVULNERABLE 11u
#define SS_PROP_NO_AI 12u
#define SS_PROP_PERSISTENT 13u
#define SS_PROP_CUSTOM_NAME_VISIBLE 14u
#define SS_PROP_INVISIBLE 15u
#define SS_PROP_ON_GROUND 16u
#define SS_PROP_AGE 17u
#define SS_PROP_TICKS_LIVED 18u
#define SS_PROP_PORTAL_COOLDOWN 19u
#define SS_PROP_SNEAKING 20u
#define SS_PROP_SPRINTING 21u
#define SS_PROP_NETWORK_ID 22u
#define SS_PROP_WIDTH 23u
#define SS_PROP_HEIGHT 24u
#define SS_PROP_YAW 25u
#define SS_PROP_PITCH 26u
#define SS_PROP_HEAD_YAW 27u
#define SS_PROP_BODY_YAW 28u
#define SS_PROP_POSE 29u
#define SS_PROP_NPC_AI 30u
#define SS_PROP_NAVIGATING 31u
#define SS_PROP_JUMP 32u
#define SS_PROP_NPC_LISTED 33u
#define SS_PROP_ITEM_USE_HAND 34u
#define SS_PROP_ITEM_USE_REMAINING 35u
#define SS_PROP_ITEM_USE_START 36u
#define SS_PROP_ITEM_USE_END 37u
#define SS_PROP_NO_DAMAGE_TICKS 38u
#define SS_PROP_LAST_DAMAGE 39u
#define SS_PROP_MAX_NO_DAMAGE_TICKS 40u
#define SS_PROP_VISIBLE_BY_DEFAULT 41u
#define SS_PROP_READY_TO_SHEAR 42u
#define SS_PROP_GLIDING 43u
#define SS_PROP_SWIMMING 44u
#define SS_PROP_TAMED 45u
#define SS_PROP_PLAYING_DEAD 46u
#define SS_PROP_SPELL 47u
#define SS_PROP_SHIVERING 48u
#define SS_PROP_CHARGING 49u
#define SS_PROP_ANGER_END 50u
#define SS_PROP_COLLIDABLE 51u
#define SS_PROP_AWARE 52u
#define SS_PROP_INCENDIARY 53u
#define SS_PROP_MAX_AIR 54u
#define SS_PROP_MAX_DOMESTICATION 55u
#define SS_PROP_MOB_PICKUP 56u
#define SS_PROP_ARMOR_STAND_TICKS 57u
#define SS_PROP_ARMOR_STAND_MOVES 58u
#define SS_PROP_MINECART_MAX_SPEED 59u
#define SS_PROP_MINECART_SLOW_WHEN_EMPTY 60u
#define SS_PROP_SAVED 61u
#define SS_PROP_PLAYER_FOOD 64u
#define SS_PROP_PLAYER_SATURATION 65u
#define SS_PROP_PLAYER_EXHAUSTION 66u
#define SS_PROP_PLAYER_XP_LEVEL 67u
#define SS_PROP_PLAYER_XP_PROGRESS 68u
#define SS_PROP_PLAYER_XP_TOTAL 69u
#define SS_PROP_PLAYER_GAME_MODE 70u
#define SS_PROP_PLAYER_FLYING 71u
#define SS_PROP_PLAYER_MAY_FLY 72u
#define SS_PROP_PLAYER_FLY_SPEED 73u
#define SS_PROP_PLAYER_WALK_SPEED 74u
#define SS_PROP_PLAYER_SELECTED_SLOT 75u
#define SS_PROP_PLAYER_SLEEPING_IGNORED 76u
#define SS_PROP_PLAYER_TIME 77u
#define SS_PROP_PLAYER_TIME_FIXED 78u
#define SS_PROP_PLAYER_WEATHER 79u
#define SS_PROP_PLAYER_SATURATED_REGEN_RATE 80u
#define SS_PROP_PLAYER_UNSATURATED_REGEN_RATE 81u
#define SS_PROP_PLAYER_STARVATION_RATE 82u
#define SS_PROP_MINECART_DERAILED_X 96u
#define SS_PROP_MINECART_DERAILED_Y 97u
#define SS_PROP_MINECART_DERAILED_Z 98u
#define SS_PROP_MINECART_FLYING_X 99u
#define SS_PROP_MINECART_FLYING_Y 100u
#define SS_PROP_MINECART_FLYING_Z 101u
#define SS_PROP_HOOK_STATE 128u
#define SS_PROP_HOOK_OPEN_WATER 129u
#define SS_PROP_HOOK_HOOKED 130u
#define SS_PROP_HOOK_LURE_TIME 131u
#define SS_PROP_HOOK_BITE_TIME 132u
#define SS_PROP_EYE_TARGET 133u
#define SS_PROP_EYE_SIGNAL_TO 134u
#define SS_PROP_EYE_LIFE 135u
#define SS_PROP_EYE_DROP 136u
#define SS_PROP_BOAT_STATUS 137u
#define SS_PROP_SPAWN_REASON 150u
#define SS_PROP_ORIGIN 151u
#define SS_PROP_ORIGIN_WORLD 152u
#define SS_PROP_NO_PHYSICS 153u
#define SS_PROP_DEFAULT_GRAVITY 154u
#define SS_PROP_JUMPING 155u
#define SS_PROP_RIPTIDING 156u
#define SS_PROP_NO_ACTION_TICKS 157u
#define SS_PROP_AGGRESSIVE 158u
#define SS_PROP_KILLER 159u
#define SS_PROP_HEAD_ROT_SPEED 160u
#define SS_PROP_MAX_HEAD_PITCH 161u
#define SS_PROP_PANDA_EATING 162u
#define SS_PROP_PANDA_ON_BACK 163u
#define SS_PROP_PANDA_ROLLING 164u
#define SS_PROP_PANDA_SNEEZING 165u
#define SS_PROP_PANDA_SCARED 166u
#define SS_PROP_ENDERMAN_SCREAMING 167u
#define SS_PROP_ENDERMAN_STARED_AT 168u
#define SS_PROP_CAMEL_DASHING 169u
#define SS_PROP_DANCING 170u
#define SS_PROP_DANCE_TICKS 171u
#define SS_PROP_ALLAY_JUKEBOX 172u
#define SS_PROP_HOOK_MIN_WAIT 173u
#define SS_PROP_HOOK_MAX_WAIT 174u
#define SS_PROP_HOOK_MIN_LURE_ANGLE 175u
#define SS_PROP_HOOK_MAX_LURE_ANGLE 176u
#define SS_PROP_HOOK_APPLY_LURE 177u
#define SS_PROP_LIGHTNING_CAUSE 178u
#define SS_PROP_VEHICLE_DAMAGE 179u
#define SS_PROP_PLAYER_EXP_COOLDOWN 180u
#define SS_PROP_PLAYER_IDLE_MILLIS 181u
#define SS_PROP_PLAYER_TRANSFERRED 182u
#define SS_PROP_PLAYER_DEATH_SCORE 183u
#define SS_PROP_PLAYER_FLYING_FALL_DAMAGE 184u
#define SS_PROP_PLAYER_VIEW_DISTANCE 185u
#define SS_PROP_PLAYER_SIMULATION_DISTANCE 186u
#define SS_PROP_PLAYER_FISHING 187u
#define SS_PROP_DRAGON_PODIUM 188u
#define SS_PROP_TRADING_PLAYER 189u
#define SS_PROP_CAN_EXPLODE 190u
#define SS_PROP_POSE_FIXED 191u
#define SS_PROP_HOOK_MIN_LURE_TIME 192u
#define SS_PROP_HOOK_MAX_LURE_TIME 193u
#define SS_PROP_ARROWS_IN_BODY 194u
#define SS_PROP_ARROW_REMOVE_TIME 195u
#define SS_PROP_STINGERS_IN_BODY 196u
#define SS_PROP_STINGER_REMOVE_TIME 197u
#define SS_PROP_FREEZE_LOCKED 198u
#define SS_PROP_AIR_DRAG 199u
#define SS_PROP_BOOST_TICKS 200u
#define SS_PROP_CURRENT_BOOST_TICKS 201u
#define SS_PROP_DESPAWN_IN_PEACEFUL 202u
#define SS_PROP_DESPAWNS_IN_PEACEFUL 203u
#define SS_PROP_BURNS_IN_DAY 204u
#define SS_PROP_MOVE_SIDEWAYS 205u
#define SS_PROP_MOVE_UPWARDS 206u
#define SS_PROP_MOVE_FORWARDS 207u
#define SS_PROP_PLAYER_AFFECTS_SPAWNING 208u
#define SS_PROP_FRICTION_STATE 209u
#define SS_PROP_PLAYER_ENCHANTMENT_SEED 210u
#define SS_PROP_PLAYER_SEEN_CREDITS 211u
#define SS_PROP_PLAYER_WARDEN_LEVEL 212u
#define SS_PROP_PLAYER_WARDEN_COOLDOWN 213u
#define SS_PROP_PLAYER_WARDEN_SINCE_WARNING 214u
#define SS_PROP_COMBAT_IN 215u
#define SS_PROP_COMBAT_TAKING_DAMAGE 216u
#define SS_PROP_COMBAT_DURATION 217u
#define SS_PROP_COMBAT_LAST_DAMAGE_TIME 218u
#define SS_PROP_FOX_INTERESTED 219u
#define SS_PROP_FOX_LEAPING 220u
#define SS_PROP_FOX_FACEPLANTED 221u
#define SS_PROP_FOX_DEFENDING 222u
#define SS_PROP_PANDA_UNHAPPY_TICKS 223u
#define SS_PROP_PANDA_SNEEZE_TICKS 224u
#define SS_PROP_PANDA_EAT_TICKS 225u
#define SS_PROP_CAT_LYING 226u
#define SS_PROP_CAT_HEAD_UP 227u
#define SS_PROP_WOLF_INTERESTED 228u
#define SS_PROP_WOLF_WET 229u
#define SS_PROP_POLAR_BEAR_STANDING 230u
#define SS_PROP_LLAMA_CARAVAN_HEAD 231u
#define SS_PROP_LLAMA_CARAVAN_TAIL 232u
#define SS_PROP_WITCH_DRINKING 233u
#define SS_PROP_WITCH_POTION_TICKS 234u
#define SS_PROP_WOLOLO_TARGET 235u
#define SS_PROP_RAIDER_CELEBRATING 236u
#define SS_PROP_RAIDER_TICKS_OUTSIDE_RAID 237u
#define SS_PROP_CHARGING_CROSSBOW 238u
#define SS_PROP_BEE_ROLLING 239u
#define SS_PROP_BEE_TIME_SINCE_STING 240u
#define SS_PROP_DOLPHIN_TREASURE 241u
#define SS_PROP_TURTLE_GOING_HOME 242u
#define SS_PROP_TURTLE_LAYING_EGG 243u
#define SS_PROP_BAT_TARGET 244u
#define SS_PROP_SNIFFER_STATE 245u
#define SS_PROP_FROG_TONGUE_TARGET 246u
#define SS_PROP_CREEPER_SWELL 247u
#define SS_PROP_GUARDIAN_MOVING 248u
#define SS_PROP_GUARDIAN_BEAM_TARGET 249u
#define SS_PROP_WITHER_TARGET_CENTER 250u
#define SS_PROP_WITHER_TARGET_LEFT 251u
#define SS_PROP_WITHER_TARGET_RIGHT 252u
#define SS_PROP_HORSE_EATING 253u
#define SS_PROP_HORSE_REARING 254u
#define SS_PROP_COPPER_GOLEM_STATE 255u
#define SS_PROP_CREAKING_ACTIVE 256u
#define SS_PROP_FISH_SCHOOL_LEADER 257u
#define SS_PROP_FISH_SCHOOL_SIZE 258u
#define SS_PROP_FISH_MAX_SCHOOL_SIZE 259u
#define SS_PROP_TRIDENT_LOYALTY 260u
#define SS_PROP_TRIDENT_GLINT 261u
#define SS_PROP_LIGHTNING_FLASHES 262u
#define SS_PROP_LIGHTNING_LIFE 263u
#define SS_PROP_LIGHTNING_VISUAL_ONLY 264u
#define SS_PROP_FIREWORK_ATTACHED 265u
#define SS_PROP_DRAGON_DEATH_TICKS 266u
#define SS_PROP_VEX_OWNER 267u
#define SS_PROP_HOOK_MAX_DISTANCE 268u
#define SS_PROP_HOOK_RAIN_INFLUENCED 269u
#define SS_PROP_HOOK_SKY_INFLUENCED 270u
#define SS_PROP_GUARDIAN_LASER_TICKS 271u
#define SS_PROP_PHANTOM_SPAWNER 272u
#define SS_PROP_SKELETON_POWDER_SNOW_TICKS 273u
#define SS_PROP_SULFUR_CUBE_FUSE 274u
#define SS_PROP_TRADER_DRINKS_MILK 275u
#define SS_PROP_TRADER_DRINKS_POTION 276u
#define SS_PROP_WITHER_PORTALS 277u
#define SS_PROP_BEE_ROLLING_OVERRIDE 278u
#define SS_PROP_CUBE_WANDER 279u
#define SS_PROP_FALLING_BLOCK_AUTO_EXPIRE 280u
#define SS_PROP_XP_ORB_REASON 281u
#define SS_PROP_XP_ORB_SOURCE 282u
#define SS_PROP_XP_ORB_TRIGGER 283u
#define SS_PROP_SNIFFER_CAN_DIG 284u
#define SS_PROP_HURT_DIRECTION 285u

/**
 * Since 2.13. Why an experience orb was added (`prop::XP_ORB_REASON`; Paper's
 * `ExperienceOrb.SpawnReason`).
 */
#define SS_XP_ORB_REASON_UNKNOWN 0u
#define SS_XP_ORB_REASON_PLAYER_DEATH 1u
#define SS_XP_ORB_REASON_ENTITY_DEATH 2u
#define SS_XP_ORB_REASON_FURNACE 3u
#define SS_XP_ORB_REASON_BREED 4u
#define SS_XP_ORB_REASON_VILLAGER_TRADE 5u
#define SS_XP_ORB_REASON_FISHING 6u
#define SS_XP_ORB_REASON_BLOCK_BREAK 7u
#define SS_XP_ORB_REASON_EXP_BOTTLE 8u
#define SS_XP_ORB_REASON_GRINDSTONE 9u

/**
 * How `prop::ITEM_USE_END` ends an item use.
 */
#define SS_ITEM_USE_END_STOP 0u
#define SS_ITEM_USE_END_RELEASE 1u
#define SS_ITEM_USE_END_COMPLETE 2u

/**
 * Since 2.2. Actions of `Entities::act`: what entities do that no property or data
 * merge gives. Each says what it takes from `ActionSpec` and what it writes.
 */
#define SS_ENTITY_ACTION_CREEPER_EXPLODE 1u
#define SS_ENTITY_ACTION_SHEAR 2u
#define SS_ENTITY_ACTION_GOAT_RAM 3u
#define SS_ENTITY_ACTION_VILLAGER_RESTOCK 4u
#define SS_ENTITY_ACTION_VILLAGER_UPDATE_DEMAND 5u
#define SS_ENTITY_ACTION_VILLAGER_INCREASE_LEVEL 6u
#define SS_ENTITY_ACTION_VILLAGER_ADD_TRADES 7u
#define SS_ENTITY_ACTION_VILLAGER_SHAKE_HEAD 8u
#define SS_ENTITY_ACTION_VILLAGER_WAKE_UP 9u
#define SS_ENTITY_ACTION_VILLAGER_SLEEP 10u
#define SS_ENTITY_ACTION_VILLAGER_ZOMBIFY 11u
#define SS_ENTITY_ACTION_COLLIDABLE_EXEMPT 12u
#define SS_ENTITY_ACTION_LEASH 32u
#define SS_ENTITY_ACTION_PLAYER_SLEEP 33u
#define SS_ENTITY_ACTION_PLAYER_WAKE_UP 34u
#define SS_ENTITY_ACTION_HOOK_PULL 35u
#define SS_ENTITY_ACTION_DRAGON_PART 36u
#define SS_ENTITY_ACTION_WARDEN_DISTURB 40u
#define SS_ENTITY_ACTION_ENDERMAN_TELEPORT 41u
#define SS_ENTITY_ACTION_ENDERMAN_TELEPORT_TOWARDS 42u
#define SS_ENTITY_ACTION_EXPLODE 43u
#define SS_ENTITY_ACTION_RANGED_ATTACK 44u
#define SS_ENTITY_ACTION_SHOULDER 45u
#define SS_ENTITY_ACTION_SET_SHOULDER 46u
#define SS_ENTITY_ACTION_RELEASE_SHOULDER 47u
#define SS_ENTITY_ACTION_BREAK_BLOCK 48u
#define SS_ENTITY_ACTION_SET_LAST_DEATH 49u
#define SS_ENTITY_ACTION_FIREWORK_ATTACH 50u
#define SS_ENTITY_ACTION_ALLAY_DUPLICATE 51u
#define SS_ENTITY_ACTION_HANGING_REFRESH 52u
#define SS_ENTITY_ACTION_CAN_USE_SLOT 53u
#define SS_ENTITY_ACTION_PLAYER_ATTACK 54u
#define SS_ENTITY_ACTION_RESET_ATTACK_STRENGTH 55u
#define SS_ENTITY_ACTION_RESET_FLYING_TICKS 56u
#define SS_ENTITY_ACTION_WARDEN_WARN 57u
#define SS_ENTITY_ACTION_RIPTIDE 58u
#define SS_ENTITY_ACTION_XP_REWARD 59u
#define SS_ENTITY_ACTION_IN_DAYLIGHT 60u
#define SS_ENTITY_ACTION_COMBAT_RESET 61u
#define SS_ENTITY_ACTION_COMBAT_SET_ENTRIES 62u
#define SS_ENTITY_ACTION_COMBAT_SIGNIFICANT_FALL 63u
#define SS_ENTITY_ACTION_SET_POST_EFFECTS 64u
#define SS_ENTITY_ACTION_ARMADILLO_ROLL_UP 65u
#define SS_ENTITY_ACTION_ARMADILLO_ROLL_OUT 66u
#define SS_ENTITY_ACTION_CREAKING_ACTIVATE 67u
#define SS_ENTITY_ACTION_CREAKING_DEACTIVATE 68u
#define SS_ENTITY_ACTION_PIGLIN_ITEMS 84u
#define SS_ENTITY_ACTION_PIGLIN_SET_ITEMS 85u
#define SS_ENTITY_ACTION_SNIFFER_EXPLORED 86u
#define SS_ENTITY_ACTION_SNIFFER_EXPLORE 87u
#define SS_ENTITY_ACTION_SNIFFER_DIG_POSITION 88u
#define SS_ENTITY_ACTION_SULFUR_CUBE_IGNITE 89u
#define SS_ENTITY_ACTION_SULFUR_CUBE_SWALLOW 90u
#define SS_ENTITY_ACTION_POTION_SPLASH 91u
#define SS_ENTITY_ACTION_WITCH_DRINK 92u
#define SS_ENTITY_ACTION_EXPLODE_POWER 93u
#define SS_ENTITY_ACTION_PROJECTILE_HIT 94u
#define SS_ENTITY_ACTION_PROJECTILE_CAN_HIT 95u
#define SS_ENTITY_ACTION_HOOK_RESET 96u
#define SS_ENTITY_ACTION_HOOK_RETRIEVE 97u
#define SS_ENTITY_ACTION_COMBAT_ENTRIES 80u
#define SS_ENTITY_ACTION_COMBAT_DEATH_MESSAGE 81u
#define SS_ENTITY_ACTION_COMBAT_FALL_LOCATION 82u
#define SS_ENTITY_ACTION_POST_EFFECTS 83u

/**
 * Flags of `EffectSpec::flags`.
 */
#define SS_EFFECT_FLAG_AMBIENT 1u
#define SS_EFFECT_FLAG_HIDE_PARTICLES 2u
#define SS_EFFECT_FLAG_HIDE_ICON 4u

/**
 * Attribute modifier operations, as `/attribute`.
 */
#define SS_ATTRIBUTE_OP_ADD_VALUE 0u
#define SS_ATTRIBUTE_OP_ADD_MULTIPLIED_BASE 1u
#define SS_ATTRIBUTE_OP_ADD_MULTIPLIED_TOTAL 2u

/**
 * Limits of entity queries.
 */
#define SS_ENTITY_LIMITS_MAX_BOX_SIDE 2048u

/**
 * What a plugin goal controls (`GoalSpec::flags`), Vanilla's `Goal.Flag`.
 */
#define SS_GOAL_FLAG_MOVE 1u
#define SS_GOAL_FLAG_LOOK 2u
#define SS_GOAL_FLAG_JUMP 4u
#define SS_GOAL_FLAG_TARGET 8u

/**
 * What a plugin goal's tick does (`GoalAction::actions`).
 */
#define SS_GOAL_ACTION_MOVE 1u
#define SS_GOAL_ACTION_LOOK 2u
#define SS_GOAL_ACTION_JUMP 4u
#define SS_GOAL_ACTION_TARGET 8u
#define SS_GOAL_ACTION_STOP 16u

/**
 * Which Vanilla goals `clear_goals` removes.
 */
#define SS_GOAL_CLEAR_GOALS 1u
#define SS_GOAL_CLEAR_TARGETS 2u

/**
 * Since 2.1. How a mob's navigation finds its paths (`nav_flags`), as Paper's
 * `Pathfinder` sets them.
 */
#define SS_NAV_FLAG_OPEN_DOORS 1u
#define SS_NAV_FLAG_PASS_DOORS 2u
#define SS_NAV_FLAG_FLOAT 4u

/**
 * Since 2.1. Marks of a `PathPoint`.
 */
#define SS_PATH_POINT_NEXT 1u
#define SS_PATH_POINT_REACHES 2u

/**
 * What an NPC starts with (`NpcSpec::flags`).
 */
#define SS_NPC_FLAG_LISTED 1u
#define SS_NPC_FLAG_AI 2u

/**
 * Since 2.8. Properties of a world for `prop` and `set_prop`.
 */
#define SS_WORLD_PROP_VOID_DAMAGE 1u
#define SS_WORLD_PROP_VOID_DAMAGE_AMOUNT 2u
#define SS_WORLD_PROP_VOID_DAMAGE_OFFSET 3u
#define SS_WORLD_PROP_BLOCK_ENTITIES 4u
#define SS_WORLD_PROP_TICKING_BLOCK_ENTITIES 5u
#define SS_WORLD_PROP_HARDCORE 6u
#define SS_WORLD_PROP_DIFFICULTY 7u
#define SS_WORLD_PROP_RAINING 8u
#define SS_WORLD_PROP_THUNDERING 9u

/**
 * Since 2.10. Which points of interest `poi` finds (Paper's `PoiType.Occupancy`,
 * Vanilla's `PoiManager.Occupancy`).
 */
#define SS_POI_OCCUPANCY_HAS_SPACE 0u
#define SS_POI_OCCUPANCY_IS_OCCUPIED 1u
#define SS_POI_OCCUPANCY_ANY 2u

/**
 * Since 2.8. Whose plugin data `plugin_data` and `set_plugin_data` mean.
 */
#define SS_DATA_SCOPE_WORLD 0u
#define SS_DATA_SCOPE_CHUNK 1u

/**
 * Weather.
 */
#define SS_WEATHER_CLEAR 0u
#define SS_WEATHER_RAIN 1u
#define SS_WEATHER_THUNDER 2u

/**
 * The environment of a world: its dimension type.
 */
#define SS_ENVIRONMENT_NORMAL 0u
#define SS_ENVIRONMENT_NETHER 1u
#define SS_ENVIRONMENT_THE_END 2u
#define SS_ENVIRONMENT_CUSTOM 3u

/**
 * Since 2.5. The categories of natural spawning (`MobCategory` without `misc`, in
 * Vanilla's order): `spawn_limit`, `ticks_per_spawn`.
 */
#define SS_SPAWN_CATEGORY_MONSTER 0u
#define SS_SPAWN_CATEGORY_CREATURE 1u
#define SS_SPAWN_CATEGORY_AMBIENT 2u
#define SS_SPAWN_CATEGORY_AXOLOTLS 3u
#define SS_SPAWN_CATEGORY_UNDERGROUND_WATER_CREATURE 4u
#define SS_SPAWN_CATEGORY_WATER_CREATURE 5u
#define SS_SPAWN_CATEGORY_WATER_AMBIENT 6u

/**
 * Since 2.5. What natural spawning spawns in a world (`spawn_flags`, Bukkit's
 * `setSpawnFlags`); both by default.
 */
#define SS_SPAWN_FLAG_MONSTERS 1u
#define SS_SPAWN_FLAG_ANIMALS 2u

/**
 * Since 2.5. Actions of `dragon_fight_act` (Bukkit's `DragonBattle`).
 */
#define SS_DRAGON_FIGHT_ACTION_GENERATE_PORTAL 1u
#define SS_DRAGON_FIGHT_ACTION_RESET_CRYSTALS 2u
#define SS_DRAGON_FIGHT_ACTION_SET_RESPAWN_PHASE 3u
#define SS_DRAGON_FIGHT_ACTION_INITIATE_RESPAWN 4u
#define SS_DRAGON_FIGHT_ACTION_SET_PREVIOUSLY_KILLED 5u
#define SS_DRAGON_FIGHT_ACTION_SPAWN_GATEWAY 6u

/**
 * Flags of `WorldCreate`.
 */
#define SS_WORLD_CREATE_FLAG_SEED 1u
#define SS_WORLD_CREATE_FLAG_NO_STRUCTURES 2u
#define SS_WORLD_CREATE_FLAG_EXISTING 4u
#define SS_WORLD_CREATE_FLAG_SPAWN 8u

/**
 * Flags of `WorldInfo`.
 */
#define SS_WORLD_FLAG_LOADED 1u
#define SS_WORLD_FLAG_EXTRA 2u

/**
 * Flags of an explosion (`explode`, the event `ENTITY_EXPLODE`).
 */
#define SS_EXPLODE_FLAG_BREAK_BLOCKS 1u
#define SS_EXPLODE_FLAG_FIRE 2u

/**
 * What a ray stops at (`raytrace`).
 */
#define SS_RAYTRACE_FLAG_BLOCKS 1u
#define SS_RAYTRACE_FLAG_FLUIDS 2u
#define SS_RAYTRACE_FLAG_ENTITIES 4u
#define SS_RAYTRACE_FLAG_OUTLINE 8u
#define SS_RAYTRACE_FLAG_SOURCE_FLUIDS 16u

/**
 * What `place_feature` does (`FeatureSpec::flags`).
 */
#define SS_FEATURE_FLAG_SEEDED 1u
#define SS_FEATURE_FLAG_CAPTURE 2u

/**
 * What a ray hit (`RayHit::kind`).
 */
#define SS_RAY_HIT_MISS 0u
#define SS_RAY_HIT_BLOCK 1u
#define SS_RAY_HIT_ENTITY 2u

/**
 * What collision queries collide with besides blocks (`collision_boxes`, `box_check`).
 */
#define SS_COLLIDE_FLAG_BORDER 1u

/**
 * What `box_check` found in a box.
 */
#define SS_BOX_HIT_COLLISION 1u
#define SS_BOX_HIT_LIQUID 2u

/**
 * Bits of `MoveQuery::flags`, `MoveResult::flags` and of the event `PLAYER_MOVE`.
 */
#define SS_MOVE_FLAG_ON_GROUND 1u
#define SS_MOVE_FLAG_COLLIDED_X 2u
#define SS_MOVE_FLAG_COLLIDED_Y 4u
#define SS_MOVE_FLAG_COLLIDED_Z 8u
#define SS_MOVE_FLAG_HORIZONTAL_COLLISION 16u

/**
 * How `strike_lightning` strikes. Since 2.1.
 */
#define SS_LIGHTNING_FLAG_VISUAL_ONLY 1u

/**
 * Limits of `set_view_distance` and `set_simulation_distance` in chunks. Since 2.3.
 */
#define SS_DISTANCE_LIMITS_MIN 2
#define SS_DISTANCE_LIMITS_MAX 32

/**
 * Limits of the physics queries.
 */
#define SS_QUERY_LIMITS_MAX_EXTENT 64u
#define SS_QUERY_LIMITS_MAX_POI_RADIUS 256u

/**
 * How blocks are changed (`set`, `set_box`).
 */
#define SS_SET_MODE_UPDATE 0u
#define SS_SET_MODE_NO_PHYSICS 1u

/**
 * Limits of block boxes.
 */
#define SS_BLOCK_LIMITS_MAX_BOX_VOLUME 16777216u

/**
 * Since 2.6. Properties of a block position for `prop` and `set_prop`.
 */
#define SS_BLOCK_PROP_TEMPERATURE 1u
#define SS_BLOCK_PROP_SIGN_EDITOR 2u
#define SS_BLOCK_PROP_LID_OPEN 3u
#define SS_BLOCK_PROP_CHEST_BLOCKED 4u
#define SS_BLOCK_PROP_FURNACE_COOK_SPEED 5u
#define SS_BLOCK_PROP_CAMPFIRE_STOPPED 6u
#define SS_BLOCK_PROP_BREWING_RECIPE_TIME 7u
#define SS_BLOCK_PROP_SCULK_LISTENER_RANGE 8u
#define SS_BLOCK_PROP_CREAKING_HEART_CREAKING 9u
#define SS_BLOCK_PROP_ENDER_CHEST_BLOCKED 10u

/**
 * Since 2.7. Actions of `Blocks::act` on the block at a position. Each says what it
 * takes from `BlockActionSpec` and what it writes; `status::INVALID_ARGUMENT` for
 * a block of another kind.
 */
#define SS_BLOCK_ACTION_JUKEBOX_START 1u
#define SS_BLOCK_ACTION_JUKEBOX_EJECT 2u
#define SS_BLOCK_ACTION_POT_WOBBLE 3u
#define SS_BLOCK_ACTION_CATALYST_BLOOM 4u
#define SS_BLOCK_ACTION_SHRIEKER_SHRIEK 5u
#define SS_BLOCK_ACTION_CREAKING_HEART_SPAWN 6u
#define SS_BLOCK_ACTION_CREAKING_HEART_SPREAD 7u

/**
 * What `destroy` does besides removing the block. Since 2.1.
 */
#define SS_DESTROY_FLAG_DROP_ITEMS 1u
#define SS_DESTROY_FLAG_DROP_XP 2u
#define SS_DESTROY_FLAG_EFFECTS 4u
#define SS_DESTROY_FLAG_CHECK_TOOL 8u

/**
 * Which redstone signal `signal` reads. Since 2.1.
 */
#define SS_SIGNAL_KIND_DIRECT_TO 0u
#define SS_SIGNAL_KIND_NEIGHBOR 1u
#define SS_SIGNAL_KIND_SIGNAL 2u
#define SS_SIGNAL_KIND_DIRECT 3u

/**
 * Which tick `tick_block` runs. Since 2.1.
 */
#define SS_TICK_KIND_SCHEDULED 0u
#define SS_TICK_KIND_RANDOM 1u
#define SS_TICK_KIND_FLUID 2u

/**
 * Which support of a face `face_sturdy` checks (`SupportType`). Since 2.4.
 */
#define SS_SUPPORT_TYPE_FULL 0u
#define SS_SUPPORT_TYPE_CENTER 1u
#define SS_SUPPORT_TYPE_RIGID 2u

/**
 * How far a chunk is loaded, Vanilla's `FullChunkStatus`.
 */
#define SS_CHUNK_STATE_UNLOADED 0u
#define SS_CHUNK_STATE_FULL 1u
#define SS_CHUNK_STATE_BLOCK_TICKING 2u
#define SS_CHUNK_STATE_ENTITY_TICKING 3u

/**
 * Options of `read` and `write` (`ChunkData::flags`).
 */
#define SS_BATCH_FLAG_LOAD 1u
#define SS_BATCH_FLAG_UPDATE 2u

/**
 * Since 2.4. Limits of the chunks interface.
 */
#define SS_CHUNK_LIMITS_MAX_CAPTURE_BATCH 4096u

/**
 * Options of `request`.
 */
#define SS_CHUNK_REQUEST_FLAG_GENERATE 1u

/**
 * Recipe types, as the recipe files name them.
 */
#define SS_RECIPE_TYPE_UNKNOWN 0u
#define SS_RECIPE_TYPE_SHAPED 1u
#define SS_RECIPE_TYPE_SHAPELESS 2u
#define SS_RECIPE_TYPE_TRANSMUTE 3u
#define SS_RECIPE_TYPE_SMELTING 4u
#define SS_RECIPE_TYPE_BLASTING 5u
#define SS_RECIPE_TYPE_SMOKING 6u
#define SS_RECIPE_TYPE_CAMPFIRE_COOKING 7u
#define SS_RECIPE_TYPE_STONECUTTING 8u
#define SS_RECIPE_TYPE_SMITHING_TRANSFORM 9u
#define SS_RECIPE_TYPE_SMITHING_TRIM 10u

/**
 * Recipe book categories, as the recipe files name them.
 */
#define SS_RECIPE_CATEGORY_UNKNOWN 0u
#define SS_RECIPE_CATEGORY_BUILDING 1u
#define SS_RECIPE_CATEGORY_REDSTONE 2u
#define SS_RECIPE_CATEGORY_EQUIPMENT 3u
#define SS_RECIPE_CATEGORY_MISC 4u
#define SS_RECIPE_CATEGORY_FOOD 5u
#define SS_RECIPE_CATEGORY_BLOCKS 6u

/**
 * What a `RecipeChoice` names.
 */
#define SS_CHOICE_KIND_UNKNOWN 0u
#define SS_CHOICE_KIND_ITEM 1u
#define SS_CHOICE_KIND_TAG 2u

/**
 * Advancement frames (`AdvancementType`).
 */
#define SS_ADVANCEMENT_FRAME_TASK 0u
#define SS_ADVANCEMENT_FRAME_CHALLENGE 1u
#define SS_ADVANCEMENT_FRAME_GOAL 2u

/**
 * Protocol states of packets.
 */
#define SS_PACKET_STATE_HANDSHAKE 0u
#define SS_PACKET_STATE_STATUS 1u
#define SS_PACKET_STATE_LOGIN 2u
#define SS_PACKET_STATE_CONFIGURATION 3u
#define SS_PACKET_STATE_PLAY 4u

/**
 * Packet directions.
 */
#define SS_PACKET_DIRECTION_CLIENTBOUND 0u
#define SS_PACKET_DIRECTION_SERVERBOUND 1u

/**
 * Special packet ids.
 */
#define SS_PACKET_ID_ANY -1

/**
 * Flags of a packet listener (`PacketSpec::flags`).
 */
#define SS_PACKET_LISTEN_BROADCAST 1u
#define SS_PACKET_LISTEN_IGNORE_CANCELLED 2u
#define SS_PACKET_LISTEN_CONCURRENT 4u

/**
 * Flags of a packet event (`PacketEvent::flags`).
 */
#define SS_PACKET_EVENT_BROADCAST 1u
#define SS_PACKET_EVENT_REPLACED 2u

/**
 * Flags of `send` and `receive`.
 */
#define SS_PACKET_SEND_SKIP_LISTENERS 1u

/**
 * Where `PacketOut::insert` and `PacketOut::transaction` put a packet.
 */
#define SS_PACKET_PLACE_BEFORE 0u
#define SS_PACKET_PLACE_AFTER 1u

/**
 * Transaction ids.
 */
#define SS_TRANSACTION_ID_FIRST 1073741824

/**
 * Limits of the network interface.
 */
#define SS_NETWORK_LIMITS_MAX_BODY 8388608u
#define SS_NETWORK_LIMITS_MAX_PLUGIN_MESSAGE 32767u
#define SS_NETWORK_LIMITS_MAX_CHANNELS 128u
#define SS_NETWORK_LIMITS_MAX_PENDING_TRANSACTIONS 65536u

/**
 * When a chunk populator runs (`PopulatorSpec::stage`).
 */
#define SS_GEN_STAGE_AFTER_SURFACE 1u
#define SS_GEN_STAGE_AFTER_FEATURES 2u

/**
 * The generation steps of a plugin generator (`GenStepMask`): flags of the masks and
 * the ids `run_step` gets. In each step the built-in part runs first, then the
 * plugin's.
 */
#define SS_GEN_STEP_NOISE 1u
#define SS_GEN_STEP_SURFACE 2u
#define SS_GEN_STEP_CAVES 4u
#define SS_GEN_STEP_DECORATIONS 8u
#define SS_GEN_STEP_STRUCTURES 16u
#define SS_GEN_STEP_MOBS 32u
#define SS_GEN_STEP_BIOMES 64u
#define SS_GEN_STEP_POPULATE 128u
#define SS_GEN_STEP_BEDROCK 256u

/**
 * Flags of `GeneratorSpec::flags`.
 */
#define SS_GENERATOR_FLAG_REPLACE 1u

/**
 * Limits of hosting.
 */
#define SS_HOSTING_LIMITS_MAX_HOSTED_PLUGINS 4096u

/**
 * Limits of forms.
 */
#define SS_FORM_LIMITS_MAX_FORM_JSON 262144u

/**
 * Which optional fields of `LootParams` are set (`LootParams::flags`).
 */
#define SS_LOOT_FLAG_SEED 1u
#define SS_LOOT_FLAG_ENTITY 2u
#define SS_LOOT_FLAG_KILLER 4u

/**
 * Raid states (`Raid.RaidStatus`, `RaidInfo::status`).
 */
#define SS_RAID_STATUS_ONGOING 0u
#define SS_RAID_STATUS_VICTORY 1u
#define SS_RAID_STATUS_LOSS 2u
#define SS_RAID_STATUS_STOPPED 3u

/**
 * Flags of `MapInfo`.
 */
#define SS_MAP_FLAG_TRACKING_POSITION 1u
#define SS_MAP_FLAG_UNLIMITED_TRACKING 2u
#define SS_MAP_FLAG_LOCKED 4u

/**
 * Limits of maps.
 */
#define SS_MAP_LIMITS_COLORS 16384u
#define SS_MAP_LIMITS_MAX_SCALE 4u

#ifdef __cplusplus
}
#endif

#endif /* SOULSHALE_H */
