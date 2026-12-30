//! `rules` of `pack.json`: the global parameters of the game.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::RawDecimal;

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
    /// Currency stolen per second by raiders in a production room.
    pub raid_steal_per_second: u32,
    /// Number of columns of the grid.
    pub grid_columns: u32,
    /// Number of floors of the grid.
    pub grid_floors: u32,
}
