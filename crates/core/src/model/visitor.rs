//! The rare visitor (GAME_RULES § 12.6).

use serde::{Deserialize, Serialize};

use crate::ids::RoomId;
use crate::units::Ms;

/// A visitor waiting to be caught.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visitor {
    /// The room where it is.
    pub(crate) room: RoomId,
    /// Game time at which it leaves.
    pub(crate) leaves_at: Ms,
}

impl Visitor {
    /// The room where it is.
    #[must_use]
    pub const fn room(&self) -> RoomId {
        self.room
    }

    /// Game time at which it leaves.
    #[must_use]
    pub const fn leaves_at(&self) -> Ms {
        self.leaves_at
    }
}
