//! An elevator: one cell that links a floor to the floors above and below (GAME_RULES § 1.1).

use serde::{Deserialize, Serialize};

use crate::ids::ElevatorId;

/// An elevator of the shelter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elevator {
    pub(crate) id: ElevatorId,
    pub(crate) floor: u8,
    pub(crate) column: u8,
}

impl Elevator {
    /// Identifier.
    #[must_use]
    pub const fn id(&self) -> ElevatorId {
        self.id
    }

    /// Floor.
    #[must_use]
    pub const fn floor(&self) -> u8 {
        self.floor
    }

    /// Column.
    #[must_use]
    pub const fn column(&self) -> u8 {
        self.column
    }
}
