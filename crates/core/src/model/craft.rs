//! A craft in progress in a workshop (GAME_RULES § 10.5).

use serde::{Deserialize, Serialize};

use crate::ids::ContentId;
use crate::units::Ms;

/// The craft of a workshop: at most one per room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Craft {
    pub(crate) recipe: ContentId,
    pub(crate) elapsed: Ms,
    pub(crate) cycle: Ms,
}

impl Craft {
    /// Recipe being made.
    #[must_use]
    pub const fn recipe(&self) -> &ContentId {
        &self.recipe
    }

    /// Time of the craft already done.
    #[must_use]
    pub const fn elapsed(&self) -> Ms {
        self.elapsed
    }

    /// Duration computed at the last step it advanced; 0 before the first one.
    #[must_use]
    pub const fn cycle(&self) -> Ms {
        self.cycle
    }

    /// True once the craft is over: it waits for the collection.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.cycle > Ms::ZERO && self.elapsed >= self.cycle
    }
}
