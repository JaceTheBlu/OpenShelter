//! Raw structures of the outside content: enemies, loot tables, exploration and journal
//! (`docs/DATA_FORMAT.md` § 14.1 to § 14.4).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::data::raw::{RawDecimal, RawItemKind};

/// `enemies/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawEnemy {
    /// Identifier.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Health points, above 0.
    pub health: u32,
    /// Lowest and highest damage of an attack.
    pub damage: [u32; 2],
    /// Seconds between two attacks, above 0.
    pub attack_interval_seconds: RawDecimal,
    /// Experience of the victory.
    #[serde(default)]
    pub xp_reward: u32,
    /// Loot table drawn at the victory.
    #[serde(default)]
    pub loot: Option<String>,
    /// Sprite, relative to the pack.
    pub sprite: String,
}

/// `loot_tables/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLootTable {
    /// Identifier.
    pub id: String,
    /// Number of draws, at least 1.
    pub rolls: u32,
    /// Weighted results.
    pub entries: Vec<RawLootEntry>,
}

/// Type of an entry of a loot table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawLootType {
    /// Nothing.
    Nothing,
    /// A quantity of a resource.
    Resource,
    /// An item type.
    Item,
    /// An item drawn among those of a kind and a rarity.
    ItemRarity,
    /// A plan of a recipe.
    Plan,
    /// The result of another table.
    Table,
    /// A legendary resident (§ 13.4).
    Legend,
    /// A new resident of a rarity (phase 5).
    Resident,
    /// A service robot (phase 5).
    Robot,
    /// Crates (phase 5).
    Crate,
}

/// An entry of a loot table: the fields of its `type`, and only those.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawLootEntry {
    /// Weight in the table.
    pub weight: u32,
    /// Type of the result.
    #[serde(rename = "type")]
    pub kind: RawLootType,
    /// `resource`: the resource.
    #[serde(default)]
    pub resource: Option<String>,
    /// `resource`: lowest and highest quantity.
    #[serde(default)]
    pub amount: Option<[u32; 2]>,
    /// `item`: the item type.
    #[serde(default)]
    pub item: Option<String>,
    /// `item_rarity`: the kind of the item.
    #[serde(default, rename = "kind")]
    pub item_kind: Option<RawItemKind>,
    /// `item_rarity`: the rarity of the item.
    #[serde(default)]
    pub rarity: Option<String>,
    /// `plan`: the recipe.
    #[serde(default)]
    pub recipe: Option<String>,
    /// `table`: the table.
    #[serde(default)]
    pub table: Option<String>,
    /// `robot`: the robot.
    #[serde(default)]
    pub robot: Option<String>,
    /// `crate`: the crate.
    #[serde(default, rename = "crate")]
    pub supply: Option<String>,
    /// `crate`: how many.
    #[serde(default)]
    pub count: Option<u32>,
}

/// `exploration.json` (`docs/GAME_RULES.md` § 11.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawExploration {
    /// Duration of a round, in seconds.
    pub round_seconds: u32,
    /// Aptitude of the combat.
    pub combat_aptitude: String,
    /// Exchanges of a combat, at most.
    pub combat_max_seconds: u32,
    /// Radiation of a round, in points.
    pub rad_per_round: RawDecimal,
    /// Aptitude that lowers the radiation.
    pub rad_aptitude: String,
    /// Weight of `rad_aptitude`, percent per point.
    pub rad_aptitude_weight: u32,
    /// Aptitude of the finds.
    pub find_aptitude: String,
    /// Weight of `find_aptitude`, percent per point.
    pub find_aptitude_weight: u32,
    /// Lowest and highest currency of a round.
    pub cells: [u32; 2],
    /// Aptitude of the currency.
    pub cells_aptitude: String,
    /// Weight of `cells_aptitude`, percent per point.
    pub cells_aptitude_weight: u32,
    /// Weights of the encounters.
    pub encounter_weights: RawEncounterWeights,
    /// Find tables by hours.
    pub find_tables: Vec<RawFindTable>,
    /// Possible enemies.
    pub enemies: Vec<RawExplorationEnemy>,
    /// Possible events.
    #[serde(default)]
    pub events: Vec<RawExplorationEvent>,
}

/// Weights of the encounters of a round.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawEncounterWeights {
    /// Nothing happens.
    pub quiet: u32,
    /// An enemy.
    pub combat: u32,
    /// A find.
    pub find: u32,
    /// An event.
    pub event: u32,
}

/// The find table used from `min_hours` on.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawFindTable {
    /// Hours outside from which the table is used.
    pub min_hours: u32,
    /// Loot table.
    pub table: String,
}

/// An enemy of the exploration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawExplorationEnemy {
    /// Enemy.
    pub enemy: String,
    /// Weight.
    pub weight: u32,
    /// Hours outside from which it can be met.
    pub min_hours: u32,
}

/// An event of the exploration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawExplorationEvent {
    /// Identifier, completed with the pack prefix.
    pub id: String,
    /// Weight.
    pub weight: u32,
    /// Hours outside from which it can happen.
    pub min_hours: u32,
    /// Effects, applied in order.
    #[serde(default)]
    pub effects: Vec<RawEventEffect>,
    /// Text variants (localization keys).
    pub journal: Vec<String>,
}

/// Type of an effect of an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawEventEffectType {
    /// Resources.
    Resources,
    /// Experience.
    Xp,
    /// Radiation.
    Radiation,
    /// Damage.
    Damage,
    /// Healing.
    Heal,
}

/// An effect of an event: `resources` for resources, `amount` for the others.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawEventEffect {
    /// Type.
    #[serde(rename = "type")]
    pub kind: RawEventEffectType,
    /// Lowest and highest quantity of each resource.
    #[serde(default)]
    pub resources: Option<BTreeMap<String, [u32; 2]>>,
    /// Experience (integer) or points.
    #[serde(default)]
    pub amount: Option<RawDecimal>,
}

/// `journal.json`: the text variants of each kind of entry (localization keys).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawJournal {
    /// Variants by kind.
    pub entries: RawJournalEntries,
}

/// One list of variants per kind of entry; every kind is mandatory.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawJournalEntries {
    /// Departure.
    pub departed: Vec<String>,
    /// Combat won.
    pub combat_won: Vec<String>,
    /// The enemy fled.
    pub combat_fled: Vec<String>,
    /// The explorer fell.
    pub fell: Vec<String>,
    /// An item found.
    pub found_item: Vec<String>,
    /// A plan found.
    pub found_plan: Vec<String>,
    /// A resource found.
    pub found_resource: Vec<String>,
    /// A medkit used.
    pub healed: Vec<String>,
    /// An anti-rad used.
    pub antirad_used: Vec<String>,
    /// Recalled.
    pub recalled: Vec<String>,
    /// Back at the shelter.
    pub returned: Vec<String>,
}
