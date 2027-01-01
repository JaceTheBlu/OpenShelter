//! Phase 2 pack files and room fields: rarities, training and recruitment
//! (`docs/DATA_FORMAT.md` § 12.1 and § 12.2).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

/// `rarities.json`: the rarities of the residents.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRarities {
    /// Rarity of the starting population and of the residents of old saves.
    pub default: String,
    /// Rarities.
    pub rarities: Vec<RawRarity>,
}

/// A rarity.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRarity {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Rank, 0 for the most common; unique.
    pub rank: u32,
    /// Display color `#rrggbb`, in lowercase.
    pub color: String,
    /// Range `[min, max]` of the base aptitudes drawn.
    pub aptitude_range: [u32; 2],
    /// Weights of the rarity of a child whose best parent has this rarity.
    pub child_weights: BTreeMap<String, u32>,
    /// Currency earned by selling an item of this rarity (§ 13.1); 0: not sellable.
    #[serde(default)]
    pub sell_value: u32,
}

/// `training` of a room (GAME_RULES § 9.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawTraining {
    /// Seconds per point of aptitude and per point of the current value, per level.
    pub seconds_per_point: Vec<u32>,
}

/// `recruitment` of a room (GAME_RULES § 9.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRecruitment {
    /// Base duration of a recruitment cycle in seconds, per level.
    pub base_cycle_seconds: Vec<u32>,
    /// Weight of the aptitude in the cycle formula.
    pub aptitude_weight: u32,
    /// Target morale added per module, per level.
    pub morale_bonus: Vec<u32>,
}
