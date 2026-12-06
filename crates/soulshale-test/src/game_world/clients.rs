//! Real client connections of scenarios.

use super::{GameWorld, NoSink};
use soulshale_base::BlockPos;
use soulshale_data::entity::ids;
use soulshale_game::entities::Entities;
use soulshale_game::mob;
use soulshale_game::player::chat::ChatSettings;
use soulshale_game::survival::player::{self as survival_player};
use soulshale_world::entity::{EntityId, Rotation};
use std::sync::Arc;

/// The packet-level players: their packets go through the real handlers
/// (`Connection::handle_packets`), then the moves and entity actions run like in the server
/// world's tick (`WorldPlayers::handle_packets`, `WorldSurvival::moves`,
/// `WorldMobs::player_actions`); keep them in step.
impl GameWorld {
    /// The network id and UUID of a packet target: a scenario entity, `uuid:<hex>` or `none`
    /// (-1 and the nil UUID when there is no such entity).
    pub(super) fn target(&self, name: &str) -> Result<(i32, u128), String> {
        let core = self.level.entities.store.columns();
        let by_uuid = |uuid: u128| {
            core.uuid
                .iter()
                .position(|u| *u == uuid)
                .map_or((-1, uuid), |row| (core.network_id[row].0, uuid))
        };
        if name == "none" {
            return Ok((-1, 0));
        }
        if let Some(hex) = name.strip_prefix("uuid:") {
            let uuid = u128::from_str_radix(hex, 16).map_err(|_| format!("bad target `{name}`"))?;
            return Ok(by_uuid(uuid));
        }
        let network_id = self
            .network_names
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, id)| *id)
            .ok_or_else(|| format!("no scenario entity `{name}`"))?;
        let uuid = core
            .network_id
            .iter()
            .position(|n| n.0 == network_id)
            .map_or(0, |row| core.uuid[row]);
        Ok((network_id, uuid))
    }

    /// Queues a packet of the client player `id`.
    pub(super) fn send(
        &mut self,
        id: EntityId,
        packet: soulshale_protocol::sets::ServerboundPlay,
    ) -> Result<(), String> {
        let client = self
            .clients
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or("packets need a client player (`\"client\": true`)")?;
        client.seq += 1;
        let inbound = soulshale_protocol::Inbound {
            seq: client.seq,
            packet,
        };
        if client.tx.try_send(inbound) {
            Ok(())
        } else {
            Err("the client's packet queue is full".to_owned())
        }
    }

    /// The join of a client player: the server teleports it to where it stands
    /// (`placeNewPlayer`); the client accepts and reports the world loaded at the start of its
    /// first tick ([`ScenarioWorld::client_begin`]).
    pub(super) fn join_client(&mut self, id: EntityId) -> Result<(), String> {
        let Entities { store, players, .. } = &mut self.level.entities;
        let entity = store.get(id).ok_or("the player is gone")?;
        let player = players.get_mut(entity.kind_row()).ok_or("no player data")?;
        let rot = entity.rot();
        let mut body = soulshale_game::player::movement::Body {
            pos: entity.pos(),
            velocity: entity.velocity(),
            y_rot: rot.y_rot,
            x_rot: rot.x_rot,
            on_ground: false,
            horizontal_collision: false,
            fall_flying: false,
        };
        let pos = body.pos;
        player
            .connection
            .movement
            .teleport(&mut body, pos, rot.y_rot, rot.x_rot, &NoSink);
        Ok(())
    }

    /// Handles the queued packets of the client players, then their moves and entity actions.
    pub(super) fn handle_clients(&mut self) -> Result<(), String> {
        use soulshale_config::GameMode;
        use soulshale_config::{Profile, RuleSet, WorldRules};
        use soulshale_game::player::connection::{ChatContext, Handled, PlayerState};
        use soulshale_game::player::movement::{Body, MoveContext};
        use soulshale_game::player::play::PlayContext;
        use soulshale_game::survival::rules::Rule;
        use soulshale_world::entity::{EntityFlags, Pose};
        if self.clients.is_empty() {
            return Ok(());
        }
        let data = soulshale_game::player::play::game_data().ok_or("no game data")?;
        let chat = ChatSettings::default();
        // The scenario world runs the `vanilla` profile.
        let movement_rules = WorldRules::for_profile(Profile::Vanilla).movement;
        let ctx = MoveContext {
            runs_normally: true,
            rules: &movement_rules,
            no_wrong_move_check: false,
            no_physics: false,
            dims: soulshale_world::entity::Dimensions::of(ids::PLAYER),
            blocks: None,
            movement_check: self.rules.bool(Rule::PLAYER_MOVEMENT_CHECK),
            elytra_movement_check: self.rules.bool(Rule::ELYTRA_MOVEMENT_CHECK),
            ahead: None,
            // The parity server keeps `MinecraftServer.allowFlight()`'s default.
            allow_flight: true,
            may_fly: false,
            chunks: None,
            sleeping: false,
        };
        let ids: Vec<EntityId> = self.clients.iter().map(|c| c.id).collect();
        let mut players = std::mem::take(&mut self.level.entities.players);
        let spectators = soulshale_base::hash::FxHashSet::default();
        let mut kicked = None;
        for &id in &ids {
            let Some(entity) = self.level.entities.store.get(id) else {
                continue;
            };
            let Some(player) = players.get_mut(entity.kind_row()) else {
                continue;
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
            let actor = soulshale_server::player_actor(
                &entity,
                player.game_mode,
                &player.survival,
                &player.inventory,
                0,
                &self.level.chunks,
            );
            let (aabb, uuid, dims) = (entity.aabb(), entity.uuid(), entity.dims());
            let mut effects = soulshale_server::LevelEffects::default();
            let mut drops = Vec::new();
            let mut swings = Vec::new();
            let protected = |_: BlockPos| false;
            let hooks = soulshale_game::hooks::NoHooks;
            let handled = {
                let mut world = soulshale_server::WorldLevel {
                    level: &mut self.level,
                    effects: &mut effects,
                    spectators: &spectators,
                    actor: Some((id, aabb)),
                    dimension: "minecraft:overworld",
                };
                let mut play = PlayContext {
                    level: &mut world,
                    inventory: &mut player.inventory,
                    xp: Some(&mut player.survival.xp),
                    random: Some(&mut player.survival.random),
                    food: Some(&mut player.survival.food),
                    recipe_book: Some(&mut player.recipe_book),
                    actor,
                    data: &data,
                    spawn_protected: &protected,
                    drops: &mut drops,
                    swings: &mut swings,
                    hooks: &hooks,
                    stats: Some(&mut player.stats),
                    advancements: Some(&mut player.advancements),
                    cooldowns: Some(&mut player.survival.cooldowns),
                    attributes: None,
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
                        sleeping: player.survival.sleeping_pos.is_some(),
                        ..ctx
                    },
                    ChatContext {
                        uuid,
                        name: &player.profile.name,
                        settings: &chat,
                    },
                    &mut play,
                    usize::MAX,
                );
                let actor = play.actor;
                for (i, drop) in drops.into_iter().enumerate() {
                    soulshale_game::player::play::throw_item(
                        &mut world,
                        &player.connection.drop_actor(&actor, i),
                        drop,
                        &mut player.survival.own_random,
                    );
                }
                handled
            };
            match handled {
                Handled::Ok => {}
                Handled::Disconnected => kicked = Some(format!("{id:?} disconnected")),
                Handled::Kick(reason) => kicked = Some(format!("{id:?} kicked: {reason:?}")),
            }
            let Some(mut entity) = self.level.entities.store.get_mut(id) else {
                continue;
            };
            // `WorldPlayers::handle_packets`: the state the packets changed.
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
            if state.shift_key_down != before.shift_key_down || state.flying != before.flying {
                entity.set_flags(EntityFlags::CROUCHING, state.shift_key_down);
                let pose = if state.shift_key_down && !state.flying {
                    Pose::Crouching
                } else {
                    Pose::Standing
                };
                entity.set_pose(pose);
                entity.set_dims(soulshale_game::player::scaled_dimensions(
                    pose,
                    soulshale_game::effect::attribute_map::scale_of(
                        &player.survival.effects.modifiers,
                    ),
                ));
            }
        }
        self.level.entities.players = players;
        if let Some(reason) = kicked {
            return Err(format!("a client player left: {reason}"));
        }
        // `WorldSurvival::moves`: fall damage and exhaustion of the accepted moves.
        self.with_env(|_, ents, env, _| {
            let Entities { store, players, .. } = ents;
            for &id in &ids {
                let Some(mut entity) = store.get_mut(id) else {
                    continue;
                };
                let Some(data) = players.get_mut(entity.as_ref().kind_row()) else {
                    continue;
                };
                survival_player::apply_moves(&mut entity, data, env);
            }
        });
        self.post_player_game_events();
        // `WorldMobs::player_actions`.
        let mut pending = Vec::new();
        let mut inputs = Vec::new();
        let riding = !self.level.entities.riding.is_empty();
        for &id in &ids {
            let Some(p) = self.level.entities.player_mut(id) else {
                continue;
            };
            pending.extend(p.connection.entity_actions.drain(..).map(|a| (id, a)));
            let v = &mut p.connection.vehicle;
            if riding || v.moved.is_some() {
                inputs.push((id, *v));
                v.moved = None;
                v.jump = None;
            }
        }
        let network_ids = Arc::clone(&self.network_ids);
        self.with_env(|level, ents, env, cx| {
            for (player, action) in pending {
                soulshale_server::player_entity_action(
                    level,
                    ents,
                    env,
                    cx,
                    &network_ids,
                    player,
                    action,
                );
            }
            for (player, input) in inputs {
                soulshale_server::player_vehicle_input(level, ents, env, cx, player, input);
            }
        });
        self.apply_actions();
        soulshale_game::menu::container::open_requests(
            &mut self.level,
            std::mem::take(&mut self.mobs.menus),
        );
        self.finish_removals();
        self.spawn_drops();
        Ok(())
    }

    /// The game events of the players (steps, item use) at the level.
    fn post_player_game_events(&mut self) {
        let mut pending = Vec::new();
        let mut actions = Vec::new();
        for (id, p) in self.level.entities.players.iter_mut() {
            pending.extend(
                p.survival
                    .game_events
                    .drain(..)
                    .map(|(event, pos, affected)| (id, event, pos, affected)),
            );
            actions.extend(p.take_world_actions().map(|a| (id, a)));
        }
        // The players' contact with blocks of the accepted moves (trampled farmland and the
        // drops of its crop) right after the moves, as the server does: in Vanilla they happen
        // while the move packet is handled, before the entities tick.
        for (id, action) in actions {
            match action {
                soulshale_game::mob::WorldAction::DestroyBlock(pos, _)
                    if !self.level.may_interact(id, pos) => {}
                soulshale_game::mob::WorldAction::Level(action) => action.apply(&mut self.level),
                other => {
                    other.apply_to_level(&mut self.level);
                }
            }
        }
        for (id, event, pos, affected) in pending {
            let context = soulshale_game::level::game_event::GameEventContext {
                source: Some(id),
                affected,
                owner: None,
            };
            self.level.game_event(event, pos, context);
        }
    }

    /// The connection tick of the client players (`WorldPlayers::tick_connections`): the
    /// digging progress, item pickup, then the movement checks start from where the player is.
    pub(super) fn tick_client_connections(&mut self) {
        if self.clients.is_empty() {
            return;
        }
        let Some(data) = soulshale_game::player::play::game_data() else {
            return;
        };
        let ids: Vec<EntityId> = self.clients.iter().map(|c| c.id).collect();
        let mut players = std::mem::take(&mut self.level.entities.players);
        let spectators = soulshale_base::hash::FxHashSet::default();
        let mut taken = Vec::new();
        let mut thrown = Vec::new();
        for &id in &ids {
            let Some(entity) = self.level.entities.store.get(id) else {
                continue;
            };
            let Some(player) = players.get_mut(entity.kind_row()) else {
                continue;
            };
            player.connection.movement.tick_client_load_timeout();
            let actor = soulshale_server::player_actor(
                &entity,
                player.game_mode,
                &player.survival,
                &player.inventory,
                0,
                &self.level.chunks,
            );
            let (aabb, uuid) = (entity.aabb(), entity.uuid());
            {
                let mut effects = soulshale_server::LevelEffects::default();
                let mut world = soulshale_server::WorldLevel {
                    level: &mut self.level,
                    effects: &mut effects,
                    spectators: &spectators,
                    actor: Some((id, aabb)),
                    dimension: "minecraft:overworld",
                };
                let mut drops = Vec::new();
                let mut swings = Vec::new();
                let protected = |_: BlockPos| false;
                let hooks = soulshale_game::hooks::NoHooks;
                let mut play = soulshale_game::player::play::PlayContext {
                    level: &mut world,
                    inventory: &mut player.inventory,
                    xp: Some(&mut player.survival.xp),
                    random: Some(&mut player.survival.random),
                    food: Some(&mut player.survival.food),
                    recipe_book: Some(&mut player.recipe_book),
                    actor,
                    data: &data,
                    spawn_protected: &protected,
                    drops: &mut drops,
                    swings: &mut swings,
                    hooks: &hooks,
                    stats: Some(&mut player.stats),
                    advancements: Some(&mut player.advancements),
                    cooldowns: Some(&mut player.survival.cooldowns),
                    attributes: None,
                };
                player.connection.play.tick(&mut play, &NoSink);
            }
            // `Player.aiStep` → `touch`: item entities in the box grown by (1, 0.5, 1), where
            // the player's server-side travel took it (like `WorldPlayers::tick_connections`).
            if player.game_mode != soulshale_config::GameMode::Spectator {
                let Entities { store, items, .. } = &mut self.level.entities;
                let step = player.survival.server_step;
                let reach = aabb.offset(step.x, step.y, step.z).inflate(1.0, 0.5, 1.0);
                let mut near = Vec::new();
                store.for_each_non_player_in(&reach, |e| near.push(e));
                let infinite = player.game_mode == soulshale_config::GameMode::Creative;
                for item_id in near {
                    let Some(row) = store
                        .get(item_id)
                        .filter(|e| e.kind() == ids::ITEM)
                        .map(|e| e.kind_row())
                    else {
                        continue;
                    };
                    let Some(item) = items.get_mut(row) else {
                        continue;
                    };
                    let target_ok = item.target.is_none_or(|t| t == uuid);
                    if item.pickup_delay != 0 || !target_ok || item.stack.is_empty() {
                        continue;
                    }
                    let before = item.thrower.map(|t| (t, item.stack.clone()));
                    if player.inventory.add(None, &mut item.stack, infinite) {
                        taken.push(item_id);
                        if let Some((thrower, mut stack)) = before {
                            if !item.stack.is_empty() {
                                stack = item.stack.clone();
                            }
                            thrown.push((id, thrower, stack));
                        }
                    }
                }
            }
        }
        self.level.entities.players = players;
        let entities = &mut self.level.entities;
        for (picker, thrower, stack) in thrown {
            mob::animal::item_picked_up(entities, picker, thrower, &stack);
        }
        for item_id in taken {
            if entities.item(item_id).is_none_or(|i| i.stack.is_empty()) {
                entities.despawn(item_id);
            }
        }
        // `resetPosition` for the moves of the next tick.
        let Entities { store, players, .. } = &mut self.level.entities;
        for &id in &ids {
            let Some(entity) = store.get(id) else {
                continue;
            };
            let Some(player) = players.get_mut(entity.kind_row()) else {
                continue;
            };
            let rot = entity.rot();
            let body = soulshale_game::player::movement::Body {
                pos: entity.pos(),
                velocity: entity.velocity(),
                y_rot: rot.y_rot,
                x_rot: rot.x_rot,
                on_ground: entity
                    .flags()
                    .contains(soulshale_world::entity::EntityFlags::ON_GROUND),
                horizontal_collision: false,
                fall_flying: false,
            };
            player.connection.movement.tick(&body);
        }
    }
}

