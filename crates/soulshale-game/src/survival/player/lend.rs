//! The world lent to the players' ticks: while plugins listen to a player's damage events, its
//! entity store and data are out during its tick and go back in while such an event fires.

use soulshale_world::entity::{EntityId, EntityMut};

use super::Env;
use crate::player::PlayerData;

/// What holds a player's place while its tick has its entity store and data out
/// ([`PlayerLend`]); kept from tick to tick.
#[derive(Debug)]
pub struct LendSpares {
    player: Box<PlayerData>,
    store: Box<soulshale_world::entity::EntityStore>,
}

impl LendSpares {
    /// Empty places.
    pub fn new() -> LendSpares {
        LendSpares {
            player: Box::new(PlayerData::placeholder()),
            store: Box::default(),
        }
    }
}

impl Default for LendSpares {
    fn default() -> Self {
        Self::new()
    }
}

/// A world whose players tick one at a time with their entity and data borrowed
/// ([`with_player`]). While a plugin listens to the damage, resurrect, death, drops, regain
/// health, exhaustion or level change events,
/// the ticking player's entity store and data are out of the entities during its tick and go
/// back in while such an event fires, so the plugins see the whole world (the victim's
/// vehicle, passengers and position, the killer). Without such a plugin nothing moves.
#[derive(Debug)]
pub struct PlayerLend<'a> {
    level: &'a crate::level::Level,
    entities: &'a mut crate::entities::Entities,
    /// The places of the store and data that are out; `None` when nothing is lent.
    spares: &'a mut Option<LendSpares>,
    /// The place of the player whose store and data are out.
    out: Option<crate::entities::PlayerSlot>,
}

impl<'a> PlayerLend<'a> {
    /// The world of `level` with its entities lent out to `entities`. `spares` are kept
    /// from tick to tick while `hooks` listen to the player's damage events (made here when
    /// missing), else dropped.
    pub fn new(
        level: &'a crate::level::Level,
        entities: &'a mut crate::entities::Entities,
        hooks: &dyn crate::hooks::GameHooks,
        spares: &'a mut Option<LendSpares>,
    ) -> Self {
        use soulshale_abi::event;
        use soulshale_abi::v2::events::event as v2;
        let lending = [
            event::ENTITY_DAMAGE,
            event::ENTITY_RESURRECT,
            event::PLAYER_DEATH,
            event::ENTITY_DROPS,
            v2::ENTITY_REGAIN_HEALTH,
            v2::ENTITY_EXHAUSTION,
            v2::PLAYER_LEVEL_CHANGE,
        ]
        .into_iter()
        .any(|kind| hooks.wants(kind));
        if !lending {
            *spares = None;
        } else if spares.is_none() {
            *spares = Some(LendSpares::new());
        }
        PlayerLend {
            level,
            entities,
            spares,
            out: None,
        }
    }

    /// The entities, between the players' ticks.
    pub fn entities(&mut self) -> &mut crate::entities::Entities {
        self.entities
    }
}

/// Runs `f` on the player `id` of the world lent to `env` ([`Env::lend`]; `None` without one
/// or when the player is gone). While plugins listen, the player's entity store and data are
/// out during `f` ([`PlayerLend`]).
pub fn with_player<R>(
    env: &mut Env<'_>,
    id: EntityId,
    f: impl FnOnce(&mut EntityMut<'_>, &mut PlayerData, &mut Env<'_>) -> R,
) -> Option<R> {
    let lend = env.lend.take()?;
    let row = lend.entities.player_slot(id);
    let spares = match row {
        Some(row) if lend.entities.player_in_mut(row).is_some() => lend.spares.take(),
        _ => None,
    };
    let (Some(row), Some(mut spares)) = (row, spares) else {
        let r = lend
            .entities
            .player_entity_mut(id)
            .map(|(mut entity, data)| f(&mut entity, data, env));
        env.lend = Some(lend);
        return r;
    };
    // The store and the data go out; their spares hold the places.
    std::mem::swap(&mut lend.entities.store, &mut *spares.store);
    if let Some(slot) = lend.entities.player_in_mut(row) {
        std::mem::swap(slot, &mut *spares.player);
    }
    lend.out = Some(row);
    env.lend = Some(lend);
    let r = spares
        .store
        .get_mut(id)
        .map(|mut entity| f(&mut entity, &mut spares.player, env));
    #[allow(clippy::expect_used, reason = "the lend was put back into `env` above")]
    let lend = env.lend.take().expect("the lend is given back");
    lend.out = None;
    if let Some(slot) = lend.entities.player_in_mut(row) {
        std::mem::swap(slot, &mut *spares.player);
    }
    std::mem::swap(&mut lend.entities.store, &mut *spares.store);
    *lend.spares = Some(spares);
    env.lend = Some(lend);
    r
}

