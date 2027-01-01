//! JSON form of the phase 5 values (GAME_RULES § 12): robots, crates, objectives,
//! achievements, visitor, calendar and seasons (docs/ARCHITECTURE.md § 6).
//!
//! Plain Rust (no Godot type), tested by `cargo test`. Every computed value comes from a query
//! of the core or from an accessor: this module contains no game rule.

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::ContentId;
use openshelter_core::model::{Robot, RobotPhase, RobotPlace};
use openshelter_core::queries;
use serde_json::{Map, Value};

use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::{amounts_to_json, optional, optional_units};

/// Adds to the header `mode`, `crates` (`{id: int}`), `objectives`, `achievements` (the
/// obtained ones), `visitor` (`null` or `{"room", "leaves_ms"}`), `calendar` (`null` or
/// `{"year", "month", "day"}`), `active_seasons` and `decor` (their decoration keys).
pub fn extend_header(state: &GameState, registry: &Registry, header: &mut Map<String, Value>) {
    header.insert(
        "mode".to_owned(),
        optional(queries::current_mode(state, registry).map(ContentId::as_str)),
    );
    let crates: Map<String, Value> = state
        .crates()
        .iter()
        .map(|(id, count)| (id.as_str().to_owned(), Value::from(*count)))
        .collect();
    header.insert("crates".to_owned(), Value::Object(crates));
    header.insert("objectives".to_owned(), objectives(state, registry));
    header.insert("achievements".to_owned(), ids(state.achievements().iter()));
    header.insert(
        "visitor".to_owned(),
        state.visitor().map_or(Value::Null, |visitor| {
            let mut entry = Map::new();
            entry.insert("room".to_owned(), Value::from(visitor.room().0));
            entry.insert(
                "leaves_ms".to_owned(),
                Value::from(ms_to_godot(visitor.leaves_at())),
            );
            Value::Object(entry)
        }),
    );
    header.insert(
        "calendar".to_owned(),
        state.calendar().map_or(Value::Null, |date| {
            let mut entry = Map::new();
            entry.insert("year".to_owned(), Value::from(date.year));
            entry.insert("month".to_owned(), Value::from(date.month));
            entry.insert("day".to_owned(), Value::from(date.day));
            Value::Object(entry)
        }),
    );
    header.insert(
        "active_seasons".to_owned(),
        ids(state.active_seasons().iter()),
    );
    let decor: Vec<Value> = state
        .active_seasons()
        .iter()
        .filter_map(|id| registry.season(id)?.decor.clone())
        .map(Value::from)
        .collect();
    header.insert("decor".to_owned(), Value::Array(decor));
}

fn ids<'a>(ids: impl Iterator<Item = &'a ContentId>) -> Value {
    ids.map(|id| Value::from(id.as_str())).collect()
}

/// The daily objectives: `[{"slot", "objective", "progress", "target", "complete", "reward"}]`
/// (`reward`: the resources it gives in this mode).
#[must_use]
pub fn objectives(state: &GameState, registry: &Registry) -> Value {
    queries::objective_statuses(state, registry)
        .into_iter()
        .map(|status| {
            let mut entry = Map::new();
            entry.insert("slot".to_owned(), Value::from(status.slot));
            entry.insert(
                "objective".to_owned(),
                optional(status.objective.as_ref().map(ContentId::as_str)),
            );
            entry.insert("progress".to_owned(), Value::from(status.progress));
            entry.insert("target".to_owned(), Value::from(status.target));
            entry.insert("complete".to_owned(), Value::from(status.complete));
            entry.insert("reward".to_owned(), amounts_to_json(&status.reward));
            Value::Object(entry)
        })
        .collect()
}

/// Every achievement: `[{"id", "progress", "target", "obtained", "reward"}]`.
#[must_use]
pub fn achievements(state: &GameState, registry: &Registry) -> Value {
    queries::achievement_statuses(state, registry)
        .into_iter()
        .map(|status| {
            let mut entry = Map::new();
            entry.insert("id".to_owned(), Value::from(status.id.as_str()));
            entry.insert("progress".to_owned(), Value::from(status.progress));
            entry.insert("target".to_owned(), Value::from(status.target));
            entry.insert("obtained".to_owned(), Value::from(status.obtained));
            entry.insert("reward".to_owned(), amounts_to_json(&status.reward));
            Value::Object(entry)
        })
        .collect()
}

