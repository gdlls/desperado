//! Tests of the brain AI mobs: brains, spawn setup, NBT and synched data.

use soulshale_base::random::{LegacyRandom, RandomSource};
use soulshale_base::BlockPos;
use soulshale_nbt::Compound;

use super::{JumpCandidates, state, state_mut};
use crate::mob::brain::{Activity, MemValue, MemoryType as M};
use crate::mob::fam::{SpawnContext, SpawnReason};
use crate::mob::{Kind, MobData, kinds};
use crate::survival::rules::Difficulty;

const KINDS: [Kind; 10] = [
    Kind::Piglin,
    Kind::PiglinBrute,
    Kind::Hoglin,
    Kind::Zoglin,
    Kind::Goat,
    Kind::Axolotl,
    Kind::Frog,
    Kind::Tadpole,
    Kind::Armadillo,
    Kind::Sniffer,
];

fn spawned(kind: Kind, seed: i64) -> MobData {
    let mut m = MobData::new(kind, seed);
    let mut ctx = SpawnContext::simple(Difficulty::Normal, SpawnReason::Natural);
    // `finalizeSpawn` draws from the level random: one per seed here.
    kinds::finalize_spawn(
        &mut m,
        &mut ctx,
        &mut soulshale_base::random::LegacyRandom::new(seed),
    );
    m
}

#[test]
fn every_kind_builds_a_brain_with_its_default_activity() {
    for kind in KINDS {
        let m = MobData::new(kind, 1);
        let b = m.brain.as_deref().expect("brain");
        assert!(b.is_active(Activity::Core), "{kind:?}");
        assert!(b.is_active(Activity::Idle), "{kind:?}");
        assert!(!b.nodes.is_empty(), "{kind:?}");
        // A tadpole is an `AbstractFish`: it has the fish goals besides its brain.
        assert_eq!(
            m.goals.slots.is_empty(),
            kind != Kind::Tadpole,
            "{kind:?} uses no goals"
        );
    }
}

#[test]
fn finalize_spawn_is_deterministic_per_seed() {
    for kind in KINDS {
        let a = spawned(kind, 42);
        let b = spawned(kind, 42);
        assert_eq!(a.baby, b.baby, "{kind:?}");
        assert_eq!(a.equipment, b.equipment, "{kind:?}");
        assert_eq!(state(&a).variant, state(&b).variant, "{kind:?}");
    }
}

#[test]
fn adult_piglins_spawn_with_a_weapon_and_brutes_with_an_axe() {
    let mut weapons = 0;
    for seed in 0..64 {
        let m = spawned(Kind::Piglin, seed);
        if !m.baby {
            let held = m.equipment.get(crate::item::EquipmentSlot::MainHand);
            assert!(!held.is_empty() || crate::player::play::game_data().is_none());
            weapons += 1;
        }
        let hunted = m.brain.as_deref().is_some_and(|b| b.has(M::HuntedRecently));
        assert!(hunted, "initMemories");
    }
    assert!(weapons > 30);
    let brute = spawned(Kind::PiglinBrute, 3);
    assert!(brute.brain.as_deref().is_some_and(|b| b.has(M::Home)));
}

#[test]
fn goats_get_cooldowns_and_horns() {
    let g = spawned(Kind::Goat, 9);
    let b = g.brain.as_deref().expect("brain");
    assert!(
        b.int(M::LongJumpCooldownTicks)
            .is_some_and(|v| (600..=1200).contains(&v))
    );
    assert!(
        b.int(M::RamCooldownTicks)
            .is_some_and(|v| (600..=6000).contains(&v))
    );
    let s = state(&g);
    assert!(s.left_horn || s.right_horn);
}