/// Runs `f` with the whole world while the ticking player's store and data are back in it
/// ([`with_player`]); `None` for `f` when nothing is lent.
pub(super) fn lend_world<R>(
    env: &mut Env<'_>,
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    f: impl FnOnce(Option<crate::hooks::HookWorld<'_>>) -> R,
) -> R {
    let Some(lend) = env.lend.as_deref_mut() else {
        return f(None);
    };
    let Some(row) = lend.out else {
        return f(None);
    };
    entity.swap_store(&mut lend.entities.store);
    if let Some(slot) = lend.entities.player_in_mut(row) {
        std::mem::swap(slot, player);
    }
    let r = f(Some(crate::hooks::HookWorld::split(
        lend.level,
        lend.entities,
    )));
    if let Some(slot) = lend.entities.player_in_mut(row) {
        std::mem::swap(slot, player);
    }
    entity.swap_store(&mut lend.entities.store);
    r
}

/// Runs `f` with the hooks and what plugins may read during an event of the ticking player:
/// the whole world with the player while it is lent ([`lend_world`]), else
/// [`Env::hook_world`].
pub(super) fn event_world<R>(
    env: &mut Env<'_>,
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    f: impl FnOnce(&dyn crate::hooks::GameHooks, crate::hooks::HookWorld<'_>) -> R,
) -> R {
    let (hooks, world) = (env.hooks, env.hook_world);
    lend_world(env, entity, player, |lent| f(hooks, lent.unwrap_or(world)))
}

/// Bukkit's `EntityRegainHealthEvent` of a ticking player (the world lent with it,
/// [`event_world`]): the amount to heal, `None` when cancelled.
pub fn regain(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
    amount: f32,
    reason: (u32, bool),
) -> Option<f32> {
    if !crate::hook_events::wants_regain(env.hooks) {
        return Some(amount);
    }
    let uuid = entity.as_ref().uuid();
    event_world(env, entity, player, |hooks, world| {
        crate::hook_events::regain(hooks, world, uuid, "minecraft:player", amount, reason)
    })
}

/// `causeFoodExhaustion` of a ticking player with Bukkit's `EntityExhaustionEvent` at once (the
/// world lent with it, [`event_world`]), as Paper fires it.
pub(super) fn exhaust_now(
    entity: &mut EntityMut<'_>,
    player: &mut PlayerData,
    env: &mut Env<'_>,
    amount: f32,
    reason: u32,
) {
    if player.survival.abilities.invulnerable {
        return;
    }
    let amount = if env
        .hooks
        .wants(soulshale_abi::v2::events::event::ENTITY_EXHAUSTION)
    {
        let uuid = entity.as_ref().uuid();
        event_world(env, entity, player, |hooks, world| {
            crate::gameplay_events::exhaustion(hooks, world, uuid, reason, amount)
        })
    } else {
        Some(amount)
    };
    if let Some(amount) = amount {
        player.survival.food.add_exhaustion(amount);
    }
}

/// Bukkit's `PlayerStatisticIncrementEvent` of a ticking player's increases so far, at once.
pub(super) fn fire_stats(entity: &EntityMut<'_>, player: &mut PlayerData, env: &Env<'_>) {
    if env.hooks.wants(soulshale_abi::event::PLAYER_STATISTIC) {
        player.stats.fire_new(env.hooks, entity.as_ref().uuid());
    }
}
