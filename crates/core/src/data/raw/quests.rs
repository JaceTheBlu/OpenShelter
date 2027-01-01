//! Raw structures of the locations, quests and office, and the `rules` of the outside
//! (`docs/DATA_FORMAT.md` § 14.5 and § 14.6).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::RawDecimal;

/// `locations/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLocation {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Position on the map, 0 to 100.
    pub map: [u32; 2],
    /// Travel from the shelter, in seconds.
    pub travel_seconds: u32,
    /// Icon, relative to the pack.
    pub icon: String,
}

/// `quests/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawQuest {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Location.
    pub location: String,
    /// Largest team, 1 to 3.
    pub team_size: u32,
    /// Level shown to the player.
    #[serde(default = "default_one")]
    pub recommended_level: u32,
    /// Conditions of the availability.
    #[serde(default)]
    pub requires: RawRequires,
    /// Hours before the quest can be done again; `null`: only once.
    #[serde(default)]
    pub repeat_after_hours: Option<u32>,
    /// Offered by the daily rotation (§ 13.2); then `repeat_after_hours` is `null`.
    #[serde(default)]
    pub daily: bool,
    /// Offered by the weekly rotation (§ 14.3); then `repeat_after_hours` is `null` and the
    /// quest is not `daily`.
    #[serde(default)]
    pub weekly: bool,
    /// Quest rooms, not empty.
    pub rooms: Vec<RawQuestRoom>,
    /// Rewards.
    #[serde(default)]
    pub rewards: RawRewards,
}

const fn default_one() -> u32 {
    1
}

const fn default_daily_slots() -> u32 {
    3
}

const fn default_weekly_slots() -> u32 {
    2
}

/// `requires` of a quest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRequires {
    /// Highest population reached.
    #[serde(default)]
    pub population: u32,
    /// Level of the office.
    #[serde(default = "default_one")]
    pub office_level: u32,
    /// Quests done.
    #[serde(default)]
    pub quests: Vec<String>,
}

impl Default for RawRequires {
    fn default() -> Self {
        Self {
            population: 0,
            office_level: default_one(),
            quests: Vec::new(),
        }
    }
}

/// A quest room: enemies, a dialogue or both.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawQuestRoom {
    /// Enemies of the room.
    #[serde(default)]
    pub enemies: Vec<RawEnemyCount>,
    /// Table drawn when the room is done.
    #[serde(default)]
    pub loot: Option<String>,
    /// Dialogue before the combat.
    #[serde(default)]
    pub dialogue: Option<RawDialogue>,
}

/// Several enemies of one type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawEnemyCount {
    /// Enemy type.
    pub enemy: String,
    /// Number, at least 1.
    pub count: u32,
}

/// A dialogue of a quest room.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawDialogue {
    /// Localization key of the text.
    pub text_key: String,
    /// Options; exactly one is the default.
    pub options: Vec<RawDialogueOption>,
}

/// An option of a dialogue.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawDialogueOption {
    /// Localization key of the answer.
    pub text_key: String,
    /// Chosen when the player does not answer.
    #[serde(default)]
    pub default: bool,
    /// Aptitude check; `null`: always a success.
    #[serde(default)]
    pub check: Option<RawCheck>,
    /// Effects of a success.
    #[serde(default)]
    pub success: Vec<RawQuestEffect>,
    /// Effects of a failure.
    #[serde(default)]
    pub failure: Vec<RawQuestEffect>,
}

/// An aptitude check.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawCheck {
    /// Aptitude.
    pub aptitude: String,
    /// Difficulty.
    pub difficulty: u32,
}

/// Type of an effect of a dialogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawQuestEffectType {
    /// No combat in the room.
    SkipCombat,
    /// More enemies.
    AddEnemies,
    /// Resources.
    Resources,
    /// A draw of a loot table.
    Loot,
    /// Experience of each member.
    Xp,
    /// Damage to each member.
    Damage,
}

