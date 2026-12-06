//! Entity seeds, UUIDs and the parity seed streams.

use soulshale_base::Vec3;
use soulshale_base::random::{LegacyRandom, RandomSource};

thread_local! {
    /// The seeds of new entities: Vanilla gives every entity a fresh random
    /// (`RandomSource.create()`), so creating one draws nothing from the level's or another
    /// entity's random. The parity scenarios replace it with a stream (see
    /// [`set_entity_seed_stream`]).
    static ENTITY_SEEDS: std::cell::RefCell<(Option<LegacyRandom>, LegacyRandom)> =
        std::cell::RefCell::new((None, LegacyRandom::new(crate::survival::sound_seed())));
}

/// The seed of a newly created entity's own random (the `Entity` constructor's
/// `RandomSource.create()`).
pub fn new_entity_seed() -> i64 {
    ENTITY_SEEDS.with_borrow_mut(|(stream, unique)| match stream {
        Some(s) => s.next_long(),
        None => unique.next_long(),
    })
}

/// A seed for what Vanilla draws from a new entity's random before the entity gets its seed
/// (`defineSynchedData` in the `Entity` constructor): unique, never from the seed stream.
pub fn new_unique_seed() -> i64 {
    ENTITY_SEEDS.with_borrow_mut(|(_, unique)| unique.next_long())
}

/// From now on (on this thread) new entities take their seeds from a legacy random seeded
/// with `seed` in creation order (`None`: unique seeds again). For tick exact comparisons with
/// Vanilla, whose recorder does the same.
pub fn set_entity_seed_stream(seed: Option<i64>) {
    ENTITY_SEEDS.with_borrow_mut(|(stream, _)| *stream = seed.map(LegacyRandom::new));
}

thread_local! {
    /// The seed of every shuffled behaviour list's own random in parity scenarios (see
    /// [`set_parity_shuffle_seed`]).
    static SHUFFLE_SEED: std::cell::Cell<Option<i64>> = const { std::cell::Cell::new(None) };
}

/// The seed of a new shuffled behaviour list's own random (`ShufflingList.random`, a
/// `RandomSource.create()` of its own): unique, or the parity seed (on this thread).
pub fn new_shuffle_seed() -> i64 {
    SHUFFLE_SEED
        .get()
        .unwrap_or_else(|| ENTITY_SEEDS.with_borrow_mut(|(_, unique)| unique.next_long()))
}

/// From now on (on this thread) every new shuffled behaviour list seeds its random with
/// `seed` (`None`: unique seeds). For tick exact comparisons with Vanilla, whose recorder
/// does the same.
pub fn set_parity_shuffle_seed(seed: Option<i64>) {
    SHUFFLE_SEED.set(seed);
}

/// The parity seed of [`set_parity_shuffle_seed`] (on this thread), if set: the wandering
/// trader spawner's random takes it too, like in Vanilla's recorder.
pub fn parity_shuffle_seed() -> Option<i64> {
    SHUFFLE_SEED.get()
}

/// The UUID of a new entity (`Mth.createInsecureUUID` of its own fresh random): draws from no
/// game random.
pub fn new_uuid() -> u128 {
    crate::block::tnt::insecure_uuid()
}

/// The UUID, yaw, motion and random state ([`crate::item_entity::ItemData::random`]) of a new
/// item entity (`new ItemEntity(level, x, y, z, stack)`): the constructor draws `bobOffs`, the
/// yaw and the motion from the item's own random, which takes its seed from the entity seed
/// stream. Throws replace the motion afterwards.
pub fn new_item_entity() -> (u128, f32, Vec3, i64) {
    let mut own = LegacyRandom::new(new_entity_seed());
    // `bobOffs`, then the yaw.
    let _bob = own.next_float();
    let y_rot = own.next_float() * 360.0;
    let x = own.next_double() * 0.2 - 0.1;
    let z = own.next_double() * 0.2 - 0.1;
    (new_uuid(), y_rot, Vec3::new(x, 0.2, z), own.state())
}

/// The UUID, yaw and random state of a new item entity made with its motion
/// (`new ItemEntity(level, x, y, z, stack, dx, dy, dz)`): the constructor draws only `bobOffs`
/// and the yaw from the item's own random.
pub fn new_item_entity_with_motion() -> (u128, f32, i64) {
    let mut own = LegacyRandom::new(new_entity_seed());
    let _bob = own.next_float();
    let y_rot = own.next_float() * 360.0;
    (new_uuid(), y_rot, own.state())
}

/// The UUID of a new entity that keeps no random of its own here (items): it still takes its
/// seed from the entity seed stream, so the entities created after it get Vanilla's seeds.
pub fn new_entity_uuid() -> u128 {
    new_entity_seed();
    new_uuid()
}

/// A random UUID (`Mth.createInsecureUUID`).
pub fn random_uuid(random: &mut impl RandomSource) -> u128 {
    let most = random.next_long() as u64 & !0xF000 | 0x4000;
    let least = random.next_long() as u64 & 0x3FFF_FFFF_FFFF_FFFF | 0x8000_0000_0000_0000;
    (u128::from(most) << 64) | u128::from(least)
}

/// The seed streams of one tiled zone's job ([`zone_seeds`], [`swap_zone_seeds`]): a job runs
/// on any thread of the pool, so it takes streams of its own, drawn in zone order.
#[derive(Debug)]
pub struct ZoneSeeds {
    entity: (Option<LegacyRandom>, LegacyRandom),
    shuffle: Option<i64>,
    orb: LegacyRandom,
}

/// Seed streams for `count` zones, drawn from this thread's in zone order (from the parity
/// stream if one is set, so that a round gives the same entities on any number of threads).
pub fn zone_seeds(count: usize) -> Vec<ZoneSeeds> {
    let shuffle = SHUFFLE_SEED.get();
    (0..count)
        .map(|_| {
            let (stream, seed) = ENTITY_SEEDS.with_borrow_mut(|(stream, unique)| match stream {
                Some(s) => (true, s.next_long()),
                None => (false, unique.next_long()),
            });
            ZoneSeeds {
                entity: (
                    stream.then(|| LegacyRandom::new(seed)),
                    LegacyRandom::new(seed ^ 0x5DEE_CE66),
                ),
                shuffle,
                orb: LegacyRandom::new(seed ^ 0x2545_F491),
            }
        })
        .collect()
}

/// Puts `seeds` in place of this thread's streams and returns those (swap them back after
/// the zone's job).
pub fn swap_zone_seeds(seeds: ZoneSeeds) -> ZoneSeeds {
    let entity = ENTITY_SEEDS.replace(seeds.entity);
    let shuffle = SHUFFLE_SEED.replace(seeds.shuffle);
    let orb = crate::experience_orb::swap_entity_random(seeds.orb);
    ZoneSeeds {
        entity,
        shuffle,
        orb,
    }
}
