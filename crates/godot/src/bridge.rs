//! `SimulationBridge`: the only class the extension exposes to Godot (docs/ARCHITECTURE.md § 6).
//!
//! Each method converts its Godot arguments, calls the [`Session`] and converts the result,
//! all inside [`guarded`]: no panic crosses the bridge. Methods without a return value
//! report a failure with `push_error` (`godot_error!`). Contains no game rule.

use std::path::Path;

use godot::builtin::{GString, VarArray, VarDictionary};
use godot::global::{godot_error, godot_warn};
use godot::meta::ToGodot;
use godot::register::{GodotClass, godot_api};
use serde_json::{Map, Value};

use crate::convert;
use crate::session::{BridgeError, Session, guarded};

/// A running simulation, driven by `main.gd`.
#[derive(GodotClass)]
#[class(init, base = RefCounted)]
pub struct SimulationBridge {
    session: Session,
}

// `#[func]` arguments are received by value from Godot (`GString`, `Dictionary` are
// reference-counted handles), so taking them by reference is not possible here.
#[allow(clippy::needless_pass_by_value)]
#[godot_api]
impl SimulationBridge {
    /// Loads every pack of directory `path` (a file system path, not `res://`) and ends the
    /// running game. Returns the errors (`{"file", "field", "message"}`), empty if loaded.
    #[func]
    fn load_packs(&mut self, path: GString) -> VarArray {
        let result = guarded(&mut self.session, |session| {
            let report = session.load_packs(Path::new(&path.to_string()));
            for warning in &report.warnings {
                godot_warn!("{warning}");
            }
            Ok(report
                .errors
                .iter()
                .map(|error| convert::json_to_variant(&convert::data_error_to_json(error)))
                .collect::<VarArray>())
        });
        result.unwrap_or_else(|error| {
            let mut entry = Map::new();
            entry.insert("file".to_owned(), Value::from("-"));
            entry.insert("field".to_owned(), Value::from("-"));
            entry.insert("message".to_owned(), Value::from(error.to_string()));
            std::iter::once(convert::json_to_dictionary(&entry).to_variant()).collect()
        })
    }

    /// Starts a new game with the loaded packs in `mode` (`""`: the default mode) for the
    /// shelter `name` (`""`: one of the packs); every `int` is a valid seed. Returns `false`
    /// (the running game is kept) if it cannot.
    #[func]
    fn new_game(&mut self, seed: i64, mode: GString, name: GString) -> bool {
        let result = guarded(&mut self.session, |session| {
            session.new_game(
                convert::seed_from_godot(seed),
                &mode.to_string(),
                &name.to_string(),
            )
        });
        report("new_game", result).is_some()
    }

    /// Advances the running game by `delta_ms` milliseconds (not negative).
    #[func]
    fn advance(&mut self, delta_ms: i64) {
        let result = guarded(&mut self.session, |session| {
            session.advance(convert::ms_from_godot(delta_ms)?)
        });
        report("advance", result);
    }

    /// Applies a command (`{"type": "build_room", …}`): returns `{"ok": true}` or
    /// `{"ok": false, "error": "<code>"}`.
    #[func]
    fn apply(&mut self, command: VarDictionary) -> VarDictionary {
        let result = guarded(&mut self.session, |session| {
            session.apply(convert::dictionary_to_json(&command)?)
        });
        let mut answer = VarDictionary::new();
        answer.set(&"ok".to_variant(), &result.is_ok().to_variant());
        if let Err(error) = result {
            answer.set(&"error".to_variant(), &error.code().to_variant());
        }
        answer
    }

    /// JSON text of a save of the running game; empty if no game is running. The writing to
    /// disk is done by `platform/save_storage.gd`.
    #[func]
    fn save(&mut self) -> GString {
        let result = guarded(&mut self.session, |session| session.save());
        report("save", result).map_or_else(GString::new, |text| GString::from(text.as_str()))
    }

