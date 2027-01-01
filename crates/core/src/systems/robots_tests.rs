//! Tests of the service robots (GAME_RULES § 12.2): placement, collection, incidents and
//! repair.

use crate::Command;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RobotId, RoomId};
use crate::model::{RobotPhase, RobotPlace, RoomState};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::{Milli, Ms};

const GENERATOR: RoomId = RoomId(9);

fn build(sim: &mut Simulation, def: &str, floor: u8, column: u8) -> RoomId {
    sim.drain_events();
    sim.apply(Command::BuildRoom {
        def: id(def),
        floor,
        column,
    })
    .unwrap();
    match sim.drain_events().first() {
        Some(SimEvent::RoomBuilt { room }) => *room,
        other => panic!("{other:?}"),
    }
}

fn give(sim: &mut Simulation) -> RobotId {
    sim.apply(Command::TestGiveRobot {
        def: id("test:bot"),
    })
    .unwrap();
    sim.state().robots().last().unwrap().id()
}

fn place(sim: &mut Simulation, robot: RobotId, floor: Option<u8>) -> Result<(), CommandError> {
    sim.apply(Command::PlaceRobot { robot, floor })
}

fn code(result: Result<(), CommandError>) -> &'static str {
    result.unwrap_err().code()
}

/// A generator (room 9) with resident 3 in it, and a robot.
fn sim() -> (Simulation, RobotId) {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    assert_eq!(build(&mut sim, "test:generator", 0, 4), GENERATOR);
    sim.apply(Command::AssignResident {
        resident: ResidentId(3),
        room: Some(GENERATOR),
    })
    .unwrap();
    let robot = give(&mut sim);
    sim.drain_events();
    (sim, robot)
}

fn robot_state(sim: &Simulation, robot: RobotId) -> (Milli, RobotPlace) {
    let robot = sim.state().robot(robot).unwrap();
    (robot.health(), robot.place())
}

#[test]
fn a_robot_serves_one_floor_alone() {
    let (mut sim, first) = sim();
    let second = give(&mut sim);
    assert_eq!(robot_state(&sim, first), (units(100), RobotPlace::Idle));
    let missing = RobotId(999);
    assert_eq!(code(place(&mut sim, missing, None)), "unknown_robot");
    assert_eq!(code(place(&mut sim, first, Some(24))), "out_of_grid");
    place(&mut sim, first, Some(0)).unwrap();
    assert_eq!(code(place(&mut sim, second, Some(0))), "floor_taken");
    // The same floor again is not taken by itself.
    place(&mut sim, first, Some(0)).unwrap();
    sim.drain_events();
    place(&mut sim, first, None).unwrap();
    let stored = SimEvent::RobotPlaced {
        robot: first,
        floor: None,
    };
    assert_eq!(sim.drain_events(), [stored]);
    place(&mut sim, second, Some(0)).unwrap();
}

#[test]
fn a_robot_above_the_limit_becomes_currency() {
    let (mut sim, _) = sim();
    give(&mut sim);
    let cells = sim.state().stock(&id("test:cells"));
    // max_count 2: the third is converted into robot_fallback_cells.
    sim.apply(Command::TestGiveRobot {
        def: id("test:bot"),
    })
    .unwrap();
    assert_eq!(sim.state().robots().count(), 2);
    assert_eq!(sim.state().stock(&id("test:cells")), cells + units(50));
}

#[test]
fn a_placed_robot_collects_the_leftmost_ready_room_of_its_floor() {
    let (mut sim, robot) = sim();
    let right = build(&mut sim, "test:kitchen", 0, 7);
    place(&mut sim, robot, Some(0)).unwrap();
    for room in [GENERATOR, right] {
        sim.state_mut().rooms.get_mut(&room).unwrap().state = RoomState::Ready;
    }
    sim.drain_events();
    // Collection every 5 s.
    sim.advance(Ms::from_millis(4_900));
    assert_eq!(state_of(&sim, GENERATOR), RoomState::Ready);
    sim.advance(Ms::from_millis(100));
    assert_ne!(state_of(&sim, GENERATOR), RoomState::Ready);
    assert_eq!(state_of(&sim, right), RoomState::Ready);
    // The resident present gains the experience of a collection.
    assert_eq!(sim.state().resident(ResidentId(3)).unwrap().xp(), 10);
    sim.advance(Ms::from_seconds(5));
    assert_ne!(state_of(&sim, right), RoomState::Ready);
}

fn state_of(sim: &Simulation, room: RoomId) -> RoomState {
    sim.state().room(room).unwrap().state()
}

#[test]
fn a_robot_fights_the_incident_of_its_floor_without_any_resident() {
    let (mut sim, robot) = sim();
    let right = build(&mut sim, "test:kitchen", 0, 7);
    place(&mut sim, robot, Some(0)).unwrap();
    sim.apply(Command::TestStartIncident {
        room: right,
        incident: id("test:fire"),
    })
    .unwrap();
    sim.advance(Ms::from_seconds(1));
    // 60 health, 4 per second from the robot, which takes the 2 of the fire.
    let fire = sim.state().incident(right).unwrap();
    assert_eq!(fire.health(), units(56));
    let placed = RobotPlace::Floor { floor: 0 };
    assert_eq!(robot_state(&sim, robot), (units(98), placed));
    sim.advance(Ms::from_seconds(14));
    assert!(!sim.state().has_incident(right));
    // The last blow resolves the fire: the robot takes nothing then.
    assert_eq!(robot_state(&sim, robot).0, units(72));
}

