//! Cross-checks of the phase 3 content (`docs/DATA_FORMAT.md` § 13).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::PackContent;
use crate::data::defs::{
    CraftKind, ItemData, ItemDef, ItemKind, LEVEL_COUNT, RecipeDef, RoomDef, ThemeDef,
};
use crate::data::loader::Sourced;
use crate::data::validate::{Known, check_ref, insert_unique};
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;
use crate::units::Ms;

/// What the checks of the equipment read.
struct Content<'a> {
    known: &'a Known,
    /// Rank of each rarity of the loaded packs.
    ranks: BTreeMap<&'a ContentId, u32>,
    /// Highest equipment bonus.
    bonus_max: Option<u32>,
    rooms: BTreeMap<&'a ContentId, &'a RoomDef>,
    items: BTreeMap<&'a ContentId, &'a ItemDef>,
    themes: BTreeSet<&'a ContentId>,
}

/// Checks the items, recipes, themes, workshops and `rules.equipment`.
pub(super) fn check(contents: &[PackContent], known: &Known, errors: &mut Vec<DataError>) {
    let mut ids = [BTreeSet::new(), BTreeSet::new(), BTreeSet::new()];
    let [items, recipes, themes] = &mut ids;
    for content in contents {
        for i in &content.items {
            insert_unique(items, &i.value.id, &i.file, errors);
        }
        for r in &content.recipes {
            insert_unique(recipes, &r.value.id, &r.file, errors);
        }
        for t in &content.themes {
            insert_unique(themes, &t.value.id, &t.file, errors);
        }
    }
    let rarities = contents
        .iter()
        .filter_map(|c| c.rarities.as_ref())
        .flat_map(|file| &file.value.rarities);
    let all = Content {
        known,
        ranks: rarities.map(|r| (&r.id, r.rank)).collect(),
        bonus_max: contents
            .iter()
            .find_map(|c| c.aptitude_bounds.as_ref())
            .map(|bounds| bounds.value.bonus_max),
        rooms: contents
            .iter()
            .flat_map(|c| &c.rooms)
            .map(|r| (&r.value.id, &r.value))
            .collect(),
        items: contents
            .iter()
            .flat_map(|c| &c.items)
            .map(|i| (&i.value.id, &i.value))
            .collect(),
        themes: contents
            .iter()
            .flat_map(|c| &c.themes)
            .map(|t| &t.value.id)
            .collect(),
    };
    for content in contents {
        for item in &content.items {
            check_item(item, &all, errors);
        }
        for recipe in &content.recipes {
            check_recipe(recipe, &all, errors);
        }
        for theme in &content.themes {
            check_theme(theme, &all, errors);
        }
        for room in &content.rooms {
            check_workshop(room, &all, errors);
        }
    }
    check_rules(contents, &all, errors);
}

/// Reports `kind` on `field` of `file`.
fn report(errors: &mut Vec<DataError>, file: &str, field: &str, kind: DataErrorKind) {
    errors.push(DataError {
        file: file.to_owned(),
        field: field.to_owned(),
        kind,
    });
}

/// Rarity of an item or a theme.
fn check_rarity(rarity: &ContentId, file: &str, all: &Content<'_>, errors: &mut Vec<DataError>) {
    // Without any rarity, `MissingRarities` says it once.
    if !all.ranks.is_empty() && !all.ranks.contains_key(rarity) {
        let id = rarity.to_string();
        let kind = DataErrorKind::UnknownReference { kind: "rarity", id };
        report(errors, file, "rarity", kind);
    }
}

fn check_item(item: &Sourced<ItemDef>, all: &Content<'_>, errors: &mut Vec<DataError>) {
    let (def, file) = (&item.value, item.file.as_str());
    check_rarity(&def.rarity, file, all, errors);
    let ItemData::Outfit { aptitude_bonus, .. } = &def.data else {
        return;
    };
    if aptitude_bonus.is_empty() {
        report(
            errors,
            file,
            "outfit.aptitude_bonus",
            DataErrorKind::NoBonus,
        );
    }
    for (aptitude, &value) in aptitude_bonus {
        let field = format!("outfit.aptitude_bonus.{}", aptitude.thing());
        check_ref(
            &all.known.aptitudes,
            "aptitude",
            aptitude,
            file,
            &field,
            errors,
        );
        if let Some(max) = all.bonus_max
            && !(1..=max).contains(&value)
        {
            report(
                errors,
                file,
                &field,
                DataErrorKind::InvalidBonus { value, max },
            );
        }
    }
}

