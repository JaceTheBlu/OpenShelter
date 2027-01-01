//! Definitions of the objectives, modes, seasons and rare visitor (GAME_RULES § 12.4 to
//! § 12.8).

use std::collections::BTreeMap;

use crate::ids::ContentId;
use crate::model::StatKey;
use crate::units::{Bp, Milli, Ms};

/// A daily objective or an achievement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the text.
    pub text_key: String,
    /// Counter measured.
    pub stat: StatKey,
    /// Daily or achievement.
    pub kind: ObjectiveKind,
    /// Reward.
    pub reward: RewardDef,
}

/// Kind of an objective.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectiveKind {
    /// Drawn in a slot.
    Daily {
        /// Lowest target.
        target_min: u32,
        /// Highest target.
        target_max: u32,
        /// Step between two targets.
        step: u32,
        /// Weight of the draw.
        weight: u32,
        /// Highest population reached needed.
        min_population: u32,
        /// Season during which it is drawn.
        season: Option<ContentId>,
    },
    /// Obtained once.
    Achievement {
        /// Target.
        target: u32,
    },
}

/// Reward of an objective.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RewardDef {
    /// Resources.
    pub resources: BTreeMap<ContentId, Milli>,
    /// Crates: crate to number.
    pub crates: BTreeMap<ContentId, u32>,
    /// Loot table drawn.
    pub loot: Option<ContentId>,
}

/// A game mode (§ 12.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Its modifiers.
    pub modifiers: Modifiers,
}

/// The modifiers of a mode; multipliers of 10 000 are neutral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modifiers {
    /// The fallen can be revived.
    pub revive_allowed: bool,
    /// Multiplier of the incident chance.
    pub incident_chance: Bp,
    /// Multiplier of the raid chance.
    pub raid_chance: Bp,
    /// Multiplier of the damage of the incidents.
    pub incident_damage: Bp,
    /// Multiplier of the damage of the enemies.
    pub enemy_damage: Bp,
    /// Multiplier of the food and water consumed.
    pub consumption: Bp,
    /// Added to the risk of a rush.
    pub rush_fail_bonus: Bp,
    /// The accelerator can be used.
    pub accelerator_allowed: bool,
    /// Multiplier of the currency of the objectives and of the visitor.
    pub reward: Bp,
}

impl Modifiers {
    /// No change to any rule.
    pub const NEUTRAL: Self = Self {
        revive_allowed: true,
        incident_chance: Bp::ONE,
        raid_chance: Bp::ONE,
        incident_damage: Bp::ONE,
        enemy_damage: Bp::ONE,
        consumption: Bp::ONE,
        rush_fail_bonus: Bp::from_bp(0),
        accelerator_allowed: true,
        reward: Bp::ONE,
    };
}

/// The modes of the game (`modes.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModesDef {
    /// Default mode.
    pub default: ContentId,
    /// Modes, in file order.
    pub modes: Vec<ModeDef>,
}

/// A day of the year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct MonthDay {
    /// Month, 1 to 12.
    pub month: u8,
    /// Day of the month, from 1.
    pub day: u8,
}

/// A season (§ 12.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeasonDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// First day.
    pub start: MonthDay,
    /// Last day.
    pub end: MonthDay,
    /// Key of the decorations.
    pub decor: Option<String>,
    /// Crates of each occurrence.
    pub gift: BTreeMap<ContentId, u32>,
    /// Themes owned from the season on.
    pub themes: Vec<ContentId>,
    /// Multiplier of the currency of the visitor.
    pub visitor_reward: Bp,
}

/// `rules.objectives`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectiveRulesDef {
    /// Number of slots.
    pub slots: u32,
    /// Time between two new draws asked by the player.
    pub reroll_cooldown: Ms,
}

/// `rules.visitor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisitorRulesDef {
    /// Period of the check.
    pub check_interval: Ms,
    /// Chance at each check.
    pub chance_base: Bp,
    /// Chance added per point of average fortune.
    pub chance_per_fortune: Bp,
    /// Time the visitor stays.
    pub stay: Ms,
    /// Lowest currency, in units.
    pub cells_min: u32,
    /// Highest currency, in units.
    pub cells_max: u32,
    /// Percent added per point of average fortune.
    pub cells_fortune_weight: u32,
    /// Chance of a crate.
    pub crate_chance: Bp,
    /// The crate.
    pub supply: Option<ContentId>,
}
