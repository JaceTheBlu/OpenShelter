//! Items owned by the shelter (GAME_RULES § 10.1).

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, ItemId};

/// An item: an instance of an item type. It is stored unless a resident, fallen ones
/// included, has it equipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub(crate) id: ItemId,
    pub(crate) def: ContentId,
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
