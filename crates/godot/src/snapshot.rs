//! JSON form of the running game for the display: rooms, residents, incidents, stocks.
//!
//! Plain Rust (no Godot type), tested by `cargo test`; the formats are documented in
//! docs/ARCHITECTURE.md § 6. Every computed value comes from a query of the core
//! (`openshelter_core::queries`) or from an accessor: this module contains no game rule.

use std::collections::BTreeMap;

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::{ContentId, ItemId, ResidentId, RoomId};
use openshelter_core::model::{
    Craft, Elevator, EquipSlot, Fallen, Incident, Item, Room, RoomState,
};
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

/// The header of a full snapshot: [`base_header`] and the daily objectives.
#[cfg(test)]
#[must_use]
pub fn header(state: &GameState, registry: &Registry) -> Map<String, Value> {
    let mut header = base_header(state, registry);
    let objectives = crate::extras::objectives(state, registry);
    header.insert("objectives".to_owned(), objectives);
    header
}

/// Values of the snapshot that are sent whole every time: time, stocks, capacities and
/// population. The daily objectives are costly to build and seldom change: the tracker adds
/// them only when they did.
#[must_use]
pub fn base_header(state: &GameState, registry: &Registry) -> Map<String, Value> {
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
    header.insert("shelter_name".to_owned(), Value::from(state.shelter_name()));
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
    header.insert(
        "inventory_count".to_owned(),
        Value::from(queries::inventory(state).len()),
    );
    header.insert(
        "inventory_capacity".to_owned(),
        Value::from(queries::inventory_capacity(state)),
    );
    header.insert("known_plans".to_owned(), ids_to_json(state.known_plans()));
    header.insert("themes_owned".to_owned(), ids_to_json(state.themes_owned()));
    header.insert("quests_done".to_owned(), quests_done(state, registry));
    crate::extras::extend_header(state, registry, &mut header);
    header
}

/// The quests done at least once, by identifier.
fn quests_done(state: &GameState, registry: &Registry) -> Value {
    registry
        .quests()
        .filter(|quest| queries::quest_record(state, &quest.id).is_some())
        .map(|quest| Value::from(quest.id.as_str()))
        .collect()
}

fn ids_to_json<'a>(ids: impl Iterator<Item = &'a ContentId>) -> Value {
    ids.map(|id| Value::from(id.as_str())).collect()
}

/// The resident wearing or wielding each equipped item, fallen residents included.
#[must_use]
pub fn item_owners(state: &GameState) -> BTreeMap<ItemId, ResidentId> {
    let fallen = state.fallen().map(Fallen::resident);
    state
        .residents()
        .chain(fallen)
        .flat_map(|resident| {
            [EquipSlot::Weapon, EquipSlot::Outfit, EquipSlot::Pet]
                .into_iter()
                .filter_map(|slot| resident.equipped(slot))
                .map(|item| (item, resident.id()))
        })
        .collect()
}

/// An item: `{"id", "def", "equipped_by", "bonus"}`; `equipped_by` is `null` for a stored
/// item, `bonus` is the value of a pet in basis points (`null` for another item).
#[must_use]
pub fn item_to_json(item: &Item, owner: Option<ResidentId>) -> Value {
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(item.id().0));
    entry.insert("def".to_owned(), Value::from(item.def().as_str()));
    entry.insert("equipped_by".to_owned(), optional(owner.map(|id| id.0)));
    entry.insert(
        "bonus".to_owned(),
        optional(item.bonus().map(openshelter_core::units::Bp::as_bp)),
    );
    Value::Object(entry)
}

/// Progress of the craft of a workshop: `{"room", "elapsed_ms", "cycle_ms"}`
/// (`cycle_ms` is 0 before the first step).
#[must_use]
pub fn craft_progress_to_json(room: RoomId, craft: &Craft) -> Value {
    let mut entry = Map::new();
    entry.insert("room".to_owned(), Value::from(room.0));
    entry.insert(
        "elapsed_ms".to_owned(),
        Value::from(ms_to_godot(craft.elapsed())),
    );
    entry.insert(
        "cycle_ms".to_owned(),
        Value::from(ms_to_godot(craft.cycle())),
    );
    Value::Object(entry)
}

/// A room: `{"id", "def", "floor", "column", "modules", "width", "level", "state",
/// "powered", "residents", "capacity", "incident", "cycle_status", "courtship", "theme",
/// "craft"}`; `courtship` is `null` or `{"female", "male"}`, `craft` is `null` or
/// `{"recipe", "ready"}`.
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
    // The two residents only: the progress of the courtship changes at every step.
    let courtship = state.courtship(room.id()).map_or(Value::Null, |courtship| {
        let mut pair = Map::new();
        pair.insert("female".to_owned(), Value::from(courtship.female.0));
        pair.insert("male".to_owned(), Value::from(courtship.male.0));
        Value::Object(pair)
    });
    entry.insert("courtship".to_owned(), courtship);
    entry.insert(
        "theme".to_owned(),
        optional(room.theme().map(ContentId::as_str)),
    );
    let craft = state.craft(room.id()).map_or(Value::Null, |craft| {
        let mut entry = Map::new();
        entry.insert("recipe".to_owned(), Value::from(craft.recipe().as_str()));
        entry.insert("ready".to_owned(), Value::from(craft.is_ready()));
        Value::Object(entry)
    });
    entry.insert("craft".to_owned(), craft);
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

