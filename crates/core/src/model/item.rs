//! Items owned by the shelter (GAME_RULES § 10.1).

use serde::{Deserialize, Serialize};

use crate::data::defs::PetBonus;
use crate::ids::{ContentId, ItemId};
use crate::model::AptitudeValues;
use crate::units::Bp;

/// An item: an instance of an item type. It is stored unless a resident, fallen ones
/// included, has it equipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub(crate) id: ItemId,
    pub(crate) def: ContentId,
    /// Value of a pet, drawn when it was received (GAME_RULES § 12.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) bonus: Option<Bp>,
}

impl Item {
    /// Identifier of the instance.
    #[must_use]
    pub const fn id(&self) -> ItemId {
        self.id
    }

    /// Item type.
    #[must_use]
    pub const fn def(&self) -> &ContentId {
        &self.def
    }

    /// Value of a pet; `None` for other items.
    #[must_use]
    pub const fn bonus(&self) -> Option<Bp> {
        self.bonus
    }
}

/// Where a resident wears an item (GAME_RULES § 10.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EquipSlot {
    /// Weapon.
    Weapon,
    /// Outfit.
    Outfit,
    /// Pet (§ 12.1).
    Pet,
}

/// What the equipment of a resident gives, derived from its items and never saved.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Gear {
    /// Sum of the bonuses of each aptitude, not yet capped.
    pub bonus: AptitudeValues,
    /// Lowest plus highest damage of the weapon.
    pub damage: u32,
    /// What the pet improves, and by how much.
    pub pet: Option<(PetBonus, Bp)>,
}

impl Gear {
    /// Adds `value` to the bonus of `aptitude`.
    pub(crate) fn add_bonus(&mut self, aptitude: &ContentId, value: u32) {
        let total = self.bonus.get(aptitude).unwrap_or(0).saturating_add(value);
        self.bonus.insert(aptitude.clone(), total);
    }
}

/// Where a received item comes from (GAME_RULES § 10.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemSource {
    /// Made in a workshop.
    Craft,
    /// Found (exploration, phase 4).
    Loot,
    /// Out of a crate (phase 5).
    Crate,
    /// Quest reward (phase 6).
    Quest,
}

/// Why an item was turned into scrap (GAME_RULES § 10.2 and § 10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrapReason {
    /// Received while the inventory was full.
    InventoryFull,
    /// Recycled by the player.
    Player,
}
