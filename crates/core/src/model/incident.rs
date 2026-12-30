//! An incident in progress in a room: fire, pests (GAME_RULES § 6).
//!
//! The state holds at most one incident per room (`GameState::incidents`, by room).

use serde::{Deserialize, Serialize};

use crate::ids::ContentId;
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
    /// Game time at which it started in this room (the spreading delay counts from it).
    pub(crate) started: Ms,
    /// True once it has spread to the adjacent rooms (it spreads only once).
    pub(crate) spread: bool,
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
}
