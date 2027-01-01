//! Definitions of the outside content (GAME_RULES § 11): enemies, loot tables, exploration
//! and journal.

use std::collections::BTreeMap;

use crate::data::defs::ItemKind;
use crate::ids::ContentId;
use crate::units::{Milli, Ms};

/// An enemy type (§ 11.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnemyDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Health points.
    pub health: u32,
    /// Lowest damage of an attack, in points.
    pub damage_min: u32,
    /// Highest damage of an attack, in points.
    pub damage_max: u32,
    /// Time between two attacks.
    pub attack_interval: Ms,
    /// Experience of the victory.
    pub xp_reward: u32,
    /// Table drawn at the victory.
    pub loot: Option<ContentId>,
    /// Sprite, relative to its pack.
    pub sprite: String,
}

/// A loot table (§ 11.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LootTableDef {
    /// Identifier.
    pub id: ContentId,
    /// Number of draws.
    pub rolls: u32,
    /// Entries, in file order.
    pub entries: Vec<LootEntry>,
}

/// A weighted entry of a loot table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LootEntry {
    /// Weight.
    pub weight: u32,
    /// What it gives.
    pub result: LootKind,
    /// Rank of the rarity of what it gives, 0 for none: derived from the whole content by
    /// the registry, so that a draw looks nothing up.
    pub rank: u32,
}

/// What an entry of a loot table gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LootKind {
    /// Nothing.
    Nothing,
    /// Between `min` and `max` units of a resource.
    Resource {
        /// Resource.
        resource: ContentId,
        /// Lowest quantity, in units.
        min: u32,
        /// Highest quantity, in units.
        max: u32,
    },
    /// One item of a type.
    Item {
        /// Item type.
        item: ContentId,
    },
    /// One item drawn uniformly among those of a kind and a rarity.
    ItemRarity {
        /// Kind of the item.
        kind: ItemKind,
        /// Rarity of the item.
        rarity: ContentId,
    },
    /// The plan of a recipe.
    Plan {
        /// Recipe.
        recipe: ContentId,
    },
    /// The result of another table.
    Table {
        /// Table.
        table: ContentId,
    },
    /// A legendary resident not met yet (§ 13.4).
    Legend,
    /// A new resident (§ 12.3).
    Resident {
        /// Its rarity.
        rarity: ContentId,
    },
    /// A service robot.
    Robot {
        /// Robot type.
        robot: ContentId,
    },
    /// Crates.
    Crate {
        /// Crate type.
        supply: ContentId,
        /// How many.
        count: u32,
    },
}

/// The exploration (`exploration.json`, § 11.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplorationDef {
    /// Duration of a round.
    pub round: Ms,
    /// Aptitude of the combat.
    pub combat_aptitude: ContentId,
    /// Exchanges of a combat, at most (one per second).
    pub combat_max_seconds: u32,
    /// Radiation of a round, in milli-points.
    pub rad_per_round: Milli,
    /// Aptitude that lowers the radiation.
    pub rad_aptitude: ContentId,
    /// Weight of `rad_aptitude`, percent per point.
    pub rad_aptitude_weight: u32,
    /// Aptitude of the finds.
    pub find_aptitude: ContentId,
    /// Weight of `find_aptitude`, percent per point.
    pub find_aptitude_weight: u32,
    /// Lowest currency of a round, before the fortune.
    pub cells_min: u32,
    /// Highest currency of a round, before the fortune.
    pub cells_max: u32,
    /// Aptitude of the currency.
    pub cells_aptitude: ContentId,
    /// Weight of `cells_aptitude`, percent per point.
    pub cells_aptitude_weight: u32,
    /// Weights of the encounters.
    pub encounters: EncounterWeights,
    /// Find tables, by increasing `min_hours`, the first at 0.
    pub find_tables: Vec<FindTable>,
    /// Possible enemies.
    pub enemies: Vec<ExplorationEnemy>,
    /// Possible events.
    pub events: Vec<EventDef>,
}

/// Weights of the encounters of a round, in the order of the draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EncounterWeights {
    /// Nothing happens.
    pub quiet: u32,
    /// An enemy.
    pub combat: u32,
    /// A find.
    pub find: u32,
    /// An event.
    pub event: u32,
}

/// The find table used from `min_hours` hours outside.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindTable {
    /// Hours outside.
    pub min_hours: u32,
    /// Loot table.
    pub table: ContentId,
}

/// An enemy that an explorer can meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplorationEnemy {
    /// Enemy type.
    pub enemy: ContentId,
    /// Weight.
    pub weight: u32,
    /// Hours outside from which it can be met.
    pub min_hours: u32,
}

/// An event of the exploration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDef {
    /// Identifier.
    pub id: ContentId,
    /// Weight.
    pub weight: u32,
    /// Hours outside from which it can happen.
    pub min_hours: u32,
    /// Effects, applied in order.
    pub effects: Vec<EventEffect>,
    /// Text variants (localization keys).
    pub journal: Vec<String>,
}

/// An effect of an exploration event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventEffect {
    /// A quantity of each resource between the two units, drawn.
    Resources(BTreeMap<ContentId, (u32, u32)>),
    /// Experience.
    Xp(u32),
    /// Radiation, in milli-points.
    Radiation(Milli),
    /// Health lost, in milli-points.
    Damage(Milli),
    /// Health given back, in milli-points.
    Heal(Milli),
}

/// Kind of a journal entry with variants in `journal.json` (§ 11.6).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum JournalKind {
    /// Departure.
    Departed,
    /// Combat won.
    CombatWon,
    /// The enemy fled.
    CombatFled,
    /// The explorer fell.
    Fell,
    /// An item found.
    FoundItem,
    /// A plan found.
    FoundPlan,
    /// A resource found.
    FoundResource,
    /// A medkit used.
    Healed,
    /// An anti-rad used.
    AntiradUsed,
    /// Recalled.
    Recalled,
    /// Back at the shelter.
    Returned,
}

impl JournalKind {
    /// Every kind, in the order of the document.
    pub const ALL: [Self; 11] = [
        Self::Departed,
        Self::CombatWon,
        Self::CombatFled,
        Self::Fell,
        Self::FoundItem,
        Self::FoundPlan,
        Self::FoundResource,
        Self::Healed,
        Self::AntiradUsed,
        Self::Recalled,
        Self::Returned,
    ];

    /// Name of the kind, as in `journal.json`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Departed => "departed",
            Self::CombatWon => "combat_won",
            Self::CombatFled => "combat_fled",
            Self::Fell => "fell",
            Self::FoundItem => "found_item",
            Self::FoundPlan => "found_plan",
            Self::FoundResource => "found_resource",
            Self::Healed => "healed",
            Self::AntiradUsed => "antirad_used",
            Self::Recalled => "recalled",
            Self::Returned => "returned",
        }
    }
}

/// The text variants of the journal entries (`journal.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalDef {
    /// Localization keys of each kind, never empty.
    pub entries: BTreeMap<JournalKind, Vec<String>>,
}
