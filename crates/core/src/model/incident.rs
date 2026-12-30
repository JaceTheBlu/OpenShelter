//! An incident in progress in a room: fire, pests, raiders (GAME_RULES § 6).
//!
//! The state holds at most one incident per room (`GameState::incidents`, by room).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, RoomId};
use crate::units::{Milli, Ms};

/// How an incident started (GAME_RULES § 6.1). A spread incident keeps the origin of the
/// incident it came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncidentOrigin {
    /// Drawn by the random check: at most one active at a time.
    Random,
    /// Started by a failed rush.
    Rush,
    /// Raiders, drawn by the raid check: at most one raid at a time.
    Raid,
}

/// Progress of a raid (GAME_RULES § 6.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raid {
    /// Health left to the entrance door, in milli-points; 0 once the raiders are inside.
    pub(crate) door: Milli,
    /// Rooms the raiders have been in, the current one included.
    pub(crate) visited: BTreeSet<RoomId>,
}

impl Raid {
    /// Health left to the entrance door; 0 once the raiders are inside.
    #[must_use]
    pub const fn door(&self) -> Milli {
        self.door
    }

    /// True once the door is destroyed.
    #[must_use]
    pub fn is_inside(&self) -> bool {
        self.door <= Milli::ZERO
    }

    /// Rooms the raiders have been in, the current one included.
    #[must_use]
    pub const fn visited(&self) -> &BTreeSet<RoomId> {
        &self.visited
    }
}

/// An incident in progress in a room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Incident {
    /// Incident type.
    pub(crate) def: ContentId,
    /// How it started.
    pub(crate) origin: IncidentOrigin,
    /// Health left, in milli-points (`health × modules` at the start, GAME_RULES § 6.2).
    pub(crate) health: Milli,
    /// Game time at which it started in this room (the spreading and moving delays count
    /// from it; for raiders, from the destruction of the door in the entrance).
    pub(crate) started: Ms,
    /// True once it has spread to the adjacent rooms (it spreads only once).
    pub(crate) spread: bool,
    /// Progress of the raid; `None` for the other incidents.
    pub(crate) raid: Option<Raid>,
}

impl Incident {
    /// Incident type.
    #[must_use]
    pub const fn def(&self) -> &ContentId {
        &self.def
    }

    /// How it started.
    #[must_use]
    pub const fn origin(&self) -> IncidentOrigin {
        self.origin
    }

    /// Health left, in milli-points.
    #[must_use]
    pub const fn health(&self) -> Milli {
        self.health
    }

    /// Game time at which it started in this room.
    #[must_use]
    pub const fn started(&self) -> Ms {
        self.started
    }

    /// True once it has spread to the adjacent rooms.
    #[must_use]
    pub const fn has_spread(&self) -> bool {
        self.spread
    }

    /// Progress of the raid; `None` for the other incidents.
    #[must_use]
    pub const fn raid(&self) -> Option<&Raid> {
        self.raid.as_ref()
    }

    /// True for raiders still attacking the door: they neither fight nor steal.
    #[must_use]
    pub fn is_at_door(&self) -> bool {
        self.raid.as_ref().is_some_and(|raid| !raid.is_inside())
    }
}
