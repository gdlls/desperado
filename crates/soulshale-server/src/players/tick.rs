//! The player tick, leaving and saving of player data.

use super::{LIVE_KEYS, WorldBlocks, WorldPlayers, actor_of, game_mode, menus, orbs, pearls};
use crate::blocks::WorldLevel;
use crate::global::Global;
use crate::player_list::Uuid;
use game_mode::game_mode_id;
use menus::drop_menus_on_leave;
use orbs::touch_orb;
use pearls::PEARLS_TAG;
use soulshale_base::BlockPos;
use soulshale_base::hash::FxHashSet;
use soulshale_config::GameMode;
use soulshale_game::entities::PERSISTENT_DATA;
use soulshale_game::gameplay_actions::remove_cause::PICKUP as PICKED_UP;
use soulshale_game::hooks::GameHooks;
use soulshale_game::item::ItemStack;
use soulshale_game::level::Level;
use soulshale_game::level::block_log::Cause;
use soulshale_game::player::join;
use soulshale_game::player::play::{PlayContext, throw_item};
use soulshale_game::stats::{Stat, StatType, custom};
use soulshale_nbt::{List, Tag};
use soulshale_protocol::SharedPacket;
use soulshale_protocol::packets::play::clientbound::{
    BlockChangedAck, SetEquipment, TakeItemEntity,
};
use soulshale_protocol::text::{Component, style};
use soulshale_storage::player_data::JsonFile;
use soulshale_world::entity::{EntityFlags, EntityId};

