//! Vanish (`/soulshale vanish`, #680): the world around a vanished player ignores it like a
//! spectator, while the player keeps its game mode.

use soulshale_base::{BlockPos, Vec3};
use soulshale_config::GameMode;
use soulshale_world::entity::EntityId;

use crate::block::spawner_tests::add_player;
use crate::level::Level;
use crate::level::tests::flat_level;
use crate::mob::WorldAction;

fn vanish(level: &mut Level, id: EntityId) {
    let p = level.entities.player_mut(id).expect("player");
    p.connection.chunks.vanish.vanished = true;
}

fn at(x: f64) -> Vec3 {
    Vec3::new(x, 4.0, 0.5)
}

#[test]
fn vanished_player_is_unseen_in_its_own_game_mode() {
    let mut level = flat_level();
    let id = add_player(&mut level, at(0.5), GameMode::Survival);
    assert!(
        !level
            .entities
            .player(id)
            .expect("player")
            .unseen_or_creative()
    );
    vanish(&mut level, id);
    let p = level.entities.player(id).expect("player");
    assert!(p.unseen() && p.unseen_or_creative());
    assert_eq!(p.game_mode, GameMode::Survival);
}

#[test]
fn vanished_player_triggers_no_blocks_and_takes_no_hits() {
    let mut level = flat_level();
    let id = add_player(&mut level, at(0.5), GameMode::Survival);
    let plate = BlockPos::new(0, 4, 0);
    let check = |level: &Level| {
        (
            crate::block::plate::ignores_block_triggers(level, id),
            crate::block::contact::physical_cancelled(level, plate, id),
            crate::mob::projectile::can_be_hit_by_projectile(&level.entities, id),
        )
    };
    assert_eq!(check(&level), (false, false, true));
    vanish(&mut level, id);
    assert_eq!(check(&level), (true, true, false));
}

#[test]
fn vanished_player_is_neither_counted_nor_needed_for_sleep() {
    let mut level = flat_level();
    let sleeper = add_player(&mut level, at(0.5), GameMode::Survival);
    let other = add_player(&mut level, at(3.5), GameMode::Survival);
    level
        .entities
        .player_mut(sleeper)
        .expect("player")
        .survival
        .sleeping_pos = Some(BlockPos::new(0, 4, 0));
    crate::survival::sleep::update_sleeping_player_list(&mut level);
    assert!(!level.sleep_status.enough_sleeping(100));
    vanish(&mut level, other);
    crate::survival::sleep::update_sleeping_player_list(&mut level);
    assert!(level.sleep_status.enough_sleeping(100));
    // A vanished sleeper does not count either.
    vanish(&mut level, sleeper);
    crate::survival::sleep::update_sleeping_player_list(&mut level);
    assert_eq!(level.sleep_status.amount_sleeping(), 0);
}

#[test]
fn vanished_players_steps_leave_no_trace() {
    let mut level = flat_level();
    let id = add_player(&mut level, at(0.5), GameMode::Survival);
    let below = BlockPos::new(0, 3, 0);
    let moves = |level: &mut Level| {
        let p = level.entities.player_mut(id).expect("player");
        p.survival
            .world_actions
            .push(WorldAction::StepOn(below, id));
        p.survival
            .world_actions
            .push(WorldAction::TrampleFarmland(below, id));
        p.survival
            .world_actions
            .push(WorldAction::DestroyBlock(below, false));
        p.take_world_actions().collect::<Vec<_>>()
    };
    assert_eq!(moves(&mut level).len(), 3);
    vanish(&mut level, id);
    assert_eq!(
        moves(&mut level),
        vec![WorldAction::DestroyBlock(below, false)]
    );
}