fn check_recipe(recipe: &Sourced<RecipeDef>, all: &Content<'_>, errors: &mut Vec<DataError>) {
    let (def, file) = (&recipe.value, recipe.file.as_str());
    let expected = match def.kind {
        CraftKind::Weapon => Some(ItemKind::Weapon),
        CraftKind::Outfit => Some(ItemKind::Outfit),
        CraftKind::Theme => None,
    };
    let unknown = |kind| DataErrorKind::UnknownReference {
        kind,
        id: def.result.to_string(),
    };
    match (expected, all.items.get(&def.result)) {
        (None, _) if !all.themes.contains(&def.result) => {
            report(errors, file, "result", unknown("theme"));
        }
        (Some(_), None) => report(errors, file, "result", unknown("item")),
        (Some(kind), Some(item)) if item.kind() != kind => {
            report(errors, file, "result", DataErrorKind::WrongResultKind);
        }
        _ => {}
    }
    for resource in def.cost.keys() {
        let field = format!("cost.{}", resource.thing());
        check_ref(
            &all.known.resources,
            "resource",
            resource,
            file,
            &field,
            errors,
        );
    }
    let mut seen = BTreeSet::new();
    for (index, ingredient) in def.ingredients.iter().enumerate() {
        let field = format!("ingredients[{index}].item");
        let id = ingredient.item.to_string();
        if !all.items.contains_key(&ingredient.item) {
            let kind = DataErrorKind::UnknownReference { kind: "item", id };
            report(errors, file, &field, kind);
        } else if !seen.insert(&ingredient.item) {
            report(
                errors,
                file,
                &field,
                DataErrorKind::DuplicateIngredient { id },
            );
        }
        if ingredient.count == 0 {
            let field = format!("ingredients[{index}].count");
            report(errors, file, &field, DataErrorKind::ZeroValue);
        }
    }
    if def.base_time == Ms::ZERO {
        report(errors, file, "base_seconds", DataErrorKind::ZeroValue);
    }
}

/// A theme names existing rooms, with the sprites of the levels and widths of each.
fn check_theme(theme: &Sourced<ThemeDef>, all: &Content<'_>, errors: &mut Vec<DataError>) {
    let (def, file) = (&theme.value, theme.file.as_str());
    check_rarity(&def.rarity, file, all, errors);
    if def.rooms.is_empty() {
        report(errors, file, "rooms", DataErrorKind::NoThemeRoom);
    }
    for (room, levels) in &def.rooms {
        let Some(room_def) = all.rooms.get(room) else {
            let id = room.to_string();
            let kind = DataErrorKind::UnknownReference { kind: "room", id };
            report(errors, file, &format!("rooms.{}", room.thing()), kind);
            continue;
        };
        let expected = if room_def.mergeable { LEVEL_COUNT } else { 1 };
        for (level, sprites) in (1..).zip(levels.iter()) {
            if sprites.len() != expected {
                let kind = DataErrorKind::WrongSpriteCount {
                    level: level.to_string(),
                    expected,
                    found: sprites.len(),
                };
                report(
                    errors,
                    file,
                    &format!("rooms.{}.{level}", room.thing()),
                    kind,
                );
            }
        }
    }
}

/// The kinds of a workshop are a set, its ranks grow and exist in the rarities.
fn check_workshop(room: &Sourced<RoomDef>, all: &Content<'_>, errors: &mut Vec<DataError>) {
    let (Some(crafting), file) = (&room.value.crafting, room.file.as_str()) else {
        return;
    };
    if crafting.kinds.is_empty() {
        report(errors, file, "crafting.kinds", DataErrorKind::NoCraftKind);
    }
    let kinds: BTreeSet<CraftKind> = crafting.kinds.iter().copied().collect();
    if kinds.len() != crafting.kinds.len() {
        report(
            errors,
            file,
            "crafting.kinds",
            DataErrorKind::DuplicateCraftKind,
        );
    }
    let ranks: Vec<u32> = crafting.max_rank.iter().copied().collect();
    if !ranks.is_sorted() {
        report(
            errors,
            file,
            "crafting.max_rank",
            DataErrorKind::DecreasingRanks,
        );
    }
    for (index, &rank) in ranks.iter().enumerate() {
        if !all.ranks.is_empty() && !all.ranks.values().any(|&known| known == rank) {
            let field = format!("crafting.max_rank[{index}]");
            report(errors, file, &field, DataErrorKind::UnknownRank { rank });
        }
    }
}

/// `rules.equipment` names a resource and is there for the items, recipes and themes;
/// those need `rarities.json`.
fn check_rules(contents: &[PackContent], all: &Content<'_>, errors: &mut Vec<DataError>) {
    let first = contents
        .iter()
        .flat_map(|c| {
            let items = c.items.iter().map(|i| i.file.as_str());
            let recipes = c.recipes.iter().map(|r| r.file.as_str());
            items
                .chain(recipes)
                .chain(c.themes.iter().map(|t| t.file.as_str()))
        })
        .next();
    for rules in contents.iter().filter_map(|c| c.rules.as_ref()) {
        let (def, file) = (&rules.value, rules.file.as_str());
        match &def.equipment {
            Some(equipment) => {
                let field = "rules.equipment.scrap_resource";
                let id = &equipment.scrap_resource;
                check_ref(&all.known.resources, "resource", id, file, field, errors);
            }
            None if first.is_some() => {
                report(
                    errors,
                    file,
                    "rules.equipment",
                    DataErrorKind::MissingEquipmentRules,
                );
            }
            None => {}
        }
    }
    if let Some(file) = first
        && contents.iter().all(|c| c.rarities.is_none())
    {
        report(errors, file, "rarity", DataErrorKind::MissingRarities);
    }
}
