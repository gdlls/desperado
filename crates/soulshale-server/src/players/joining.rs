//! Joining players and their incoming packets.

use super::{
    ahead_part, Arrival, PACKETS_PER_TICK, WorldBlocks, WorldPlayers, actor_of, arrival, body_of,
    chunk_of, game_mode, works_ahead,
};
use crate::blocks::WorldLevel;
use crate::compute::Compute;
use crate::global::Global;
use crate::player_list::Uuid;
use arrival::{load_motion, load_post_effects, load_tags};
use game_mode::game_mode_by_id;
use soulshale_base::hash::FxHashSet;
use soulshale_base::{BlockPos, Vec3};
use soulshale_config::{GameMode, WorldRules};
use soulshale_game::advancements::PlayerAdvancements;
use soulshale_game::entities::Entities;
use soulshale_game::entities::PERSISTENT_DATA;
use soulshale_game::inventory::{Drop, PlayerInventory};
use soulshale_game::item::ItemStack;
use soulshale_game::level::Level;
use soulshale_game::level::block_log::Cause;
use soulshale_game::player::encode::EQUIPMENT_SLOTS;
use soulshale_game::player::join;
use soulshale_game::player::play::{PlayContext, Swing, throw_item};
use soulshale_game::player::{
    Body, ChatContext, ChunkView, Connection, Handled, MoveContext, PlayerData, PlayerState,
    effective_view_distance,
};
use soulshale_game::stats::{Stat, StatType, StatsCounter, custom};
use soulshale_game::survival::player::Survival;
use soulshale_nbt::Tag;
use soulshale_protocol::SharedPacket;
use soulshale_protocol::packets::play::clientbound::{SetHeldSlot, SwingAnimation};
use soulshale_protocol::packets::play::serverbound::Hand;
use soulshale_protocol::text::style;
use soulshale_world::entity::{Dimensions, EntityFlags, EntityId, Rotation};
use std::sync::Arc;

