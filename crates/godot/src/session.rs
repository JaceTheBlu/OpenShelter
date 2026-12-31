//! `Session`: the bridge state and its operations, in plain Rust (no Godot type).
//!
//! [`crate::bridge::SimulationBridge`] only converts Godot values and calls a `Session`
//! through [`guarded`]. Keeping this part free of Godot types lets `cargo test` exercise
//! every operation without the engine. Contains no game rule: it calls the public API of
//! the core (docs/ARCHITECTURE.md § 3.1).

use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;

use openshelter_core::Simulation;
use openshelter_core::data::{self, Registry};
use openshelter_core::error::{CommandError, DataError, DataWarning, SaveError};
use openshelter_core::save;
use openshelter_core::units::Ms;
use serde_json::Value;
use thiserror::Error;

use crate::convert;

/// Why a bridge operation did not happen. Each variant has a stable code ([`BridgeError::code`]).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BridgeError {
    /// No pack is loaded: `load_packs` was not called or failed.
    #[error("no pack is loaded")]
    NoPacks,
    /// No game is running: `new_game` was not called.
    #[error("no game is running")]
    NoGame,
    /// The command is not a valid serialization of a core `Command`.
    #[error("malformed command: {message}")]
    MalformedCommand {
        /// What is wrong.
        message: String,
    },
    /// An argument is out of its range (a negative duration).
    #[error("invalid argument: {message}")]
    InvalidArgument {
        /// What is wrong.
        message: String,
    },
    /// The core refused the command.
    #[error(transparent)]
    Command(#[from] CommandError),
    /// The save cannot be read or resumed.
    #[error(transparent)]
    Save(#[from] SaveError),
    /// A panic was caught; the running game was discarded.
    #[error("internal error: {message}")]
    Internal {
        /// Message of the panic, or what failed.
        message: String,
    },
}

impl BridgeError {
    /// Stable `snake_case` code, translated by the interface (`error.<code>`).
    ///
    /// A refused command gives the code of the core ([`CommandError::code`]).
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match *self {
            Self::NoPacks => "no_packs",
            Self::NoGame => "no_game",
            Self::MalformedCommand { .. } => "malformed_command",
            Self::InvalidArgument { .. } => "invalid_argument",
            Self::Command(ref error) => error.code(),
            Self::Save(ref error) => error.code(),
            Self::Internal { .. } => "internal_error",
        }
    }
}

/// Result of [`Session::load_packs`].
#[derive(Debug, Clone, Default)]
pub struct LoadReport {
    /// Every problem that prevents loading; empty if the packs are loaded.
    pub errors: Vec<DataError>,
    /// Problems that do not prevent the game from starting (missing translations).
    pub warnings: Vec<DataWarning>,
}

/// Loaded content and running game of one `SimulationBridge`.
#[derive(Debug, Default)]
pub struct Session {
    registry: Option<Arc<Registry>>,
    simulation: Option<Simulation>,
}

impl Session {
    /// Loads every pack of directory `root`. Ends the running game, if any.
    ///
    /// On failure, no content stays loaded and the report lists every error.
    pub fn load_packs(&mut self, root: &Path) -> LoadReport {
        self.simulation = None;
        match data::load_packs(root) {
            Ok(loaded) => {
                self.registry = Some(Arc::new(loaded.registry));
                LoadReport {
                    errors: Vec::new(),
                    warnings: loaded.warnings,
                }
            }
            Err(errors) => {
                self.registry = None;
                LoadReport {
                    errors,
                    warnings: Vec::new(),
                }
            }
        }
    }

    /// Starts a new game with the loaded content and `seed`, replacing the running one.
    ///
    /// # Errors
    /// [`BridgeError::NoPacks`] if no content is loaded.
    pub fn new_game(&mut self, seed: u64) -> Result<(), BridgeError> {
        let registry = self.registry.clone().ok_or(BridgeError::NoPacks)?;
        let simulation =
            Simulation::new_game(registry, seed).map_err(|error| BridgeError::Internal {
                message: error.to_string(),
            })?;
        self.simulation = Some(simulation);
        Ok(())
    }

    /// Advances the running game by `delta`.
    ///
    /// # Errors
    /// [`BridgeError::NoGame`] if no game is running.
    pub fn advance(&mut self, delta: Ms) -> Result<(), BridgeError> {
        self.simulation_mut()?.advance(delta);
        Ok(())
    }