    /// Resumes the game saved in `text`: returns `{"ok": true}` or
    /// `{"ok": false, "error": "<code>"}`; on failure the running game is kept.
    #[func]
    fn load_save(&mut self, text: GString) -> VarDictionary {
        let result = guarded(&mut self.session, |session| {
            session.load_save(&text.to_string())
        });
        let mut answer = VarDictionary::new();
        answer.set(&"ok".to_variant(), &result.is_ok().to_variant());
        if let Err(error) = result {
            answer.set(&"error".to_variant(), &error.code().to_variant());
        }
        answer
    }

    /// Returns the events produced since the last call (`Dictionary` each), and forgets them.
    #[func]
    fn drain_events(&mut self) -> VarArray {
        let result = guarded(&mut self.session, |session| {
            Ok(session
                .drain_events()?
                .iter()
                .map(convert::json_to_variant)
                .collect::<VarArray>())
        });
        report("drain_events", result).unwrap_or_default()
    }

    /// Simulates `offline_ms` milliseconds spent away (offline progression) and returns the
    /// report (`{"duration_ms", "produced", "consumed", "deaths", "arrivals",
    /// "crafts_ready"}`); empty `Dictionary` if no game is running or the duration is
    /// negative.
    #[func]
    fn catch_up(&mut self, offline_ms: i64) -> VarDictionary {
        let result = guarded(&mut self.session, |session| {
            session.catch_up(convert::ms_from_godot(offline_ms)?)
        });
        report("catch_up", result).map_or_else(VarDictionary::new, |value| to_dictionary(&value))
    }

    /// Full snapshot of the running game (rooms, elevators, residents, incidents, stocks;
    /// docs/ARCHITECTURE.md § 6); empty `Dictionary` if no game is running. To call when a
    /// game starts or is loaded; then [`Self::get_changes`] each frame.
    #[func]
    fn get_snapshot(&mut self) -> VarDictionary {
        let result = guarded(&mut self.session, Session::snapshot);
        report("get_snapshot", result)
            .map_or_else(VarDictionary::new, |value| to_dictionary(&value))
    }

    /// Incremental snapshot: what changed since the last `get_snapshot` or `get_changes`,
    /// in the same format; empty `Dictionary` if no game is running.
    #[func]
    fn get_changes(&mut self) -> VarDictionary {
        let result = guarded(&mut self.session, Session::changes);
        report("get_changes", result).map_or_else(VarDictionary::new, |value| to_dictionary(&value))
    }

    /// Detail of room `room_id` for its panel; empty `Dictionary` if there is no such room
    /// or no game is running.
    #[func]
    fn get_room(&mut self, room_id: i64) -> VarDictionary {
        let result = guarded(&mut self.session, |session| session.room(room_id));
        report("get_room", result)
            .flatten()
            .map_or_else(VarDictionary::new, |value| to_dictionary(&value))
    }

    /// Runs the query `name` of the core with `args`: returns `{"ok": true, "value": …}` or
    /// `{"ok": false, "error": "<code>"}`.
    #[func]
    fn query(&mut self, name: GString, args: VarDictionary) -> VarDictionary {
        let result = guarded(&mut self.session, |session| {
            session.query(&name.to_string(), &convert::dictionary_to_json(&args)?)
        });
        let mut answer = VarDictionary::new();
        answer.set(&"ok".to_variant(), &result.is_ok().to_variant());
        match result {
            Ok(value) => answer.set(&"value".to_variant(), &convert::json_to_variant(&value)),
            Err(error) => answer.set(&"error".to_variant(), &error.code().to_variant()),
        }
        answer
    }

    /// Definitions of the loaded content for the interface (room types, resources,
    /// aptitudes, incidents, rules); empty `Dictionary` if no pack is loaded.
    #[func]
    fn get_definitions(&mut self) -> VarDictionary {
        let result = guarded(&mut self.session, |session| session.definitions());
        report("get_definitions", result)
            .map_or_else(VarDictionary::new, |value| to_dictionary(&value))
    }
}

/// A JSON object as a `Dictionary` (an empty one for any other value).
fn to_dictionary(value: &Value) -> VarDictionary {
    value
        .as_object()
        .map_or_else(VarDictionary::new, convert::json_to_dictionary)
}

/// Sends the error of `method` to the Godot output, and keeps the value of a success.
fn report<T>(method: &str, result: Result<T, BridgeError>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            godot_error!("SimulationBridge.{method}: {error}");
            None
        }
    }
}
