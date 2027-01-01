//! Definitions of the equipment: items, recipes, themes, workshops (GAME_RULES § 10).

use std::collections::BTreeMap;

use crate::data::defs::ByLevel;
use crate::ids::ContentId;
use crate::units::{Milli, Ms};

/// `rules.equipment` (GAME_RULES § 10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipmentRulesDef {
    /// Resource of the scrap.
    pub scrap_resource: ContentId,
    /// Inventory places without any storage room.
    pub inventory_base_capacity: u32,
    /// Experience of each resident present when a workshop is collected.
    pub xp_per_craft: u32,
    /// Scrap given for a plan already known.
    pub plan_duplicate_scrap: Milli,
}

/// Kind of an item, also the slot it is equipped in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    /// Weapon.
    Weapon,
    /// Outfit.
    Outfit,
    /// Junk, used as an ingredient; never equipped.
    Junk,
    /// Animal (§ 12.1).
    Pet,
}

/// What an item does, by kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemData {
    /// A weapon.
    Weapon {
        /// Lowest damage.
        min: u32,
        /// Highest damage.
        max: u32,
    },
    /// An outfit.
    Outfit {
        /// Bonus of each aptitude.
        aptitude_bonus: BTreeMap<ContentId, u32>,
        /// Sprite of a resident wearing it, relative to its pack.
        sprite: Option<String>,
    },
    /// Junk.
    Junk,
    /// An animal.
    Pet {
        /// What it improves.
        bonus: crate::data::defs::PetBonus,
        /// Lowest value.
        min: crate::units::Bp,
        /// Highest value.
        max: crate::units::Bp,
        /// Sprite, relative to its pack.
        sprite: String,
    },
}

/// An item (`items/<id>.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Rarity.
    pub rarity: ContentId,
    /// Scrap given when recycled.
    pub scrap_value: Milli,
    /// Icon, relative to its pack.
    pub icon: String,
    /// Kind and values.
    pub data: ItemData,
}

impl ItemDef {
    /// Kind of the item.
    #[must_use]
    pub const fn kind(&self) -> ItemKind {
        match self.data {
            ItemData::Weapon { .. } => ItemKind::Weapon,
            ItemData::Outfit { .. } => ItemKind::Outfit,
            ItemData::Junk => ItemKind::Junk,
            ItemData::Pet { .. } => ItemKind::Pet,
        }
    }
}

/// What a workshop makes, and the kind of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CraftKind {
    /// Weapons.
    Weapon,
    /// Outfits.
    Outfit,
    /// Room themes.
    Theme,
}

/// An ingredient of a recipe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    /// Item.
    pub item: ContentId,
    /// How many of it.
    pub count: u32,
}

/// A recipe (`recipes/<id>.json`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecipeDef {
    /// Identifier.
    pub id: ContentId,
    /// Kind of the result.
    pub kind: CraftKind,
    /// Item or theme made.
    pub result: ContentId,
    /// Resources paid at the start.
    pub cost: BTreeMap<ContentId, Milli>,
    /// Stored items used up.
    pub ingredients: Vec<Ingredient>,
    /// Base duration.
    pub base_time: Ms,
    /// Unknown without its plan.
    pub requires_plan: bool,
}

/// A room theme (`themes/<id>.json`): only visual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeDef {
    /// Identifier.
    pub id: ContentId,
    /// Localization key of the name.
    pub name_key: String,
    /// Rarity.
    pub rarity: ContentId,
    /// Sprites of each room type it applies to, relative to its pack, like
    /// `RoomDef::sprites`.
    pub rooms: BTreeMap<ContentId, ByLevel<Vec<String>>>,
}

/// A workshop (`crafting` of a room type).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CraftingDef {
    /// What it makes.
    pub kinds: Vec<CraftKind>,
    /// Highest rank of the results, per level.
    pub max_rank: ByLevel<u32>,
    /// Weight of the aptitude in the duration formula.
    pub aptitude_weight: u32,
}
