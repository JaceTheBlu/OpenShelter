//! Tests of the queries of the phase 5 screens.

use super::*;
use crate::ids::RobotId;
use crate::test_support::{fixture_sim, id, units};
use crate::{Command, NewGameOptions, Simulation};

fn statuses(sim: &Simulation) -> Vec<ObjectiveStatus> {
    objective_statuses(sim.state(), sim.registry())
}

#[test]
fn slots_are_listed_empty_before_the_first_step_then_with_their_progress() {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    let first = statuses(&sim);
    assert_eq!(first.len(), 2);
    assert!(first.iter().all(|s| s.objective.is_none() && !s.complete));
    sim.state_mut().max_population_reached = 100;
    sim.advance(Ms::from_millis(100));
    let drawn = statuses(&sim);
    assert!(
        drawn
            .iter()
            .all(|s| s.objective.is_some() && s.progress == 0)
    );
}

#[test]
fn progress_is_capped_at_the_target_and_marks_the_slot_complete() {
    let mut sim = fixture_sim("test_minimal");
    sim.state_mut().objectives = vec![crate::model::ObjectiveSlot {
        objective: Some(id("test:build")),
        target: 1,
        start: 0,
        completed: false,
    }];
    for column in [4, 7] {
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column,
        })
        .unwrap();
    }
    let slot = &statuses(&sim)[0];
    assert_eq!((slot.progress, slot.target, slot.complete), (1, 1, true));
}

#[test]
fn the_reroll_delay_counts_down_from_the_cooldown() {
    let mut sim = fixture_sim("test_minimal");
    assert_eq!(reroll_delay(sim.state(), sim.registry()), Ms::ZERO);
    sim.apply(Command::RerollObjective { slot: 0 }).unwrap();
    sim.advance(Ms::from_seconds(600));
    assert_eq!(
        reroll_delay(sim.state(), sim.registry()),
        Ms::from_seconds(3_000)
    );
}

#[test]
fn achievements_show_their_counter_and_whether_they_are_obtained() {
    let mut sim = fixture_sim("test_minimal");
    let status = &achievement_statuses(sim.state(), sim.registry())[0];
    assert_eq!(status.id, id("test:builder"));
    assert_eq!(
        (status.progress, status.target, status.obtained),
        (0, 30, false)
    );
    sim.state_mut().achievements.insert(id("test:builder"));
    let status = &achievement_statuses(sim.state(), sim.registry())[0];
    assert_eq!((status.progress, status.obtained), (30, true));
}

#[test]
fn a_robot_status_applies_the_checks_of_the_commands() {
    let mut sim = fixture_sim("test_minimal");
    assert_eq!(robot_status(sim.state(), sim.registry(), RobotId(99)), None);
    sim.apply(Command::TestGiveRobot {
        def: id("test:bot"),
    })
    .unwrap();
    let robot = sim.state().robots().last().unwrap().id();
    let status = robot_status(sim.state(), sim.registry(), robot).unwrap();
    assert_eq!(status.max_health, units(100));
    assert_eq!(status.repair_cost, units(30));
    assert!(status.explores);
    assert_eq!(
        status.floors.len(),
        usize::from(sim.state().grid().floors())
    );
    assert_eq!((status.send, status.returns_in), (None, None));
    assert_eq!(status.recall.map(|e| e.code()), Some("not_exploring"));
    assert_eq!(status.repair.map(|e| e.code()), Some("not_broken"));
    sim.apply(Command::SendRobot { robot }).unwrap();
    let status = robot_status(sim.state(), sim.registry(), robot).unwrap();
    assert_eq!(status.floors, [] as [u8; 0]);
    assert_eq!(status.send.map(|e| e.code()), Some("robot_away"));
    assert_eq!(status.returns_in, Some(Ms::from_seconds(12 * 3_600)));
}

#[test]
fn the_next_health_of_the_door_follows_its_level() {
    let mut sim = fixture_sim("test_minimal");
    assert_eq!(
        door_next_health(sim.state(), sim.registry()),
        Some(units(600))
    );
    sim.apply(Command::UpgradeRoom {
        room: crate::ids::RoomId(1),
    })
    .unwrap();
    assert_eq!(
        door_next_health(sim.state(), sim.registry()),
        Some(units(1_000))
    );
}

#[test]
fn the_mode_of_a_game_is_the_chosen_one_or_the_default() {
    let sim = fixture_sim("test_minimal");
    assert_eq!(
        current_mode(sim.state(), sim.registry()),
        Some(&id("test:normal"))
    );
    let options = NewGameOptions {
        mode: Some(id("test:hard")),
        name: None,
    };
    let registry = crate::test_support::fixture_registry("test_minimal");
    let sim = Simulation::new_game(registry, 1, options).unwrap();
    assert_eq!(
        current_mode(sim.state(), sim.registry()),
        Some(&id("test:hard"))
    );
}

#[test]
fn a_reward_is_multiplied_by_the_mode() {
    let sim = fixture_sim("test_minimal");
    let reward = reward_resources(sim.state(), sim.registry(), &id("test:gather"));
    assert_eq!(reward.get(&id("test:cells")), Some(&units(40)));
    assert_eq!(
        reward_resources(sim.state(), sim.registry(), &id("test:none")).len(),
        0
    );
}
