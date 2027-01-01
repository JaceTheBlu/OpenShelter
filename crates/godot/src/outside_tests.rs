//! Tests of the outside on the bridge: snapshot, queries, definitions and report.

use openshelter_core::ids::ResidentId;
use openshelter_core::test_support::{fixture_registry, fixture_sim, id};
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation};
use serde_json::{Value, json};

use crate::definitions::definitions_to_json;
use crate::queries;
use crate::snapshot::report_to_json;
use crate::tracker::Tracker;

fn query(sim: &Simulation, name: &str, args: &Value) -> Value {
    queries::run(name, args, sim.registry(), Some(sim.state())).unwrap()
}

/// A game with a warden office (room 9) and medkits in stock.
fn office() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.apply(Command::BuildRoom {
        def: id("test:office"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim
}

fn explore(sim: &mut Simulation, resident: u32) {
    sim.apply(Command::StartExploration {
        resident: ResidentId(resident),
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
}

#[test]
fn explorer_is_listed_with_its_journal_then_removed() {
    let mut sim = fixture_sim("test_minimal");
    let mut tracker = Tracker::default();
    tracker.changes(sim.state(), sim.registry());
    explore(&mut sim, 3);
    let left = tracker.changes(sim.state(), sim.registry());
    let expedition = &left["expeditions"][0];
    assert_eq!(expedition["resident"], json!(3));
    assert_eq!(expedition["phase"], json!("outbound"));
    assert_eq!(expedition["arrives_ms"], json!(null));
    assert_eq!(expedition["journal_count"], json!(1));
    assert_eq!(
        expedition["loot"],
        json!({"resources": {}, "items": [], "plans": [], "legends": []})
    );
    assert_eq!(left["residents"][0]["away"], json!("exploring"));
    assert_eq!(left["residents"][0]["room"], json!(null));

    let journal = query(&sim, "expedition_journal", &json!({"resident": 3}));
    assert_eq!(journal["dropped"], json!(0));
    let entry = &journal["entries"][0];
    let name = sim.state().resident(ResidentId(3)).unwrap().first_name();
    assert_eq!(entry["resident"], json!(name));
    assert!(entry["key"].as_str().is_some_and(|key| !key.is_empty()));

    // Nothing changes before the first round.
    sim.advance(Ms::from_millis(100));
    let quiet = tracker.changes(sim.state(), sim.registry());
    assert_eq!(quiet["expeditions"], json!([]));

    sim.apply(Command::RecallExplorer {
        resident: ResidentId(3),
    })
    .unwrap();
    let back = tracker.changes(sim.state(), sim.registry());
    assert_eq!(back["expeditions"][0]["phase"], json!("returning"));
    assert_eq!(back["expeditions"][0]["arrives_ms"], json!(150));
    sim.advance(Ms::from_millis(100));
    tracker.changes(sim.state(), sim.registry());
    sim.apply(Command::ClearExpeditionReport {
        resident: ResidentId(3),
    })
    .unwrap();
    let cleared = tracker.changes(sim.state(), sim.registry());
    assert_eq!(cleared["removed_expeditions"], json!([3]));
}

#[test]
fn quest_team_is_followed_from_the_start_to_its_fight() {
    let mut sim = office();
    assert_eq!(query(&sim, "quest_slots", &json!({})), json!(1));
    assert_eq!(
        query(&sim, "available_quests", &json!({})),
        json!(["test:errand", "test:first"])
    );
    assert_eq!(
        query(&sim, "is_quest_available", &json!({"quest": "test:talk"})),
        json!(false)
    );
    assert_eq!(
        query(&sim, "quest_record", &json!({"quest": "test:first"})),
        json!(null)
    );
    let mut tracker = Tracker::default();
    tracker.changes(sim.state(), sim.registry());
    sim.apply(Command::StartQuest {
        quest: id("test:first"),
        team: vec![ResidentId(3)],
        medkits: 0,
    })
    .unwrap();
    let left = tracker.changes(sim.state(), sim.registry());
    let team = left["teams"][0].clone();
    assert_eq!(team["quest"], json!("test:first"));
    assert_eq!(team["members"], json!([3]));
    assert_eq!(team["phase"], json!("outbound"));
    assert_eq!(team["combat"], json!(null));
    assert_eq!(left["residents"][0]["away"], json!("quest"));
    assert_eq!(left["residents"][0]["team"], team["id"]);
    let target = json!({"target": {"team": team["id"]}});
    assert!(query(&sim, "accelerator_cost", &target).as_u64().unwrap() >= 1);

    let arrives = u64::try_from(team["deadline_ms"].as_i64().unwrap()).unwrap();
    sim.advance(Ms::from_millis(arrives));
    let fight = tracker.changes(sim.state(), sim.registry());
    let team = &fight["teams"][0];
    assert_eq!(team["phase"], json!("combat"));
    assert_eq!(team["room"], json!(0));
    assert_eq!(team["combat"]["fighters"][0]["resident"], json!(3));
    assert_eq!(team["combat"]["fighters"][0]["ready_ms"], json!(null));
    assert!(team["combat"]["foes"][0]["health"].as_f64().unwrap() > 0.0);
    let window = json!({"team": team["id"], "resident": 3});
    assert_eq!(query(&sim, "critical_window", &window), json!(null));
}

#[test]
fn departures_and_recall_are_answered_by_the_core() {
    let mut sim = fixture_sim("test_minimal");
    let resident = json!({"resident": 3});
    assert_eq!(
        query(&sim, "departure_check", &resident),
        json!({"explore": null, "quest": null})
    );
    assert_eq!(query(&sim, "recall_duration", &resident), json!(null));
    explore(&mut sim, 3);
    assert_eq!(
        query(&sim, "departure_check", &resident)["explore"],
        json!("resident_away")
    );
    sim.advance(Ms::from_seconds(10));
    assert_eq!(query(&sim, "recall_duration", &resident), json!(5_000));
}

#[test]
fn the_risk_of_a_departure_is_answered_by_the_core() {
    let sim = fixture_sim("test_minimal");
    let args = json!({"resident": 3, "medkits": 0, "antirads": 0});
    let risk = query(&sim, "expedition_risk", &args);
    assert_eq!(risk["level"], json!("high"));
    assert_eq!(
        risk["factors"][0],
        json!({"reason": "low_level", "resident": 3, "value": 1, "needed": 10})
    );
    let args = json!({"quest": "test:first", "team": [3], "medkits": 0});
    let risk = query(&sim, "quest_risk", &args);
    assert_eq!(risk["factors"].as_array().unwrap()[0]["resident"], json!(3));
    let nobody = json!({"quest": "test:first", "team": [], "medkits": 0});
    assert_eq!(query(&sim, "quest_risk", &nobody), json!(null));
}

#[test]
fn definitions_describe_enemies_places_and_quests() {
    let definitions = definitions_to_json(&fixture_registry("test_minimal"));
    assert_eq!(definitions["enemies"].as_array().unwrap().len(), 2);
    assert_eq!(definitions["locations"].as_array().unwrap().len(), 2);
    let quests = definitions["quests"].as_array().unwrap();
    let errand = quests
        .iter()
        .find(|quest| quest["id"] == json!("test:errand"))
        .unwrap();
    assert_eq!(errand["daily"], json!(false));
    assert_eq!(quests[0]["daily"], json!(true));
    assert_eq!(errand["repeat_after_ms"], json!(3_600_000));
    let option = &errand["rooms"][0]["dialogue"]["options"][1];
    assert_eq!(
        option["check"],
        json!({"aptitude": "test:vigor", "difficulty": 8})
    );
    assert_eq!(errand["rewards"]["resources"], json!({"test:cells": 100.0}));
    let office = definitions["rooms"]
        .as_array()
        .unwrap()
        .iter()
        .find(|room| room["id"] == json!("test:office"))
        .unwrap();
    assert_eq!(office["max_count"], json!(1));
    assert!(office["quest_office"]["slots"].is_array());
    assert_eq!(
        definitions["rules"]["accelerator"]["resource"],
        json!("test:accelerator")
    );
}

#[test]
fn offline_report_tells_the_explorers_and_quests() {
    let mut sim = office();
    explore(&mut sim, 3);
    sim.advance(Ms::from_seconds(1));
    sim.apply(Command::RecallExplorer {
        resident: ResidentId(3),
    })
    .unwrap();
    sim.apply(Command::StartQuest {
        quest: id("test:first"),
        team: vec![ResidentId(4)],
        medkits: 0,
    })
    .unwrap();
    let team = sim.state().quest_teams().next().unwrap().id();
    sim.apply(Command::AbandonQuest { team }).unwrap();
    let report = report_to_json(&sim.catch_up(Ms::from_seconds(86_400)));
    assert_eq!(report["explorers_returned"][0]["resident"], json!(3));
    assert_eq!(
        report["quests"],
        json!([{"quest": "test:first", "result": "abandoned"}])
    );
}