impl WorldPlayers {
    /// `ServerGamePacketListenerImpl.tick` and `ServerPlayer.doTick` for blocks and items: the
    /// block change acknowledgement, digging progress, item pickup, the inventory menu's
    /// `broadcastChanges` and equipment changes for other players.
    pub(super) fn tick_players(
        &mut self,
        level: &mut Level,
        global: &Global,
        blocks: &mut WorldBlocks<'_>,
    ) {
        let protection = self.spawn_protection(global, level);
        let dimension_name = self.level.dimension.clone();
        let dimension_name = dimension_name.as_str();
        // As in `handle_packets`: the players leave the level while it may change.
        let gear_hooks = level.hooks().cloned();
        let hide_items = level.entities.item_obfuscation;
        let mut players = level.entities.lend_players();
        let spectators: FxHashSet<EntityId> = players
            .iter()
            .filter(|(_, p)| p.unseen())
            .map(|(id, _)| id)
            .collect();
        let mut taken: Vec<(EntityId, EntityId, i32)> = Vec::new();
        let mut equipment: Vec<(EntityId, SetEquipment)> = Vec::new();
        let mut attributes = Vec::new();
        let mut taken_orbs: Vec<(EntityId, EntityId)> = Vec::new();
        // Picked up stacks with a thrower: the picker, the thrower's UUID and `getItem()`.
        let mut thrown: Vec<(EntityId, u128, ItemStack)> = Vec::new();
        let mut taken_projectiles: Vec<(EntityId, EntityId)> = Vec::new();
        for (id, player) in players.iter_mut() {
            let sink = &player.connection.sink;
            if let Some(sequence) = player.connection.play.take_ack() {
                sink.send(&BlockChangedAck { sequence });
            }
            let Some(entity) = level.entities.store.get(id) else {
                continue;
            };
            let mut actor = actor_of(
                &entity,
                player.game_mode,
                &player.survival,
                &player.inventory,
                global,
                &level.chunks,
            );
            actor.vanished = player.vanished();
            let aabb = entity.aabb();
            let network_id = entity.network_id().0;
            let uuid = entity.uuid();
            let op = actor.permission_level > 0;
            let protected = |pos: BlockPos| protection.protects(pos, op);
            // Paper's `PlayerChunkLoadEvent` and `PlayerChunkUnloadEvent` of the chunks sent
            // and forgotten since the last tick.
            let chunks = player.connection.chunks.take_reported();
            let hooks = crate::plugins::Hooks::of(global, dimension_name);
            if !chunks.is_empty() {
                soulshale_game::gameplay_actions::player_chunks(
                    &hooks,
                    soulshale_game::hooks::HookWorld::of(level),
                    uuid,
                    &chunks,
                );
            }
            // Bukkit's `PrepareItemCraftEvent` of a 2 × 2 grid a plugin changed.
            player.inventory.craft_prepare_event(&hooks, uuid);
            let logged = level.log_cause_begin(|_| Cause::Player(uuid));
            {
                let mut level = WorldLevel {
                    level: &mut *level,
                    effects: &mut *blocks.effects,
                    spectators: &spectators,
                    actor: Some((id, aabb)),
                    dimension: dimension_name,
                };
                let mut drops = Vec::new();
                let mut hands = Vec::new();
                let hooks = crate::plugins::Hooks::of(global, self.level.dimension.as_str());
                let mut play = PlayContext {
                    level: &mut level,
                    inventory: &mut player.inventory,
                    xp: Some(&mut player.survival.xp),
                    random: Some(&mut player.survival.random),
                    food: Some(&mut player.survival.food),
                    recipe_book: Some(&mut player.recipe_book),
                    actor,
                    data: &global.game(),
                    spawn_protected: &protected,
                    drops: &mut drops,
                    swings: &mut hands,
                    hooks: &hooks,
                    stats: Some(&mut player.stats),
                    advancements: Some(&mut player.advancements),
                    cooldowns: Some(&mut player.survival.cooldowns),
                    attributes: Some(soulshale_game::hooks::LentAttributes {
                        uuid,
                        own: &player.survival.effects.modifiers,
                        equipment: &player.survival.equipment_modifiers,
                        input: player.connection.vehicle.input,
                        fall_distance: player.survival.fall_distance,
                    }),
                };
                player.connection.play.tick(&mut play, sink.as_ref());
                for pos in std::mem::take(&mut player.connection.paper.breaks) {
                    let dig = &mut player.connection.play;
                    dig.destroy_block(&mut play, pos, sink.as_ref());
                }
            }
            level.log_cause_end(logged);
            // `LivingEntity.tick`: `detectEquipmentUpdates` (with Paper's armour and equipment
            // change events) before `aiStep`, so what the player picks up below counts next tick.
            let events = gear_hooks.as_deref().map(|h| (h as &dyn GameHooks, uuid));
            let changed = player.equipment_changes(events);
            // `collectEquipmentChanges`: the attribute modifiers of the new equipment (and of
            // Frost Walker / Soul Speed) to the client and its trackers.
            if (!changed.is_empty() || player.survival.equipment_dirty)
                && let Some(update) = soulshale_game::effect::living::player_equipment_update(
                    network_id, player, false,
                )
            {
                attributes.push((id, update));
            }
            if !changed.is_empty() {
                equipment.push((
                    id,
                    SetEquipment {
                        entity_id: network_id,
                        slots: if hide_items.is_off() {
                            changed
                        } else {
                            changed
                                .iter()
                                .map(|(slot, stack)| (*slot, hide_items.apply(stack).into_owned()))
                                .collect()
                        },
                    },
                ));
            }
            // `Player.aiStep` → `touch`: item entities in the box grown by (1, 0.5, 1), where
            // the player's server-side travel took it (as its push and the cubes' touch,
            // `player_ai_step_end`).
            // A passenger touches the box spanning it and its vehicle, grown by (1, 0, 1); a
            // dead player touches nothing.
            let step = player.survival.server_step;
            let own = aabb.offset(step.x, step.y, step.z);
            let reach = match level
                .entities
                .vehicle_of(id)
                .and_then(|v| level.entities.store.get(v))
            {
                Some(v) => {
                    let b = v.aabb();
                    soulshale_base::Aabb::new(
                        own.min_x.min(b.min_x),
                        own.min_y.min(b.min_y),
                        own.min_z.min(b.min_z),
                        own.max_x.max(b.max_x),
                        own.max_y.max(b.max_y),
                        own.max_z.max(b.max_z),
                    )
                    .inflate(1.0, 0.0, 1.0)
                }
                None => own.inflate(1.0, 0.5, 1.0),
            };
            // A vanished player picks nothing up (items, arrows, orbs), as vanish plugins do.
            if !player.unseen() && player.survival.health > 0.0 {
                let store = &level.entities.store;
                let mut near = Vec::new();
                store.for_each_non_player_in(&reach, |e| {
                    if crate::blocks::is_item(store, e) {
                        near.push(e);
                    }
                });
                let infinite = player.game_mode == GameMode::Creative;
                let slot_hooks = gear_hooks
                    .as_deref()
                    .map(|h| h as &dyn GameHooks)
                    .filter(|h| h.wants(soulshale_abi::v2::events::event::INVENTORY_SLOT_CHANGE));
                // `AbstractArrow.playerTouch`: arrows and tridents in the ground.
                let taken_arrows = &mut taken_projectiles;
                soulshale_game::mob::arrow_pickup::take(level, &reach, player, id, taken_arrows);
                for item_id in near {
                    let Some(item) = level.entities.item(item_id) else {
                        continue;
                    };
                    let target_ok = item.target.is_none_or(|t| t == uuid);
                    if item.pickup_delay != 0 || !target_ok || item.stack.is_empty() {
                        continue;
                    }
                    // Bukkit's `EntityPickupItemEvent` with what fits: cancelled, the item
                    // stays. The handlers read the world (the item entity) and the player's
                    // inventory.
                    let hooks = crate::plugins::Hooks::of(global, dimension_name);
                    if soulshale_game::hooks::GameHooks::wants(
                        &hooks,
                        soulshale_abi::event::ENTITY_PICKUP_ITEM,
                    ) {
                        let room = if infinite {
                            item.stack.count
                        } else {
                            player.inventory.room_for(&item.stack)
                        };
                        let snbt = soulshale_game::hooks::item_snbt(&item.stack);
                        let world = soulshale_game::hooks::HookWorld {
                            player: Some((uuid, &player.inventory)),
                            attributes: None,
                            ..soulshale_game::hooks::HookWorld::of(level)
                        };
                        if room > 0
                            && let Some(item_uuid) =
                                level.entities.store.get(item_id).map(|e| e.uuid())
                            && soulshale_game::player::player_event(
                                &hooks,
                                world,
                                soulshale_abi::event::ENTITY_PICKUP_ITEM,
                                uuid,
                                |e| {
                                    e.other = item_uuid;
                                    e.other_type = "minecraft:item".to_owned();
                                    e.item = snbt;
                                    e.value = i64::from(room);
                                },
                            )
                            .is_some_and(|e| e.cancelled)
                        {
                            continue;
                        }
                    }
                    let Some(item) = level.entities.item_mut(item_id) else {
                        continue;
                    };
                    let count = item.stack.count;
                    let kind = item.stack.item;
                    let before = item.thrower.map(|t| (t, item.stack.clone()));
                    if player.inventory.add(None, &mut item.stack, infinite) {
                        taken.push((item_id, id, count));
                        // Paper's `PlayerInventorySlotChangeEvent` of the pickup at once.
                        if let Some(h) = slot_hooks {
                            player
                                .advancements
                                .check_inventory(&player.inventory, Some((h, uuid)));
                        }
                        if let Some((thrower, mut stack)) = before {
                            // `getItem()` after `take`: the rest, or the whole stack again.
                            if !item.stack.is_empty() {
                                stack = item.stack.clone();
                            }
                            thrown.push((id, thrower, stack));
                        }
                        player
                            .stats
                            .award(Stat::of(StatType::PickedUp, kind), count);
                    }
                }
            }
            // The rest of `touch`: one random experience orb of those the box touches.
            if !player.unseen() && player.survival.health > 0.0 {
                touch_orb(
                    level,
                    id,
                    &mut player.survival,
                    &mut player.inventory,
                    &reach,
                    global,
                    &mut taken_orbs,
                );
            }
            // `Inventory.tick` of maps and lodestone compasses, and the map updates.
            {
                let owner = soulshale_game::carried::Owner {
                    uuid,
                    pos: actor.pos,
                    y_rot: actor.y_rot,
                    dimension: dimension_name,
                    has_ceiling: global
                        .dimensions
                        .world(dimension_name)
                        .and_then(|w| global.dimensions.facts(w))
                        .is_some_and(|t| t.has_ceiling),
                };
                soulshale_game::carried::tick(level, owner, player);
            }
            let sink = &player.connection.sink;
            if player.inventory.container.is_some() {
                // `containerMenu.broadcastChanges`, then `stillValid`.
                use soulshale_game::menu::container as menus;
                menus::with_view(
                    &mut player.inventory,
                    level,
                    actor.pos,
                    Some(&mut player.survival.xp),
                    Some(&mut player.survival.random),
                    |view| {
                        view.flush_result_updates(sink.as_ref());
                        soulshale_game::menu::broadcast_changes(view, sink.as_ref());
                    },
                );
                let in_range = |pos| actor.within_block_range(pos, 4.0);
                let in_entity_range = |b: &soulshale_base::Aabb| actor.within_entity_range(b, 4.0);
                if !menus::still_valid(
                    &player.inventory,
                    level,
                    actor.entity,
                    &in_range,
                    &in_entity_range,
                ) {
                    let who = menus::Opener {
                        spectator: player.game_mode == GameMode::Spectator,
                        infinite: player.game_mode == GameMode::Creative,
                        disconnected: false,
                        vanished: player.vanished(),
                    };
                    let mut drops = Vec::new();
                    menus::close(
                        &mut player.inventory,
                        level,
                        who,
                        &mut drops,
                        Some(sink.as_ref()),
                    );
                    let mut world = WorldLevel {
                        level: &mut *level,
                        effects: &mut *blocks.effects,
                        spectators: &spectators,
                        actor: Some((id, aabb)),
                        dimension: dimension_name,
                    };
                    for drop in drops {
                        throw_item(&mut world, &actor, drop, &mut player.survival.own_random);
                    }
                }
            } else {
                player.inventory.broadcast_changes(sink.as_ref());
            }
        }
        level.entities.restore_players(players);
        let entities = &mut level.entities;
        for (picker, thrower, stack) in thrown {
            soulshale_game::mob::animal::item_picked_up(entities, picker, thrower, &stack);
        }
        // `detectEquipmentUpdates` changed the attributes in the player's tick; the tracking
        // of the next tick sends them.
        self.dirty_attributes.extend(attributes);
        for (id, packet) in equipment {
            let packet = SharedPacket::of(&packet);
            for viewer in blocks.tracker.seen_by(id) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
        }
        for (orb, taker) in taken_orbs {
            // `Player.take(orb, 1)`; the orb goes when its last merged orb was taken.
            let Some(orb_net) = entities.store.get(orb).map(|e| e.network_id().0) else {
                continue;
            };
            let Some(player_net) = entities.store.get(taker).map(|e| e.network_id().0) else {
                continue;
            };
            let packet = SharedPacket::of(&TakeItemEntity {
                item_id: orb_net,
                player_id: player_net,
                amount: 1,
            });
            for viewer in blocks.tracker.seen_by(orb) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
            if entities.experience_orb(orb).is_some_and(|d| d.count <= 0) {
                entities.despawn_for(orb, PICKED_UP);
            }
        }
        for (projectile, taker) in taken_projectiles {
            // `Player.take(arrow, 1)`, then the arrow is gone.
            let (Some(net), Some(player_net)) = (
                entities.store.get(projectile).map(|e| e.network_id().0),
                entities.store.get(taker).map(|e| e.network_id().0),
            ) else {
                continue;
            };
            let packet = SharedPacket::of(&TakeItemEntity {
                item_id: net,
                player_id: player_net,
                amount: 1,
            });
            for viewer in blocks.tracker.seen_by(projectile) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
            entities.despawn_for(projectile, PICKED_UP);
        }
        let mut pickers: Vec<EntityId> = taken.iter().map(|&(_, p, _)| p).collect();
        pickers.dedup();
        for (item_id, player_id, count) in taken {
            let (Some(item_net), Some(player_net)) = (
                entities.store.get(item_id).map(|e| e.network_id().0),
                entities.store.get(player_id).map(|e| e.network_id().0),
            ) else {
                continue;
            };
            let packet = SharedPacket::of(&TakeItemEntity {
                item_id: item_net,
                player_id: player_net,
                amount: count,
            });
            for viewer in blocks.tracker.seen_by(item_id) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
            let empty = entities.item(item_id).is_none_or(|i| i.stack.is_empty());
            if empty {
                entities.despawn_for(item_id, PICKED_UP);
            } else if let Some(mut e) = entities.store.get_mut(item_id) {
                e.mark_data_dirty();
            }
        }
        // As Paper: the pickup statistic's event after the item is gone.
        if !pickers.is_empty() && global.plugins.wants(soulshale_abi::event::PLAYER_STATISTIC) {
            let hooks = crate::plugins::Hooks::of(global, dimension_name);
            for picker in pickers {
                let uuid = entities.store.get(picker).map(|e| e.uuid());
                if let (Some(uuid), Some(p)) = (uuid, entities.player_mut(picker)) {
                    p.stats.fire_new(&hooks, uuid);
                }
            }
        }
    }