    /// Applies `command`, the JSON form of a core `Command`.
    ///
    /// # Errors
    /// [`BridgeError::MalformedCommand`] if `command` is not a valid command,
    /// [`BridgeError::Command`] if the core refuses it, [`BridgeError::NoGame`] if no game
    /// is running.
    pub fn apply(&mut self, command: Value) -> Result<(), BridgeError> {
        let simulation = self.simulation_mut()?;
        let command = convert::command_from_json(command)?;
        simulation.apply(command)?;
        Ok(())
    }

    /// JSON text of a save of the running game (docs/ARCHITECTURE.md § 5).
    ///
    /// # Errors
    /// [`BridgeError::NoGame`] if no game is running, [`BridgeError::Save`] if it cannot be
    /// serialized.
    pub fn save(&self) -> Result<String, BridgeError> {
        let simulation = self.simulation.as_ref().ok_or(BridgeError::NoGame)?;
        Ok(save::to_json(&simulation.to_save())?)
    }

    /// Resumes the game saved in `text` with the loaded content, replacing the running one.
    /// On failure the running game is kept.
    ///
    /// # Errors
    /// [`BridgeError::NoPacks`] if no content is loaded, [`BridgeError::Save`] if the save
    /// cannot be read or does not match the loaded packs.
    pub fn load_save(&mut self, text: &str) -> Result<(), BridgeError> {
        let registry = self.registry.clone().ok_or(BridgeError::NoPacks)?;
        let file = save::from_json(text)?;
        self.simulation = Some(Simulation::from_save(registry, file)?);
        Ok(())
    }

    /// Returns the events produced since the last call, in JSON form, and forgets them.
    ///
    /// # Errors
    /// [`BridgeError::NoGame`] if no game is running.
    pub fn drain_events(&mut self) -> Result<Vec<Value>, BridgeError> {
        self.simulation_mut()?
            .drain_events()
            .iter()
            .map(convert::event_to_json)
            .collect()
    }

    /// Snapshot of the running game for the display (docs/ARCHITECTURE.md § 6).
    ///
    /// # Errors
    /// [`BridgeError::NoGame`] if no game is running.
    pub fn snapshot(&self) -> Result<Value, BridgeError> {
        let simulation = self.simulation.as_ref().ok_or(BridgeError::NoGame)?;
        Ok(convert::snapshot_to_json(simulation.state()))
    }

    /// `true` if a game is running.
    #[must_use]
    pub const fn has_game(&self) -> bool {
        self.simulation.is_some()
    }

    fn simulation_mut(&mut self) -> Result<&mut Simulation, BridgeError> {
        self.simulation.as_mut().ok_or(BridgeError::NoGame)
    }
}

/// Runs `operation` on `session` and turns a panic into [`BridgeError::Internal`].
///
/// No panic crosses the bridge (CLAUDE.md § 2, rule 5). After a panic the running game may
/// be half-modified, so it is discarded; the loaded content is kept.
///
/// # Errors
/// The error of `operation`, or [`BridgeError::Internal`] if it panicked.
pub fn guarded<T>(
    session: &mut Session,
    operation: impl FnOnce(&mut Session) -> Result<T, BridgeError>,
) -> Result<T, BridgeError> {
    match panic::catch_unwind(AssertUnwindSafe(|| operation(session))) {
        Ok(result) => result,
        Err(payload) => {
            session.simulation = None;
            Err(BridgeError::Internal {
                message: panic_message(payload.as_ref()),
            })
        }
    }
}