#[test]
fn a_robot_of_another_floor_does_not_fight() {
    let (mut sim, robot) = sim();
    place(&mut sim, robot, Some(1)).unwrap();
    sim.apply(Command::TestStartIncident {
        room: GENERATOR,
        incident: id("test:fire"),
    })
    .unwrap();
    sim.advance(Ms::from_seconds(1));
    assert_eq!(robot_state(&sim, robot).0, units(100));
}

#[test]
fn a_broken_robot_is_repaired_for_its_cost() {
    let (mut sim, robot) = sim();
    let repair = Command::RepairRobot { robot };
    assert_eq!(code(sim.apply(repair.clone())), "not_broken");
    let missing = Command::RepairRobot {
        robot: RobotId(999),
    };
    assert_eq!(code(sim.apply(missing)), "unknown_robot");
    place(&mut sim, robot, Some(0)).unwrap();
    sim.state_mut().robots.get_mut(&robot).unwrap().health = units(2);
    sim.apply(Command::TestStartIncident {
        room: GENERATOR,
        incident: id("test:fire"),
    })
    .unwrap();
    sim.state_mut().assign(ResidentId(3), None);
    sim.drain_events();
    sim.advance(Ms::from_seconds(1));
    assert!(
        sim.drain_events()
            .contains(&SimEvent::RobotBroken { robot })
    );
    assert_eq!(robot_state(&sim, robot), (Milli::ZERO, RobotPlace::Broken));
    assert_eq!(code(place(&mut sim, robot, None)), "robot_broken");
    sim.state_mut().stocks.insert(id("test:cells"), units(29));
    assert_eq!(code(sim.apply(repair.clone())), "not_enough_currency");
    sim.state_mut().stocks.insert(id("test:cells"), units(31));
    sim.apply(repair).unwrap();
    assert_eq!(robot_state(&sim, robot), (units(100), RobotPlace::Idle));
    assert_eq!(sim.state().stock(&id("test:cells")), units(1));
}

fn cells(sim: &Simulation) -> Milli {
    sim.state().stock(&id("test:cells"))
}

fn exploring(sim: &Simulation, robot: RobotId) -> (u32, Milli, RobotPhase) {
    match robot_state(sim, robot).1 {
        RobotPlace::Exploring {
            rounds,
            cells,
            phase,
            ..
        } => (rounds, cells, phase),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_sent_robot_picks_up_currency_each_round_and_is_recalled() {
    let (mut sim, robot) = sim();
    let recall = Command::RecallRobot { robot };
    assert_eq!(code(sim.apply(recall.clone())), "not_exploring");
    place(&mut sim, robot, Some(0)).unwrap();
    sim.apply(Command::SendRobot { robot }).unwrap();
    assert_eq!(code(place(&mut sim, robot, None)), "robot_away");
    let again = sim.apply(Command::SendRobot { robot });
    assert_eq!(code(again), "robot_away");
    // A round a minute, 3 to 8 each.
    sim.advance(Ms::from_seconds(600));
    let (rounds, found, phase) = exploring(&sim, robot);
    assert_eq!((rounds, phase), (10, RobotPhase::Outbound));
    assert!(units(30) <= found && found <= units(80), "{found:?}");
    let before = cells(&sim);
    sim.drain_events();
    sim.apply(recall.clone()).unwrap();
    // 600 s out, half of it back.
    let arrives_at = Ms::from_seconds(900);
    let recalled = SimEvent::RobotRecalled { robot, arrives_at };
    assert_eq!(sim.drain_events(), [recalled]);
    assert_eq!(code(sim.apply(recall)), "already_returning");
    sim.advance(Ms::from_seconds(299));
    assert_eq!(exploring(&sim, robot).0, 10);
    sim.advance(Ms::from_seconds(1));
    assert_eq!(robot_state(&sim, robot).1, RobotPlace::Idle);
    assert_eq!(cells(&sim), before + found);
    let returned = SimEvent::RobotReturned {
        robot,
        cells: found,
    };
    assert!(sim.drain_events().contains(&returned));
}

#[test]
fn a_robot_comes_back_by_itself_after_its_longest_time() {
    let (mut sim, robot) = sim();
    sim.apply(Command::SendRobot { robot }).unwrap();
    // 12 hours of rounds, then 6 hours back.
    sim.catch_up(Ms::from_seconds(12 * 3_600));
    let (rounds, _, phase) = exploring(&sim, robot);
    let arrives_at = Ms::from_seconds(18 * 3_600);
    assert_eq!((rounds, phase), (720, RobotPhase::Returning { arrives_at }));
    sim.catch_up(Ms::from_seconds(6 * 3_600));
    assert_eq!(robot_state(&sim, robot).1, RobotPlace::Idle);
}

#[test]
fn offline_robots_are_deterministic() {
    let play = || {
        let (mut sim, robot) = sim();
        sim.apply(Command::SendRobot { robot }).unwrap();
        sim.catch_up(Ms::from_seconds(20 * 3_600));
        sim.state().hash()
    };
    assert_eq!(play(), play());
}
