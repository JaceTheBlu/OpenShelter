//! `query(name, args)`: the read-only queries of the core for the interface
//! (docs/ARCHITECTURE.md § 3.10 and § 6).
//!
//! Each query reads its arguments from a JSON object, calls one function of the core and
//! converts its result. Plain Rust (no Godot type), tested by `cargo test`. Contains no game
//! rule: a value the core does not compute is not computed here either.

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::error::CommandError;
use openshelter_core::ids::{ContentId, ItemId, ResidentId, RobotId, RoomId};
use openshelter_core::model::Cell;
use openshelter_core::queries;
use openshelter_core::units::Bp;
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, seed_from_godot, units_to_json};
use crate::extras;
use crate::session::BridgeError;
use crate::snapshot::{item_to_json, optional, optional_units};

mod life;
mod outside;
mod upgrade;

/// Names of the queries, in the order of docs/ARCHITECTURE.md § 6.
pub const QUERY_NAMES: [&str; 60] = [
    "build_cost",
    "is_room_unlocked",
    "elevator_cost",
    "upgrade_cost",
    "upgrade_preview",
    "destroy_refund",
    "room_capacity",
    "effective_aptitude",
    "rush_heat",
    "rush_fail_chance",
    "rush_fail_percent",
    "room_placements",
    "elevator_placements",
    "storage_capacity",
    "generator_distance",
    "text",
    "is_room_buildable",
    "room_build_options",
    "elevator_build_options",
    "resident_max_health",
    "incident_max_health",
    "collect_preview",
    "cycle_status",
    "cycle_preview",
    "texts",
    "aptitude_fit",
    "assignment_options",
    "swap_preview",
    "medkit_preview",
    "antirad_preview",
    "revive_cost",
    "xp_progress",
    "resident_rarity",
    "training_status",
    "inventory",
    "inventory_capacity",
    "craft_options",
    "craft_status",
    "equip_preview",
    "equip_candidates",
    "available_quests",
    "is_quest_available",
    "quest_slots",
    "quest_record",
    "expedition_journal",
    "critical_window",
    "accelerator_cost",
    "departure_check",
    "recall_duration",
    "expedition_risk",
    "quest_risk",
    "objectives",
    "objective_reroll_delay",
    "achievements",
    "robot_status",
    "notification_forecast",
    "default_shelter_name",
    "is_valid_shelter_name",
    "salon_cost",
    "exploration_refusal",
];

/// Runs the query `name` with `args` (a JSON object). `state` is `None` when no game is
/// running: only `elevator_cost`, `text`, `texts` and `is_room_buildable` answer then.
///
/// # Errors
/// [`BridgeError::UnknownQuery`] for an unknown name, [`BridgeError::InvalidArgument`] if
/// `args` is not an object, misses an argument, has an unexpected one or one of the wrong
/// type, [`BridgeError::NoGame`] if the query needs a running game.
pub fn run(
    name: &str,
    args: &Value,
    registry: &Registry,
    state: Option<&GameState>,
) -> Result<Value, BridgeError> {
    let args = args
        .as_object()
        .ok_or_else(|| invalid("arguments are not a dictionary"))?;
    match name {
        "elevator_cost" => {
            expect(args, &[])?;
            Ok(units_to_json(queries::elevator_cost(registry)))
        }
        "text" => {
            expect(args, &["language", "key"])?;
            let text = registry.text(text_arg(args, "language")?, text_arg(args, "key")?);
            Ok(optional(text))
        }
        "texts" => {
            expect(args, &["language"])?;
            let texts = registry.texts(text_arg(args, "language")?);
            Ok(Value::Object(
                texts
                    .map(|(key, text)| (key.to_owned(), Value::from(text)))
                    .collect(),
            ))
        }
        "default_shelter_name" => {
            expect(args, &["seed"])?;
            let seed = args.get("seed").and_then(Value::as_i64);
            let seed = seed.ok_or_else(|| invalid("`seed` is not an integer"))?;
            let name = queries::default_shelter_name(registry, seed_from_godot(seed));
            Ok(Value::from(name))
        }
        "is_valid_shelter_name" => {
            expect(args, &["name"])?;
            let name = text_arg(args, "name")?;
            Ok(Value::from(queries::is_valid_shelter_name(name)))
        }
        "is_room_buildable" => {
            expect(args, &["def"])?;
            Ok(optional(queries::is_room_buildable(
                registry,
                &id_arg(args, "def")?,
            )))
        }
        _ if QUERY_NAMES.contains(&name) => {
            game_query(name, args, registry, state.ok_or(BridgeError::NoGame)?)
        }
        _ => Err(BridgeError::UnknownQuery {
            name: name.to_owned(),
        }),
    }
}