/// Text of a panic payload (`panic!` gives a `&str` or a `String`).
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "unknown panic".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::json;

    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../core/tests/fixtures/packs")
            .join(name)
    }

    fn running_session() -> Session {
        let mut session = Session::default();
        let report = session.load_packs(&fixture("test_minimal"));
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        session.new_game(42).unwrap();
        session
    }

    #[test]
    fn operations_without_a_game_are_refused() {
        let mut session = Session::default();
        assert_eq!(session.new_game(1), Err(BridgeError::NoPacks));
        assert_eq!(
            session.advance(Ms::from_millis(100)),
            Err(BridgeError::NoGame)
        );
        assert_eq!(session.apply(json!({})), Err(BridgeError::NoGame));
        assert_eq!(session.drain_events(), Err(BridgeError::NoGame));
        assert_eq!(session.snapshot(), Err(BridgeError::NoGame));
    }

    #[test]
    fn saved_game_loads_back_in_another_session() {
        let mut session = running_session();
        session.advance(Ms::from_millis(5_000)).unwrap();
        let text = session.save().unwrap();
        let mut other = Session::default();
        assert_eq!(other.load_save(&text), Err(BridgeError::NoPacks));
        other.load_packs(&fixture("test_minimal"));
        other.load_save(&text).unwrap();
        assert_eq!(other.snapshot().unwrap(), session.snapshot().unwrap());
        assert_eq!(other.snapshot().unwrap()["time_ms"], json!(5000));
    }

    #[test]
    fn invalid_save_is_refused_and_the_game_is_kept() {
        let mut session = running_session();
        assert_eq!(Session::default().save(), Err(BridgeError::NoGame));
        let error = session.load_save("{").unwrap_err();
        assert_eq!(error.code(), "invalid_save");
        let error = session.load_save(r#"{"save_version": 99}"#).unwrap_err();
        assert_eq!(error.code(), "save_from_future_version");
        assert!(session.has_game());
    }

    #[test]
    fn invalid_packs_are_reported_and_nothing_stays_loaded() {
        let mut session = running_session();
        let report = session.load_packs(&fixture("invalid_json"));
        assert_ne!(report.errors.len(), 0);
        assert!(!session.has_game());
        assert_eq!(session.new_game(1), Err(BridgeError::NoPacks));
    }

    #[test]
    fn new_game_then_one_second_gives_the_expected_snapshot() {
        let mut session = running_session();
        session.advance(Ms::from_millis(1_000)).unwrap();
        // test_minimal: starting stocks 50 of power, water and food, 1000 cells; in 1 s,
        // 6 residents × 3 per hour eat and drink 18 000 × 1 000 / 3 600 000 = 5 milli-units.
        assert_eq!(
            session.snapshot().unwrap(),
            json!({
                "time_ms": 1000,
                "stocks": {"test:cells": 1000.0, "test:food": 49.995, "test:power": 50.0, "test:water": 49.995}
            })
        );
    }

    #[test]
    fn malformed_command_is_refused_without_a_panic() {
        let mut session = running_session();
        for command in [
            json!({}),
            json!({"type": "nothing"}),
            json!({"type": "test_adjust_stock", "resource": "food", "amount": 1}),
            json!([1, 2]),
            json!(null),
        ] {
            let error = guarded(&mut session, |s| s.apply(command.clone())).unwrap_err();
            assert_eq!(error.code(), "malformed_command", "{command}");
        }
        assert!(session.has_game());
    }

    #[test]
    fn valid_command_changes_the_state_and_produces_an_event() {
        let mut session = running_session();
        let command = json!({"type": "test_adjust_stock", "resource": "test:food", "amount": 2500});
        session.apply(command).unwrap();
        assert_eq!(
            session.snapshot().unwrap()["stocks"]["test:food"],
            json!(52.5)
        );
        assert_eq!(
            session.drain_events().unwrap(),
            [json!({"type": "test_stock_adjusted", "resource": "test:food", "amount": 2500})]
        );
        assert_eq!(session.drain_events().unwrap(), Vec::<Value>::new());
    }

    #[test]
    fn refused_command_gives_the_code_of_the_core() {
        let mut session = running_session();
        let command = json!({"type": "test_adjust_stock", "resource": "test:gold", "amount": 1});
        assert_eq!(
            session.apply(command).unwrap_err().code(),
            "unknown_resource"
        );
    }

    #[test]
    fn panic_is_caught_and_discards_the_game() {
        let mut session = running_session();
        let result: Result<(), BridgeError> = guarded(&mut session, |_| panic!("boom"));
        assert_eq!(
            result,
            Err(BridgeError::Internal {
                message: "boom".to_owned()
            })
        );
        assert!(!session.has_game());
        // The content stays loaded: a new game can start.
        session.new_game(7).unwrap();
    }

    #[test]
    fn formatted_panic_message_is_kept() {
        let mut session = Session::default();
        let value = 3;
        let result: Result<(), BridgeError> = guarded(&mut session, |_| panic!("value {value}"));
        assert_eq!(result.unwrap_err().to_string(), "internal error: value 3");
    }
}
