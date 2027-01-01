//! What the shelter remembers of the quests (GAME_RULES § 11.7).

use serde::{Deserialize, Serialize};

use crate::model::CalendarDate;
use crate::units::Ms;

/// The successes of one quest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestRecord {
    /// Number of successes.
    pub successes: u32,
    /// Game time of the last one.
    pub last_success: Ms,
    /// Date of the host at the last one; `None` without date (GAME_RULES § 13.2).
    pub day: Option<CalendarDate>,
}
