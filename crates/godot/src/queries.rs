//! `query(name, args)`: the read-only queries of the core for the interface
//! (docs/ARCHITECTURE.md § 3.10 and § 6).
//!
//! Each query reads its arguments from a JSON object, calls one function of the core and
//! converts its result. Plain Rust (no Godot type), tested by `cargo test`. Contains no game
//! rule: a value the core does not compute is not computed here either.

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::{ContentId, ResidentId, RoomId};
use openshelter_core::model::Cell;
use openshelter_core::queries;
use openshelter_core::units::Bp;
use serde_json::{Map, Value};

use crate::convert::units_to_json;
use crate::session::BridgeError;
use crate::snapshot::{optional, optional_units};

/// Names of the queries, in the order of docs/ARCHITECTURE.md § 6.
pub const QUERY_NAMES: [&str; 15] = [
    "build_cost",
    "is_room_unlocked",
    "elevator_cost",
    "upgrade_cost",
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
];

/// Runs the query `name` with `args` (a JSON object). `state` is `None` when no game is
/// running: only `elevator_cost` and `text` answer then.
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
        _ if QUERY_NAMES.contains(&name) => {
            game_query(name, args, registry, state.ok_or(BridgeError::NoGame)?)
        }
        _ => Err(BridgeError::UnknownQuery {
            name: name.to_owned(),
        }),
    }
}

/// The queries that need a running game.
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
        _ => room_query(name, args, registry, state),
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
        "destroy_refund" => optional_units(queries::destroy_refund(state, registry, room)),
        "room_capacity" => optional(queries::room_capacity(state, registry, room)),
        "rush_heat" => Value::from(queries::rush_heat(state, registry, room)),
        "rush_fail_chance" => {
            optional(queries::rush_fail_chance(state, registry, room).map(Bp::as_bp))
        }
        "rush_fail_percent" => optional(queries::rush_fail_percent(state, registry, room)),
        "generator_distance" => optional(state.generator_distance(room)),
        _ => {
            return Err(BridgeError::UnknownQuery {
                name: name.to_owned(),
            });
        }
    })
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
    fn every_listed_query_answers() {
        let sim = with_generator();
        for name in QUERY_NAMES {
            let args = match name {
                "elevator_cost" | "room_placements" | "elevator_placements" => json!({}),
                "build_cost" | "is_room_unlocked" => json!({"def": "test:generator"}),
                "effective_aptitude" => json!({"resident": 3, "aptitude": "test:vigor"}),
                "storage_capacity" => json!({"resource": "test:food"}),
                "text" => json!({"language": "en", "key": "resource.food.name"}),
                _ => json!({"room": 9}),
            };
            assert!(
                run(name, &args, sim.registry(), Some(sim.state())).is_ok(),
                "{name}"
            );
        }
    }
}
