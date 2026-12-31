//! JSON form of the running game for the display: rooms, residents, incidents, stocks.
//!
//! Plain Rust (no Godot type), tested by `cargo test`; the formats are documented in
//! docs/ARCHITECTURE.md § 6. Every computed value comes from a query of the core
//! (`openshelter_core::queries`) or from an accessor: this module contains no game rule.

use std::collections::BTreeMap;

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::{ContentId, RoomId};
use openshelter_core::model::{Elevator, Incident, Resident, Room, RoomState};
use openshelter_core::offline::OfflineReport;
use openshelter_core::queries::{self, CycleStatus};
use openshelter_core::units::Milli;
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};

/// Name of a room state, as shown in the snapshot (`"idle"`, `"producing"`, `"ready"`).
#[must_use]
pub const fn room_state_name(state: RoomState) -> &'static str {
    match state {
        RoomState::Idle => "idle",
        RoomState::Producing { .. } => "producing",
        RoomState::Ready => "ready",
    }
}

/// Values of the snapshot that are sent whole every time: time, stocks, capacities and
/// population.
#[must_use]
pub fn header(state: &GameState, registry: &Registry) -> Map<String, Value> {
    let stocks: Map<String, Value> = state
        .stocks()
        .map(|(resource, stock)| (resource.as_str().to_owned(), units_to_json(stock)))
        .collect();
    let capacities: Map<String, Value> = registry
        .resources()
        .filter_map(|resource| {
            let capacity = state.storage_capacity(&resource.id)?;
            Some((resource.id.as_str().to_owned(), units_to_json(capacity)))
        })
        .collect();
    let mut header = Map::new();
    header.insert("time_ms".to_owned(), Value::from(ms_to_godot(state.time())));
    header.insert("stocks".to_owned(), Value::Object(stocks));
    header.insert("capacities".to_owned(), Value::Object(capacities));
    header.insert("population".to_owned(), Value::from(state.population()));
    header.insert(
        "population_capacity".to_owned(),
        Value::from(state.population_capacity()),
    );
    header.insert(
        "max_population_reached".to_owned(),
        Value::from(state.max_population_reached()),
    );
    header
}

/// A room: `{"id", "def", "floor", "column", "modules", "width", "level", "state",
/// "powered", "residents", "capacity", "incident", "cycle_status"}`.
#[must_use]
pub fn room_to_json(state: &GameState, registry: &Registry, room: &Room) -> Value {
    let residents: Vec<Value> = room
        .residents()
        .iter()
        .map(|resident| Value::from(resident.0))
        .collect();
    let incident = state
        .incident(room.id())
        .map_or(Value::Null, |incident| Value::from(incident.def().as_str()));
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(room.id().0));
    entry.insert("def".to_owned(), Value::from(room.def().as_str()));
    entry.insert("floor".to_owned(), Value::from(room.floor()));
    entry.insert("column".to_owned(), Value::from(room.column()));
    entry.insert("modules".to_owned(), Value::from(room.modules()));
    entry.insert("width".to_owned(), Value::from(room.width()));
    entry.insert("level".to_owned(), Value::from(room.level()));
    entry.insert(
        "state".to_owned(),
        Value::from(room_state_name(room.state())),
    );
    entry.insert("powered".to_owned(), Value::from(room.is_powered()));
    entry.insert("residents".to_owned(), Value::Array(residents));
    entry.insert(
        "capacity".to_owned(),
        optional(queries::room_capacity(state, registry, room.id())),
    );
    entry.insert("incident".to_owned(), incident);
    entry.insert(
        "cycle_status".to_owned(),
        optional(queries::cycle_status(state, registry, room.id()).map(CycleStatus::name)),
    );
    Value::Object(entry)
}

