//! Service robots (GAME_RULES § 12.2).

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, RobotId};
use crate::units::{Milli, Ms};

/// Where a robot is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RobotPlace {
    /// Stored, out of the way.
    Idle,
    /// Serving a floor; one robot per floor.
    Floor {
        /// The floor.
        floor: u8,
    },
    /// Gathering outside.
    Exploring {
        /// Game time of the departure.
        started: Ms,
        /// Rounds played.
        rounds: u32,
        /// Currency picked up.
        cells: Milli,
        /// Going out or coming back.
        phase: RobotPhase,
    },
    /// Destroyed until repaired.
    Broken,
}

/// Where the exploration of a robot is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum RobotPhase {
    /// Outside, one round after the other.
    Outbound,
    /// Coming back; no more round.
    Returning {
        /// Game time of the arrival.
        arrives_at: Ms,
    },
}

/// A service robot of the shelter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Robot {
    pub(crate) id: RobotId,
    pub(crate) def: ContentId,
    pub(crate) health: Milli,
    pub(crate) place: RobotPlace,
}

impl Robot {
    /// Identifier of the instance.
    #[must_use]
    pub const fn id(&self) -> RobotId {
        self.id
    }

    /// Robot type.
    #[must_use]
    pub const fn def(&self) -> &ContentId {
        &self.def
    }

    /// Health left.
    #[must_use]
    pub const fn health(&self) -> Milli {
        self.health
    }

    /// Where it is.
    #[must_use]
    pub const fn place(&self) -> RobotPlace {
        self.place
    }

    /// The floor it serves, if it serves one.
    #[must_use]
    pub const fn floor(&self) -> Option<u8> {
        match self.place {
            RobotPlace::Floor { floor } => Some(floor),
            _ => None,
        }
    }
}
