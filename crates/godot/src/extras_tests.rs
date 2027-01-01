//! Tests of the JSON of phase 5, on the `test_minimal` fixture.

use openshelter_core::model::CalendarDate;
use openshelter_core::test_support::{fixture_sim, id};
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation};
use serde_json::{Value, json};

use crate::definitions::definitions_to_json;
use crate::queries::run;
use crate::snapshot::{header, room_detail};
use crate::tracker::Tracker;

fn query(sim: &Simulation, name: &str, args: &Value) -> Value {
    run(name, args, sim.registry(), Some(sim.state())).unwrap()
}

fn with_robot() -> (Simulation, u32) {
    let mut sim = fixture_sim("test_minimal");
    sim.apply(Command::TestGiveRobot {
        def: id("test:bot"),
    })
    .unwrap();
    let robot = sim.state().robots().last().unwrap().id().0;
    (sim, robot)
}

#[test]
fn header_holds_the_values_of_phase_five() {
    let mut sim = fixture_sim("test_minimal");
    sim.apply(Command::TestGiveCrate {
        supply: id("test:box"),
    })
    .unwrap();
    sim.apply(Command::SetCalendarDate {
        date: CalendarDate {
            year: 2027,
            month: 1,
            day: 1,
        },
    })
    .unwrap();
    let header = Value::Object(header(sim.state(), sim.registry()));
    assert_eq!(header["mode"], json!("test:normal"));
    assert!(header["crates"]["test:box"].as_u64().unwrap() >= 1);
    assert_eq!(
        header["calendar"],
        json!({"year": 2027, "month": 1, "day": 1})
    );
    assert_eq!(header["active_seasons"], json!(["test:winter"]));
    assert_eq!(header["visitor"], json!(null));
    assert_eq!(header["objectives"][1]["slot"], json!(1));
    assert_eq!(header["achievements"], json!([]));
}

#[test]
fn a_robot_is_in_the_changes_when_it_moves() {
    let (mut sim, robot) = with_robot();
    let mut tracker = Tracker::default();
    let first = tracker.changes(sim.state(), sim.registry());
    assert_eq!(first["robots"][0]["place"], json!("idle"));
    assert_eq!(first["robots"][0]["health"], json!(100.0));
    let next = tracker.changes(sim.state(), sim.registry());
    assert_eq!(next["robots"], json!([]));
    let command = Command::PlaceRobot {
        robot: openshelter_core::ids::RobotId(robot),
        floor: Some(0),
    };
    sim.apply(command).unwrap();
    let moved = tracker.changes(sim.state(), sim.registry());
    assert_eq!(moved["robots"][0]["place"], json!("floor"));
    assert_eq!(moved["robots"][0]["floor"], json!(0));
}

#[test]
fn robot_objective_and_achievement_queries_answer() {
    let (sim, robot) = with_robot();
    let status = query(&sim, "robot_status", &json!({"robot": robot}));
    assert_eq!(status["repair_cost"], json!(30.0));
    assert_eq!(status["repair"], json!("not_broken"));
    assert_eq!(status["send"], json!(null));
    assert_eq!(
        query(&sim, "robot_status", &json!({"robot": 999})),
        json!(null)
    );
    assert_eq!(query(&sim, "objectives", &json!({}))[0]["slot"], json!(0));
    assert_eq!(query(&sim, "objective_reroll_delay", &json!({})), json!(0));
    assert_eq!(
        query(&sim, "achievements", &json!({}))[0]["id"],
        json!("test:builder")
    );
    let forecast = query(&sim, "notification_forecast", &json!({}));
    assert!(forecast.is_array());
}

#[test]
fn only_a_hair_salon_gives_prices() {
    let sim = fixture_sim("test_minimal");
    let room = openshelter_core::ids::RoomId(1);
    let detail = room_detail(sim.state(), sim.registry(), room).unwrap();
    assert_eq!(detail["salon"], serde_json::Value::Null);
}

#[test]
fn entrance_detail_gives_the_door() {
    let mut sim = fixture_sim("test_minimal");
    sim.advance(Ms::from_millis(100));
    let room = openshelter_core::ids::RoomId(1);
    let detail = room_detail(sim.state(), sim.registry(), room).unwrap();
    assert_eq!(detail["door"], json!({"health": 300.0, "next": 600.0}));
}

#[test]
fn definitions_list_the_phase_five_content() {
    let sim = fixture_sim("test_minimal");
    let definitions = definitions_to_json(sim.registry());
    assert_eq!(definitions["default_mode"], json!("test:normal"));
    assert_eq!(definitions["modes"].as_array().unwrap().len(), 2);
    assert_eq!(definitions["robots"][0]["id"], json!("test:bot"));
    assert_eq!(definitions["seasons"][0]["id"], json!("test:winter"));
    assert_eq!(definitions["crates"].as_array().unwrap().len(), 2);
    assert_eq!(definitions["objectives"].as_array().unwrap().len(), 3);
}

#[test]
fn the_objectives_are_sent_only_when_they_change() {
    let mut sim = fixture_sim("test_minimal");
    // The slots of the rules appear at the first step.
    sim.advance(Ms::from_millis(100));
    let mut tracker = Tracker::default();
    let first = tracker.changes(sim.state(), sim.registry());
    assert!(first["objectives"].is_array());
    sim.advance(Ms::from_millis(100));
    let next = tracker.changes(sim.state(), sim.registry());
    assert!(next.get("objectives").is_none(), "unchanged: {next}");
}
