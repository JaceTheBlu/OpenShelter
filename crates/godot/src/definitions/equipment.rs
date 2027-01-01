//! Definitions of the equipment (phase 3): items, recipes, themes, workshops and the rules
//! of `rules.equipment`. A mechanic the packs do not have is empty or `null`.

use openshelter_core::data::Registry;
use openshelter_core::data::defs::{
    CraftKind, ItemData, ItemDef, ItemKind, RecipeDef, RoomDef, RulesDef, ThemeDef,
};
use openshelter_core::ids::ContentId;
use openshelter_core::queries;
use serde_json::{Map, Value};

use super::object;
use crate::convert::{ms_to_godot, units_to_json};
use crate::snapshot::optional;

/// `[{"id", "pack", "name_key", "description_key", "kind", "rarity", "scrap_value",
/// "sell_value", "icon", "damage", "aptitude_bonus", "sprite", "pet"}]`: `damage` is `[min, max]` for a
/// weapon, `aptitude_bonus` belongs to outfits, `sprite` to outfits and pets, and `pet` is
/// `{"bonus", "min", "max"}` (basis points).
pub(super) fn items(registry: &Registry) -> Value {
    registry.items().map(|def| item(registry, def)).collect()
}

fn item(registry: &Registry, item: &ItemDef) -> Value {
    let kind = match item.kind() {
        ItemKind::Weapon => "weapon",
        ItemKind::Outfit => "outfit",
        ItemKind::Junk => "junk",
        ItemKind::Pet => "pet",
    };
    let (mut damage, mut bonus, mut sprite) = (Value::Null, Value::Null, Value::Null);
    let mut pet = Value::Null;
    match &item.data {
        ItemData::Weapon { min, max } => damage = Value::from(vec![*min, *max]),
        ItemData::Outfit {
            aptitude_bonus,
            sprite: worn,
        } => {
            let entries = aptitude_bonus
                .iter()
                .map(|(id, value)| (id.as_str().to_owned(), Value::from(*value)));
            bonus = Value::Object(entries.collect());
            sprite = optional(worn.clone());
        }
        ItemData::Pet {
            bonus: effect,
            min,
            max,
            sprite: walking,
        } => {
            sprite = Value::from(walking.clone());
            pet = object([
                ("bonus", Value::from(effect.name())),
                ("min", Value::from(min.as_bp())),
                ("max", Value::from(max.as_bp())),
            ]);
        }
        ItemData::Junk => {}
    }
    object([
        ("id", Value::from(item.id.as_str())),
        ("pack", Value::from(item.id.pack())),
        ("name_key", Value::from(item.name_key.clone())),
        ("description_key", Value::from(item.description_key.clone())),
        ("kind", Value::from(kind)),
        ("rarity", Value::from(item.rarity.as_str())),
        ("scrap_value", units_to_json(item.scrap_value)),
        (
            "sell_value",
            units_to_json(queries::sell_value(registry, &item.id)),
        ),
        ("icon", Value::from(item.icon.clone())),
        ("damage", damage),
        ("aptitude_bonus", bonus),
        ("sprite", sprite),
        ("pet", pet),
    ])
}

const fn craft_kind(kind: CraftKind) -> &'static str {
    match kind {
        CraftKind::Weapon => "weapon",
        CraftKind::Outfit => "outfit",
        CraftKind::Theme => "theme",
    }
}

/// `[{"id", "pack", "kind", "result", "cost", "ingredients", "base_time_ms",
/// "requires_plan"}]`; `ingredients` is `[{"item", "count"}]`.
pub(super) fn recipes(registry: &Registry) -> Value {
    registry.recipes().map(recipe).collect()
}

fn recipe(recipe: &RecipeDef) -> Value {
    let cost = recipe
        .cost
        .iter()
        .map(|(id, amount)| (id.as_str().to_owned(), units_to_json(*amount)));
    let ingredients = recipe.ingredients.iter().map(|ingredient| {
        object([
            ("item", Value::from(ingredient.item.as_str())),
            ("count", Value::from(ingredient.count)),
        ])
    });
    object([
        ("id", Value::from(recipe.id.as_str())),
        ("pack", Value::from(recipe.id.pack())),
        ("kind", Value::from(craft_kind(recipe.kind))),
        ("result", Value::from(recipe.result.as_str())),
        ("cost", Value::Object(cost.collect())),
        ("ingredients", ingredients.collect()),
        ("base_time_ms", Value::from(ms_to_godot(recipe.base_time))),
        ("requires_plan", Value::from(recipe.requires_plan)),
    ])
}

/// `[{"id", "pack", "name_key", "rarity", "rooms"}]`; `rooms` gives, for each room type the
/// theme applies to, the sprites of each level like the `sprites` of a room.
pub(super) fn themes(registry: &Registry) -> Value {
    registry.themes().map(theme).collect()
}

fn theme(theme: &ThemeDef) -> Value {
    let rooms: Map<String, Value> = theme
        .rooms
        .iter()
        .map(|(room, levels)| {
            let sprites = levels.iter().map(|level| {
                level
                    .iter()
                    .map(|path| Value::from(path.clone()))
                    .collect::<Value>()
            });
            (room.as_str().to_owned(), sprites.collect())
        })
        .collect();
    object([
        ("id", Value::from(theme.id.as_str())),
        ("pack", Value::from(theme.id.pack())),
        ("name_key", Value::from(theme.name_key.clone())),
        ("rarity", Value::from(theme.rarity.as_str())),
        ("rooms", Value::Object(rooms)),
    ])
}

/// `{"kinds", "max_rank", "aptitude_weight"}` for a workshop, `null` otherwise.
pub(super) fn crafting(room: &RoomDef) -> Value {
    room.crafting.as_ref().map_or(Value::Null, |crafting| {
        object([
            (
                "kinds",
                crafting
                    .kinds
                    .iter()
                    .map(|kind| Value::from(craft_kind(*kind)))
                    .collect(),
            ),
            (
                "max_rank",
                crafting
                    .max_rank
                    .iter()
                    .map(|rank| Value::from(*rank))
                    .collect(),
            ),
            ("aptitude_weight", Value::from(crafting.aptitude_weight)),
        ])
    })
}

/// Places of inventory added by the room, per level, or `null`.
pub(super) fn inventory_bonus(room: &RoomDef) -> Value {
    room.inventory_bonus.as_ref().map_or(Value::Null, |bonus| {
        bonus.iter().map(|places| Value::from(*places)).collect()
    })
}

/// `{"scrap_resource", "inventory_base_capacity", "xp_per_craft",
/// "plan_duplicate_scrap"}`, or `null`.
pub(super) fn rules(rules: &RulesDef) -> Value {
    rules.equipment.as_ref().map_or(Value::Null, |equipment| {
        object([
            (
                "scrap_resource",
                Value::from(ContentId::as_str(&equipment.scrap_resource)),
            ),
            (
                "inventory_base_capacity",
                Value::from(equipment.inventory_base_capacity),
            ),
            ("xp_per_craft", Value::from(equipment.xp_per_craft)),
            (
                "plan_duplicate_scrap",
                units_to_json(equipment.plan_duplicate_scrap),
            ),
        ])
    })
}