/// `ExperienceOrb.playerTouch` of the orb `Util.getRandom` picks among those `reach` touches
/// (as the server's player tick does it).
pub(super) fn touch_orb(
    ents: &mut Entities,
    player: &mut soulshale_game::player::PlayerData,
    reach: &soulshale_base::Aabb,
) {
    use soulshale_base::random::RandomSource;
    use soulshale_game::experience_orb as orbs;
    let mut near = Vec::new();
    orbs::touching(ents, reach, &mut near);
    if near.is_empty() {
        return;
    }
    let n = i32::try_from(near.len()).unwrap_or(i32::MAX);
    let pick = player.survival.random.next_int_bounded(n);
    let Some(&orb) = usize::try_from(pick).ok().and_then(|i| near.get(i)) else {
        return;
    };
    if player.survival.take_xp_delay != 0 {
        return;
    }
    player.survival.take_xp_delay = orbs::TAKE_XP_DELAY;
    let Some(data) = soulshale_game::player::play::game_data() else {
        return;
    };
    let random = &mut player.survival.random;
    let Some(points) = orbs::take_one(
        ents,
        orb,
        &mut player.inventory,
        &data.enchanting,
        &mut |n| random.next_int_bounded(n),
        &mut |_, _, repair, _| Some(repair),
    ) else {
        return;
    };
    if points > 0 {
        let _ = player.survival.give_experience_points(points);
    }
    // The orb goes when its last merged orb was taken.
    if ents.experience_orb(orb).is_some_and(|d| d.count <= 0) {
        ents.despawn(orb);
    }
}
