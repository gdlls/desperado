//! Delivery of survival effects to the players that receive them.

use super::{
    Outgoing, PARALLEL_PAIRS, PARALLEL_RECEIVERS, RECEIVERS_PER_PART, Reach, Receiver,
    WorldSurvival, chunk_of, collect_game_events, drops, send_departed,
};
use crate::compute::Compute;
use crate::global::Global;
use drops::spawn_drops;
use soulshale_base::hash::FxHashMap;
use soulshale_base::random::LegacyRandom;
use soulshale_base::{ChunkPos, Vec3};
use soulshale_data::entity::ids;
use soulshale_game::entities::Entities;
use soulshale_game::player::PacketSink;
use soulshale_game::survival::Effect;
use soulshale_game::survival::rules::Rule;
use soulshale_protocol::tap::BatchMark;
use soulshale_world::entity::EntityId;
use std::sync::Arc;

impl WorldSurvival {
    /// The players by row and by chunk for the delivery of effects.
    fn build_grid(&mut self, entities: &Entities) {
        for list in self.grid.values_mut() {
            list.clear();
        }
        self.receivers.clear();
        for ((id, player), row) in entities.all_players().zip(0u32..) {
            let pos = entities.store.get(id).map(|e| e.pos());
            if let Some(pos) = pos {
                self.grid.entry(chunk_of(pos)).or_default().push(row);
            }
            self.receivers.push(Receiver {
                view: soulshale_world::tracking::Viewer {
                    entity: id,
                    view_center: player.chunk_view.center,
                    view_distance: player.chunk_view.view_distance,
                    sent_radius: 0,
                },
                pos,
                sees: player.connection.chunks.vanish.sees,
            });
        }
        self.grid.retain(|_, list| !list.is_empty());
    }

    /// Sends what the survival logic produced to its receivers. Each receiver lookup visits
    /// the players near the source only: all players when there are few, else the chunks in
    /// range.
    pub(crate) fn deliver(&mut self, world: &mut soulshale_game::level::Level, global: &Global) {
        if self.effects.is_empty() {
            return;
        }
        let (entities, _, _) = world.entity_parts();
        let effects = std::mem::take(&mut self.effects);
        collect_game_events(&effects, &mut self.game_events);
        self.build_grid(entities);
        let mut out = std::mem::take(&mut self.outgoing);
        out.begin(entities);
        match self.compute.clone().filter(|c| {
            c.phase_threads() > 1
                && self.receivers.len() >= PARALLEL_RECEIVERS
                && effects.len().saturating_mul(self.receivers.len()) >= PARALLEL_PAIRS
        }) {
            Some(compute) => self.deliver_parts(&effects, entities, global, &mut out, &compute),
            None => self.deliver_serial(&effects, entities, global, &mut out),
        }
        out.flush(entities);
        self.outgoing = out;
        let mut random = world.lend_random();
        world.with_spawn_world(|entities, level, ids| {
            spawn_drops(&effects, entities, level, ids, &mut random, global);
        });
        world.restore_random(random);
    }