/// Progress of the cycle of a producing room: `{"room", "elapsed_ms", "cycle_ms"}`;
/// `None` for a room in another state.
#[must_use]
pub fn progress_to_json(room: &Room) -> Option<Value> {
    let RoomState::Producing { elapsed, cycle } = room.state() else {
        return None;
    };
    let mut entry = Map::new();
    entry.insert("room".to_owned(), Value::from(room.id().0));
    entry.insert("elapsed_ms".to_owned(), Value::from(ms_to_godot(elapsed)));
    entry.insert("cycle_ms".to_owned(), Value::from(ms_to_godot(cycle)));
    Some(Value::Object(entry))
}

/// Detail of a room for its panel: the fields of [`room_to_json`], plus `"elapsed_ms"`,
/// `"cycle_ms"`, `"upgrade_cost"`, `"destroy_refund"`, `"rush_heat"`,
/// `"rush_fail_percent"`, `"generator_distance"`, `"incident_detail"` and `"collect"`
/// (next collection, `null` without production). `None` for an unknown room.
#[must_use]
pub fn room_detail(state: &GameState, registry: &Registry, id: RoomId) -> Option<Value> {
    let room = state.room(id)?;
    let Value::Object(mut entry) = room_to_json(state, registry, room) else {
        return None;
    };
    let (elapsed, cycle) = match room.state() {
        RoomState::Producing { elapsed, cycle } => (
            Value::from(ms_to_godot(elapsed)),
            Value::from(ms_to_godot(cycle)),
        ),
        RoomState::Idle | RoomState::Ready => (Value::Null, Value::Null),
    };
    entry.insert("elapsed_ms".to_owned(), elapsed);
    entry.insert("cycle_ms".to_owned(), cycle);
    entry.insert(
        "upgrade_cost".to_owned(),
        optional_units(queries::upgrade_cost(state, registry, id)),
    );
    entry.insert(
        "destroy_refund".to_owned(),
        optional_units(queries::destroy_refund(state, registry, id)),
    );
    entry.insert(
        "rush_heat".to_owned(),
        Value::from(queries::rush_heat(state, registry, id)),
    );
    entry.insert(
        "rush_fail_percent".to_owned(),
        optional(queries::rush_fail_percent(state, registry, id)),
    );
    entry.insert(
        "generator_distance".to_owned(),
        optional(state.generator_distance(id)),
    );
    entry.insert(
        "incident_detail".to_owned(),
        state.incident(id).map_or(Value::Null, |incident| {
            incident_to_json(state, registry, id, incident)
        }),
    );
    entry.insert(
        "collect".to_owned(),
        queries::collect_preview(state, registry, id).map_or(Value::Null, |preview| {
            crate::queries::collect_preview_to_json(&preview)
        }),
    );
    Some(Value::Object(entry))
}

/// A resident: `{"id", "first_name", "last_name", "sex", "level", "xp", "morale",
/// "health", "radiation", "max_health", "room", "aptitudes", "base_aptitudes"}`; `aptitudes` holds the
/// effective values (`queries::effective_aptitude`), `base_aptitudes` the base values.
#[must_use]
pub fn resident_to_json(state: &GameState, registry: &Registry, resident: &Resident) -> Value {
    let mut effective = Map::new();
    let mut base = Map::new();
    for aptitude in registry.aptitudes() {
        let key = aptitude.id.as_str().to_owned();
        let value = queries::effective_aptitude(state, registry, resident.id(), &aptitude.id);
        effective.insert(key.clone(), optional(value));
        base.insert(key, Value::from(resident.base_aptitude(&aptitude.id)));
    }
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(resident.id().0));
    entry.insert("first_name".to_owned(), Value::from(resident.first_name()));
    entry.insert("last_name".to_owned(), Value::from(resident.last_name()));
    entry.insert(
        "sex".to_owned(),
        serde_json::to_value(resident.sex()).unwrap_or(Value::Null),
    );
    entry.insert("level".to_owned(), Value::from(resident.level()));
    entry.insert("xp".to_owned(), Value::from(resident.xp()));
    entry.insert("morale".to_owned(), Value::from(resident.morale()));
    entry.insert("health".to_owned(), units_to_json(resident.health()));
    entry.insert("radiation".to_owned(), units_to_json(resident.radiation()));
    entry.insert(
        "max_health".to_owned(),
        optional_units(queries::resident_max_health(state, registry, resident.id())),
    );
    entry.insert(
        "room".to_owned(),
        resident
            .room()
            .map_or(Value::Null, |room| Value::from(room.0)),
    );
    entry.insert("aptitudes".to_owned(), Value::Object(effective));
    entry.insert("base_aptitudes".to_owned(), Value::Object(base));
    Value::Object(entry)
}

