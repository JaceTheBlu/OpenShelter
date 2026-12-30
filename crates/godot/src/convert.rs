//! Conversions between the core types, their JSON form and the Godot values.
//!
//! Commands and events go through their `serde` form (docs/ARCHITECTURE.md § 6): a
//! `Dictionary` becomes a [`serde_json::Value`] tree (no JSON text), then a `Command`.
//! Quantities shown to the player are converted for the display: `Milli` becomes a float
//! in units, `Ms` an integer of milliseconds. Contains no game rule.

use godot::builtin::{GString, StringName, VarArray, VarDictionary, Variant, VariantType};
use godot::meta::ToGodot;
use openshelter_core::error::DataError;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, GameState, SimEvent};
use serde_json::{Map, Number, Value};

use crate::session::BridgeError;

/// Milli-units in one unit (docs/ARCHITECTURE.md § 3.7).
const MILLIS_PER_UNIT: f64 = 1_000.0;

// --- Core <-> JSON (plain Rust, tested by `cargo test`) ---

/// Reads a core `Command` from its JSON form (`{"type": "build_room", …}`).
///
/// # Errors
/// [`BridgeError::MalformedCommand`] if `value` is not a valid command.
pub fn command_from_json(value: Value) -> Result<Command, BridgeError> {
    serde_json::from_value(value).map_err(|error| BridgeError::MalformedCommand {
        message: error.to_string(),
    })
}

/// JSON form of an event (`{"type": "room_built", "room": 12}`).
///
/// # Errors
/// [`BridgeError::Internal`] if the event cannot be serialized (never expected: events only
/// hold integers, strings and identifiers).
pub fn event_to_json(event: &SimEvent) -> Result<Value, BridgeError> {
    serde_json::to_value(event).map_err(|error| BridgeError::Internal {
        message: error.to_string(),
    })
}

/// Snapshot of `state` for the display: `{"time_ms": int, "stocks": {id: float units}}`.
#[must_use]
pub fn snapshot_to_json(state: &GameState) -> Value {
    let stocks: Map<String, Value> = state
        .stocks()
        .map(|(resource, stock)| (resource.as_str().to_owned(), units_to_json(stock)))
        .collect();
    let mut snapshot = Map::new();
    snapshot.insert("time_ms".to_owned(), Value::from(ms_to_godot(state.time())));
    snapshot.insert("stocks".to_owned(), Value::Object(stocks));
    Value::Object(snapshot)
}

/// A pack loading error for the display: `{"file", "field", "message"}`.
#[must_use]
pub fn data_error_to_json(error: &DataError) -> Value {
    let mut entry = Map::new();
    entry.insert("file".to_owned(), Value::from(error.file.clone()));
    entry.insert("field".to_owned(), Value::from(error.field.clone()));
    entry.insert("message".to_owned(), Value::from(error.kind.to_string()));
    Value::Object(entry)
}

/// A quantity in units, for the display (`Milli(2500)` gives `2.5`).
#[must_use]
pub fn milli_to_units(quantity: Milli) -> f64 {
    // Display only: an `i64` of milli-units is exact in an `f64` up to 2^53 (9 billion
    // units), far above any stock.
    #[allow(clippy::cast_precision_loss)]
    let millis = quantity.as_millis() as f64;
    millis / MILLIS_PER_UNIT
}

/// A duration for Godot, in milliseconds; saturates at `i64::MAX` (292 million years).
#[must_use]
pub fn ms_to_godot(duration: Ms) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// A duration received from Godot, in milliseconds.
///
/// # Errors
/// [`BridgeError::InvalidArgument`] if `millis` is negative.
pub fn ms_from_godot(millis: i64) -> Result<Ms, BridgeError> {
    u64::try_from(millis)
        .map(Ms::from_millis)
        .map_err(|_| BridgeError::InvalidArgument {
            message: format!("duration {millis} ms is negative"),
        })
}

/// A seed received from Godot: the 64 bits of the integer, so every `int` is a valid seed.
#[must_use]
pub const fn seed_from_godot(seed: i64) -> u64 {
    seed.cast_unsigned()
}

fn units_to_json(quantity: Milli) -> Value {
    Number::from_f64(milli_to_units(quantity)).map_or(Value::Null, Value::Number)
}

// --- JSON <-> Godot values (need the engine: tested by GUT) ---

/// Converts a Godot value (`null`, `bool`, `int`, `float`, `String`, `StringName`, `Array`,
/// `Dictionary` with text keys) into JSON.
///
/// # Errors
/// [`BridgeError::MalformedCommand`] for any other type, a non-text key or a non-finite float.
pub fn variant_to_json(value: &Variant) -> Result<Value, BridgeError> {
    match value.get_type() {
        VariantType::NIL => Ok(Value::Null),
        VariantType::BOOL => Ok(Value::Bool(value.to::<bool>())),
        VariantType::INT => Ok(Value::from(value.to::<i64>())),
        VariantType::FLOAT => Number::from_f64(value.to::<f64>())
            .map(Value::Number)
            .ok_or_else(|| malformed("a float is not finite")),
        VariantType::STRING => Ok(Value::String(value.to::<GString>().to_string())),
        VariantType::STRING_NAME => Ok(Value::String(value.to::<StringName>().to_string())),
        VariantType::ARRAY => value
            .to::<VarArray>()
            .iter_shared()
            .map(|item| variant_to_json(&item))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        VariantType::DICTIONARY => dictionary_to_json(&value.to::<VarDictionary>()),
        other => Err(malformed(&format!("type {other:?} is not accepted"))),
    }
}

