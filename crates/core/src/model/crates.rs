//! Crates (GAME_RULES § 12.3): where a received one comes from.

use serde::Serialize;

/// Where a received crate comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CrateSource {
    /// Reward of a daily objective.
    Objective,
    /// Reward of an achievement.
    Achievement,
    /// Reward of a quest.
    Quest,
    /// Gift of a season.
    Season,
    /// The rare visitor.
    Visitor,
    /// Found: exploration, quest room, or inside another crate.
    Loot,
}