impl WorldPlayers {
    /// `placeNewPlayer`: spawns the player and sends the join sequence. The player is already
    /// in the global player list. `fresh_spawn` is where a new player lands.
    #[allow(clippy::too_many_arguments, reason = "split borrows of world state")]
    pub(crate) fn join(
        &mut self,
        entities: &mut Entities,
        global: &Global,
        world: crate::world::WorldId,
        arrival: Arrival,
        fresh_spawn: Option<Vec3>,
        weather: &[soulshale_protocol::packets::play::clientbound::GameEvent],
        state: &join::LevelPackets,
    ) {
        let mut arrival = arrival;
        // Creative forks (#717): creative inside, the game mode from before back outside.
        if let Some(mode) =
            crate::operator::fork::visitor_mode(global, world, arrival.uuid, arrival.game_mode)
        {
            arrival.game_mode = mode;
        }
        let mut survival = arrival
            .saved
            .as_ref()
            .map(|saved| Survival::load(&saved.other))
            .unwrap_or_default();
        // `loadGameTypes` → `updatePlayerAbilities`: creative keeps the saved flying state.
        survival.update_abilities(arrival.game_mode);
        let (pos, rot, on_ground) = match &arrival.saved {
            Some(saved) => (
                Vec3::new(saved.pos[0], saved.pos[1], saved.pos[2]),
                (saved.rotation[0], saved.rotation[1]),
                saved.on_ground,
            ),
            None => match &arrival.spawn_at {
                Some(at) => (at.pos, at.rot, true),
                None => (
                    fresh_spawn.unwrap_or(self.level.spawn.0),
                    (self.level.spawn.1, 0.0),
                    true,
                ),
            },
        };
        let center = chunk_of(pos);
        let view_distance = effective_view_distance(&arrival.client, self.view_distance);
        let sink = arrival.sink;
        let name = arrival.profile.name.clone();
        let resumed = arrival.details.as_ref().and_then(|d| d.resumed());
        let inventory = arrival
            .saved
            .as_ref()
            .map(|saved| PlayerInventory::load(&saved.other))
            .unwrap_or_default();
        let post_effects = arrival
            .saved
            .as_ref()
            .map(|saved| load_post_effects(&saved.other))
            .unwrap_or_default();
        let mut stats = match arrival.stats.as_deref().map(StatsCounter::from_json) {
            Some(Ok(stats)) => stats,
            Some(Err(e)) => {
                log::error!("Couldn't parse statistics of {name}: {e}");
                StatsCounter::default()
            }
            None => StatsCounter::default(),
        };
        stats.mark_all_dirty();
        let mut advancements = PlayerAdvancements::load(
            global.systems.advancements(),
            arrival.advancements.as_deref(),
        );
        advancements.grant_gate = Some(crate::plugins::grant_gate(global, arrival.uuid));
        let recipe_book = match (
            arrival
                .saved
                .as_ref()
                .and_then(|saved| saved.other.get("recipeBook"))
                .and_then(soulshale_nbt::Tag::as_compound),
            soulshale_game::player::play::game_data(),
        ) {
            (Some(c), Some(d)) => {
                soulshale_game::recipe::book::PlayerRecipeBook::load(c, &d.recipes.book)
            }
            _ => soulshale_game::recipe::book::PlayerRecipeBook::default(),
        };
        self.store
            .joined(arrival.uuid, arrival.saved.as_ref(), &arrival.profile.name);
        global
            .access
            .remember_user(arrival.uuid, &arrival.profile.name);
        let saved = arrival.saved.as_ref().map(|saved| &saved.other);
        let previous_game_mode = saved
            .and_then(|d| d.get("previousPlayerGameType"))
            .and_then(Tag::as_i64)
            .and_then(|v| i32::try_from(v).ok())
            .and_then(game_mode_by_id);
        let tags = saved.map(load_tags).unwrap_or_default();
        let persistent = saved.and_then(|d| match d.get(PERSISTENT_DATA) {
            Some(Tag::Compound(c)) => Some(c.clone()),
            _ => None,
        });
        let motion = saved.map_or(Vec3::ZERO, load_motion);
        let icon = saved
            .and_then(|d| d.get("locator_bar_icon"))
            .and_then(Tag::as_compound)
            .and_then(crate::command_state::WaypointIcon::from_nbt);
        if let Some(icon) = icon {
            global.systems.waypoints().insert(arrival.uuid, icon);
        }
        let mut data = PlayerData {
            stats,
            advancements,
            recipe_book,
            inventory,
            last_equipment: std::array::from_fn(|_| ItemStack::EMPTY),
            profile: arrival.profile,
            game_mode: arrival.game_mode,
            previous_game_mode,
            client: arrival.client,
            chunk_view: ChunkView {
                center,
                view_distance,
            },
            connection: Connection::new(
                Arc::clone(&sink),
                arrival.inbound,
                pos,
                arrival.memory_connection,
                arrival.virtual_connection,
                &global.chat,
                Arc::clone(&arrival.inbox),
            ),
            survival,
            post_effects,
        };
        // Published for the other worlds through the player list entry.
        if let Some((_, presence)) = global.players.presence(Uuid(arrival.uuid)) {
            data.connection.presence = presence;
        }
        data.connection.paper.transferred = arrival.transferred;
        let id = entities.spawn_player(
            &global.network_ids,
            arrival.uuid,
            pos,
            Rotation {
                y_rot: rot.0,
                x_rot: rot.1,
                y_head_rot: rot.0,
            },
            data,
        );
        entities.set_tags(id, tags);
        entities.set_persistent_data(id, persistent);
        entities.record_player_origin(id);
        let Some(mut entity) = entities.store.get_mut(id) else {
            return;
        };
        entity.set_flags(EntityFlags::ON_GROUND, on_ground);
        entity.set_velocity(motion);
        let network_id = entity.as_ref().network_id().0;
        let mut body = body_of(entities, id);
        let Some(player) = entities.player_mut(id) else {
            return;
        };
        log::info!(
            "{}[{}] logged in with entity id {network_id} at ({}, {}, {})",
            style::console(style::NAME, &name),
            arrival.address,
            pos.x,
            pos.y,
            pos.z
        );
        arrival::initial_client_options(
            global,
            self.level.dimension.as_str(),
            arrival.uuid,
            &player.client,
        );
        let rules = global.level.rules().clone();
        join::send_login(
            sink.as_ref(),
            &self.level,
            network_id,
            player,
            global.chat.enforce_secure,
            &rules,
        );
        sink.send(&crate::survival::change_difficulty(&global.level));
        join::send_abilities(sink.as_ref(), &player.survival);
        let Some(global_arc) = global.arc() else {
            return;
        };
        let source = crate::commands::CommandSource::new(
            global_arc,
            crate::commands::SourceKind::Player {
                uuid: arrival.uuid,
                name: name.clone(),
                sink: Arc::clone(&sink),
            },
            crate::commands::permission_level(global, arrival.uuid),
            world,
            pos,
            rot,
            None,
        );
        crate::commands::send_permissions(global, sink.as_ref(), network_id, &source);
        crate::scoreboard::send_all(global, sink.as_ref(), arrival.uuid);
        // `CustomBossEvents.onPlayerConnect`.
        let mut bars = Vec::new();
        global
            .systems
            .bossbars()
            .player_connected(arrival.uuid, &mut bars);
        for (_, packet) in bars {
            sink.send_shared(&packet);
        }
        // With join listeners the message goes out after them (they may change it).
        let quiet = crate::operator::vanish::on_join(global, arrival.uuid, &mut player.connection);
        if let Some(pause) = resumed {
            log::info!(
                "{name} is back after the restart ({:.1}s)",
                pause.as_secs_f64()
            );
            sink.send(
                &soulshale_protocol::packets::play::clientbound::SystemChat {
                    content: crate::operator::restart::resumed_message(pause),
                    overlay: false,
                },
            );
        }
        if !quiet && resumed.is_none() && !global.plugins.wants(soulshale_abi::event::PLAYER_JOIN) {
            global.players.broadcast_system(
                join::joined_message(crate::scoreboard::display_name(global, &name, arrival.uuid)),
                false,
                None,
            );
        }
        let connection = &mut player.connection;
        connection
            .movement
            .teleport(&mut body, pos, rot.0, rot.1, sink.as_ref());
        if !arrival.transferred {
            let data = global
                .server_data
                .read()
                .map_or_else(|e| Arc::clone(&e.into_inner()), |d| Arc::clone(&d));
            sink.send_shared(&data);
        }
        // The tab list: everyone to the new player (itself included), the new player to everyone else.
        let entries = global.players.info_entries_for(Uuid(arrival.uuid));
        sink.send(&join::player_info_add(&entries));
        if let Some(own) = entries.iter().find(|e| e.uuid == arrival.uuid) {
            global
                .players
                .broadcast_info(&join::player_info_add([own]), Some(Uuid(arrival.uuid)));
        }
        join::send_level_info(
            sink.as_ref(),
            &self.level,
            state,
            &crate::survival::full_time_sync(&global.level),
            weather,
        );
        connection
            .chunks
            .update_view(center, view_distance, sink.as_ref());
        // `placeNewPlayer`: the selected slot, then `initInventoryMenu`.
        sink.send(&SetHeldSlot {
            slot: i32::try_from(player.inventory.selected).unwrap_or(0),
        });
        let recipes = Arc::clone(
            &global
                .recipes_packet
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        sink.send_shared(&recipes);
        if let Some(d) = soulshale_game::player::play::game_data() {
            let (settings, book) = player.recipe_book.initial(&d.recipes.book);
            sink.send(&settings);
            sink.send(&book);
        }
        player.inventory.send_all(sink.as_ref());
        for (last, slot) in player.last_equipment.iter_mut().zip(EQUIPMENT_SLOTS) {
            *last = player.inventory.equipment(slot).clone();
        }
        // The first `collectEquipmentChanges`: the equipment's attribute modifiers.
        player.survival.equipment_modifiers = Default::default();
        if let Some(update) =
            soulshale_game::effect::living::player_equipment_update(network_id, player, true)
        {
            sink.send(&update);
        }
        // `sendPostEffects` of the first tick (an empty list changes nothing on the client).
        if !player.post_effects.is_empty() {
            crate::commands::send_post_effects(player);
        }
    }

    /// Handles the queued packets of all players (Vanilla handles them between ticks), applies
    /// their effects to the entities and moves chunk views.
    #[allow(clippy::too_many_arguments, reason = "split borrows of world state")]
    pub(crate) fn handle_packets(
        &mut self,
        level: &mut Level,
        rules: &WorldRules,
        runs_normally: bool,
        global: &Global,
        world: crate::world::WorldId,
        blocks: &mut WorldBlocks<'_>,
        compute: &Compute,
    ) {
        let (movement_check, elytra_movement_check) = {
            use soulshale_game::survival::rules::Rule;
            let game_rules = global.level.rules();
            (
                game_rules.bool(Rule::PLAYER_MOVEMENT_CHECK),
                game_rules.bool(Rule::ELYTRA_MOVEMENT_CHECK),
            )
        };
        let ctx = MoveContext {
            runs_normally,
            rules: &rules.movement,
            no_wrong_move_check: false,
            no_physics: false,
            dims: Dimensions::of(soulshale_data::entity::ids::PLAYER),
            blocks: None,
            movement_check,
            elytra_movement_check,
            ahead: None,
            allow_flight: global.allow_flight,
            may_fly: false,
            chunks: None,
            sleeping: false,
            fail_move: None,
            solids: None,
        };
        let protection = self.spawn_protection(global, level);
        let dimension_name = self.level.dimension.clone();
        let dimension_name = dimension_name.as_str();
        // The player kind data leaves the level while the packets are handled, so the block
        // handlers can change the level (`setBlock` with its updates) meanwhile. Nothing in
        // between adds or removes players.
        self.recording.begin_tick(&mut level.entities);
        let mut players = level.entities.lend_players();
        let ahead = self.collide_ahead(&mut players, level, ctx, compute);
        // The holders of leads (`FenceBlock.useWithoutItem` ties their mobs to fences).
        let lead_holders: FxHashSet<EntityId> =
            level.entities.all_leashes().map(|(_, h)| h).collect();
        let spectators: FxHashSet<EntityId> = players
            .iter()
            .filter(|(_, p)| p.unseen())
            .map(|(id, _)| id)
            .collect();
        let mut swings: Vec<(EntityId, (Hand, Swing))> = Vec::new();
        for (row, (id, player)) in players.iter_mut().enumerate() {
            player.connection.play.fast_break_check = rules.digging.fast_break_check;
            player.connection.guard.immobile_check = rules.interaction.immobile_check;
            player.connection.guard.throttle = rules.interaction.throttle;
            let Some(entity) = level.entities.store.get(id) else {
                continue;
            };
            let chat = ChatContext {
                uuid: entity.uuid(),
                name: &player.profile.name,
                settings: &global.chat,
            };
            let flags = entity.flags();
            let rot = entity.rot();
            let before = PlayerState {
                body: Body {
                    pos: entity.pos(),
                    velocity: entity.velocity(),
                    y_rot: rot.y_rot,
                    x_rot: rot.x_rot,
                    on_ground: flags.contains(EntityFlags::ON_GROUND),
                    horizontal_collision: false,
                    fall_flying: flags.contains(EntityFlags::FALL_FLYING),
                },
                shift_key_down: flags.contains(EntityFlags::CROUCHING),
                sprinting: flags.contains(EntityFlags::SPRINTING),
                client: None,
                respawn: false,
                flying: player.survival.flying,
            };
            let mut state = before.clone();
            let mut actor = actor_of(
                &entity,
                player.game_mode,
                &player.survival,
                &player.inventory,
                global,
                &level.chunks,
            );
            actor.respawn_here = player
                .survival
                .respawn
                .as_ref()
                .filter(|r| r.dimension == dimension_name)
                .map(|r| r.pos);
            actor.leads_mobs = lead_holders.contains(&id);
            actor.vanished = player.vanished();
            let op = actor.permission_level > 0;
            let protected = |pos: BlockPos| protection.protects(pos, op);
            let (aabb, dims) = (entity.aabb(), entity.dims());
            let mut drops: Vec<Drop> = Vec::new();
            let mut hands: Vec<(Hand, Swing)> = Vec::new();
            let may_fly = soulshale_game::player::floating::may_fly(player);
            // The block log names the player as the cause of what its packets change.
            let player_uuid = chat.uuid;
            let logged = level.log_cause_begin(|_| Cause::Player(player_uuid));
            let handled = {
                let mut level = WorldLevel {
                    level: &mut *level,
                    effects: &mut *blocks.effects,
                    spectators: &spectators,
                    actor: Some((id, aabb)),
                    dimension: dimension_name,
                };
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
                        uuid: player_uuid,
                        own: &player.survival.effects.modifiers,
                        equipment: &player.survival.equipment_modifiers,
                        input: player.connection.vehicle.input,
                        fall_distance: player.survival.fall_distance,
                    }),
                };
                let handled = player.connection.handle_packets(
                    &mut state,
                    MoveContext {
                        no_wrong_move_check: matches!(
                            player.game_mode,
                            GameMode::Spectator | GameMode::Creative
                        ),
                        no_physics: player.game_mode == GameMode::Spectator,
                        dims,
                        ahead: ahead.then(|| self.moves_ahead.get(row)).flatten(),
                        may_fly,
                        sleeping: player.survival.sleeping_pos.is_some(),
                        ..ctx
                    },
                    chat,
                    &mut play,
                    PACKETS_PER_TICK,
                );
                actor = play.actor;
                for (i, mut drop) in drops.into_iter().enumerate() {
                    // Thrown from where the player was when its packet dropped it.
                    let actor = player.connection.drop_actor(&actor, i);
                    // `LivingEntity.drop`: a stack to drop swings the main hand.
                    if !drop.stack.is_empty() {
                        hands.push((
                            soulshale_protocol::packets::play::serverbound::Hand::MainHand,
                            Swing::Use,
                        ));
                    }
                    // Bukkit's `PlayerDropItemEvent` with the item entity before it joins the
                    // world: cancelled, the stack goes back into the inventory (what no longer
                    // fits still falls).
                    if drop.thrown
                        && !drop.stack.is_empty()
                        && soulshale_game::hooks::GameHooks::wants(
                            &hooks,
                            soulshale_abi::event::PLAYER_DROP_ITEM,
                        )
                    {
                        let (item, count) = (drop.stack.item, drop.stack.count);
                        match soulshale_game::player::play::throw_item_event(
                            level.level,
                            &hooks,
                            &player.inventory,
                            &actor,
                            std::mem::take(&mut drop.stack),
                            &mut player.survival.own_random,
                        ) {
                            Ok(()) => {
                                player.stats.award(Stat::of(StatType::Dropped, item), count);
                                player.stats.award(custom::DROP, 1);
                                // As Paper: the statistic events right after the drop's.
                                if soulshale_game::hooks::GameHooks::wants(
                                    &hooks,
                                    soulshale_abi::event::PLAYER_STATISTIC,
                                ) {
                                    player.stats.fire_new(&hooks, player_uuid);
                                }
                                continue;
                            }
                            Err(mut back) => {
                                let selected = player.inventory.selected;
                                player.inventory.add(Some(selected), &mut back, false);
                                player.inventory.add(None, &mut back, false);
                                if back.is_empty() {
                                    continue;
                                }
                                drop.stack = back;
                            }
                        }
                    }
                    // `ServerPlayer.drop` of a stack thrown from the hand.
                    if drop.thrown && !drop.stack.is_empty() {
                        let item = drop.stack.item;
                        player
                            .stats
                            .award(Stat::of(StatType::Dropped, item), drop.stack.count);
                        player.stats.award(custom::DROP, 1);
                    }
                    throw_item(&mut level, &actor, drop, &mut player.survival.own_random);
                }
                handled
            };
            level.log_cause_end(logged);
            crate::blocklog::inspect(global, world, player, player_uuid);
            self.recording.packets(id, player, &level.entities, global);
            swings.extend(hands.into_iter().map(|h| (id, h)));
            // `player-idle-timeout` (`ServerGamePacketListenerImpl.tick`; not while the end
            // credits show).
            let idle_minutes = u64::try_from(global.access.idle_timeout()).unwrap_or(0);
            let handled = match handled {
                Handled::Ok
                    if idle_minutes > 0
                        && !player.survival.portal.won_game
                        && player.connection.last_action.elapsed()
                            > std::time::Duration::from_secs(idle_minutes.saturating_mul(60)) =>
                {
                    let reason = soulshale_protocol::text::Component::translatable(
                        "multiplayer.disconnect.idling",
                        vec![],
                    );
                    match crate::plugins::player_kick(
                        &global.plugins,
                        u32::from(world.0),
                        actor.uuid,
                        reason,
                    ) {
                        Some(reason) => Handled::Kick(Box::new(reason)),
                        None => Handled::Ok,
                    }
                }
                other => other,
            };
            match handled {
                Handled::Ok => {}
                Handled::Disconnected => self.leaving.push((id, None)),
                Handled::Kick(reason) => self.leaving.push((id, Some(reason))),
            }
            soulshale_game::player::client_options(level, actor.uuid, &player.client, &state);
            let Some(mut entity) = level.entities.store.get_mut(id) else {
                continue;
            };
            let body = state.body;
            if body.pos != before.body.pos {
                entity.set_pos(body.pos);
            }
            if body.velocity != before.body.velocity {
                entity.set_velocity(body.velocity);
            }
            if body.y_rot != before.body.y_rot || body.x_rot != before.body.x_rot {
                entity.set_rot(Rotation {
                    y_rot: body.y_rot,
                    x_rot: body.x_rot,
                    y_head_rot: body.y_rot,
                });
            }
            entity.set_flags(EntityFlags::ON_GROUND, body.on_ground);
            entity.set_flags(EntityFlags::SPRINTING, state.sprinting);
            player.survival.flying = state.flying;
            if state.shift_key_down != before.shift_key_down {
                // `setShiftKeyDown`; the pose follows in the player's tick
                // (`Player.updatePlayerPose`, with Bukkit's `EntityPoseChangeEvent`).
                entity.set_flags(EntityFlags::CROUCHING, state.shift_key_down);
            }
            if let Some(client) = state.client {
                if client.model_customisation != player.client.model_customisation
                    || client.main_hand != player.client.main_hand
                {
                    entity.mark_data_dirty();
                }
                global.players.set_client_options(
                    Uuid(entity.as_ref().uuid()),
                    client.model_customisation,
                    client.allows_listing,
                );
                player.client = client;
            }
            if state.respawn {
                self.respawns.push(id);
            }
            if !player.connection.chat.requests.is_empty() {
                self.chatting.push(id);
            }
            let view = ChunkView {
                center: chunk_of(body.pos),
                view_distance: player
                    .connection
                    .paper
                    .view_distance(&player.client, self.view_distance),
            };
            if view != player.chunk_view {
                player.chunk_view = view;
                player.connection.chunks.update_view(
                    view.center,
                    view.view_distance,
                    player.connection.sink.as_ref(),
                );
            }
        }
        level.entities.restore_players(players);
        soulshale_game::block::contact::push_up_deferred(level);
        // The bed and anchor clicks, then `STOP_SLEEPING`.
        {
            let hooks = crate::plugins::Hooks::of(global, dimension_name);
            soulshale_game::survival::sleep::run_block_uses(level, &hooks);
            let leaving: Vec<EntityId> = level
                .entities
                .all_players_mut()
                .filter_map(|(id, p)| std::mem::take(&mut p.connection.leave_bed).then_some(id))
                .collect();
            for id in leaving {
                soulshale_game::survival::sleep::stop_sleep_in_bed(level, id, false, true, &hooks);
            }
        }
        let entities = &mut level.entities;
        // Hand swings go to the players that see the swinging one (`sendToTrackingPlayers`).
        for (id, (hand, swing)) in swings {
            let Some(network_id) = entities.store.get(id).map(|e| e.network_id().0) else {
                continue;
            };
            // `LivingEntity.swing(hand, animation, false)`: only when `startIfAble` lets it.
            let Some((kind, duration)) = entities.player_mut(id).and_then(|p| {
                let animation = if swing == Swing::Attack {
                    soulshale_game::item::attack_animation(p.inventory.selected_item())
                } else {
                    (1, 6)
                };
                soulshale_game::survival::player::start_swing(&mut p.survival, animation.1)
                    .then_some(animation)
            }) else {
                continue;
            };
            let packet = SharedPacket::of(&SwingAnimation {
                entity_id: network_id,
                hand,
                kind,
                duration,
            });
            for viewer in blocks.tracker.seen_by(id) {
                if let Some(p) = entities.player(*viewer) {
                    p.connection.sink.send_shared(&packet);
                }
            }
            // `sendToTrackingPlayersAndSelf` for a `SUCCESS_SERVER` use.
            if swing == Swing::UseServer
                && let Some(p) = entities.player(id)
            {
                p.connection.sink.send_shared(&packet);
            }
        }
        for id in std::mem::take(&mut self.chatting) {
            crate::chat::handle_requests(level, global, id, world, &mut self.leaving);
        }
        for (id, reason) in std::mem::take(&mut self.leaving) {
            self.leave(level, global, id, reason);
        }
        self.recording.end_tick(&level.entities);
    }

    /// Takes the players' packets of this tick and works out the collisions of their moves
    /// ahead, in parallel on the tick phase threads against the blocks as they are now
    /// ([`Connection::take_ahead`]); the handling in player order takes an answer only while
    /// the blocks are unchanged and collides anew otherwise, so every connection sees the same
    /// as with one thread. Only with several threads and enough players; returns whether it
    /// ran.
    ///
    /// [`Connection::take_ahead`]: soulshale_game::player::connection::Connection::take_ahead
    fn collide_ahead(
        &mut self,
        players: &mut soulshale_game::entities::LentPlayers,
        level: &Level,
        ctx: MoveContext<'_>,
        compute: &Compute,
    ) -> bool {
        if !works_ahead(compute, players.len()) {
            if !self.moves_ahead.is_empty() {
                self.moves_ahead = Vec::new();
            }
            return false;
        }
        self.moves_ahead.clear();
        self.moves_ahead.resize(players.len(), Default::default());
        let store = &level.entities.store;
        // Partition by partition, in the order the handling walks the players.
        let mut base = 0;
        for part in players.parts_mut() {
            let n = part.len();
            let (ids, rows) = part.rows_mut();
            let Some(moves) = self.moves_ahead.get_mut(base..base + n) else {
                break;
            };
            base += n;
            collide_part(compute, store, level, ctx, ids, rows, moves);
        }
        true
    }
}

