//! A slot of daily objective (GAME_RULES § 12.4).

use serde::{Deserialize, Serialize};

use crate::ids::ContentId;

/// One slot of the daily objectives.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectiveSlot {
    /// The objective drawn; `None` while nothing can be drawn.
    pub(crate) objective: Option<ContentId>,
    /// Target drawn.
    pub(crate) target: u32,
    /// Value of the counter at the draw.
    pub(crate) start: u64,
    /// True once reached, so that it is announced once.
    pub(crate) completed: bool,
}

impl ObjectiveSlot {
    /// The objective drawn.
    #[must_use]
    pub const fn objective(&self) -> Option<&ContentId> {
        self.objective.as_ref()
    }

    /// Target drawn.
    #[must_use]
    pub const fn target(&self) -> u32 {
        self.target
    }

    /// Value of the counter at the draw.
    #[must_use]
    pub const fn start(&self) -> u64 {
        self.start
    }
}