    /// The player leaves: kicked with `reason`, or the connection is gone.
    pub(crate) fn leave(
        &mut self,
        level: &mut Level,
        global: &Global,
        id: EntityId,
        reason: Option<Box<Component>>,
    ) {
        // `ServerPlayer.disconnect`: out of bed before the player is saved.
        let hooks = crate::plugins::Hooks::of(global, self.level.dimension.as_str());
        soulshale_game::survival::sleep::stop_sleep_in_bed(level, id, true, false, &hooks);
        let entities = &mut level.entities;
        let Some(entity) = entities.store.get(id) else {
            return;
        };
        let uuid = entity.uuid();
        let Some(player) = entities.player_mut(id) else {
            return;
        };
        player.stats.award(custom::LEAVE_GAME, 1);
        let name = player.profile.name.clone();
        let mut changes = player.stats.take_score_changes();
        player.stats.fire_increases(&mut changes, &hooks, uuid);
        crate::progress::apply_scores(global, vec![(name.clone(), uuid, changes)]);
        match reason {
            Some(reason) => {
                let shown = style::console(style::NAME, &name);
                log::info!("{shown} lost connection: {}", reason.plain());
                player.connection.sink.kick(*reason);
            }
            None => log::info!(
                "{} lost connection: Disconnected",
                style::console(style::NAME, &name)
            ),
        }
        // Bukkit's `PlayerQuitEvent` while the player is still in the world (read-only), before
        // it is saved and removed, as Paper's `PlayerList.remove` fires it.
        let hooks = crate::plugins::Hooks::of(global, self.level.dimension.as_str());
        let message = join::left_message(crate::scoreboard::display_name(global, &name, uuid));
        // The player's persistent data stays writable for the event (saved with the player).
        let mut data = level
            .entities
            .persistent_data_mut(id)
            .map(std::mem::take)
            .unwrap_or_default();
        let message = crate::plugins::player_message(global, message, |json| {
            let mut view = hooks
                .view(soulshale_game::hooks::HookWorld::of(level))
                .with_leaving(uuid, &mut data);
            global.plugins.player_leave(&mut view, uuid, &name, json)
        });
        if let Some(d) = level.entities.persistent_data_mut(id) {
            *d = data;
        }
        self.save_player(level, Some(global), id);
        level.remove_root_vehicle(id);
        self.store_pearls(level, global, uuid);
        self.store.left(uuid);
        global.plugins.player_gone(uuid);
        if let Some(p) = level.entities.player_mut(id) {
            let mut carried = std::mem::take(&mut p.survival.carried_maps);
            if let Some(maps) = level.maps() {
                for map in carried.drain(..) {
                    maps.with(map, |d| d.carrier_gone(uuid));
                }
            }
        }
        drop_menus_on_leave(level, id);
        let entities = &mut level.entities;
        entities.despawn(id);
        // Vanilla's order: the message, the entity removal (sent by the tracker this tick),
        // then the tab list entry. A vanished player leaves silently.
        if let Some(message) = message.filter(|_| !global.players.is_vanished(uuid)) {
            global
                .players
                .broadcast_system(message, false, Some(Uuid(uuid)));
        }
        self.left.push(uuid);
    }

