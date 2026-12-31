//! Loot carried home: resources, items and plans (GAME_RULES § 11.2).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::ContentId;
use crate::units::Milli;

/// One result of a draw of a loot table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loot {
    /// A quantity of a resource.
    Resource {
        /// Resource.
        resource: ContentId,
        /// Quantity.
        amount: Milli,
    },
    /// One item of a type.
    Item(ContentId),
    /// The plan of a recipe.
    Plan(ContentId),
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
}

impl LootBag {
    /// Adds one result.
    pub(crate) fn add(&mut self, loot: Loot) {
        match loot {
            Loot::Resource { resource, amount } => self.add_resource(resource, amount),
            Loot::Item(item) => self.items.push(item),
            Loot::Plan(recipe) => self.plans.push(recipe),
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

    /// True if nothing is carried.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.resources.is_empty() && self.items.is_empty() && self.plans.is_empty()
    }
}
