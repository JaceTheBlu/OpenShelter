//! Definitions of the locations, quests and office, and the rules of the outside
//! (GAME_RULES § 11).

use std::collections::BTreeMap;

use crate::data::defs::ByLevel;
use crate::ids::ContentId;
use crate::units::{Bp, Milli, Ms};

/// A place of the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocationDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Position on the map, 0 to 100.
    pub map: [u8; 2],
    /// Travel from the shelter.
    pub travel: Ms,
    /// Icon, relative to its pack.
    pub icon: String,
}

/// A quest (§ 11.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Location.
    pub location: ContentId,
    /// Largest team.
    pub team_size: u32,
    /// Level shown to the player.
    pub recommended_level: u32,
    /// Conditions of the availability.
    pub requires: QuestRequires,
    /// Delay before the quest can be done again; `None`: only once.
    pub repeat_after: Option<Ms>,
    /// Offered by the daily rotation (GAME_RULES § 13.2), once per day offered.
    pub daily: bool,
    /// Offered by the weekly rotation.
    pub weekly: bool,
    /// Quest rooms, in order, not empty.
    pub rooms: Vec<QuestRoomDef>,
    /// Rewards.
    pub rewards: Rewards,
}

/// Conditions of the availability of a quest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRequires {
    /// Highest population reached.
    pub population: u32,
    /// Level of the office.
    pub office_level: u8,
    /// Quests done.
    pub quests: Vec<ContentId>,
}

/// A quest room.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRoomDef {
    /// Enemies, in file order.
    pub enemies: Vec<EnemyCount>,
    /// Table drawn when the room is done.
    pub loot: Option<ContentId>,
    /// Dialogue before the combat.
    pub dialogue: Option<DialogueDef>,
}

/// Several enemies of one type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnemyCount {
    /// Enemy type.
    pub enemy: ContentId,
    /// Number.
    pub count: u32,
}

/// A dialogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueDef {
    /// Localization key of the text.
    pub text_key: String,
    /// Options, in file order; exactly one is the default.
    pub options: Vec<DialogueOption>,
}

/// An option of a dialogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogueOption {
    /// Localization key of the answer.
    pub text_key: String,
    /// Chosen when the player does not answer.
    pub is_default: bool,
    /// Aptitude check; `None`: always a success.
    pub check: Option<CheckDef>,
    /// Effects of a success.
    pub success: Vec<QuestEffect>,
    /// Effects of a failure.
    pub failure: Vec<QuestEffect>,
}

/// An aptitude check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckDef {
    /// Aptitude.
    pub aptitude: ContentId,
    /// Difficulty.
    pub difficulty: u32,
}

/// An effect of a dialogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuestEffect {
    /// No combat in the room.
    SkipCombat,
    /// More enemies.
    AddEnemies(Vec<EnemyCount>),
    /// Resources.
    Resources(BTreeMap<ContentId, Milli>),
    /// A draw of a loot table.
    Loot(ContentId),
    /// Experience of each member.
    Xp(u32),
    /// Damage to each member.
    Damage(Milli),
}

/// Rewards of a quest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rewards {
    /// Resources.
    pub resources: BTreeMap<ContentId, Milli>,
    /// Experience of each living member.
    pub xp: u32,
    /// Item types.
    pub items: Vec<ContentId>,
    /// Recipes whose plan is given.
    pub plans: Vec<ContentId>,
    /// Loot table.
    pub loot: Option<ContentId>,
    /// Crates (§ 12.3): crate to number.
    pub crates: std::collections::BTreeMap<ContentId, u32>,
    /// Legendary residents (§ 13.4).
    pub legends: Vec<ContentId>,
}

/// The office of the quests, a room function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestOfficeDef {
    /// Teams at once, per level.
    pub slots: ByLevel<u32>,
}

/// `rules.outside` (§ 11.0 to § 11.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideRulesDef {
    /// Expeditions at once.
    pub max_explorers: u32,
    /// Medkits, and anti-rad, an explorer can carry.
    pub max_carried: u32,
    /// Share of the time outside that the way back takes.
    pub return_ratio: Bp,
    /// Health share below which a medkit is used.
    pub auto_heal_threshold: Bp,
    /// Radiation share above which an anti-rad is used.
    pub auto_antirad_threshold: Bp,
    /// Entries of a journal.
    pub journal_max_entries: u32,
    /// Weight of the fortune in the loot, percent per point and rank.
    pub loot_fortune_weight: u32,
}

/// `rules.risk` (§ 11.13): the thresholds of the warning before a departure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskRulesDef {
    /// Level an explorer needs; a quest states its own.
    pub min_level: u32,
    /// Share of the maximum health a resident needs.
    pub min_health: Bp,
    /// Medkits an explorer needs.
    pub min_medkits: u32,
    /// Anti-rad an explorer needs.
    pub min_antirads: u32,
    /// Medkits a quest team needs.
    pub quest_min_medkits: u32,
    /// Score of a member below the level needed.
    pub low_level_weight: u32,
    /// Score of a member below the health needed.
    pub low_health_weight: u32,
    /// Score of too few medkits.
    pub few_medkits_weight: u32,
    /// Score of too few anti-rad.
    pub few_antirads_weight: u32,
    /// Score of a member without weapon.
    pub unarmed_weight: u32,
    /// Score of a team smaller than the quest allows.
    pub short_team_weight: u32,
    /// Score from which the risk is high.
    pub high_score: u32,
}

/// `rules.quests` (§ 11.7 and § 11.8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRulesDef {
    /// Walk from a room to the next.
    pub room_walk: Ms,
    /// Time to answer a dialogue.
    pub dialogue_timeout: Ms,
    /// Time between two attacks of a member without aptitude.
    pub attack_base: Ms,
    /// Shortest time between two attacks.
    pub min_attack: Ms,
    /// Aptitude of the attack speed.
    pub attack_aptitude: ContentId,
    /// Weight of the attack aptitude, percent per point.
    pub attack_aptitude_weight: u32,
    /// Aptitude of the damage.
    pub damage_aptitude: ContentId,
    /// Damage per point of the damage aptitude.
    pub damage_per_aptitude: Milli,
    /// Aptitude of the defense.
    pub defense_aptitude: ContentId,
    /// Weight of the defense aptitude, percent per point.
    pub defense_aptitude_weight: u32,
    /// Lowest damage without a weapon, in points.
    pub unarmed_min: u32,
    /// Highest damage without a weapon, in points.
    pub unarmed_max: u32,
    /// Medkits a team can carry.
    pub max_carried: u32,
    /// Daily quests offered at the same time (§ 13.2).
    pub daily_slots: u32,
    /// Weekly quests offered at the same time.
    pub weekly_slots: u32,
    /// Gauge gained per attack.
    pub crit_base: Bp,
    /// Aptitude of the gauge.
    pub crit_aptitude: ContentId,
    /// Gauge gained per attack and per point.
    pub crit_per_aptitude: Bp,
    /// Cycle of the indicator.
    pub crit_cycle: Ms,
    /// Half width of the perfect window.
    pub crit_perfect: Ms,
    /// Lowest multiplier of a critical attack.
    pub crit_min_multiplier: Bp,
    /// Highest multiplier.
    pub crit_max_multiplier: Bp,
}

/// `rules.accelerator` (§ 11.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceleratorDef {
    /// Resource consumed.
    pub resource: ContentId,
    /// Time saved by one unit.
    pub per_unit: Ms,
}
