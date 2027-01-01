//! Deterministic simulation core of OpenShelter.
//!
//! This crate has no dependency on Godot. See `docs/ARCHITECTURE.md` § 3.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::pedantic)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo)]
#![deny(
    clippy::float_arithmetic,
    clippy::indexing_slicing,
    clippy::print_stdout
)]
// docs/CONVENTIONS.md § 3.9: the core writes nothing to the standard streams.
#![deny(clippy::print_stderr, clippy::dbg_macro)]

pub mod commands;
pub mod constants;
pub mod data;
pub mod error;
pub mod events;
pub mod ids;
pub mod model;
pub mod offline;
pub mod queries;
pub mod rng;
pub mod save;
pub mod simulation;
pub mod state;
mod systems;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod units;

pub use commands::{AcceleratorTarget, Command};
pub use events::SimEvent;
pub use simulation::{NewGameOptions, Simulation};
pub use state::GameState;
