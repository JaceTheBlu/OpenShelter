//! Saved games: the `SaveFile` and its JSON form (docs/ARCHITECTURE.md § 5).
//!
//! The core never touches the disk for the saves: it turns a game into JSON text and back;
//! Godot writes the text (`godot/platform/save_storage.gd`).

use serde::{Deserialize, Serialize};

use crate::rng::SimRng;
use crate::state::GameState;

mod codec;
mod migrations;

pub use codec::{from_json, to_json};

/// Version of the save format written by this engine. A change of `GameState` raises it by
/// one and adds a migration (`save/migrations.rs`).
pub const SAVE_VERSION: u32 = 4;

/// A saved game: what [`crate::Simulation::from_save`] needs to resume it exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveFile {
    /// Version of the save format ([`SAVE_VERSION`] when written).
    pub save_version: u32,
    /// Packs loaded when the game was saved, in load order.
    pub packs: Vec<PackRef>,
    /// Random generator: its seed and position.
    pub rng: SimRng,
    /// State of the game (its cache is rebuilt at load time).
    pub state: GameState,
}

/// A pack a saved game was played with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackRef {
    /// Identifier of the pack.
    pub id: String,
    /// Version of the pack (`MAJOR.MINOR.PATCH`).
    pub version: String,
}