    /// [`WorldSurvival::deliver`] to a crowd: the packets are framed once on the tick thread,
    /// then parts of the receivers (contiguous rows) pick the packets they get in effect
    /// order, each into its own batches, and queue them, in parallel. Every receiver gets the
    /// same packets in the same order as from [`WorldSurvival::deliver_serial`]. Effects that
    /// reach beyond the packets (messages, deaths) and packets that cannot be framed run on
    /// the tick thread between the parts.
    fn deliver_parts(
        &self,
        effects: &[Effect],
        entities: &mut Entities,
        global: &Global,
        out: &mut Outgoing,
        compute: &Compute,
    ) {
        let mut reaches: Vec<(Reach, usize, usize)> = Vec::new();
        out.arena.clear();
        for effect in effects {
            let (reach, packet) = match effect {
                Effect::Tracking { packet, .. } | Effect::TrackingAt { packet, .. } => {
                    let Some((entity, pos, hidden, with_self)) = tracking(entities, effect) else {
                        continue;
                    };
                    let own_row = if with_self
                        && entities
                            .store
                            .get(entity)
                            .is_some_and(|s| s.kind() == ids::PLAYER)
                    {
                        entities.player_index(entity)
                    } else {
                        None
                    };
                    let reach = Reach::Tracking {
                        entity,
                        pos,
                        chunk: chunk_of(pos),
                        own_row,
                        hidden,
                    };
                    (reach, packet)
                }
                Effect::Nearby {
                    pos,
                    range,
                    except,
                    packet,
                } => {
                    let reach = Reach::Nearby {
                        pos: *pos,
                        range: *range,
                        except: *except,
                        hidden: hidden_player(entities, *except),
                    };
                    (reach, packet)
                }
                Effect::To { player, packet } if entities.player(*player).is_some() => {
                    match entities.player_index(*player) {
                        Some(row) => (Reach::Row(row), packet),
                        None => continue,
                    }
                }
                Effect::To { player, packet } => {
                    // Not in this world: sent past the batches, which only this world's
                    // players get.
                    send_departed(entities, global, *player, packet);
                    continue;
                }
                Effect::Broadcast(_) | Effect::Died { .. } => {
                    self.run_parts(&reaches, entities, out, compute);
                    reaches.clear();
                    out.arena.clear();
                    self.deliver_serial(std::slice::from_ref(effect), entities, global, out);
                    out.flush(entities);
                    continue;
                }
                _ => continue,
            };
            out.packet(packet);
            if out.frame.is_empty() {
                // Not framed: on its own after what is batched, like the serial delivery.
                self.run_parts(&reaches, entities, out, compute);
                reaches.clear();
                out.arena.clear();
                self.deliver_serial(std::slice::from_ref(effect), entities, global, out);
                out.flush(entities);
                continue;
            }
            let start = out.arena.len();
            out.arena.extend_from_slice(&out.frame);
            reaches.push((reach, start, out.arena.len()));
        }
        self.run_parts(&reaches, entities, out, compute);
        out.arena.clear();
    }

    /// The parallel parts of [`WorldSurvival::deliver_parts`] for `reaches` (framed in
    /// `out.arena`): batches and queues the packets of every receiver.
    fn run_parts(
        &self,
        reaches: &[(Reach, usize, usize)],
        entities: &Entities,
        out: &mut Outgoing,
        compute: &Compute,
    ) {
        if reaches.is_empty() {
            return;
        }
        let sinks: Vec<&Arc<dyn PacketSink>> = entities
            .all_players()
            .map(|(_, player)| &player.connection.sink)
            .collect();
        let n = sinks.len().min(out.batches.len());
        let Outgoing {
            threshold,
            arena,
            batches,
            ..
        } = out;
        let (threshold, arena) = (*threshold, &*arena);
        let (grid, receivers) = (&self.grid, &self.receivers);
        let player_range = f64::from(self.player_range);
        compute.parts(&mut batches[..n], RECEIVERS_PER_PART, |offset, part| {
            let rows = offset..offset + part.len();
            let mut near = Vec::new();
            let mut add = |row: u32, frame: &[u8]| {
                if let Some(batch) = (row as usize)
                    .checked_sub(offset)
                    .and_then(|i| part.get_mut(i))
                {
                    batch.extend_from_slice(frame);
                }
            };
            for &(reach, start, end) in reaches {
                let frame = &arena[start..end];
                match reach {
                    Reach::Tracking {
                        entity,
                        pos,
                        chunk,
                        own_row,
                        hidden,
                    } => {
                        near_rows(grid, receivers.len(), pos, player_range, &mut near);
                        for &row in &near {
                            if !rows.contains(&(row as usize)) {
                                continue;
                            }
                            let Some(&Receiver {
                                view,
                                pos: Some(at),
                                sees,
                            }) = receivers.get(row as usize)
                            else {
                                continue;
                            };
                            if view.entity == entity || hidden && !sees {
                                continue;
                            }
                            let d = at - pos;
                            if view.sees_chunk(chunk)
                                && d.x * d.x + d.z * d.z <= player_range * player_range
                            {
                                add(row, frame);
                            }
                        }
                        if let Some(row) = own_row {
                            add(row, frame);
                        }
                    }
                    Reach::Nearby {
                        pos,
                        range,
                        except,
                        hidden,
                    } => {
                        near_rows(grid, receivers.len(), pos, range, &mut near);
                        for &row in &near {
                            if !rows.contains(&(row as usize)) {
                                continue;
                            }
                            let Some(&Receiver {
                                view,
                                pos: Some(at),
                                sees,
                            }) = receivers.get(row as usize)
                            else {
                                continue;
                            };
                            if Some(view.entity) == except || hidden && !sees {
                                continue;
                            }
                            let d = at - pos;
                            if d.x * d.x + d.y * d.y + d.z * d.z < range * range {
                                add(row, frame);
                            }
                        }
                    }
                    Reach::Row(row) => add(row, frame),
                }
            }
            for (i, batch) in part.iter_mut().enumerate() {
                if batch.is_empty() {
                    continue;
                }
                let frames = std::mem::take(batch);
                if let Some(sink) = sinks.get(offset + i) {
                    sink.send_batch(frames, threshold, BatchMark::UNKNOWN);
                }
            }
        });
    }

