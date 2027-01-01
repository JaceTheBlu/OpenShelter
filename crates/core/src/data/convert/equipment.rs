//! Converts the items, recipes, themes and workshops (`docs/DATA_FORMAT.md` § 13).

use std::collections::BTreeMap;

use crate::data::convert::{Ctx, extras, seconds, units};
use crate::data::defs::{
    ByLevel, CraftKind, CraftingDef, EquipmentRulesDef, Ingredient, ItemData, ItemDef, LEVEL_COUNT,
    RecipeDef, ThemeDef,
};
use crate::data::loader::Sourced;
use crate::data::raw::{
    RawCraftKind, RawCrafting, RawEquipmentRules, RawItem, RawItemKind, RawRecipe, RawTheme,
};
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;

/// Level keys of the sprites, in order.
const SPRITE_LEVELS: [&str; LEVEL_COUNT] = ["1", "2", "3"];

/// Converts every file of a directory with `convert_one`.
pub(super) fn convert_all<R, T>(
    pack: &str,
    files: &[Sourced<R>],
    errors: &mut Vec<DataError>,
    convert_one: impl Fn(&mut Ctx<'_>, &R) -> Option<T>,
) -> Vec<Sourced<T>> {
    files
        .iter()
        .filter_map(|file| {
            let mut ctx = Ctx {
                pack,
                file: &file.file,
                errors: &mut *errors,
            };
            let value = convert_one(&mut ctx, &file.value)?;
            Some(Sourced {
                file: file.file.clone(),
                value,
            })
        })
        .collect()
}

/// Converts one item.
pub(super) fn item(ctx: &mut Ctx<'_>, raw: &RawItem) -> Option<ItemDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let rarity = ctx.id("rarity", &raw.rarity);
    let data = item_data(ctx, raw);
    Some(ItemDef {
        id: id?,
        name_key: raw.name_key.clone(),
        description_key: raw.description_key.clone(),
        rarity: rarity?,
        scrap_value: units(raw.scrap_value),
        icon: raw.icon.clone(),
        data: data?,
    })
}

/// The values of the kind of an item: its block is there, and only its block.
fn item_data(ctx: &mut Ctx<'_>, raw: &RawItem) -> Option<ItemData> {
    let blocks = [
        ("weapon", RawItemKind::Weapon, raw.weapon.is_some()),
        ("outfit", RawItemKind::Outfit, raw.outfit.is_some()),
        ("pet", RawItemKind::Pet, raw.pet.is_some()),
    ];
    let mut is_valid = true;
    for (block, kind, present) in blocks {
        if present != (raw.kind == kind) {
            let error = if present {
                DataErrorKind::UnexpectedBlock { block }
            } else {
                DataErrorKind::MissingBlock { block }
            };
            ctx.error(block, error);
            is_valid = false;
        }
    }
    let data = match (raw.kind, &raw.weapon, &raw.outfit) {
        (RawItemKind::Weapon, Some(weapon), _) => {
            let [min, max] = weapon.damage;
            if min > max {
                ctx.error("weapon.damage", DataErrorKind::InvalidDamage { min, max });
            }
            Some(ItemData::Weapon { min, max })
        }
        (RawItemKind::Outfit, _, Some(outfit)) => {
            let bonus: Vec<_> = outfit
                .aptitude_bonus
                .iter()
                .map(|(aptitude, value)| {
                    let field = format!("outfit.aptitude_bonus.{aptitude}");
                    Some((ctx.id(&field, aptitude)?, *value))
                })
                .collect();
            let aptitude_bonus: Option<BTreeMap<ContentId, u32>> = bonus.into_iter().collect();
            Some(ItemData::Outfit {
                aptitude_bonus: aptitude_bonus?,
                sprite: outfit.sprite.clone(),
            })
        }
        (RawItemKind::Junk, _, _) => Some(ItemData::Junk),
        (RawItemKind::Pet, _, _) => raw.pet.as_ref().and_then(|pet| extras::pet(ctx, pet)),
        _ => None,
    };
    data.filter(|_| is_valid)
}

/// Kind of a recipe from the raw kind.
const fn craft_kind(raw: RawCraftKind) -> CraftKind {
    match raw {
        RawCraftKind::Weapon => CraftKind::Weapon,
        RawCraftKind::Outfit => CraftKind::Outfit,
        RawCraftKind::Theme => CraftKind::Theme,
    }
}

/// Converts one recipe.
pub(super) fn recipe(ctx: &mut Ctx<'_>, raw: &RawRecipe) -> Option<RecipeDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let result = ctx.id("result", &raw.result);
    let cost: Vec<_> = raw
        .cost
        .iter()
        .map(|(resource, amount)| {
            let field = format!("cost.{resource}");
            Some((ctx.id(&field, resource)?, units(*amount)))
        })
        .collect();
    let ingredients: Vec<_> = raw
        .ingredients
        .iter()
        .enumerate()
        .map(|(index, ingredient)| {
            let field = format!("ingredients[{index}].item");
            Some(Ingredient {
                item: ctx.id(&field, &ingredient.item)?,
                count: ingredient.count,
            })
        })
        .collect();
    Some(RecipeDef {
        id: id?,
        kind: craft_kind(raw.kind),
        result: result?,
        cost: cost.into_iter().collect::<Option<_>>()?,
        ingredients: ingredients.into_iter().collect::<Option<_>>()?,
        base_time: seconds(raw.base_seconds),
        requires_plan: raw.requires_plan,
    })
}

/// Converts one theme. A missing level has no sprite: the validation counts them.
pub(super) fn theme(ctx: &mut Ctx<'_>, raw: &RawTheme) -> Option<ThemeDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let rarity = ctx.id("rarity", &raw.rarity);
    let rooms: Vec<_> = raw
        .rooms
        .iter()
        .map(|(room, sprites)| {
            for level in sprites.keys() {
                if !SPRITE_LEVELS.contains(&level.as_str()) {
                    let level = level.clone();
                    let field = format!("rooms.{room}.{level}");
                    ctx.error(&field, DataErrorKind::UnknownSpriteLevel { level });
                }
            }
            let levels = SPRITE_LEVELS.map(|level| sprites.get(level).cloned().unwrap_or_default());
            let field = format!("rooms.{room}");
            Some((ctx.id(&field, room)?, ByLevel::new(levels)))
        })
        .collect();
    Some(ThemeDef {
        id: id?,
        name_key: raw.name_key.clone(),
        rarity: rarity?,
        rooms: rooms.into_iter().collect::<Option<_>>()?,
    })
}

/// Converts the `crafting` of a room.
pub(super) fn crafting(ctx: &mut Ctx<'_>, raw: &RawCrafting) -> Option<CraftingDef> {
    let max_rank = ctx.levels("crafting.max_rank", &raw.max_rank, |v| v);
    Some(CraftingDef {
        kinds: raw.kinds.iter().copied().map(craft_kind).collect(),
        max_rank: max_rank?,
        aptitude_weight: raw.aptitude_weight,
    })
}

/// Converts `rules.equipment`.
pub(super) fn equipment_rules(
    ctx: &mut Ctx<'_>,
    raw: &RawEquipmentRules,
) -> Option<EquipmentRulesDef> {
    let scrap = ctx.id("rules.equipment.scrap_resource", &raw.scrap_resource);
    Some(EquipmentRulesDef {
        scrap_resource: scrap?,
        inventory_base_capacity: raw.inventory_base_capacity,
        xp_per_craft: raw.xp_per_craft,
        plan_duplicate_scrap: units(raw.plan_duplicate_scrap),
    })
}
