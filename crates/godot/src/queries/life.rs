//! The queries about the life of one resident (phase 2): care, revival, level, rarity and
//! training (argument `resident`).

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::ResidentId;
use openshelter_core::queries;
use serde_json::{Map, Value};

use crate::convert::ms_to_godot;
use crate::snapshot::{optional, optional_units};

/// Answers one of the queries listed above; `name` is one of them.
pub(super) fn run(
    name: &str,
    resident: ResidentId,
    registry: &Registry,
    state: &GameState,
) -> Value {
    match name {
        "medkit_preview" => optional_units(queries::medkit_preview(state, registry, resident)),
        "antirad_preview" => optional_units(queries::antirad_preview(state, registry, resident)),
        "revive_cost" => optional_units(queries::revive_cost(state, registry, resident)),
        "xp_progress" => {
            queries::xp_progress(state, registry, resident).map_or(Value::Null, |progress| {
                let mut entry = Map::new();
                entry.insert("level".to_owned(), Value::from(progress.level));
                entry.insert("xp".to_owned(), Value::from(progress.xp));
                entry.insert("current".to_owned(), Value::from(progress.current));
                entry.insert("next".to_owned(), optional(progress.next));
                Value::Object(entry)
            })
        }
        "resident_rarity" => optional(
            queries::resident_rarity(state, registry, resident).map(|rarity| rarity.id.as_str()),
        ),
        _ => queries::training_status(state, registry, resident).map_or(Value::Null, |status| {
            let mut entry = Map::new();
            entry.insert("aptitude".to_owned(), Value::from(status.aptitude.as_str()));
            entry.insert("value".to_owned(), Value::from(status.value));
            entry.insert(
                "remaining_ms".to_owned(),
                optional(status.remaining.map(ms_to_godot)),
            );
            Value::Object(entry)
        }),
    }
}