    /// [`WorldSurvival::deliver`] on the tick thread, effect by effect.
    fn deliver_serial(
        &self,
        effects: &[Effect],
        entities: &mut Entities,
        global: &Global,
        out: &mut Outgoing,
    ) {
        let mut receivers = Vec::new();
        for effect in effects {
            match effect {
                Effect::Tracking { packet, .. } | Effect::TrackingAt { packet, .. } => {
                    let Some((entity, pos, hidden, with_self)) = tracking(entities, effect) else {
                        continue;
                    };
                    let chunk = chunk_of(pos);
                    let range = f64::from(self.player_range);
                    near_rows(&self.grid, self.receivers.len(), pos, range, &mut receivers);
                    out.packet(packet);
                    for &row in &receivers {
                        let Some(&Receiver {
                            view,
                            pos: Some(at),
                            sees,
                        }) = self.receivers.get(row as usize)
                        else {
                            continue;
                        };
                        if view.entity == entity || hidden && !sees {
                            continue;
                        }
                        let d = at - pos;
                        if view.sees_chunk(chunk) && d.x * d.x + d.z * d.z <= range * range {
                            out.send_row(entities, row, packet);
                        }
                    }
                    if with_self {
                        out.send(entities, entity, packet);
                    }
                }
                Effect::Nearby {
                    pos,
                    range,
                    except,
                    packet,
                } => {
                    near_rows(
                        &self.grid,
                        self.receivers.len(),
                        *pos,
                        *range,
                        &mut receivers,
                    );
                    out.packet(packet);
                    let hidden = hidden_player(entities, *except);
                    for &row in &receivers {
                        let Some(&Receiver {
                            view,
                            pos: Some(at),
                            sees,
                        }) = self.receivers.get(row as usize)
                        else {
                            continue;
                        };
                        if Some(view.entity) == *except || hidden && !sees {
                            continue;
                        }
                        let d = at - *pos;
                        if d.x * d.x + d.y * d.y + d.z * d.z < range * range {
                            out.send_row(entities, row, packet);
                        }
                    }
                }
                Effect::Broadcast(message) => {
                    out.flush(entities);
                    global
                        .players
                        .broadcast_system(message.clone(), false, None);
                }
                Effect::Died {
                    victim,
                    killer,
                    killer_kind,
                    message,
                } => {
                    out.flush(entities);
                    // `ServerPlayer.die`: `tellNeutralMobsThatIDied` with `forgive_dead_players`.
                    if entities.player(*victim).is_some()
                        && global.level.rules().bool(Rule::FORGIVE_DEAD_PLAYERS)
                    {
                        soulshale_game::mob::common::tell_neutral_mobs_player_died(
                            entities, *victim,
                        );
                    }
                    crate::scoreboard::died(
                        global,
                        entities,
                        *victim,
                        *killer,
                        *killer_kind,
                        message.as_ref(),
                    );
                }
                Effect::To { player, packet } => {
                    if entities.player(*player).is_none() {
                        send_departed(entities, global, *player, packet);
                        continue;
                    }
                    out.packet(packet);
                    out.send(entities, *player, packet);
                }
                Effect::DropItem { .. }
                | Effect::Experience { .. }
                | Effect::SpawnMob { .. }
                | Effect::GameEvent { .. }
                | Effect::PearlsVanish(_)
                | Effect::RespawnShoulder { .. }
                | Effect::DyingPose(_)
                | Effect::DeathStats(_)
                | Effect::DyingVelocity { .. } => {}
            }
        }
    }
}

/// The rows of the receivers near `pos`: all of them when there are few, else those of the
/// chunks in range.
fn near_rows(
    grid: &FxHashMap<ChunkPos, Vec<u32>>,
    receivers: usize,
    pos: Vec3,
    range: f64,
    out: &mut Vec<u32>,
) {
    out.clear();
    let r = (range / 16.0).ceil() as i32 + 1;
    let side = usize::try_from(2 * r + 1).unwrap_or(usize::MAX);
    if receivers <= side.saturating_mul(side) {
        out.extend((0u32..).take(receivers));
        return;
    }
    let c = chunk_of(pos);
    for x in c.x - r..=c.x + r {
        for z in c.z - r..=c.z + r {
            if let Some(list) = grid.get(&ChunkPos::new(x, z)) {
                out.extend_from_slice(list);
            }
        }
    }
}

