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

pub mod constants;
pub mod data;
pub mod error;
pub mod ids;
pub mod rng;
pub mod units;
