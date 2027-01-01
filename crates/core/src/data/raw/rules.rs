//! `rules` of `pack.json`: the global parameters of the game.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::{
    RawAccelerator, RawCratesRules, RawDecimal, RawEquipmentRules, RawObjectivesRules, RawOutside,
    RawQuests, RawRobotsRules, RawVisitor,
};

/// `rules` of `pack.json`: global parameters (`docs/GAME_RULES.md` § 5 and § 6).
///
/// Quantities are in units, durations in seconds, chances in fractions of 1.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRules {
    /// Currency at the start of a game.
    pub starting_cells: u32,
    /// Residents at the start of a game.
    pub starting_population: u32,
    /// Population capacity without any housing room.
    pub starting_population_capacity: u32,
    /// Highest population capacity, whatever the housing rooms (GAME_RULES § 3.3).
    /// Absent: only the grid limits the population.
    #[serde(default)]
    pub max_population: Option<u32>,
    /// Stock of each resource at the start of a game.
    #[serde(default)]
    pub starting_stock: BTreeMap<String, u32>,
    /// Resource used as currency.
    pub currency: String,
    /// Resource eaten by the residents.
    pub food_resource: String,
    /// Resource drunk by the residents.
    pub water_resource: String,
    /// Resource consumed by the rooms.
    pub power_resource: String,
    /// Aptitude of the luck rules: collection bonus and rush (GAME_RULES § 4.3 and § 4.4).
    /// Absent: no resident has any luck.
    #[serde(default)]
    pub fortune_aptitude: Option<String>,
    /// Food eaten by each resident per hour.
    pub food_per_resident_per_hour: u32,
    /// Water drunk by each resident per hour.
    pub water_per_resident_per_hour: u32,
    /// Health lost per hour when food is at 0.
    pub starvation_damage_per_hour: u32,
    /// Radiation gained per hour when water is at 0.
    pub dehydration_rad_per_hour: u32,
    /// Maximum health of a new resident.
    pub base_max_health: u32,
    /// Health regained per hour.
    pub regen_per_hour: u32,
    /// Cost of an elevator, in currency.
    pub elevator_cost: u32,
    /// Percentage of the build cost refunded on destruction.
    pub refund_percent: u32,
    /// Cap of the offline progression, in hours.
    pub max_offline_hours: u32,
    /// Experience gained by each resident at a collection.
    pub xp_per_collect: u32,
    /// Experience gained by each resident at a successful rush.
    pub xp_per_rush: u32,
    /// Currency gained per room level at a successful rush.
    pub rush_success_cells: u32,
    /// Base failure chance of a rush.
    pub rush_base_fail: RawDecimal,
    /// Failure chance added by each recent rush of the room.
    pub rush_heat_fail: RawDecimal,
    /// Failure chance removed by each point of average fortune.
    pub rush_fortune_reduction: RawDecimal,
    /// Window, in seconds, during which a rush counts as recent.
    pub rush_heat_window_seconds: u32,
    /// Interval, in seconds, between two random incident checks.
    pub incident_check_interval_seconds: u32,
    /// Chance of a random incident at each check.
    pub incident_chance: RawDecimal,
    /// Time, in seconds, without random incident at the start of a game.
    pub incident_grace_seconds: u32,
    /// Interval, in seconds, between two raid checks.
    pub raid_check_interval_seconds: u32,
    /// Chance of a raid at each check.
    pub raid_chance: RawDecimal,
    /// Population needed for raids.
    pub raid_min_population: u32,
    /// Health of the entrance door.
    pub door_health: u32,
    /// Vermin appearing by position (§ 13.3). Absent: none.
    #[serde(default)]
    pub infestation: Option<RawInfestation>,
    /// Number of columns of the grid.
    pub grid_columns: u32,
    /// Number of floors of the grid.
    pub grid_floors: u32,
    /// Levels (GAME_RULES § 9.1). Absent: no levels.
    #[serde(default)]
    pub progression: Option<RawProgression>,
    /// Couples and children (§ 9.4). Absent: none.
    #[serde(default)]
    pub family: Option<RawFamily>,
    /// Radio and wanderers (§ 9.5 and § 9.6). Absent: no wanderers.
    #[serde(default)]
    pub recruitment: Option<RawRecruitmentRules>,
    /// Medkits and anti-rad (§ 9.7). Absent: no healing commands.
    #[serde(default)]
    pub healing: Option<RawHealing>,
    /// Revival (§ 9.8). Absent: death is final.
    #[serde(default)]
    pub revive: Option<RawRevive>,
    /// Items and inventory (GAME_RULES § 10). Absent: no items.
    #[serde(default)]
    pub equipment: Option<RawEquipmentRules>,
    /// Exploration (GAME_RULES § 11). Needed with an exploration or a quest.
    #[serde(default)]
    pub outside: Option<RawOutside>,
    /// Quests (§ 11.7 and § 11.8). Needed with a quest.
    #[serde(default)]
    pub quests: Option<RawQuests>,
    /// Accelerator (§ 11.9). Absent: nothing can be accelerated.
    #[serde(default)]
    pub accelerator: Option<RawAccelerator>,
    /// Service robots (GAME_RULES § 12.2). Needed with a robot.
    #[serde(default)]
    pub robots: Option<RawRobotsRules>,
    /// Crates (§ 12.3). Needed with a crate.
    #[serde(default)]
    pub crates: Option<RawCratesRules>,
    /// Daily objectives and achievements (§ 12.4). Needed with an objective.
    #[serde(default)]
    pub objectives: Option<RawObjectivesRules>,
    /// Rare visitor (§ 12.6). Absent: none.
    #[serde(default)]
    pub visitor: Option<RawVisitor>,
    /// Warning before a risky departure (§ 11.13). Absent: none.
    #[serde(default)]
    pub risk: Option<RawRisk>,
}

