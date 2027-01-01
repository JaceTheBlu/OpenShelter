//! What the bridge shows of the equipment (phase 3), on the version 3 saved game of the core
//! tests: a coverall (11) worn by resident 3, a blade (12) held by the fallen resident 4, a
//! coverall (14) in the inventory, a craft of coverall in the workshop 9, the theme of the
//! dormitory 10, the plan of the blade.

use std::path::Path;
use std::sync::Arc;

use openshelter_core::ids::{ItemId, ResidentId, RoomId};
use openshelter_core::offline::OfflineReport;
use openshelter_core::test_support::{fixture_registry, id};
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation, save};
use serde_json::{Value, json};

use crate::queries;
use crate::session::{BridgeError, Session};
use crate::snapshot::{report_to_json, room_detail};
use crate::tracker::Tracker;

fn sim() -> Simulation {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../core/tests/fixtures/saves/v3_test_minimal.json");
    let text = std::fs::read_to_string(path).unwrap();
    let file = save::from_json(&text).unwrap();
    Simulation::from_save(Arc::clone(&fixture_registry("test_minimal")), file).unwrap()
}

fn ask(sim: &Simulation, name: &str, args: &Value) -> Result<Value, BridgeError> {
    queries::run(name, args, sim.registry(), Some(sim.state()))
}

/// The entry of `list` whose `id` is `id`.
fn entry(list: &Value, id: u32) -> &Value {
    list.as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"] == json!(id))
        .unwrap()
}

#[test]
fn full_snapshot_gives_the_items_the_plans_and_the_themes() {
    let sim = sim();
    let full = Tracker::default().changes(sim.state(), sim.registry());
    assert_eq!(
        full["items"],
        json!([
            {"id": 11, "def": "test:coverall", "equipped_by": 3, "bonus": null},
            {"id": 12, "def": "test:blade", "equipped_by": 4, "bonus": null},
            {"id": 14, "def": "test:coverall", "equipped_by": null, "bonus": null}
        ])
    );
    assert_eq!(full["inventory_count"], json!(1));
    // The base capacity: no storage room in this shelter.
    assert_eq!(full["inventory_capacity"], json!(4));
    assert_eq!(full["known_plans"], json!(["test:blade"]));
    assert_eq!(full["themes_owned"], json!(["test:calm"]));
    assert_eq!(entry(&full["rooms"], 10)["theme"], json!("test:calm"));
    assert_eq!(entry(&full["rooms"], 10)["craft"], json!(null));
    assert_eq!(
        entry(&full["rooms"], 9)["craft"],
        json!({"recipe": "test:coverall", "ready": false})
    );
    assert_eq!(
        full["craft_progress"],
        json!([{"room": 9, "elapsed_ms": 60_000, "cycle_ms": 555_556}])
    );
    let resident = entry(&full["residents"], 3);
    assert_eq!(resident["outfit"], json!(11));
    assert_eq!(resident["weapon"], json!(null));
    // Base 2, plus the 3 of the coverall.
    assert_eq!(resident["base_aptitudes"]["test:vigor"], json!(2));
    assert_eq!(resident["aptitudes"]["test:vigor"], json!(5));
}

#[test]
fn changes_give_only_the_items_rooms_and_residents_that_changed() {
    let mut sim = sim();
    let mut tracker = Tracker::default();
    tracker.changes(sim.state(), sim.registry());
    let none = tracker.changes(sim.state(), sim.registry());
    assert_eq!(none["items"], json!([]));
    assert_eq!(none["rooms"], json!([]));
    assert_eq!(none["residents"], json!([]));

    sim.apply(Command::EquipItem {
        resident: ResidentId(5),
        item: ItemId(14),
    })
    .unwrap();
    sim.apply(Command::SetRoomTheme {
        room: RoomId(10),
        theme: None,
    })
    .unwrap();
    let changes = tracker.changes(sim.state(), sim.registry());
    assert_eq!(
        changes["items"],
        json!([{"id": 14, "def": "test:coverall", "equipped_by": 5, "bonus": null}])
    );
    assert_eq!(entry(&changes["residents"], 5)["outfit"], json!(14));
    assert_eq!(entry(&changes["rooms"], 10)["theme"], json!(null));
    assert_eq!(changes["inventory_count"], json!(0));

    sim.apply(Command::UnequipItem {
        resident: ResidentId(5),
        slot: openshelter_core::model::EquipSlot::Outfit,
    })
    .unwrap();
    tracker.changes(sim.state(), sim.registry());
    sim.apply(Command::ScrapItem { item: ItemId(14) }).unwrap();
    let changes = tracker.changes(sim.state(), sim.registry());
    assert_eq!(changes["removed_items"], json!([14]));
}

#[test]
fn a_ready_craft_is_told_by_the_room() {
    let mut sim = sim();
    let mut tracker = Tracker::default();
    tracker.changes(sim.state(), sim.registry());
    // The workshop has a worker and power for long enough to finish 555 s of craft.
    sim.advance(Ms::from_millis(600_000));
    let changes = tracker.changes(sim.state(), sim.registry());
    assert_eq!(
        entry(&changes["rooms"], 9)["craft"],
        json!({"recipe": "test:coverall", "ready": true})
    );
    let detail = room_detail(sim.state(), sim.registry(), RoomId(9)).unwrap();
    assert_eq!(detail["craft"]["ready"], json!(true));
    assert_eq!(detail["craft"]["recipe"], json!("test:coverall"));
}