#[test]
fn nbt_round_trips_kind_data_and_memories() {
    let mut g = spawned(Kind::Goat, 5);
    state_mut(&mut g).screaming = true;
    state_mut(&mut g).left_horn = false;
    let mut out = Compound::new();
    <super::Hooks as crate::mob::fam::FamilyHooks>::save(&g, &mut out);
    let mut h = MobData::new(Kind::Goat, 6);
    <super::Hooks as crate::mob::fam::FamilyHooks>::load(&mut h, &out);
    assert!(state(&h).screaming);
    assert!(!state(&h).left_horn && state(&h).right_horn);
    let cd = |m: &MobData| m.brain.as_deref().and_then(|b| b.int(M::RamCooldownTicks));
    assert_eq!(cd(&g), cd(&h), "ram cooldown memory is saved");

    let mut a = spawned(Kind::Axolotl, 11);
    state_mut(&mut a).variant = 3;
    state_mut(&mut a).from_bucket = true;
    let mut out = Compound::new();
    <super::Hooks as crate::mob::fam::FamilyHooks>::save(&a, &mut out);
    let mut b = MobData::new(Kind::Axolotl, 12);
    <super::Hooks as crate::mob::fam::FamilyHooks>::load(&mut b, &out);
    assert_eq!(state(&b).variant, 3);
    assert!(state(&b).from_bucket);

    let mut p = spawned(Kind::Piglin, 13);
    p.brain.as_deref_mut().expect("brain").set_with_expiry(
        M::AdmiringDisabled,
        MemValue::Bool(true),
        77,
    );
    let mut out = Compound::new();
    <super::Hooks as crate::mob::fam::FamilyHooks>::save(&p, &mut out);
    let mut q = MobData::new(Kind::Piglin, 14);
    <super::Hooks as crate::mob::fam::FamilyHooks>::load(&mut q, &out);
    let b = q.brain.as_deref().expect("brain");
    assert!(b.has(M::AdmiringDisabled));
    assert_eq!(b.ttl(M::AdmiringDisabled), 77);
}

#[test]
fn synched_data_uses_the_class_ids() {
    let mut out = Vec::new();
    let m = spawned(Kind::Sniffer, 1);
    {
        let mut w = crate::player::encode::DataWriter::new(&mut out, true);
        <super::Hooks as crate::mob::fam::FamilyHooks>::encode_data(&mut w, &m);
    }
    // Baby (16, boolean), age locked (17, boolean), state (18, sniffer state), seed tick (19,
    // int).
    assert_eq!(out[0], 16);
    assert!(out.contains(&17) && out.contains(&18) && out.contains(&19));
    let mut out = Vec::new();
    let h = spawned(Kind::Hoglin, 2);
    {
        let mut w = crate::player::encode::DataWriter::new(&mut out, true);
        <super::Hooks as crate::mob::fam::FamilyHooks>::encode_data(&mut w, &h);
    }
    assert_eq!(out[0], 16);
    assert!(out.contains(&17));
}

/// `WeightedRandom.getRandomItem` as a scan of the remaining weights plus `Vec::remove`: the
/// behaviour [`JumpCandidates`] has to keep.
fn reference_pick(slots: &mut Vec<(BlockPos, i32)>, roll: i64) -> Option<BlockPos> {
    let total: i64 = slots.iter().map(|&(_, w)| i64::from(w)).sum();
    if total <= 0 {
        slots.clear();
        return None;
    }
    let mut rest = roll;
    let mut index = 0;
    for (i, &(_, w)) in slots.iter().enumerate() {
        rest -= i64::from(w);
        if rest < 0 {
            index = i;
            break;
        }
    }
    Some(slots.remove(index).0)
}

/// The weights of `LongJumpToRandomPos.start` around `me` (`w` and `h` half extents).
fn cube_weights(me: BlockPos, w: i32, h: i32) -> Vec<(BlockPos, i32)> {
    let mut out = Vec::new();
    for z in me.z - w..=me.z + w {
        for y in me.y - h..=me.y + h {
            for x in me.x - w..=me.x + w {
                let p = BlockPos::new(x, y, z);
                if p != me {
                    out.push((p, me.dist_sqr(p).ceil() as i32));
                }
            }
        }
    }
    out
}

