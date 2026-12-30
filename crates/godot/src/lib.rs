//! `GDExtension` bridge between the simulation core and Godot.
//!
//! Contains no game rule: it only converts and forwards. See `docs/ARCHITECTURE.md` § 6.

// Linked now so that the dependency graph is fixed; the bridge uses it from T0.11.
use openshelter_core as _;