/// The incident of `room`: `{"room", "def", "origin", "health", "max_health",
/// "started_ms", "spread", "at_door", "raid"}`; `raid` is `null`, or `{"door",
/// "door_max", "inside", "visited"}` for raiders.
#[must_use]
pub fn incident_to_json(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    incident: &Incident,
) -> Value {
    let raid = incident.raid().map_or(Value::Null, |raid| {
        let visited: Vec<Value> = raid.visited().iter().map(|r| Value::from(r.0)).collect();
        let mut entry = Map::new();
        entry.insert("door".to_owned(), units_to_json(raid.door()));
        entry.insert(
            "door_max".to_owned(),
            units_to_json(queries::door_max_health(registry)),
        );
        entry.insert("inside".to_owned(), Value::from(raid.is_inside()));
        entry.insert("visited".to_owned(), Value::Array(visited));
        Value::Object(entry)
    });
    let mut entry = Map::new();
    entry.insert("room".to_owned(), Value::from(room.0));
    entry.insert("def".to_owned(), Value::from(incident.def().as_str()));
    entry.insert(
        "origin".to_owned(),
        serde_json::to_value(incident.origin()).unwrap_or(Value::Null),
    );
    entry.insert("health".to_owned(), units_to_json(incident.health()));
    entry.insert(
        "max_health".to_owned(),
        optional_units(queries::incident_max_health(state, registry, room)),
    );
    entry.insert(
        "started_ms".to_owned(),
        Value::from(ms_to_godot(incident.started())),
    );
    entry.insert("spread".to_owned(), Value::from(incident.has_spread()));
    entry.insert("at_door".to_owned(), Value::from(incident.is_at_door()));
    entry.insert("raid".to_owned(), raid);
    Value::Object(entry)
}

/// An elevator: `{"id", "floor", "column"}`.
#[must_use]
pub fn elevator_to_json(elevator: &Elevator) -> Value {
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(elevator.id().0));
    entry.insert("floor".to_owned(), Value::from(elevator.floor()));
    entry.insert("column".to_owned(), Value::from(elevator.column()));
    Value::Object(entry)
}

/// The offline report: `{"duration_ms", "produced": {id: float}, "consumed": {id: float},
/// "deaths": [{"resident", "first_name", "last_name"}]}`.
#[must_use]
pub fn report_to_json(report: &OfflineReport) -> Value {
    let deaths: Vec<Value> = report
        .deaths
        .iter()
        .map(|death| {
            let mut entry = Map::new();
            entry.insert("resident".to_owned(), Value::from(death.resident.0));
            entry.insert(
                "first_name".to_owned(),
                Value::from(death.first_name.clone()),
            );
            entry.insert("last_name".to_owned(), Value::from(death.last_name.clone()));
            Value::Object(entry)
        })
        .collect();
    let mut entry = Map::new();
    entry.insert(
        "duration_ms".to_owned(),
        Value::from(ms_to_godot(report.duration)),
    );
    entry.insert("produced".to_owned(), amounts_to_json(&report.produced));
    entry.insert("consumed".to_owned(), amounts_to_json(&report.consumed));
    entry.insert("deaths".to_owned(), Value::Array(deaths));
    Value::Object(entry)
}

