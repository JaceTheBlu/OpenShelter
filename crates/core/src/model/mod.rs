//! Instances of a game: the grid, the rooms, the elevators, the residents
//! (docs/ARCHITECTURE.md § 4.3).
//!
//! An instance holds the identifier of its definition and its own state; it never copies
//! the values of its definition.

mod elevator;
mod grid;
mod resident;
mod room;

pub use elevator::Elevator;
pub use grid::{Cell, Grid, Occupant};
pub use resident::{Resident, Sex};
pub use room::{MAX_MODULES, MODULE_COLUMNS, Room, RoomState};
