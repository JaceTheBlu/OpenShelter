//! Phase 3 pack files and room fields: items, recipes, themes, workshops and
//! `rules.equipment` (`docs/DATA_FORMAT.md` § 13).

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::Deserialize;

/// Kind of an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawItemKind {
    /// Weapon.
    Weapon,
    /// Outfit.
    Outfit,
    /// Junk, used as an ingredient.
    Junk,
    /// Animal (phase 5).
    Pet,
}

/// What a workshop makes, and the kind of a recipe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RawCraftKind {
    /// Weapons.
    Weapon,
    /// Outfits.
    Outfit,
    /// Room themes.
    Theme,
}

/// `items/<id>.json`: an item (`docs/DATA_FORMAT.md` § 13.1).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawItem {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Localization key of the description.
    pub description_key: String,
    /// Kind.
    pub kind: RawItemKind,
    /// Rarity of `rarities.json`.
    pub rarity: String,
    /// Scrap given when the item is recycled.
    #[serde(default)]
    pub scrap_value: u32,
    /// Icon, relative to the pack.
    pub icon: String,
    /// Weapon values; required for a weapon, refused otherwise.
    #[serde(default)]
    pub weapon: Option<RawWeapon>,
    /// Outfit values; required for an outfit, refused otherwise.
    #[serde(default)]
    pub outfit: Option<RawOutfit>,
    /// Pet values; required for a pet, refused otherwise.
    #[serde(default)]
    pub pet: Option<crate::data::raw::RawPet>,
}

/// `weapon` of an item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawWeapon {
    /// Damage `[min, max]`.
    pub damage: [u32; 2],
}

/// `outfit` of an item.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawOutfit {
    /// Bonus of each aptitude, from 1 to `bonus_max`.
    pub aptitude_bonus: BTreeMap<String, u32>,
    /// Sprite of a resident wearing it, relative to the pack.
    #[serde(default)]
    pub sprite: Option<String>,
}

/// `recipes/<id>.json`: a recipe (`docs/DATA_FORMAT.md` § 13.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawRecipe {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Kind of the result.
    pub kind: RawCraftKind,
    /// Item or theme made.
    pub result: String,
    /// Resources paid at the start.
    #[serde(default)]
    pub cost: BTreeMap<String, u32>,
    /// Stored items used up.
    #[serde(default)]
    pub ingredients: Vec<RawIngredient>,
    /// Base duration in seconds.
    pub base_seconds: u32,
    /// Unknown without its plan.
    #[serde(default)]
    pub requires_plan: bool,
}

/// An ingredient of a recipe.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawIngredient {
    /// Item.
    pub item: String,
    /// How many of it, at least 1.
    pub count: u32,
}

/// `themes/<id>.json`: a room theme (`docs/DATA_FORMAT.md` § 13.3).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawTheme {
    /// Identifier; the file name is `<id>.json`.
    pub id: String,
    /// Localization key of the name.
    pub name_key: String,
    /// Rarity of `rarities.json`.
    pub rarity: String,
    /// Sprites of each room type it applies to, like `sprites` of a room.
    pub rooms: BTreeMap<String, BTreeMap<String, Vec<String>>>,
}

/// `crafting` of a room: a workshop (GAME_RULES § 10.5).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawCrafting {
    /// What it makes.
    pub kinds: Vec<RawCraftKind>,
    /// Highest rank of the results, per level.
    pub max_rank: Vec<u32>,
    /// Weight of the aptitude in the duration formula.
    pub aptitude_weight: u32,
}

/// `rules.equipment`: items and inventory (GAME_RULES § 10).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RawEquipmentRules {
    /// Resource of the scrap.
    pub scrap_resource: String,
    /// Inventory places without any storage room.
    pub inventory_base_capacity: u32,
    /// Experience of each resident present when a workshop is collected.
    #[serde(default)]
    pub xp_per_craft: u32,
    /// Scrap given for a plan already known.
    #[serde(default)]
    pub plan_duplicate_scrap: u32,
}
