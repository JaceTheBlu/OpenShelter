//! GDExtension bridge between the OpenShelter core and Godot.
//!
//! Contains no game rule: it only converts and forwards (docs/ARCHITECTURE.md § 6). The
//! Godot types stay in [`bridge`] and [`convert`]; [`session`], [`snapshot`], [`residents`],
//! [`tracker`], [`queries`], [`definitions`], [`outside`] and [`extras`] are plain Rust, tested without the engine.

pub mod bridge;
pub mod convert;
pub mod definitions;
#[cfg(test)]
mod equipment_tests;
pub mod extras;
#[cfg(test)]
mod extras_tests;
pub mod outside;
pub mod queries;
pub mod residents;
pub mod session;
pub mod snapshot;
pub mod tracker;

use godot::init::{ExtensionLibrary, gdextension};

/// Entry point of the extension (symbol `gdext_rust_init`, see `godot/openshelter.gdextension`).
struct OpenShelterExtension;

// SAFETY: required by godot-rust for every extension. The default safeguard level is kept
// (no `safeguards-*-disengaged` feature) and the bridge holds no raw pointer.
#[gdextension]
unsafe impl ExtensionLibrary for OpenShelterExtension {}
