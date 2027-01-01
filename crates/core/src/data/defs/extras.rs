//! Definitions of the phase 5 content (GAME_RULES § 12): pets, robots and crates.

use crate::ids::ContentId;
use crate::units::{Milli, Ms};

/// What a pet improves (§ 12.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PetBonus {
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

impl PetBonus {
    /// Name of the bonus, as in the item files.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::XpGain => "xp_gain",
            Self::MaxHealth => "max_health",
            Self::ProductionSpeed => "production_speed",
            Self::CraftingSpeed => "crafting_speed",
            Self::TrainingSpeed => "training_speed",
            Self::Damage => "damage",
            Self::DamageResist => "damage_resist",
            Self::ExploreFind => "explore_find",
            Self::ExploreCells => "explore_cells",
            Self::ReturnSpeed => "return_speed",
            Self::RadiationResist => "radiation_resist",
            Self::ChildRarity => "child_rarity",
        }
    }
}

/// A service robot (`robots/<id>.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RobotDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Rarity.
    pub rarity: ContentId,
    /// Health.
    pub health: Milli,
    /// Time between two collections.
    pub collect_interval: Ms,
    /// Damage per second against an incident.
    pub combat_dps: Milli,
    /// Price of a repair.
    pub repair_cost: Milli,
    /// Exploration; `None`: the robot does not explore.
    pub explore: Option<RobotExploreDef>,
    /// Sprite, relative to its pack.
    pub sprite: String,
}

/// The exploration of a robot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RobotExploreDef {
    /// Lowest currency of a round, in units.
    pub cells_min: u32,
    /// Highest currency of a round, in units.
    pub cells_max: u32,
    /// Time after which the robot comes back by itself.
    pub max_time: Ms,
}

/// A crate (`crates/<id>.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Icon, relative to its pack.
    pub icon: String,
    /// Number of cards.
    pub cards: u32,
    /// Loot table of each card.
    pub table: ContentId,
    /// Guarantee of a rank.
    pub guaranteed: Option<Guarantee>,
}

/// The guarantee of a crate: one card at least of `min_rank`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarantee {
    /// Lowest rank.
    pub min_rank: u32,
    /// Table of the last card when no card has it.
    pub table: ContentId,
}

/// `rules.robots`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RobotRulesDef {
    /// Most robots kept.
    pub max_count: u32,
    /// Currency given for a robot above the limit.
    pub fallback: Milli,
}

/// `rules.crates`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateRulesDef {
    /// Currency given for a resident without place.
    pub resident_fallback: Milli,
}