/// The collisions ahead (`collide_ahead`) of the players of one partition.
fn collide_part(
    compute: &Compute,
    store: &soulshale_world::entity::EntityStore,
    level: &Level,
    ctx: MoveContext<'_>,
    ids: &[EntityId],
    rows: &mut [PlayerData],
    moves: &mut [soulshale_game::player::movement::MovesAhead],
) {
    compute.parts_zip(rows, moves, ahead_part(), |offset, rows, out| {
        // Summed here and added to the counters once per part: a part that touched a shared
        // atomic per player would measure its own contention.
        let mut cost = super::AheadPartCost::default();
        for (i, (player, out)) in rows.iter_mut().zip(out).enumerate() {
            let Some(entity) = ids.get(offset + i).and_then(|&id| store.get(id)) else {
                continue;
            };
            let flags = entity.flags();
            let rot = entity.rot();
            let body = Body {
                pos: entity.pos(),
                velocity: entity.velocity(),
                y_rot: rot.y_rot,
                x_rot: rot.x_rot,
                on_ground: flags.contains(EntityFlags::ON_GROUND),
                horizontal_collision: false,
                fall_flying: flags.contains(EntityFlags::FALL_FLYING),
            };
            let ctx = MoveContext {
                no_wrong_move_check: matches!(
                    player.game_mode,
                    GameMode::Spectator | GameMode::Creative
                ),
                no_physics: player.game_mode == GameMode::Spectator,
                dims: entity.dims(),
                blocks: Some(level),
                sleeping: player.survival.sleeping_pos.is_some(),
                ..ctx
            };
            let spent = player
                .connection
                .take_ahead(PACKETS_PER_TICK, &body, ctx, out);
            let worked_out = out.len() as u64;
            cost.add(spent, worked_out);
        }
        super::note_ahead_cost(cost);
    });
}
