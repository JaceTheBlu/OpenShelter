//! Test helpers: fixture packs, simulations and unit shortcuts (docs/CONVENTIONS.md § 6.1).
//!
//! Compiled only for the tests and with the `test-support` feature, never in a release.
// Test helpers panic on a broken fixture: that is the expected failure of a test.
#![allow(clippy::expect_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::NewGameOptions;
use crate::data::{Registry, load_packs};
use crate::ids::ContentId;
use crate::simulation::Simulation;
use crate::units::Milli;

/// Seed of the simulations built by [`fixture_sim`].
pub const FIXTURE_SEED: u64 = 42;

/// Directory of the fixture `name` (`crates/core/tests/fixtures/packs/<name>`).
#[must_use]
pub fn fixture_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/packs")
        .join(name)
}

/// Loads the fixture `name`.
///
/// # Panics
/// Panics with the list of errors if the fixture is invalid.
#[must_use]
pub fn fixture_registry(name: &str) -> Arc<Registry> {
    match load_packs(&fixture_dir(name)) {
        Ok(loaded) => Arc::new(loaded.registry),
        Err(errors) => panic!("fixture `{name}` is invalid: {errors:#?}"),
    }
}

/// New game on the fixture `name`, with the seed [`FIXTURE_SEED`].
///
/// # Panics
/// Panics if the fixture is invalid.
#[must_use]
pub fn fixture_sim(name: &str) -> Simulation {
    Simulation::new_game(
        fixture_registry(name),
        FIXTURE_SEED,
        NewGameOptions::default(),
    )
    .expect("new game")
}

/// Whole units as a quantity (`units(3)` is 3 000 milli-units).
#[must_use]
pub const fn units(units: i64) -> Milli {
    Milli::from_units(units)
}

/// Complete content identifier.
///
/// # Panics
/// Panics if `text` is not a valid `pack_id:thing_id`.
#[must_use]
pub fn id(text: &str) -> ContentId {
    ContentId::parse(text).expect("valid identifier")
}