/// `rules.risk`: what the departure of an explorer or of a team needs not to be risky
/// (`GAME_RULES.md` § 11.13).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRisk {
    /// Level an explorer needs; a quest states its own.
    pub min_level: u32,
    /// Share of the maximum health a resident needs, 0 to 1.
    pub min_health: RawDecimal,
    /// Medkits an explorer needs.
    pub min_medkits: u32,
    /// Anti-rad an explorer needs.
    pub min_antirads: u32,
    /// Medkits a quest team needs.
    pub quest_min_medkits: u32,
    /// Score of each reason.
    pub weights: RawRiskWeights,
    /// Score from which the risk is high, at least 1.
    pub high_score: u32,
}

/// Score of each reason of a risk; 0 leaves the reason out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRiskWeights {
    /// A member below the level needed.
    pub low_level: u32,
    /// A member below the health needed.
    pub low_health: u32,
    /// Fewer medkits than needed.
    pub few_medkits: u32,
    /// Fewer anti-rad than needed.
    pub few_antirads: u32,
    /// A member without weapon.
    pub unarmed: u32,
    /// A team smaller than the quest allows.
    pub short_team: u32,
}

/// `rules.infestation`: the check of the vermin (GAME_RULES § 13.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawInfestation {
    /// Interval, in seconds, between two checks, at least 1.
    pub check_interval_seconds: u32,
    /// Chance of vermin at each check.
    pub chance: RawDecimal,
}

/// `rules.progression`: experience, levels and health per level (GAME_RULES § 9.1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawProgression {
    /// Highest level, at least 1.
    pub max_level: u32,
    /// Constant term of the experience needed for a level.
    pub xp_level_base: u32,
    /// Linear term.
    pub xp_level_step: u32,
    /// Square term.
    pub xp_level_square: u32,
    /// Aptitude of the health gained per level.
    pub health_aptitude: String,
    /// Health gained per level, in points.
    pub health_per_level_base: RawDecimal,
    /// Health gained per level and per point of the aptitude.
    pub health_per_level_per_aptitude: RawDecimal,
}

/// `rules.family`: couples, pregnancies and children (GAME_RULES § 9.4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawFamily {
    /// Aptitude of the courtship.
    pub courtship_aptitude: String,
    /// Speed of a courtship, in basis points per second.
    pub courtship_base: u32,
    /// Speed added per point of the aptitude of the two, in basis points per second.
    pub courtship_per_aptitude: u32,
    /// Duration of the bond of a couple, in seconds.
    pub couple_bond_seconds: u32,
    /// Duration of a pregnancy, in seconds.
    pub pregnancy_seconds: u32,
    /// Duration of the childhood, in seconds.
    pub childhood_seconds: u32,
}

/// `rules.recruitment`: radio and wanderers (GAME_RULES § 9.5 and § 9.6).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRecruitmentRules {
    /// Period of the wanderer check, in seconds.
    pub wanderer_check_interval_seconds: u32,
    /// Chance of a wanderer at each check.
    pub wanderer_chance: RawDecimal,
    /// Weight of each rarity for the radio.
    pub radio_rarity: BTreeMap<String, u32>,
    /// Weight of each rarity for the wanderers.
    pub wanderer_rarity: BTreeMap<String, u32>,
    /// Cap of the morale bonus of the radios.
    pub radio_morale_cap: u32,
}

/// `rules.healing`: medkits and anti-rad (GAME_RULES § 9.7).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawHealing {
    /// Resource consumed by a medkit.
    pub medkit_resource: String,
    /// Resource consumed by an anti-rad.
    pub antirad_resource: String,
    /// Share of the maximum health healed by a medkit.
    pub medkit_heal: RawDecimal,
    /// Share of the maximum health removed from the radiation by an anti-rad.
    pub antirad_remove: RawDecimal,
}

/// `rules.revive`: revival of the fallen (GAME_RULES § 9.8).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRevive {
    /// Cost at level 1, in currency.
    pub revive_cost_base: u32,
    /// Cost added per level above 1.
    pub revive_cost_per_level: u32,
}
