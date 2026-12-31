//! A resident who fell and can be revived (GAME_RULES § 9.8).

use serde::{Deserialize, Serialize};

use crate::ids::RoomId;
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
    pub(crate) place: Option<RoomId>,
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
    pub const fn place(&self) -> Option<RoomId> {
        self.place
    }
}