/// The source of a tracking effect: the entity, where it is, whether it is a hidden player and
/// whether it gets the packet itself; `None` for an entity gone before the delivery.
fn tracking(entities: &Entities, effect: &Effect) -> Option<(EntityId, Vec3, bool, bool)> {
    match effect {
        Effect::Tracking {
            entity, with_self, ..
        } => entities.store.get(*entity).map(|source| {
            let hidden = hidden_player(entities, Some(*entity));
            (*entity, source.pos(), hidden, *with_self)
        }),
        Effect::TrackingAt { entity, pos, .. } => Some((*entity, *pos, false, false)),
        _ => None,
    }
}

/// Whether `entity` is a vanished player: what it causes reaches only the players that see
/// vanished players.
fn hidden_player(entities: &Entities, entity: Option<EntityId>) -> bool {
    entity
        .and_then(|e| entities.player(e))
        .is_some_and(soulshale_game::player::PlayerData::vanished)
}

/// Effects of a command, delivered by looking at all players of the world.
/// `random` is the level random.
pub(super) fn deliver_simple(
    effects: &[Effect],
    entities: &mut Entities,
    level: Option<&soulshale_game::level::Level>,
    network_ids: &soulshale_world::entity::NetworkIds,
    random: &mut LegacyRandom,
    global: &Global,
) {
    for effect in effects {
        match effect {
            Effect::Tracking { packet, .. } | Effect::TrackingAt { packet, .. } => {
                let Some((entity, pos, hidden, with_self)) = tracking(entities, effect) else {
                    continue;
                };
                let chunk = chunk_of(pos);
                for (id, p) in entities.all_players() {
                    if id != entity && hidden && !p.connection.chunks.vanish.sees {
                        continue;
                    }
                    let sees = soulshale_world::tracking::Viewer {
                        entity: id,
                        view_center: p.chunk_view.center,
                        view_distance: p.chunk_view.view_distance,
                        sent_radius: 0,
                    }
                    .sees_chunk(chunk);
                    if (id == entity && with_self) || (id != entity && sees) {
                        p.connection.sink.send_shared(packet);
                    }
                }
            }
            Effect::Nearby {
                pos,
                range,
                except,
                packet,
            } => {
                let hidden = hidden_player(entities, *except);
                for (id, p) in entities.all_players() {
                    if Some(id) == *except || hidden && !p.connection.chunks.vanish.sees {
                        continue;
                    }
                    if let Some(e) = entities.store.get(id) {
                        let d = e.pos() - *pos;
                        if d.x * d.x + d.y * d.y + d.z * d.z < range * range {
                            p.connection.sink.send_shared(packet);
                        }
                    }
                }
            }
            Effect::Broadcast(message) => {
                global
                    .players
                    .broadcast_system(message.clone(), false, None);
            }
            Effect::Died {
                victim,
                killer,
                killer_kind,
                message,
            } => {
                // `ServerPlayer.die`: `tellNeutralMobsThatIDied` with `forgive_dead_players`.
                if entities.player(*victim).is_some()
                    && global.level.rules().bool(Rule::FORGIVE_DEAD_PLAYERS)
                {
                    soulshale_game::mob::common::tell_neutral_mobs_player_died(entities, *victim);
                }
                crate::scoreboard::died(
                    global,
                    entities,
                    *victim,
                    *killer,
                    *killer_kind,
                    message.as_ref(),
                );
            }
            Effect::To { player, packet } => {
                if let Some(p) = entities.player(*player) {
                    p.connection.sink.send_shared(packet);
                } else {
                    send_departed(entities, global, *player, packet);
                }
            }
            Effect::DropItem { .. }
            | Effect::Experience { .. }
            | Effect::SpawnMob { .. }
            | Effect::GameEvent { .. }
            | Effect::PearlsVanish(_)
            | Effect::RespawnShoulder { .. }
            | Effect::DyingPose(_)
            | Effect::DeathStats(_)
            | Effect::DyingVelocity { .. } => {}
        }
    }
    spawn_drops(effects, entities, level, network_ids, random, global);
}