#[test]
fn queries_of_the_equipment() {
    let sim = sim();
    assert_eq!(
        ask(&sim, "inventory", &json!({})).unwrap(),
        json!([{"id": 14, "def": "test:coverall", "equipped_by": null, "bonus": null}])
    );
    assert_eq!(
        ask(&sim, "inventory_capacity", &json!({})).unwrap(),
        json!(4)
    );
    assert_eq!(
        ask(&sim, "craft_status", &json!({"room": 9})).unwrap(),
        json!({"recipe": "test:coverall", "elapsed_ms": 60_000, "cycle_ms": 555_556,
               "ready": false})
    );
    assert_eq!(
        ask(&sim, "craft_status", &json!({"room": 10})).unwrap(),
        json!(null)
    );
    let options = ask(&sim, "craft_options", &json!({"room": 9})).unwrap();
    let options = options.as_array().unwrap();
    let recipes: Vec<&Value> = options.iter().map(|option| &option["recipe"]).collect();
    assert_eq!(recipes, ["test:blade", "test:calm", "test:coverall"]);
    // The workshop is busy.
    assert_eq!(options[2]["error"], json!("craft_in_progress"));
    assert_eq!(
        ask(&sim, "craft_options", &json!({"room": 10})).unwrap(),
        json!([])
    );
    // Resident 5: vigor 3, plus the 3 of the coverall 14; the others are unchanged.
    let preview = ask(&sim, "equip_preview", &json!({"resident": 5, "item": 14})).unwrap();
    assert_eq!(preview["test:vigor"], json!(6));
    assert_eq!(preview["test:knowledge"], json!(3));
    // Nothing is equipped by the question.
    assert_eq!(
        sim.state()
            .resident(ResidentId(5))
            .unwrap()
            .equipped(openshelter_core::model::EquipSlot::Outfit),
        None
    );
    for unknown in [
        json!({"resident": 99, "item": 14}),
        json!({"resident": 5, "item": 99}),
    ] {
        assert_eq!(ask(&sim, "equip_preview", &unknown).unwrap(), json!(null));
    }
    // The grouped question answers for every resident what the single one does.
    let candidates = ask(&sim, "equip_candidates", &json!({"item": 14})).unwrap();
    let candidates = candidates.as_array().unwrap();
    assert_eq!(candidates.len(), sim.state().residents().count());
    for candidate in candidates {
        let args = json!({"resident": candidate["resident"], "item": 14});
        let single = ask(&sim, "equip_preview", &args).unwrap();
        assert_eq!(candidate["aptitudes"], single);
    }
    assert_eq!(
        ask(&sim, "equip_candidates", &json!({"item": 99})).unwrap(),
        json!([])
    );
}

#[test]
fn the_report_lists_the_ready_crafts() {
    let report = OfflineReport {
        crafts_ready: vec![RoomId(9)],
        ..OfflineReport::default()
    };
    assert_eq!(report_to_json(&report)["crafts_ready"], json!([9]));
}

#[test]
fn definitions_give_the_items_recipes_themes_and_workshops() {
    let mut session = Session::default();
    session.load_packs(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/tests/fixtures/packs/test_minimal"),
    );
    let definitions = session.definitions().unwrap();
    let find = |list: &str, key: &str| {
        definitions[list]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == json!(id(key).as_str()))
            .unwrap()
            .clone()
    };
    let blade = find("items", "test:blade");
    assert_eq!(blade["kind"], json!("weapon"));
    assert_eq!(blade["damage"], json!([5, 9]));
    assert_eq!(blade["rarity"], json!("test:rare"));
    assert_eq!(blade["scrap_value"], json!(14.0));
    assert_eq!(blade["aptitude_bonus"], json!(null));
    let coverall = find("items", "test:coverall");
    assert_eq!(coverall["aptitude_bonus"], json!({"test:vigor": 3}));
    let recipe = find("recipes", "test:blade");
    assert_eq!(recipe["kind"], json!("weapon"));
    assert_eq!(recipe["result"], json!("test:blade"));
    assert_eq!(
        recipe["cost"],
        json!({"test:cells": 100.0, "test:scrap": 10.0})
    );
    assert_eq!(
        recipe["ingredients"],
        json!([{"item": "test:wire", "count": 2}, {"item": "test:gear", "count": 1}])
    );
    assert_eq!(recipe["base_time_ms"], json!(1_800_000));
    assert_eq!(recipe["requires_plan"], json!(true));
    let theme = find("themes", "test:calm");
    assert_eq!(
        theme["rooms"]["test:dormitory"][0][0],
        json!("assets/themes/calm_dormitory_l1_w1.png")
    );
    let workshop = find("rooms", "test:workshop");
    assert_eq!(workshop["category"], json!("crafting"));
    assert_eq!(
        workshop["crafting"],
        json!({"kinds": ["weapon", "outfit", "theme"], "max_rank": [0, 1, 2],
               "aptitude_weight": 10})
    );
    assert_eq!(
        find("rooms", "test:storage")["inventory_bonus"],
        json!([10, 14, 18])
    );
    assert_eq!(
        definitions["rules"]["equipment"],
        json!({"scrap_resource": "test:scrap", "inventory_base_capacity": 4,
               "xp_per_craft": 40, "plan_duplicate_scrap": 15.0})
    );
}