/// The door of the entrance: `{"health", "next"}` (`next` is `null` at the last level).
fn door_to_json(state: &GameState, registry: &Registry) -> Value {
    let mut entry = Map::new();
    entry.insert(
        "health".to_owned(),
        units_to_json(queries::door_max_health(state, registry)),
    );
    entry.insert(
        "next".to_owned(),
        optional_units(queries::door_next_health(state, registry)),
    );
    Value::Object(entry)
}

/// Detail of a room for its panel: the fields of [`room_to_json`], plus `"elapsed_ms"`,
/// `"cycle_ms"`, `"upgrade_cost"`, `"destroy_refund"`, `"rush_heat"`,
/// `"rush_fail_percent"`, `"generator_distance"`, `"incident_detail"`, `"collect"`
/// (next collection, `null` without production), `"door"` (entrance with a door), `"salon"`
/// (prices of a hair salon) and
/// `"trainees"` (the residents in
/// training, `[{"resident", "aptitude", "value", "elapsed_ms", "remaining_ms"}]`).
/// `None` for an unknown room.
#[must_use]
pub fn room_detail(state: &GameState, registry: &Registry, id: RoomId) -> Option<Value> {
    let room = state.room(id)?;
    let Value::Object(mut entry) = room_to_json(state, registry, room) else {
        return None;
    };
    if let Some(status) = queries::craft_status(state, id) {
        entry.insert(
            "craft".to_owned(),
            crate::queries::craft_status_to_json(&status),
        );
    }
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
    entry.insert("trainees".to_owned(), trainees(state, registry, room));
    entry.insert(
        "couples".to_owned(),
        queries::couple_status(state, registry, id).map_or(Value::Null, couples_to_json),
    );
    let door = registry.room(room.def()).and_then(|def| def.door.as_ref());
    entry.insert(
        "door".to_owned(),
        door.map_or(Value::Null, |_| door_to_json(state, registry)),
    );
    entry.insert("salon".to_owned(), salon_to_json(state, registry, id));
    Some(Value::Object(entry))
}

/// The prices of a hair salon: `{"cost", "next"}` (`next` is `null` at the last level);
/// `null` for another room.
fn salon_to_json(state: &GameState, registry: &Registry, id: RoomId) -> Value {
    queries::salon_prices(state, registry, id).map_or(Value::Null, |(cost, next)| {
        let mut entry = Map::new();
        entry.insert("cost".to_owned(), units_to_json(cost));
        entry.insert("next".to_owned(), optional_units(next));
        Value::Object(entry)
    })
}

/// The couples of a dormitory: `{"courtship": {"female", "male", "percent", "remaining_ms"}
/// | null, "bonds": [{"female", "male", "remaining_ms"}], "pregnancies": [{"mother",
/// "remaining_ms"}], "blocker": String | null, "place_limit": String | null}`.
fn couples_to_json(status: queries::CoupleStatus) -> Value {
    let pair = |female: ResidentId, male: ResidentId| {
        let mut entry = Map::new();
        entry.insert("female".to_owned(), Value::from(female.0));
        entry.insert("male".to_owned(), Value::from(male.0));
        entry
    };
    let courtship = status.courtship.map_or(Value::Null, |courtship| {
        let mut entry = pair(courtship.female, courtship.male);
        entry.insert("percent".to_owned(), Value::from(courtship.percent));
        entry.insert(
            "remaining_ms".to_owned(),
            optional(courtship.remaining.map(ms_to_godot)),
        );
        Value::Object(entry)
    });
    let bonds = status.bonds.into_iter().map(|bond| {
        let mut entry = pair(bond.female, bond.male);
        entry.insert(
            "remaining_ms".to_owned(),
            Value::from(ms_to_godot(bond.remaining)),
        );
        Value::Object(entry)
    });
    let pregnancies = status.pregnancies.into_iter().map(|pregnancy| {
        let mut entry = Map::new();
        entry.insert("mother".to_owned(), Value::from(pregnancy.mother.0));
        entry.insert(
            "remaining_ms".to_owned(),
            Value::from(ms_to_godot(pregnancy.remaining)),
        );
        Value::Object(entry)
    });
    let mut entry = Map::new();
    entry.insert("courtship".to_owned(), courtship);
    entry.insert("bonds".to_owned(), bonds.collect());
    entry.insert("pregnancies".to_owned(), pregnancies.collect());
    entry.insert(
        "blocker".to_owned(),
        optional(status.blocker.map(queries::CourtshipBlocker::code)),
    );
    entry.insert(
        "place_limit".to_owned(),
        optional(status.place_limit.map(queries::PlaceLimit::code)),
    );
    Value::Object(entry)
}