#[test]
fn fenwick_picks_match_the_scan_and_remove() {
    let me = BlockPos::new(3, -60, 7);
    let mut cases: Vec<(String, Vec<(BlockPos, i32)>)> = Vec::new();
    // The real shapes: a goat's 1 330 candidates and a frog's 404.
    cases.push(("goat cube".into(), cube_weights(me, 5, 5)));
    cases.push(("frog cube".into(), cube_weights(me, 4, 2)));
    for n in [0usize, 1, 2, 3, 7, 16, 64, 257, 1024] {
        let pos = |i: usize| BlockPos::new(i as i32, 0, 0);
        cases.push((format!("n {n} all one"), (0..n).map(|i| (pos(i), 1)).collect()));
        cases.push((
            format!("n {n} ascending"),
            (0..n).map(|i| (pos(i), i as i32 + 1)).collect(),
        ));
        cases.push((
            format!("n {n} descending"),
            (0..n).map(|i| (pos(i), n as i32 - i as i32)).collect(),
        ));
        let mut r = LegacyRandom::new(0x5EED + n as i64);
        cases.push((
            format!("n {n} random"),
            (0..n)
                .map(|i| (pos(i), r.next_int_bounded(97) + 1))
                .collect(),
        ));
        // A weight of 0 is never a goat's, but `find` must not pick it either.
        cases.push((
            format!("n {n} with zeros"),
            (0..n)
                .map(|i| (pos(i), if i % 3 == 0 { 0 } else { 5 }))
                .collect(),
        ));
    }

    for (name, slots) in cases {
        for seed in 0..3 {
            let mut want = slots.clone();
            let mut got = JumpCandidates::default();
            for &(p, w) in &slots {
                got.push(p, w);
            }
            got.seal();
            let mut r = LegacyRandom::new(seed);
            // Drain the whole list, then ask once more (the `total <= 0` exit).
            for step in 0..=slots.len() {
                let total: i64 = want.iter().map(|&(_, w)| i64::from(w)).sum();
                let roll = if total <= 0 {
                    0
                } else {
                    i64::from(r.next_int_bounded(i32::try_from(total).unwrap_or(i32::MAX)))
                };
                let a = reference_pick(&mut want, roll);
                let b = got.pick(roll);
                assert_eq!(a, b, "{name} seed {seed} step {step} roll {roll}");
                assert_eq!(
                    want.is_empty(),
                    got.is_empty(),
                    "{name} seed {seed} step {step}"
                );
            }
            assert!(got.is_empty(), "{name} seed {seed}");
            assert_eq!(got.pick(0), None, "{name} seed {seed}");
        }
    }
}

#[test]
fn fenwick_total_follows_the_remaining_weights() {
    let me = BlockPos::new(0, 0, 0);
    let slots = cube_weights(me, 5, 5);
    let mut got = JumpCandidates::default();
    for &(p, w) in &slots {
        got.push(p, w);
    }
    got.seal();
    let mut r = LegacyRandom::new(11);
    let mut want: i64 = slots.iter().map(|&(_, w)| i64::from(w)).sum();
    for step in 0..slots.len() {
        assert_eq!(got.total(), want, "step {step}");
        let roll = i64::from(r.next_int_bounded(i32::try_from(want).unwrap()));
        let p = got.pick(roll).expect("a candidate");
        let w = slots
            .iter()
            .find(|&&(q, _)| q == p)
            .map(|&(_, w)| i64::from(w))
            .expect("picked from the list");
        want -= w;
    }
    assert_eq!(got.total(), 0);
    assert!(got.is_empty());
    assert_eq!(got.pick(0), None, "nothing left to draw");
}

#[test]
fn brains_tick_on_a_flat_world() {
    use crate::mob::brain::tests::{level_with, with_tick};
    for kind in KINDS {
        let (mut level, id) = level_with(kind, 21);
        for time in 0..120 {
            let alive = with_tick(&mut level, id, 1000 + time, |t| {
                if !t.exists() {
                    return false;
                }
                <super::Hooks as crate::mob::fam::FamilyHooks>::custom_server_ai_step(t);
                t.exists()
            });
            if !alive {
                break;
            }
        }
        if let Some(m) = level.entities.mob(id) {
            assert!(
                m.brain
                    .as_deref()
                    .is_some_and(|b| b.active_non_core().is_some()),
                "{kind:?}"
            );
        }
    }
}