/// Quantities by resource, in units: `{id: float}`.
#[must_use]
pub fn amounts_to_json(amounts: &BTreeMap<ContentId, Milli>) -> Value {
    Value::Object(
        amounts
            .iter()
            .map(|(id, amount)| (id.as_str().to_owned(), units_to_json(*amount)))
            .collect(),
    )
}

/// `null` for `None`, the value otherwise.
pub fn optional<T: Into<Value>>(value: Option<T>) -> Value {
    value.map_or(Value::Null, Into::into)
}

/// `null` for `None`, the quantity in units otherwise.
pub fn optional_units(value: Option<Milli>) -> Value {
    value.map_or(Value::Null, units_to_json)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use openshelter_core::test_support::{fixture_registry, fixture_sim, id};
    use openshelter_core::units::Ms;
    use openshelter_core::{Command, Simulation, save};
    use serde_json::json;

    use super::*;

    /// The saved game of the core tests: raiders at the door of the entrance (1), rats in
    /// room 10, at 312.3 s.
    fn saved_sim() -> Simulation {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../core/tests/fixtures/saves/v1_test_minimal.json");
        let text = std::fs::read_to_string(path).unwrap();
        let file = save::from_json(&text).unwrap();
        Simulation::from_save(Arc::clone(&fixture_registry("test_minimal")), file).unwrap()
    }

    #[test]
    fn header_holds_time_stocks_capacities_and_population() {
        let mut sim = fixture_sim("test_minimal");
        sim.advance(Ms::from_millis(1_000));
        // test_minimal: starting stocks 50 of power, water and food, 1000 cells; in 1 s,
        // 6 residents × 3 per hour eat and drink 18 000 × 1 000 / 3 600 000 = 5 milli-units.
        // Capacity 100 for power, water and food, 10 for medkits and anti-rad, cells unlimited;
        // 6 residents, capacity 8.
        assert_eq!(
            Value::Object(header(sim.state(), sim.registry())),
            json!({
                "time_ms": 1000,
                "stocks": {"test:cells": 1000.0, "test:food": 49.995, "test:power": 50.0,
                           "test:water": 49.995},
                "capacities": {"test:antirad": 10.0, "test:food": 100.0, "test:medkit": 10.0,
                               "test:power": 100.0, "test:water": 100.0},
                "population": 6,
                "population_capacity": 8,
                "max_population_reached": 6
            })
        );
    }

    #[test]
    fn room_lists_its_place_state_and_residents() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::AssignResident {
            resident: openshelter_core::ids::ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        let state = sim.state();
        let room = state.room(RoomId(1)).unwrap();
        // The entrance: columns 0 to 2 of floor 0, 2 residents per module.
        assert_eq!(
            room_to_json(state, sim.registry(), room),
            json!({
                "id": 1, "def": "test:entrance", "floor": 0, "column": 0, "modules": 1,
                "width": 3, "level": 1, "state": "idle", "powered": true, "residents": [3],
                "capacity": 2, "incident": null, "cycle_status": null
            })
        );
    }

    #[test]
    fn room_detail_adds_the_values_of_the_panel() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let detail = room_detail(sim.state(), sim.registry(), RoomId(9)).unwrap();
        // Level 2 costs 400 per module; refund 50 % × (100 + 25 × 1 module built) × 1 =
        // 62.5, rounded down to 62; rush risk 40 % (no heat, no resident); the room is a
        // generator itself.
        assert_eq!(detail["def"], json!("test:generator"));
        assert_eq!(detail["upgrade_cost"], json!(400.0));
        assert_eq!(detail["destroy_refund"], json!(62.0));
        assert_eq!(detail["rush_heat"], json!(0));
        assert_eq!(detail["rush_fail_percent"], json!(40));
        assert_eq!(detail["generator_distance"], json!(0));
        assert_eq!(detail["elapsed_ms"], json!(null));
        assert_eq!(detail["cycle_ms"], json!(null));
        assert_eq!(detail["incident_detail"], json!(null));
        assert_eq!(detail["cycle_status"], json!("no_resident"));
        assert_eq!(
            detail["collect"],
            json!({"resource": "test:power", "amount": 10.0, "bonus": 5.0, "bonus_chance": 0})
        );
        assert_eq!(room_detail(sim.state(), sim.registry(), RoomId(99)), None);
    }

    #[test]
    fn resident_shows_its_aptitudes_and_its_room() {
        let sim = fixture_sim("test_minimal");
        let state = sim.state();
        let resident = state
            .resident(openshelter_core::ids::ResidentId(3))
            .unwrap();
        let entry = resident_to_json(state, sim.registry(), resident);
        assert_eq!(entry["id"], json!(3));
        assert_eq!(entry["first_name"], json!(resident.first_name()));
        assert_eq!(entry["last_name"], json!(resident.last_name()));
        assert!(matches!(entry["sex"].as_str(), Some("female" | "male")));
        // New resident: level 1, no experience, morale 50, health 100, no radiation.
        assert_eq!(entry["level"], json!(1));
        assert_eq!(entry["xp"], json!(0));
        assert_eq!(entry["morale"], json!(50));
        assert_eq!(entry["health"], json!(100.0));
        assert_eq!(entry["radiation"], json!(0.0));
        assert_eq!(entry["max_health"], json!(100.0));
        assert_eq!(entry["room"], json!(null));
        let vigor = id("test:vigor");
        let base = resident.base_aptitude(&vigor);
        assert_eq!(entry["base_aptitudes"]["test:vigor"], json!(base));
        // Base values are drawn between 1 and 3, within the bounds 1..10, no bonus yet.
        assert_eq!(entry["aptitudes"]["test:vigor"], json!(base));
        assert_eq!(entry["aptitudes"].as_object().unwrap().len(), 7);
    }

    #[test]
    fn raiders_and_room_incidents_are_described() {
        let sim = saved_sim();
        let state = sim.state();
        let registry = sim.registry();
        assert_eq!(
            incident_to_json(
                state,
                registry,
                RoomId(1),
                state.incident(RoomId(1)).unwrap()
            ),
            json!({
                "room": 1, "def": "test:raiders", "origin": "raid", "health": 150.0,
                "max_health": 150.0, "started_ms": 300_000, "spread": false, "at_door": true,
                "raid": {"door": 264.0, "door_max": 300.0, "inside": false, "visited": [1]}
            })
        );
        assert_eq!(
            incident_to_json(
                state,
                registry,
                RoomId(10),
                state.incident(RoomId(10)).unwrap()
            ),
            json!({
                "room": 10, "def": "test:rats", "origin": "rush", "health": 64.4,
                "max_health": 80.0, "started_ms": 300_000, "spread": false, "at_door": false,
                "raid": null
            })
        );
    }

    #[test]
    fn elevator_gives_its_cell() {
        let sim = fixture_sim("test_minimal");
        let elevator = sim.state().elevators().next().unwrap();
        assert_eq!(
            elevator_to_json(elevator),
            json!({"id": 2, "floor": 0, "column": 3})
        );
    }

    #[test]
    fn offline_report_is_in_units() {
        let mut sim = fixture_sim("test_minimal");
        let report = sim.catch_up(Ms::from_seconds(3_600));
        // One hour: 6 residents × 3 food and 3 water per hour = 18 each, plus the wanderer
        // of seed 42 who arrives at the check at 2 400 s and eats 1 of each over the last
        // 1 200 s; the entrance consumes no power, nothing is produced, nobody dies.
        assert_eq!(
            report_to_json(&report),
            json!({
                "duration_ms": 3_600_000,
                "produced": {},
                "consumed": {"test:food": 19.0, "test:water": 19.0},
                "deaths": []
            })
        );
    }
}