/// An effect of a dialogue: the fields of its `type`, and only those.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawQuestEffect {
    /// Type.
    #[serde(rename = "type")]
    pub kind: RawQuestEffectType,
    /// `add_enemies`.
    #[serde(default)]
    pub enemies: Option<Vec<RawEnemyCount>>,
    /// `resources`: quantity of each resource.
    #[serde(default)]
    pub resources: Option<BTreeMap<String, u32>>,
    /// `loot`: the table.
    #[serde(default)]
    pub table: Option<String>,
    /// `xp` (integer) and `damage` (points).
    #[serde(default)]
    pub amount: Option<RawDecimal>,
}

/// Rewards of a quest.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRewards {
    /// Quantity of each resource.
    #[serde(default)]
    pub resources: BTreeMap<String, u32>,
    /// Experience of each living member.
    #[serde(default)]
    pub xp: u32,
    /// Item types.
    #[serde(default)]
    pub items: Vec<String>,
    /// Recipes whose plan is given.
    #[serde(default)]
    pub plans: Vec<String>,
    /// Loot table.
    #[serde(default)]
    pub loot: Option<String>,
    /// Crates given (phase 5): crate to number.
    #[serde(default)]
    pub crates: std::collections::BTreeMap<String, u32>,
    /// Legendary residents given (§ 13.4).
    #[serde(default)]
    pub legends: Vec<String>,
}

/// `quest_office` of a room type.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawQuestOffice {
    /// Teams at once, per level.
    pub slots: Vec<u32>,
}

/// `rules.outside`: the exploration (`GAME_RULES.md` § 11.0 to § 11.4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawOutside {
    /// Expeditions at once.
    pub max_explorers: u32,
    /// Medkits, and anti-rad, an explorer can carry.
    pub max_carried: u32,
    /// Share of the time outside that the way back takes.
    pub return_ratio: RawDecimal,
    /// Health share below which a medkit is used.
    pub auto_heal_threshold: RawDecimal,
    /// Radiation share above which an anti-rad is used.
    pub auto_antirad_threshold: RawDecimal,
    /// Entries of a journal.
    pub journal_max_entries: u32,
    /// Weight of the fortune in the loot, percent per point and rank.
    pub loot_fortune_weight: u32,
}

/// `rules.quests` (`GAME_RULES.md` § 11.7 and § 11.8).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawQuests {
    /// Walk from a room to the next.
    pub room_walk_seconds: RawDecimal,
    /// Time to answer a dialogue.
    pub dialogue_timeout_seconds: RawDecimal,
    /// Time between two attacks of a member without aptitude.
    pub attack_base_seconds: RawDecimal,
    /// Shortest time between two attacks.
    pub min_attack_seconds: RawDecimal,
    /// Aptitude of the attack speed.
    pub attack_aptitude: String,
    /// Weight of the attack aptitude, percent per point.
    pub attack_aptitude_weight: u32,
    /// Aptitude of the damage.
    pub damage_aptitude: String,
    /// Damage per point of the damage aptitude, in points.
    pub damage_per_aptitude: RawDecimal,
    /// Aptitude of the defense.
    pub defense_aptitude: String,
    /// Weight of the defense aptitude, percent per point.
    pub defense_aptitude_weight: u32,
    /// Damage without a weapon.
    pub unarmed_damage: [u32; 2],
    /// Medkits a team can carry.
    pub max_carried: u32,
    /// Daily quests offered at the same time (§ 13.2).
    #[serde(default = "default_daily_slots")]
    pub daily_slots: u32,
    /// Weekly quests offered at the same time (§ 14.3).
    #[serde(default = "default_weekly_slots")]
    pub weekly_slots: u32,
    /// Gauge gained per attack.
    pub crit_base: RawDecimal,
    /// Aptitude of the gauge.
    pub crit_aptitude: String,
    /// Gauge gained per attack and per point.
    pub crit_per_aptitude: RawDecimal,
    /// Cycle of the indicator.
    pub crit_cycle_seconds: RawDecimal,
    /// Half width of the perfect window.
    pub crit_perfect_seconds: RawDecimal,
    /// Lowest multiplier of a critical attack.
    pub crit_min_multiplier: RawDecimal,
    /// Highest multiplier.
    pub crit_max_multiplier: RawDecimal,
}

/// `rules.accelerator` (`GAME_RULES.md` § 11.9).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawAccelerator {
    /// Resource consumed.
    pub resource: String,
    /// Time saved by one unit.
    pub seconds_per_unit: u32,
}