    /// Queues the write of a player's data file (`PlayerList.save`): what the server keeps of
    /// the player is written from its live state, the fields it does not handle stay as they
    /// are in the file. Without `global` (world saves) the waypoint icon stays as saved.
    pub(crate) fn save_player(&self, level: &Level, global: Option<&Global>, id: EntityId) {
        let entities = &level.entities;
        let (Some(entity), Some(player)) = (entities.store.get(id), entities.player(id)) else {
            return;
        };
        let pos = entity.pos();
        let pos = [pos.x, pos.y, pos.z];
        let rotation = [entity.rot().y_rot, entity.rot().x_rot];
        let flags = entity.flags();
        let on_ground = flags.contains(EntityFlags::ON_GROUND);
        let dimension = self.level.dimension.as_str().to_owned();
        let game_mode = game_mode_id(player.game_mode);
        let uuid = entity.uuid();
        let mut live = soulshale_nbt::Compound::new();
        live.insert(
            "UUID",
            Tag::IntArray(soulshale_nbt::snbt::uuid_to_ints(uuid).to_vec()),
        );
        let motion = entity.velocity();
        live.insert(
            "Motion",
            Tag::List(List(vec![
                Tag::Double(motion.x),
                Tag::Double(motion.y),
                Tag::Double(motion.z),
            ])),
        );
        if let Some(tags) = entities.tags_nbt(id) {
            live.insert("Tags", tags);
        }
        if let Some(data) = entities.persistent_data(id) {
            live.insert(PERSISTENT_DATA, data.clone());
        }
        player.inventory.save(&mut live);
        player.survival.save(&mut live);
        live.insert(
            "post_effects",
            Tag::List(List(
                player
                    .post_effects
                    .iter()
                    .map(|e| Tag::String(e.clone()))
                    .collect(),
            )),
        );
        live.insert("recipeBook", player.recipe_book.save());
        if let Some(previous) = player.previous_game_mode {
            live.insert("previousPlayerGameType", Tag::Int(game_mode_id(previous)));
        }
        // Players do not glide, freeze or keep explosion impulses here yet: those keys carry
        // the state of a player that does none of it.
        live.insert(
            "FallFlying",
            Tag::Byte(i8::from(flags.contains(EntityFlags::FALL_FLYING))),
        );
        live.insert("current_impulse_context_reset_grace_time", Tag::Int(0));
        live.insert("spawn_extra_particles_on_fall", Tag::Byte(0));
        if let Some((attacker, tick)) = player.survival.last_hurt_by_mob
            && let Some(attacker) = entities.store.get(attacker)
        {
            live.insert(
                "last_hurt_by_mob",
                Tag::IntArray(soulshale_nbt::snbt::uuid_to_ints(attacker.uuid()).to_vec()),
            );
            live.insert(
                "ticks_since_last_hurt_by_mob",
                Tag::Int(player.survival.tick_count.wrapping_sub(tick)),
            );
        }
        if let Some(vehicle) = level.save_root_vehicle(id) {
            live.insert("RootVehicle", Tag::Compound(vehicle));
        }
        let icon = global.map(|global| {
            global
                .systems
                .waypoints()
                .get(&uuid)
                .and_then(crate::command_state::WaypointIcon::to_nbt)
        });
        if let Some(Some(icon)) = &icon {
            live.insert("locator_bar_icon", Tag::Compound(icon.clone()));
        }
        let (abilities, flying) = (player.survival.abilities, player.survival.flying);
        // `PlayerList.save`: the statistics and advancements files with the data.
        self.store
            .save_json(JsonFile::Stats, uuid, player.stats.to_json());
        self.store
            .save_json(JsonFile::Advancements, uuid, player.advancements.to_json());
        let icon_is_live = icon.is_some();
        self.store.update(uuid, move |data| {
            data.pos = pos;
            data.rotation = rotation;
            data.on_ground = on_ground;
            data.dimension = dimension;
            data.game_mode = game_mode;
            for key in LIVE_KEYS {
                data.other.remove(key);
            }
            if icon_is_live {
                data.other.remove("locator_bar_icon");
            }
            let saved = match data.other.remove("abilities") {
                Some(Tag::Compound(c)) => c,
                _ => soulshale_nbt::Compound::new(),
            };
            data.other
                .insert("abilities", Tag::Compound(abilities.save(flying, saved)));
            // The pearls live in their worlds while the player is online.
            data.other.remove(PEARLS_TAG);
            for (key, tag) in live.iter() {
                data.other.insert(key, tag.clone());
            }
        });
    }

    /// Saves all players of this world.
    pub(crate) fn save_all(&self, level: &Level) {
        for (id, _) in level.entities.all_players() {
            self.save_player(level, None, id);
        }
    }
}
