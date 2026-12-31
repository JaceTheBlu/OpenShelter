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

    /// Starts a new game with the loaded packs; every `int` is a valid seed.
    #[func]
    fn new_game(&mut self, seed: i64) {
        let result = guarded(&mut self.session, |session| {
            session.new_game(convert::seed_from_godot(seed))
        });
        report("new_game", result);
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

    /// Snapshot of the running game: `{"time_ms": int, "stocks": {id: float}}`; empty
    /// `Dictionary` if no game is running.
    #[func]
    fn get_snapshot(&mut self) -> VarDictionary {
        let result = guarded(&mut self.session, |session| {
            let snapshot = session.snapshot()?;
            Ok(convert::json_to_variant(&snapshot).to::<VarDictionary>())
        });
        report("get_snapshot", result).unwrap_or_default()
    }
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
