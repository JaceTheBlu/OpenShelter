//! Raw structures of the objectives, modes, seasons and rare visitor
//! (`docs/DATA_FORMAT.md` § 15.4 to § 15.7).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::RawDecimal;

/// Kind of an objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawObjectiveKind {
    /// Drawn in a slot.
    Daily,
    /// Obtained once.
    Achievement,
}

/// `objectives/<id>.json`: a daily objective or an achievement.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawObjective {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// `daily` or `achievement`.
    pub kind: RawObjectiveKind,
    /// Localization key of the text, with `{target}`.
    pub text_key: String,
    /// Counter measured: a kind, followed by `:` and an identifier for some kinds.
    pub stat: String,
    /// `daily`: lowest and highest target.
    #[serde(default)]
    pub target_range: Option<[u32; 2]>,
    /// `daily`: step between two targets.
    #[serde(default)]
    pub target_step: Option<u32>,
    /// `achievement`: target.
    #[serde(default)]
    pub target: Option<u32>,
    /// `daily`: weight of the draw (default 1).
    #[serde(default)]
    pub weight: Option<u32>,
    /// `daily`: highest population reached needed (default 0).
    #[serde(default)]
    pub min_population: Option<u32>,
    /// `daily`: only during this season.
    #[serde(default)]
    pub season: Option<String>,
    /// Reward.
    #[serde(default)]
    pub reward: RawReward,
}

/// Reward of an objective.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawReward {
    /// Resources.
    #[serde(default)]
    pub resources: BTreeMap<String, u32>,
    /// Crates: crate to number.
    #[serde(default)]
    pub crates: BTreeMap<String, u32>,
    /// Loot table drawn.
    #[serde(default)]
    pub loot: Option<String>,
}

/// `modes.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawModes {
    /// Default mode.
    pub default: String,
    /// Modes.
    pub modes: Vec<RawMode>,
}

/// A game mode and its modifiers (GAME_RULES § 12.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawMode {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// The fallen can be revived (default true).
    #[serde(default)]
    pub revive_allowed: Option<bool>,
    /// Multiplier of the incident chance.
    #[serde(default)]
    pub incident_chance: Option<RawDecimal>,
    /// Multiplier of the raid chance.
    #[serde(default)]
    pub raid_chance: Option<RawDecimal>,
    /// Multiplier of the damage of the incidents.
    #[serde(default)]
    pub incident_damage: Option<RawDecimal>,
    /// Multiplier of the damage of the enemies.
    #[serde(default)]
    pub enemy_damage: Option<RawDecimal>,
    /// Multiplier of the food and water consumed.
    #[serde(default)]
    pub consumption: Option<RawDecimal>,
    /// Added to the risk of a rush.
    #[serde(default)]
    pub rush_fail_bonus: Option<RawDecimal>,
    /// The accelerator can be used (default true).
    #[serde(default)]
    pub accelerator_allowed: Option<bool>,
    /// Multiplier of the currency of the objectives and of the visitor.
    #[serde(default)]
    pub reward: Option<RawDecimal>,
}

/// `seasons/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawSeason {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// First day, `MM-DD`.
    pub start: String,
    /// Last day, `MM-DD`; before `start`: the season passes the new year.
    pub end: String,
    /// Key of the decorations, read by the display.
    #[serde(default)]
    pub decor: Option<String>,
    /// Gift of each occurrence.
    #[serde(default)]
    pub gift: RawGift,
    /// Room themes owned from the season on.
    #[serde(default)]
    pub themes: Vec<String>,
    /// Multiplier of the currency of the visitor (default 1).
    #[serde(default)]
    pub visitor_reward: Option<RawDecimal>,
}

/// `gift` of a season.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawGift {
    /// Crates: crate to number.
    #[serde(default)]
    pub crates: BTreeMap<String, u32>,
}

/// `rules.objectives` (GAME_RULES § 12.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawObjectivesRules {
    /// Number of slots, 1 to 5.
    pub slots: u32,
    /// Seconds between two new draws asked by the player.
    pub reroll_cooldown_seconds: u32,
}

/// `rules.visitor` (GAME_RULES § 12.6).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawVisitor {
    /// Period of the check, in seconds.
    pub check_interval_seconds: u32,
    /// Chance at each check.
    pub chance_base: RawDecimal,
    /// Chance added per point of average fortune.
    pub chance_per_fortune: RawDecimal,
    /// Seconds the visitor stays.
    pub stay_seconds: u32,
    /// Lowest and highest currency.
    pub cells: [u32; 2],
    /// Percent added per point of average fortune.
    pub cells_fortune_weight: u32,
    /// Chance of a crate.
    pub crate_chance: RawDecimal,
    /// The crate.
    #[serde(default, rename = "crate")]
    pub supply: Option<String>,
}