/// A robot: `{"id", "def", "health", "place" ("idle" | "floor" | "exploring" | "returning" |
/// "broken"), "floor", "started_ms", "arrives_ms", "rounds", "cells"}`.
#[must_use]
pub fn robot_to_json(robot: &Robot) -> Value {
    let (mut floor, mut started, mut arrives) = (None, None, None);
    let (mut rounds, mut cells) = (None, None);
    let place = match robot.place() {
        RobotPlace::Idle => "idle",
        RobotPlace::Broken => "broken",
        RobotPlace::Floor { floor: served } => {
            floor = Some(served);
            "floor"
        }
        RobotPlace::Exploring {
            started: at,
            rounds: played,
            cells: found,
            phase,
        } => {
            started = Some(ms_to_godot(at));
            rounds = Some(played);
            cells = Some(found);
            match phase {
                RobotPhase::Outbound => "exploring",
                RobotPhase::Returning { arrives_at } => {
                    arrives = Some(ms_to_godot(arrives_at));
                    "returning"
                }
            }
        }
    };
    let mut entry = Map::new();
    entry.insert("id".to_owned(), Value::from(robot.id().0));
    entry.insert("def".to_owned(), Value::from(robot.def().as_str()));
    entry.insert("health".to_owned(), units_to_json(robot.health()));
    entry.insert("place".to_owned(), Value::from(place));
    entry.insert("floor".to_owned(), optional(floor));
    entry.insert("started_ms".to_owned(), optional(started));
    entry.insert("arrives_ms".to_owned(), optional(arrives));
    entry.insert("rounds".to_owned(), optional(rounds));
    entry.insert("cells".to_owned(), optional_units(cells));
    Value::Object(entry)
}

/// What can be done with a robot: `{"max_health", "repair_cost", "explores", "floors",
/// "store", "send", "recall", "repair", "returns_in_ms"}`; the four actions give the error
/// code of their command, `null` when it is accepted.
#[must_use]
pub fn robot_status_to_json(status: &queries::RobotStatus) -> Value {
    let code = |refusal: &Option<openshelter_core::error::CommandError>| {
        optional(
            refusal
                .as_ref()
                .map(openshelter_core::error::CommandError::code),
        )
    };
    let mut entry = Map::new();
    entry.insert("max_health".to_owned(), units_to_json(status.max_health));
    entry.insert("repair_cost".to_owned(), units_to_json(status.repair_cost));
    entry.insert("explores".to_owned(), Value::from(status.explores));
    entry.insert(
        "floors".to_owned(),
        status
            .floors
            .iter()
            .map(|floor| Value::from(*floor))
            .collect(),
    );
    entry.insert("store".to_owned(), code(&status.store));
    entry.insert("send".to_owned(), code(&status.send));
    entry.insert("recall".to_owned(), code(&status.recall));
    entry.insert("repair".to_owned(), code(&status.repair));
    entry.insert(
        "returns_in_ms".to_owned(),
        optional(status.returns_in.map(ms_to_godot)),
    );
    Value::Object(entry)
}

/// The notifications ahead: `[{"delay_ms", "kind", "subject"}]`; `subject` is the
/// identifier of a room, resident, team or robot, `null` without one.
#[must_use]
pub fn forecast_to_json(state: &GameState, registry: &Registry) -> Value {
    queries::notification_forecast(state, registry)
        .iter()
        .map(|forecast| {
            let mut entry = Map::new();
            entry.insert(
                "delay_ms".to_owned(),
                Value::from(ms_to_godot(forecast.delay)),
            );
            entry.insert("kind".to_owned(), Value::from(forecast.kind.name()));
            entry.insert(
                "subject".to_owned(),
                forecast.subject.map_or(Value::Null, subject),
            );
            Value::Object(entry)
        })
        .collect()
}

fn subject(subject: queries::ForecastSubject) -> Value {
    use queries::ForecastSubject as Subject;
    match subject {
        Subject::Room(id) => Value::from(id.0),
        Subject::Resident(id) => Value::from(id.0),
        Subject::Team(id) => Value::from(id.0),
        Subject::Robot(id) => Value::from(id.0),
    }
}