/// Converts a Godot `Dictionary` with text keys into a JSON object.
///
/// # Errors
/// [`BridgeError::MalformedCommand`] if a key is not text or a value cannot be converted.
pub fn dictionary_to_json(dictionary: &VarDictionary) -> Result<Value, BridgeError> {
    let mut object = Map::new();
    for (key, item) in dictionary.iter_shared() {
        let key = match key.get_type() {
            VariantType::STRING => key.to::<GString>().to_string(),
            VariantType::STRING_NAME => key.to::<StringName>().to_string(),
            _ => return Err(malformed("a dictionary key is not text")),
        };
        object.insert(key, variant_to_json(&item)?);
    }
    Ok(Value::Object(object))
}

/// Converts JSON into a Godot value: integers that fit an `i64` become `int`, other numbers
/// `float`, objects `Dictionary`, arrays `Array`.
#[must_use]
pub fn json_to_variant(value: &Value) -> Variant {
    match value {
        Value::Null => Variant::nil(),
        Value::Bool(flag) => flag.to_variant(),
        Value::Number(number) => number.as_i64().map_or_else(
            || number.as_f64().unwrap_or(f64::NAN).to_variant(),
            |integer| integer.to_variant(),
        ),
        Value::String(text) => GString::from(text.as_str()).to_variant(),
        Value::Array(items) => items
            .iter()
            .map(json_to_variant)
            .collect::<VarArray>()
            .to_variant(),
        Value::Object(object) => json_to_dictionary(object).to_variant(),
    }
}

/// Converts a JSON object into a Godot `Dictionary` with `String` keys.
#[must_use]
pub fn json_to_dictionary(object: &Map<String, Value>) -> VarDictionary {
    let mut dictionary = VarDictionary::new();
    for (key, item) in object {
        dictionary.set(
            &GString::from(key.as_str()).to_variant(),
            &json_to_variant(item),
        );
    }
    dictionary
}

fn malformed(message: &str) -> BridgeError {
    BridgeError::MalformedCommand {
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use openshelter_core::ids::ContentId;
    use serde_json::json;

    use super::*;

    #[test]
    fn milli_is_shown_in_units() {
        assert!((milli_to_units(Milli::from_millis(2_500)) - 2.5).abs() < f64::EPSILON);
        assert!((milli_to_units(Milli::from_millis(-1)) + 0.001).abs() < f64::EPSILON);
        assert!(milli_to_units(Milli::ZERO).abs() < f64::EPSILON);
    }

    #[test]
    fn durations_are_whole_milliseconds() {
        assert_eq!(ms_to_godot(Ms::from_millis(1_500)), 1_500);
        assert_eq!(ms_to_godot(Ms::from_millis(u64::MAX)), i64::MAX);
        assert_eq!(ms_from_godot(250), Ok(Ms::from_millis(250)));
        assert_eq!(ms_from_godot(-1).unwrap_err().code(), "invalid_argument");
    }

    #[test]
    fn every_godot_int_is_a_seed() {
        assert_eq!(seed_from_godot(42), 42);
        assert_eq!(seed_from_godot(-1), u64::MAX);
    }

    #[test]
    fn command_is_read_from_its_json_form() {
        let command = command_from_json(
            json!({"type": "test_adjust_stock", "resource": "test:food", "amount": -2000}),
        )
        .unwrap();
        assert_eq!(
            command,
            Command::TestAdjustStock {
                resource: ContentId::parse("test:food").unwrap(),
                amount: Milli::from_millis(-2_000),
            }
        );
    }

    #[test]
    fn malformed_command_gives_its_code() {
        for value in [
            json!({"type": "test_adjust_stock", "resource": "test:food"}),
            json!({"type": "test_adjust_stock", "resource": "test:food", "amount": 1.5}),
            json!({"type": "test_adjust_stock", "resource": "test:food", "amount": 1, "x": 0}),
            json!("test_adjust_stock"),
        ] {
            assert_eq!(
                command_from_json(value.clone()).unwrap_err().code(),
                "malformed_command",
                "{value}"
            );
        }
    }

    #[test]
    fn event_keeps_its_serde_form() {
        let event = SimEvent::TestStockAdjusted {
            resource: ContentId::parse("test:food").unwrap(),
            amount: Milli::from_millis(5_000),
        };
        assert_eq!(
            event_to_json(&event).unwrap(),
            json!({"type": "test_stock_adjusted", "resource": "test:food", "amount": 5000})
        );
    }

    #[test]
    fn data_error_lists_file_field_and_message() {
        let error = DataError {
            file: "test/pack.json".to_owned(),
            field: "-".to_owned(),
            kind: openshelter_core::error::DataErrorKind::MissingManifest,
        };
        assert_eq!(
            data_error_to_json(&error),
            json!({"file": "test/pack.json", "field": "-", "message": "no pack.json manifest"})
        );
    }
}
