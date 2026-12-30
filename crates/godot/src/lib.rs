//! GDExtension bridge between the OpenShelter core and Godot.
//!
//! Contains no game rule: it only converts and forwards (docs/ARCHITECTURE.md § 6). The
//! Godot types stay in [`bridge`] and [`convert`]; [`session`] is plain Rust, tested
//! without the engine.

pub mod bridge;
pub mod convert;
pub mod session;

use godot::init::{ExtensionLibrary, gdextension};

/// Entry point of the extension (symbol `gdext_rust_init`, see `godot/openshelter.gdextension`).
struct OpenShelterExtension;

// SAFETY: required by godot-rust for every extension. The default safeguard level is kept
// (no `safeguards-*-disengaged` feature) and the bridge holds no raw pointer.
#[gdextension]
unsafe impl ExtensionLibrary for OpenShelterExtension {}