/// The queries that need a running game.
#[expect(clippy::too_many_lines, reason = "one arm per query")]
fn game_query(
    name: &str,
    args: &Map<String, Value>,
    registry: &Registry,
    state: &GameState,
) -> Result<Value, BridgeError> {
    match name {
        "build_cost" | "is_room_unlocked" => {
            expect(args, &["def"])?;
            let def = id_arg(args, "def")?;
            Ok(if name == "build_cost" {
                optional_units(queries::build_cost(state, registry, &def))
            } else {
                optional(queries::is_room_unlocked(state, registry, &def))
            })
        }
        "effective_aptitude" => {
            expect(args, &["resident", "aptitude"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let aptitude = id_arg(args, "aptitude")?;
            Ok(optional(queries::effective_aptitude(
                state, registry, resident, &aptitude,
            )))
        }
        "room_placements" | "elevator_placements" => {
            expect(args, &[])?;
            let cells = if name == "room_placements" {
                queries::room_placements(state)
            } else {
                queries::elevator_placements(state)
            };
            Ok(cells.into_iter().map(cell_to_json).collect())
        }
        "storage_capacity" => {
            expect(args, &["resource"])?;
            let resource = id_arg(args, "resource")?;
            Ok(optional_units(state.storage_capacity(&resource)))
        }
        "room_build_options" => {
            expect(args, &["def"])?;
            let options = queries::room_build_options(state, registry, &id_arg(args, "def")?);
            Ok(options.map_or(Value::Null, build_options_to_json))
        }
        "elevator_build_options" => {
            expect(args, &[])?;
            Ok(build_options_to_json(queries::elevator_build_options(
                state, registry,
            )))
        }
        "resident_max_health" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            Ok(optional_units(queries::resident_max_health(
                state, registry, resident,
            )))
        }
        "cycle_preview" => {
            expect(args, &["room", "resident"])?;
            let room = RoomId(int_arg(args, "room")?);
            let resident = ResidentId(int_arg(args, "resident")?);
            let cycle = queries::cycle_preview(state, registry, room, resident);
            Ok(cycle.map_or(Value::Null, |ms| Value::from(ms_to_godot(ms))))
        }
        "aptitude_fit" | "assignment_options" | "swap_preview" => {
            resident_query(name, args, registry, state)
        }
        "medkit_preview" | "antirad_preview" | "revive_cost" | "xp_progress"
        | "resident_rarity" | "training_status" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            Ok(life::run(name, resident, registry, state))
        }
        "inventory" => {
            expect(args, &[])?;
            Ok(queries::inventory(state)
                .into_iter()
                .map(|item| item_to_json(item, None))
                .collect())
        }
        "inventory_capacity" => {
            expect(args, &[])?;
            Ok(Value::from(queries::inventory_capacity(state)))
        }
        "equip_preview" => {
            expect(args, &["resident", "item"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let item = ItemId(int_arg(args, "item")?);
            let preview = queries::equip_preview(state, registry, resident, item);
            Ok(preview.map_or(Value::Null, aptitudes_to_json))
        }
        "equip_candidates" => {
            expect(args, &["item"])?;
            let item = ItemId(int_arg(args, "item")?);
            Ok(equip_candidates(state, registry, item))
        }
        "available_quests" | "is_quest_available" | "quest_slots" | "quest_record"
        | "expedition_journal" | "critical_window" | "accelerator_cost" | "departure_check"
        | "recall_duration" | "expedition_risk" | "quest_risk" => {
            outside::run(name, args, registry, state)
        }
        "objectives"
        | "objective_reroll_delay"
        | "achievements"
        | "notification_forecast"
        | "salon_cost"
        | "exploration_refusal"
        | "robot_status" => extra_query(name, args, registry, state),
        _ => room_query(name, args, registry, state),
    }
}

/// The queries of the phase 5 screens.
fn extra_query(
    name: &str,
    args: &Map<String, Value>,
    registry: &Registry,
    state: &GameState,
) -> Result<Value, BridgeError> {
    if name == "robot_status" {
        expect(args, &["robot"])?;
        let robot = RobotId(int_arg(args, "robot")?);
        return Ok(queries::robot_status(state, registry, robot)
            .map_or(Value::Null, |status| extras::robot_status_to_json(&status)));
    }
    expect(args, &[])?;
    Ok(match name {
        "objectives" => extras::objectives(state, registry),
        "achievements" => extras::achievements(state, registry),
        "salon_cost" => optional_units(queries::salon_cost(state, registry)),
        "notification_forecast" => extras::forecast_to_json(state, registry),
        "exploration_refusal" => queries::exploration_refusal(state, registry)
            .map_or(Value::Null, |error| Value::from(error.code())),
        _ => Value::from(ms_to_godot(queries::reroll_delay(state, registry))),
    })
}

/// Effective aptitudes: `{"<aptitude>": int}`.
fn aptitudes_to_json(aptitudes: Vec<(ContentId, u32)>) -> Value {
    let entries = aptitudes
        .into_iter()
        .map(|(id, value)| (id.as_str().to_owned(), Value::from(value)));
    Value::Object(entries.collect())
}

/// `equip_preview` of every resident for one item, so that the interface asks once:
/// `[{"resident", "aptitudes"}]`, by resident identifier. Empty for an item that cannot be
/// equipped.
fn equip_candidates(state: &GameState, registry: &Registry, item: ItemId) -> Value {
    state
        .residents()
        .filter_map(|resident| {
            let preview = queries::equip_preview(state, registry, resident.id(), item)?;
            let mut entry = Map::new();
            entry.insert("resident".to_owned(), Value::from(resident.id().0));
            entry.insert("aptitudes".to_owned(), aptitudes_to_json(preview));
            Some(Value::Object(entry))
        })
        .collect()
}

/// Fit of a resident for a room: `{"aptitude": String | null, "value": int | null,
/// "best": bool}`.
fn aptitude_fit_to_json(fit: &queries::AptitudeFit) -> Value {
    let mut entry = Map::new();
    entry.insert(
        "aptitude".to_owned(),
        optional(fit.aptitude.as_ref().map(ContentId::as_str)),
    );
    entry.insert("value".to_owned(), optional(fit.value));
    entry.insert("best".to_owned(), Value::from(fit.best));
    Value::Object(entry)
}

/// The queries about a resident and the rooms it could go to (T1.30 to T1.32).
fn resident_query(
    name: &str,
    args: &Map<String, Value>,
    registry: &Registry,
    state: &GameState,
) -> Result<Value, BridgeError> {
    match name {
        "assignment_options" => {
            expect(args, &["resident"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let options = queries::assignment_options(state, registry, resident);
            Ok(options
                .iter()
                .map(|option| {
                    let mut entry = Map::new();
                    entry.insert("room".to_owned(), Value::from(option.room.0));
                    if let Value::Object(fit) = aptitude_fit_to_json(&option.fit) {
                        entry.extend(fit);
                    }
                    entry.insert("residents".to_owned(), Value::from(option.residents));
                    entry.insert("capacity".to_owned(), Value::from(option.capacity));
                    Value::Object(entry)
                })
                .collect())
        }
        "aptitude_fit" => {
            expect(args, &["resident", "room"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let room = RoomId(int_arg(args, "room")?);
            Ok(queries::aptitude_fit(state, registry, resident, room)
                .map_or(Value::Null, |fit| aptitude_fit_to_json(&fit)))
        }
        "swap_preview" => {
            expect(args, &["resident", "room"])?;
            let resident = ResidentId(int_arg(args, "resident")?);
            let room = RoomId(int_arg(args, "room")?);
            Ok(
                queries::swap_preview(state, registry, resident, room).map_or(
                    Value::Null,
                    |swap| {
                        let mut entry = Map::new();
                        entry.insert("evicted".to_owned(), Value::from(swap.evicted.0));
                        entry.insert(
                            "destination".to_owned(),
                            optional(swap.destination.map(|room| room.0)),
                        );
                        Value::Object(entry)
                    },
                ),
            )
        }
        _ => Err(BridgeError::UnknownQuery {
            name: name.to_owned(),
        }),
    }
}

/// The queries about one room (argument `room`).
fn room_query(
    name: &str,
    args: &Map<String, Value>,
    registry: &Registry,
    state: &GameState,
) -> Result<Value, BridgeError> {
    expect(args, &["room"])?;
    let room = RoomId(int_arg(args, "room")?);
    Ok(match name {
        "upgrade_cost" => optional_units(queries::upgrade_cost(state, registry, room)),
        "upgrade_preview" => queries::upgrade_preview(state, registry, room)
            .map_or(Value::Null, |preview| upgrade::to_json(&preview)),
        "destroy_refund" => optional_units(queries::destroy_refund(state, registry, room)),
        "room_capacity" => optional(queries::room_capacity(state, registry, room)),
        "rush_heat" => Value::from(queries::rush_heat(state, registry, room)),
        "rush_fail_chance" => {
            optional(queries::rush_fail_chance(state, registry, room).map(Bp::as_bp))
        }
        "rush_fail_percent" => optional(queries::rush_fail_percent(state, registry, room)),
        "generator_distance" => optional(state.generator_distance(room)),
        "incident_max_health" => {
            optional_units(queries::incident_max_health(state, registry, room))
        }
        "collect_preview" => queries::collect_preview(state, registry, room)
            .map_or(Value::Null, |preview| collect_preview_to_json(&preview)),
        "craft_options" => queries::craft_options(state, registry, room)
            .into_iter()
            .map(|option| {
                let mut entry = Map::new();
                entry.insert("recipe".to_owned(), Value::from(option.recipe.as_str()));
                let error = option.refusal.as_ref().map(CommandError::code);
                entry.insert("error".to_owned(), optional(error));
                Value::Object(entry)
            })
            .collect(),
        "craft_status" => queries::craft_status(state, room)
            .map_or(Value::Null, |status| craft_status_to_json(&status)),
        "cycle_status" => {
            optional(queries::cycle_status(state, registry, room).map(queries::CycleStatus::name))
        }
        _ => {
            return Err(BridgeError::UnknownQuery {
                name: name.to_owned(),
            });
        }
    })
}

/// The craft of a workshop: `{"recipe", "elapsed_ms", "cycle_ms", "ready"}`.
#[must_use]
pub fn craft_status_to_json(status: &queries::CraftStatus) -> Value {
    let mut entry = Map::new();
    entry.insert("recipe".to_owned(), Value::from(status.recipe.as_str()));
    entry.insert(
        "elapsed_ms".to_owned(),
        Value::from(ms_to_godot(status.elapsed)),
    );
    entry.insert(
        "cycle_ms".to_owned(),
        Value::from(ms_to_godot(status.cycle)),
    );
    entry.insert("ready".to_owned(), Value::from(status.ready));
    Value::Object(entry)
}

/// Build options: `{"cost": float, "unlocked": bool, "affordable": bool, "cells": [cell]}`.
fn build_options_to_json(options: queries::BuildOptions) -> Value {
    let mut entry = Map::new();
    entry.insert("cost".to_owned(), units_to_json(options.cost));
    entry.insert("unlocked".to_owned(), Value::from(options.unlocked));
    entry.insert("affordable".to_owned(), Value::from(options.affordable));
    entry.insert(
        "cells".to_owned(),
        options.cells.into_iter().map(cell_to_json).collect(),
    );
    Value::Object(entry)
}

/// Next collection: `{"resource", "amount": float, "bonus": float, "bonus_chance": int,
/// "extra": [{"resource", "amount": float}]}`.
#[must_use]
pub fn collect_preview_to_json(preview: &queries::CollectPreview) -> Value {
    let mut entry = Map::new();
    entry.insert(
        "resource".to_owned(),
        Value::from(preview.resource.as_str()),
    );
    entry.insert("amount".to_owned(), units_to_json(preview.amount));
    entry.insert("bonus".to_owned(), units_to_json(preview.bonus));
    entry.insert(
        "bonus_chance".to_owned(),
        Value::from(preview.bonus_chance.as_bp()),
    );
    let extra = preview.extras.iter().map(|(resource, amount)| {
        let mut entry = Map::new();
        entry.insert("resource".to_owned(), Value::from(resource.as_str()));
        entry.insert("amount".to_owned(), units_to_json(*amount));
        Value::Object(entry)
    });
    entry.insert("extra".to_owned(), extra.collect());
    Value::Object(entry)
}

/// A cell: `{"column", "floor"}`.
fn cell_to_json(cell: Cell) -> Value {
    let mut entry = Map::new();
    entry.insert("column".to_owned(), Value::from(cell.column));
    entry.insert("floor".to_owned(), Value::from(cell.floor));
    Value::Object(entry)
}

/// Refuses `args` unless its keys are exactly `names`.
fn expect(args: &Map<String, Value>, names: &[&str]) -> Result<(), BridgeError> {
    if let Some(key) = args.keys().find(|key| !names.contains(&key.as_str())) {
        return Err(invalid(&format!("unexpected argument `{key}`")));
    }
    if let Some(name) = names.iter().find(|name| !args.contains_key(**name)) {
        return Err(invalid(&format!("missing argument `{name}`")));
    }
    Ok(())
}

fn int_arg(args: &Map<String, Value>, name: &str) -> Result<u32, BridgeError> {
    args.get(name)
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| invalid(&format!("`{name}` is not an identifier")))
}

fn text_arg<'a>(args: &'a Map<String, Value>, name: &str) -> Result<&'a str, BridgeError> {
    args.get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(&format!("`{name}` is not text")))
}

fn id_arg(args: &Map<String, Value>, name: &str) -> Result<ContentId, BridgeError> {
    ContentId::parse(text_arg(args, name)?)
        .map_err(|_| invalid(&format!("`{name}` is not a content identifier")))
}

fn invalid(message: &str) -> BridgeError {
    BridgeError::InvalidArgument {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use openshelter_core::Command;
    use openshelter_core::test_support::{fixture_sim, id};
    use serde_json::json;

    use super::*;

    fn ask(sim: &openshelter_core::Simulation, name: &str, args: &Value) -> Value {
        run(name, args, sim.registry(), Some(sim.state())).unwrap()
    }

    fn error(sim: &openshelter_core::Simulation, name: &str, args: &Value) -> &'static str {
        run(name, args, sim.registry(), Some(sim.state()))
            .unwrap_err()
            .code()
    }

    fn with_generator() -> openshelter_core::Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim
    }

    #[test]
    fn content_queries_answer_without_a_game() {
        let sim = fixture_sim("test_minimal");
        let registry = sim.registry();
        // test_minimal: an elevator costs 50.
        assert_eq!(
            run("elevator_cost", &json!({}), registry, None).unwrap(),
            json!(50.0)
        );
        let args = json!({"language": "en", "key": "resource.food.name"});
        assert_eq!(run("text", &args, registry, None).unwrap(), json!("Food"));
        let args = json!({"language": "en", "key": "nothing"});
        assert_eq!(run("text", &args, registry, None).unwrap(), json!(null));
        let args = json!({"def": "test:generator"});
        assert_eq!(
            run("build_cost", &args, registry, None).unwrap_err().code(),
            "no_game"
        );
    }

    #[test]
    fn room_type_queries() {
        let sim = with_generator();
        // Second generator: 100 + 25 × 1 module already built.
        assert_eq!(
            ask(&sim, "build_cost", &json!({"def": "test:generator"})),
            json!(125.0)
        );
        assert_eq!(
            ask(&sim, "build_cost", &json!({"def": "test:nothing"})),
            json!(null)
        );
        // Storage: unlocked at a population of 10, 6 reached.
        assert_eq!(
            ask(&sim, "is_room_unlocked", &json!({"def": "test:generator"})),
            json!(true)
        );
        assert_eq!(
            ask(&sim, "is_room_unlocked", &json!({"def": "test:storage"})),
            json!(false)
        );
    }

    #[test]
    fn room_queries() {
        let sim = with_generator();
        let room = json!({"room": 9});
        // Level 2: 400 per module; refund 50 % of 125, rounded down; 2 residents per
        // module; no rush yet, risk 40 % (4 000 bp) without resident; it is a generator.
        assert_eq!(ask(&sim, "upgrade_cost", &room), json!(400.0));
        let preview = ask(&sim, "upgrade_preview", &room);
        assert_eq!(preview["next_level"], json!(2));
        assert_eq!(preview["cost"], json!(400.0));
        assert_eq!(preview["stats"][0]["stat"], json!("places"));
        assert_eq!(preview["stats"][0]["change"], json!("same"));
        assert_eq!(ask(&sim, "destroy_refund", &room), json!(62.0));
        assert_eq!(ask(&sim, "room_capacity", &room), json!(2));
        assert_eq!(ask(&sim, "rush_heat", &room), json!(0));
        assert_eq!(ask(&sim, "rush_fail_chance", &room), json!(4_000));
        assert_eq!(ask(&sim, "rush_fail_percent", &room), json!(40));
        assert_eq!(ask(&sim, "generator_distance", &room), json!(0));
        // The entrance has no production, room 99 does not exist.
        assert_eq!(
            ask(&sim, "rush_fail_percent", &json!({"room": 1})),
            json!(null)
        );
        assert_eq!(ask(&sim, "upgrade_cost", &json!({"room": 99})), json!(null));
        assert_eq!(
            ask(&sim, "upgrade_preview", &json!({"room": 99})),
            json!(null)
        );
    }

    #[test]
    fn resident_and_stock_queries() {
        let sim = fixture_sim("test_minimal");
        let resident = sim
            .state()
            .resident(openshelter_core::ids::ResidentId(3))
            .unwrap();
        let args = json!({"resident": 3, "aptitude": "test:vigor"});
        assert_eq!(
            ask(&sim, "effective_aptitude", &args),
            json!(resident.base_aptitude(&id("test:vigor")))
        );
        let args = json!({"resident": 99, "aptitude": "test:vigor"});
        assert_eq!(ask(&sim, "effective_aptitude", &args), json!(null));
        // Food: 100 without storage room; cells: unlimited.
        let args = json!({"resource": "test:food"});
        assert_eq!(ask(&sim, "storage_capacity", &args), json!(100.0));
        let args = json!({"resource": "test:cells"});
        assert_eq!(ask(&sim, "storage_capacity", &args), json!(null));
    }

    #[test]
    fn placements_are_lists_of_cells() {
        let sim = fixture_sim("test_minimal");
        let rooms = ask(&sim, "room_placements", &json!({}));
        let rooms = rooms.as_array().unwrap();
        // Right of the elevator (column 3 of floor 0): free; the entrance: taken.
        assert!(rooms.contains(&json!({"column": 4, "floor": 0})));
        assert!(!rooms.contains(&json!({"column": 0, "floor": 0})));
        let elevators = ask(&sim, "elevator_placements", &json!({}));
        assert!(
            elevators
                .as_array()
                .unwrap()
                .contains(&json!({"column": 4, "floor": 0}))
        );
    }

    #[test]
    fn wrong_queries_are_refused_with_a_code() {
        let sim = fixture_sim("test_minimal");
        assert_eq!(error(&sim, "nothing", &json!({})), "unknown_query");
        assert_eq!(error(&sim, "upgrade_cost", &json!({})), "invalid_argument");
        let extra = json!({"room": 1, "level": 2});
        assert_eq!(error(&sim, "upgrade_cost", &extra), "invalid_argument");
        let text = json!({"room": "1"});
        assert_eq!(error(&sim, "upgrade_cost", &text), "invalid_argument");
        let negative = json!({"room": -1});
        assert_eq!(error(&sim, "upgrade_cost", &negative), "invalid_argument");
        let bad_id = json!({"def": "generator"});
        assert_eq!(error(&sim, "build_cost", &bad_id), "invalid_argument");
        assert_eq!(error(&sim, "elevator_cost", &json!([])), "invalid_argument");
    }

    #[test]
    fn display_queries_without_a_game() {
        let sim = fixture_sim("test_minimal");
        let registry = sim.registry();
        let texts = run("texts", &json!({"language": "en"}), registry, None).unwrap();
        assert_eq!(texts["resource.food.name"], json!("Food"));
        let args = json!({"def": "test:entrance"});
        assert_eq!(
            run("is_room_buildable", &args, registry, None).unwrap(),
            json!(false)
        );
        let args = json!({"def": "test:nothing"});
        assert_eq!(
            run("is_room_buildable", &args, registry, None).unwrap(),
            json!(null)
        );
    }

    #[test]
    fn build_options_queries() {
        let sim = fixture_sim("test_minimal");
        // A generator costs 100 of the 1 000 cells; only right of the first elevator.
        assert_eq!(
            ask(
                &sim,
                "room_build_options",
                &json!({"def": "test:generator"})
            ),
            json!({"cost": 100.0, "unlocked": true, "affordable": true,
                   "cells": [{"column": 4, "floor": 0}]})
        );
        assert_eq!(
            ask(&sim, "room_build_options", &json!({"def": "test:nothing"})),
            json!(null)
        );
        let elevator = ask(&sim, "elevator_build_options", &json!({}));
        assert_eq!(elevator["cost"], json!(50.0));
        assert_eq!(elevator["cells"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn bar_and_preview_queries() {
        let mut sim = with_generator();
        sim.apply(Command::AssignResident {
            resident: openshelter_core::ids::ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        // base_max_health 100, no radiation.
        let resident = json!({"resident": 3});
        assert_eq!(ask(&sim, "resident_max_health", &resident), json!(100.0));
        let room = json!({"room": 9});
        assert_eq!(ask(&sim, "incident_max_health", &room), json!(null));
        assert_eq!(ask(&sim, "cycle_status", &room), json!("running"));
        assert_eq!(ask(&sim, "cycle_status", &json!({"room": 1})), json!(null));
        let preview = ask(&sim, "collect_preview", &room);
        assert_eq!(preview["resource"], json!("test:power"));
        assert_eq!(preview["amount"], json!(10.0));
        assert_eq!(preview["bonus"], json!(5.0));
        let cycle = ask(&sim, "cycle_preview", &json!({"room": 9, "resident": 3}));
        assert!(cycle.as_u64().unwrap() <= 30_000);
        let none = ask(&sim, "cycle_preview", &json!({"room": 1, "resident": 3}));
        assert_eq!(none, json!(null));
    }

    #[test]
    fn aptitude_fit_query() {
        let sim = with_generator();
        let fit = ask(&sim, "aptitude_fit", &json!({"resident": 3, "room": 9}));
        let vigor = queries::effective_aptitude(
            sim.state(),
            sim.registry(),
            ResidentId(3),
            &id("test:vigor"),
        );
        assert_eq!(fit["aptitude"], json!("test:vigor"));
        assert_eq!(fit["value"], json!(vigor.unwrap()));
        assert!(fit["best"].is_boolean());
        let entrance = ask(&sim, "aptitude_fit", &json!({"resident": 3, "room": 1}));
        assert_eq!(
            entrance,
            json!({"aptitude": null, "value": null, "best": false})
        );
        let unknown = ask(&sim, "aptitude_fit", &json!({"resident": 99, "room": 9}));
        assert_eq!(unknown, json!(null));
    }

    #[test]
    fn assignment_options_query() {
        let sim = with_generator();
        let options = ask(&sim, "assignment_options", &json!({"resident": 3}));
        let rooms: Vec<_> = options
            .as_array()
            .unwrap()
            .iter()
            .map(|option| option["room"].clone())
            .collect();
        // The generator (vigor), then the entrance (no aptitude).
        assert_eq!(rooms, [json!(9), json!(1)]);
        assert_eq!(options[0]["aptitude"], json!("test:vigor"));
        assert_eq!(options[0]["residents"], json!(0));
        assert_eq!(options[0]["capacity"], json!(2));
        assert!(options[0]["best"].is_boolean());
        let none = ask(&sim, "assignment_options", &json!({"resident": 99}));
        assert_eq!(none, json!([]));
    }

    #[test]
    fn swap_preview_query() {
        let mut sim = with_generator();
        for resident in [3, 4] {
            sim.apply(Command::AssignResident {
                resident: ResidentId(resident),
                room: Some(RoomId(9)),
            })
            .unwrap();
        }
        let swap = ask(&sim, "swap_preview", &json!({"resident": 5, "room": 9}));
        // Resident 5 has no room: the resident who leaves goes to the entrance.
        assert!(swap["evicted"] == json!(3) || swap["evicted"] == json!(4));
        assert_eq!(swap["destination"], json!(null));
        let none = ask(&sim, "swap_preview", &json!({"resident": 3, "room": 9}));
        assert_eq!(none, json!(null));
    }

    #[test]
    fn life_queries() {
        // test_minimal: a medkit heals 40 %, an anti-rad removes 35 %, of the maximum
        // health; nobody is injured in a new game, nobody is fallen, level 1 needs 100 xp.
        let sim = fixture_sim("test_minimal");
        let resident = json!({"resident": 3});
        assert_eq!(ask(&sim, "medkit_preview", &resident), json!(0.0));
        assert_eq!(ask(&sim, "antirad_preview", &resident), json!(0.0));
        assert_eq!(ask(&sim, "revive_cost", &resident), json!(null));
        assert_eq!(
            ask(&sim, "xp_progress", &resident),
            json!({"level": 1, "xp": 0, "current": 0, "next": 100})
        );
        assert_eq!(
            ask(&sim, "resident_rarity", &resident),
            json!("test:common")
        );
        assert_eq!(ask(&sim, "training_status", &resident), json!(null));
        let unknown = json!({"resident": 99});
        assert_eq!(ask(&sim, "medkit_preview", &unknown), json!(null));
        assert_eq!(ask(&sim, "xp_progress", &unknown), json!(null));
        // Fallen resident 3 of the phase 2 fixture, level 1: 150 cells.
        let sim = crate::residents::tests::phase_two_sim();
        assert_eq!(ask(&sim, "revive_cost", &resident), json!(150.0));
    }

    #[test]
    fn every_listed_query_answers() {
        let sim = with_generator();
        for name in QUERY_NAMES {
            let args = match name {
                "elevator_cost"
                | "room_placements"
                | "elevator_placements"
                | "elevator_build_options"
                | "inventory"
                | "inventory_capacity"
                | "available_quests"
                | "quest_slots"
                | "objectives"
                | "objective_reroll_delay"
                | "achievements"
                | "notification_forecast"
                | "salon_cost"
                | "exploration_refusal" => json!({}),
                "robot_status" => json!({"robot": 1}),
                "is_quest_available" | "quest_record" => json!({"quest": "test:first"}),
                "critical_window" => json!({"team": 1, "resident": 3}),
                "accelerator_cost" => json!({"target": {"expedition": 3}}),
                "equip_preview" => json!({"resident": 3, "item": 1}),
                "equip_candidates" => json!({"item": 1}),
                "build_cost" | "is_room_unlocked" | "is_room_buildable" | "room_build_options" => {
                    json!({"def": "test:generator"})
                }
                "effective_aptitude" => json!({"resident": 3, "aptitude": "test:vigor"}),
                "storage_capacity" => json!({"resource": "test:food"}),
                "text" => json!({"language": "en", "key": "resource.food.name"}),
                "texts" => json!({"language": "en"}),
                "default_shelter_name" => json!({"seed": 4}),
                "is_valid_shelter_name" => json!({"name": "Cairn"}),
                "resident_max_health"
                | "assignment_options"
                | "medkit_preview"
                | "antirad_preview"
                | "revive_cost"
                | "xp_progress"
                | "resident_rarity"
                | "training_status"
                | "expedition_journal"
                | "departure_check"
                | "recall_duration" => json!({"resident": 3}),
                "expedition_risk" => json!({"resident": 3, "medkits": 0, "antirads": 0}),
                "quest_risk" => json!({"quest": "test:first", "team": [3], "medkits": 0}),
                "cycle_preview" | "aptitude_fit" | "swap_preview" => {
                    json!({"room": 9, "resident": 3})
                }
                _ => json!({"room": 9}),
            };
            assert!(
                run(name, &args, sim.registry(), Some(sim.state())).is_ok(),
                "{name}"
            );
        }
    }
}
