//! Loot carried home: resources, items and plans (GAME_RULES § 11.2).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::ContentId;
use crate::units::Milli;

/// One result of a draw of a loot table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Loot {
    /// A quantity of a resource.
    Resource {
        /// Resource.
        resource: ContentId,
        /// Quantity.
        amount: Milli,
    },
    /// One item of a type.
    Item {
        /// Item type.
        item: ContentId,
    },
    /// The plan of a recipe.
    Plan {
        /// Recipe.
        recipe: ContentId,
    },
    /// A legendary resident (§ 13.4); `None`: chosen when it arrives.
    Legend {
        /// Legendary resident.
        legend: Option<ContentId>,
    },
    /// A new resident (§ 12.3).
    Resident {
        /// Rarity.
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
        #[serde(rename = "crate")]
        supply: ContentId,
        /// How many.
        count: u32,
    },
}

/// Everything found and not yet in the shelter.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LootBag {
    /// Quantity of each resource.
    pub(crate) resources: BTreeMap<ContentId, Milli>,
    /// Item types, in the order found.
    pub(crate) items: Vec<ContentId>,
    /// Recipes whose plan was found, in the order found.
    pub(crate) plans: Vec<ContentId>,
    /// Rarities of the new residents found, in the order found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) residents: Vec<ContentId>,
    /// Legendary residents found, in the order found; `None`: not chosen yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) legends: Vec<Option<ContentId>>,
    /// Robot types found, in the order found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) robots: Vec<ContentId>,
    /// Crates found: type to number.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) crates: BTreeMap<ContentId, u32>,
}

impl LootBag {
    /// Adds one result.
    pub(crate) fn add(&mut self, loot: Loot) {
        match loot {
            Loot::Resource { resource, amount } => self.add_resource(resource, amount),
            Loot::Item { item } => self.items.push(item),
            Loot::Plan { recipe } => self.plans.push(recipe),
            Loot::Resident { rarity } => self.residents.push(rarity),
            Loot::Robot { robot } => self.robots.push(robot),
            Loot::Legend { legend } => self.legends.push(legend),
            Loot::Crate { supply, count } => {
                let held = self.crates.entry(supply).or_insert(0);
                *held = held.saturating_add(count);
            }
        }
    }

    /// Adds `amount` of `resource`.
    pub(crate) fn add_resource(&mut self, resource: ContentId, amount: Milli) {
        if amount > Milli::ZERO {
            *self.resources.entry(resource).or_insert(Milli::ZERO) += amount;
        }
    }

    /// Quantity of each resource.
    #[must_use]
    pub const fn resources(&self) -> &BTreeMap<ContentId, Milli> {
        &self.resources
    }

    /// Item types, in the order found.
    #[must_use]
    pub fn items(&self) -> &[ContentId] {
        &self.items
    }

    /// Recipes whose plan was found, in the order found.
    #[must_use]
    pub fn plans(&self) -> &[ContentId] {
        &self.plans
    }

    /// Legendary residents found, in the order found; `None`: not chosen yet.
    #[must_use]
    pub fn legends(&self) -> &[Option<ContentId>] {
        &self.legends
    }

    /// True if nothing is carried.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty()
            && self.items.is_empty()
            && self.plans.is_empty()
            && self.residents.is_empty()
            && self.legends.is_empty()
            && self.robots.is_empty()
            && self.crates.is_empty()
    }
}
