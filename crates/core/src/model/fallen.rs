//! A resident who fell and can be revived (GAME_RULES § 9.8).

use serde::{Deserialize, Serialize};

use crate::ids::{RoomId, TeamId};
use crate::model::Resident;
use crate::units::Ms;

/// A resident at 0 health, kept until revived or dismissed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fallen {
    /// The whole resident: level, aptitudes, rarity, family.
    pub(crate) resident: Resident,
    /// Instant of the fall.
    pub(crate) fell_at: Ms,
    /// Room the resident fell in; `None`: the entrance (not assigned).
    pub(crate) place: Option<FallenPlace>,
}

impl Fallen {
    /// The resident as it fell.
    #[must_use]
    pub const fn resident(&self) -> &Resident {
        &self.resident
    }

    /// Instant of the fall.
    #[must_use]
    pub const fn fell_at(&self) -> Ms {
        self.fell_at
    }

    /// Room the resident fell in; `None` if not assigned.
    #[must_use]
    pub const fn place(&self) -> Option<FallenPlace> {
        self.place
    }
}

/// Where a resident fell (§ 9.8 and § 11.0).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallenPlace {
    /// Outside, exploring or after a lost quest.
    Outside,
    /// Away with a quest team still on its way.
    Quest {
        /// The team.
        team: TeamId,
    },
    /// In a room of the shelter; saved as its identifier.
    #[serde(untagged)]
    Room(RoomId),
}

impl FallenPlace {
    /// The room, for a fall inside the shelter.
    #[must_use]
    pub const fn room(self) -> Option<RoomId> {
        match self {
            Self::Room(room) => Some(room),
            Self::Outside | Self::Quest { .. } => None,
        }
    }
}
