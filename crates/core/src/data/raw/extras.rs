//! Raw structures of the phase 5 content: pets, service robots, crates and their `rules`
//! (`docs/DATA_FORMAT.md` § 15).

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::RawDecimal;

/// `pet` of an item of kind `pet`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawPet {
    /// What the pet improves.
    pub bonus: RawPetBonus,
    /// Lowest and highest value, fractions of 1.
    pub value: [RawDecimal; 2],
    /// Sprite of the pet next to its resident, relative to the pack.
    pub sprite: String,
}

/// Bonus of a pet (GAME_RULES § 12.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawPetBonus {
    /// Experience gained.
    XpGain,
    /// Health gained per level.
    MaxHealth,
    /// Production cycles of its room.
    ProductionSpeed,
    /// Crafts of its workshop.
    CraftingSpeed,
    /// Training.
    TrainingSpeed,
    /// Damage dealt.
    Damage,
    /// Damage received.
    DamageResist,
    /// Finds of the exploration.
    ExploreFind,
    /// Currency found per round.
    ExploreCells,
    /// Way back of the exploration.
    ReturnSpeed,
    /// Radiation received.
    RadiationResist,
    /// Rarity of the children.
    ChildRarity,
}

/// `robots/<id>.json`: a service robot.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRobot {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Rarity of `rarities.json`.
    pub rarity: String,
    /// Health points, above 0.
    pub health: u32,
    /// Seconds between two collections, above 0.
    pub collect_interval_seconds: u32,
    /// Damage per second against an incident.
    pub combat_dps: RawDecimal,
    /// Price of a repair, in currency.
    pub repair_cost: u32,
    /// Exploration; absent: the robot does not explore.
    #[serde(default)]
    pub explore: Option<RawRobotExplore>,
    /// Sprite, relative to the pack.
    pub sprite: String,
}

/// `explore` of a robot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRobotExplore {
    /// Lowest and highest currency of a round.
    pub cells: [u32; 2],
    /// Hours after which the robot comes back by itself, above 0.
    pub max_hours: u32,
}

/// `crates/<id>.json`: a crate.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawCrate {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Icon, relative to the pack.
    pub icon: String,
    /// Number of cards, at least 1.
    pub cards: u32,
    /// Loot table of each card.
    pub table: String,
    /// Guarantee of a rank.
    #[serde(default)]
    pub guaranteed: Option<RawGuarantee>,
}

/// `guaranteed` of a crate.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawGuarantee {
    /// Lowest rarity rank that one card at least has.
    pub min_rank: u32,
    /// Table of the last card when no card has it.
    pub table: String,
}

/// `door` of the entrance: its health per level (GAME_RULES § 12.7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawDoor {
    /// Health per level, each above 0.
    pub health: Vec<u32>,
}

/// `rules.robots` (GAME_RULES § 12.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRobotsRules {
    /// Most robots the shelter keeps.
    pub max_count: u32,
    /// Currency given for a robot above the limit.
    pub robot_fallback_cells: u32,
}

/// `rules.crates` (GAME_RULES § 12.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawCratesRules {
    /// Currency given for a resident without place.
    pub resident_fallback_cells: u32,
}