/// The training of each resident of `room` (empty outside a training room).
fn trainees(state: &GameState, registry: &Registry, room: &Room) -> Value {
    room.residents()
        .iter()
        .filter_map(|id| {
            let status = queries::training_status(state, registry, *id)?;
            let mut entry = Map::new();
            entry.insert("resident".to_owned(), Value::from(id.0));
            entry.insert("aptitude".to_owned(), Value::from(status.aptitude.as_str()));
            entry.insert("value".to_owned(), Value::from(status.value));
            let elapsed = state.resident(*id)?.training_elapsed();
            entry.insert("elapsed_ms".to_owned(), Value::from(ms_to_godot(elapsed)));
            entry.insert(
                "remaining_ms".to_owned(),
                optional(status.remaining.map(ms_to_godot)),
            );
            Some(Value::Object(entry))
        })
        .collect()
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
            units_to_json(queries::door_max_health(state, registry)),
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
/// "deaths": [{"resident", "first_name", "last_name"}], "arrivals": {"<source>": int}}`.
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
    let arrivals: Map<String, Value> = report
        .arrivals
        .iter()
        .filter_map(|(source, count)| {
            let name = serde_json::to_value(source).ok()?.as_str()?.to_owned();
            Some((name, Value::from(*count)))
        })
        .collect();
    entry.insert("arrivals".to_owned(), Value::Object(arrivals));
    let crafts_ready = report.crafts_ready.iter().map(|room| Value::from(room.0));
    entry.insert("crafts_ready".to_owned(), crafts_ready.collect());
    crate::outside::report_outside(report, &mut entry);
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
    use crate::residents::tests::phase_two_sim;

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
        // Capacity 100 for power, water and food, 200 for scrap, 10 for medkits and anti-rad,
        // cells unlimited;
        // 6 residents, capacity 8.
        assert_eq!(
            Value::Object(header(sim.state(), sim.registry())),
            json!({
                "time_ms": 1000,
                "stocks": {"test:cells": 1000.0, "test:food": 49.995, "test:power": 50.0,
                           "test:water": 49.995},
                "capacities": {"test:accelerator": 50.0, "test:antirad": 10.0, "test:food": 100.0, "test:medkit": 10.0,
                               "test:power": 100.0, "test:scrap": 200.0, "test:water": 100.0},
                "population": 6,
                "population_capacity": 8,
                "max_population_reached": 6,
                "inventory_count": 0, "inventory_capacity": 4,
                "known_plans": [], "themes_owned": [], "quests_done": [],
                "mode": "test:normal", "crates": {}, "achievements": [], "visitor": null,
                "shelter_name": "Les Aulnes",
                "calendar": null, "active_seasons": [], "decor": [],
                "objectives": [
                    {"slot": 0, "objective": null, "progress": 0, "target": 0, "complete": false, "reward": {}},
                    {"slot": 1, "objective": null, "progress": 0, "target": 0, "complete": false, "reward": {}}
                ]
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
                "capacity": 2, "incident": null, "cycle_status": null, "courtship": null,
                "theme": null, "craft": null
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
            json!({"resource": "test:power", "amount": 10.0, "bonus": 5.0, "bonus_chance": 0,
                   "extra": []})
        );
        assert_eq!(room_detail(sim.state(), sim.registry(), RoomId(99)), None);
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
    fn room_shows_its_courtship_and_its_trainees() {
        let sim = phase_two_sim();
        let state = sim.state();
        // The dormitory 11 of the phase 2 fixture: 8 (female) and 6 (male) court.
        let room = state.room(RoomId(11)).unwrap();
        let entry = room_to_json(state, sim.registry(), room);
        assert_eq!(entry["courtship"], json!({"female": 8, "male": 6}));
        assert_eq!(
            room_detail(state, sim.registry(), RoomId(11)).unwrap()["trainees"],
            json!([])
        );
        let couples = room_detail(state, sim.registry(), RoomId(11)).unwrap()["couples"].clone();
        assert_eq!(couples["courtship"]["female"], json!(8));
        assert_eq!(couples["courtship"]["male"], json!(6));
        assert!(couples["courtship"]["remaining_ms"].as_u64().unwrap() > 0);
        assert_eq!(couples["blocker"], json!(null));
        // A room that is not a dormitory has none.
        let generator = room_detail(state, sim.registry(), RoomId(9)).unwrap();
        assert_eq!(generator["couples"], json!(null));

        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:gym"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.apply(Command::AssignResident {
            resident: openshelter_core::ids::ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        sim.advance(Ms::from_millis(1_000));
        let detail = room_detail(sim.state(), sim.registry(), RoomId(9)).unwrap();
        let trainee = &detail["trainees"][0];
        assert_eq!(trainee["resident"], json!(3));
        assert_eq!(trainee["aptitude"], json!("test:vigor"));
        assert_eq!(trainee["elapsed_ms"], json!(1_000));
        // Level 1: 600 s × value v / morale factor 0.75 (morale 50): 800 s × v.
        let value = trainee["value"].as_u64().unwrap();
        assert_eq!(trainee["remaining_ms"], json!(800_000 * value - 1_000));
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
                "deaths": [],
                "arrivals": {"wanderer": 1}, "crafts_ready": [],
                "explorers_returned": [], "explorers_fallen": [], "quests": []
            })
        );
    }
}
