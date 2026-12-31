//! Loading of the phase 3 content (`docs/DATA_FORMAT.md` § 13): conversion and one test per
//! validation rule.

use std::path::{Path, PathBuf};

use openshelter_core::data::defs::{CraftKind, ItemData, ItemDef, ItemKind};
use openshelter_core::data::{LoadedPacks, load_packs};
use openshelter_core::error::{DataError, DataErrorKind};
use openshelter_core::ids::ContentId;
use openshelter_core::units::{Milli, Ms};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/packs")
        .join(name)
}

fn load_valid(name: &str) -> LoadedPacks {
    load_packs(&fixture(name)).unwrap_or_else(|errors| panic!("{errors:#?}"))
}

fn id(text: &str) -> ContentId {
    ContentId::parse(text).unwrap()
}

fn error(file: &str, field: &str, kind: DataErrorKind) -> DataError {
    DataError {
        file: file.to_owned(),
        field: field.to_owned(),
        kind,
    }
}

/// Asserts that the errors of fixture `name` are exactly `expected`, in any order.
fn assert_errors(name: &str, expected: &[DataError]) {
    let Err(errors) = load_packs(&fixture(name)) else {
        panic!("{name} loaded without error");
    };
    assert_eq!(errors.len(), expected.len(), "{errors:#?}");
    for one in expected {
        assert!(errors.contains(one), "{one:?} not in {errors:#?}");
    }
}

fn unknown(kind: &'static str, id: &str) -> DataErrorKind {
    DataErrorKind::UnknownReference {
        kind,
        id: id.to_owned(),
    }
}

#[test]
fn phase_three_content_is_converted_to_simulation_units() {
    let loaded = load_valid("valid_phase3");
    assert_eq!(loaded.warnings, []);
    let registry = loaded.registry;

    let ids: Vec<_> = registry.items().map(|i| i.id.to_string()).collect();
    assert_eq!(
        ids,
        ["test:blade", "test:coverall", "test:gear", "test:wire"]
    );
    let blade = registry.item(&id("test:blade")).unwrap();
    assert_eq!(blade.kind(), ItemKind::Weapon);
    assert_eq!(blade.data, ItemData::Weapon { min: 5, max: 9 });
    assert_eq!(blade.rarity, id("test:rare"));
    assert_eq!(blade.scrap_value, Milli::from_units(14));
    assert_eq!(blade.name_key, "item.blade.name");
    assert_eq!(blade.icon, "assets/items/blade.png");
    let coverall = registry.item(&id("test:coverall")).unwrap();
    assert_eq!(coverall.kind(), ItemKind::Outfit);
    assert_eq!(
        coverall.data,
        ItemData::Outfit {
            aptitude_bonus: [(id("test:vigor"), 3)].into(),
            sprite: None,
        }
    );
    assert_eq!(
        registry.item(&id("test:wire")).map(ItemDef::kind),
        Some(ItemKind::Junk)
    );
    assert_eq!(registry.item(&id("test:nothing")), None);

    assert_eq!(registry.recipes().count(), 3);
    let recipe = registry.recipe(&id("test:blade")).unwrap();
    assert_eq!(recipe.kind, CraftKind::Weapon);
    assert_eq!(recipe.result, id("test:blade"));
    assert_eq!(recipe.cost[&id("test:cells")], Milli::from_units(100));
    assert_eq!(recipe.cost[&id("test:scrap")], Milli::from_units(10));
    let ingredients: Vec<_> = recipe
        .ingredients
        .iter()
        .map(|i| (i.item.to_string(), i.count))
        .collect();
    assert_eq!(
        ingredients,
        [("test:wire".to_owned(), 2), ("test:gear".to_owned(), 1)]
    );
    assert_eq!(recipe.base_time, Ms::from_seconds(1_800));
    assert!(recipe.requires_plan);
    let theme_recipe = registry.recipe(&id("test:calm")).unwrap();
    assert_eq!(theme_recipe.kind, CraftKind::Theme);
    assert!(theme_recipe.ingredients.is_empty() && !theme_recipe.requires_plan);

    assert_eq!(registry.themes().count(), 1);
    let theme = registry.theme(&id("test:calm")).unwrap();
    assert_eq!(theme.rarity, id("test:common"));
    let sprites = &theme.rooms[&id("test:dormitory")];
    assert_eq!(
        sprites.get(2).map(|s| s[2].as_str()),
        Some("assets/themes/calm_dormitory_l2_w3.png")
    );

    let workshop = registry.room(&id("test:workshop")).unwrap();
    let crafting = workshop.crafting.as_ref().unwrap();
    assert_eq!(
        crafting.kinds,
        [CraftKind::Weapon, CraftKind::Outfit, CraftKind::Theme]
    );
    assert_eq!(crafting.max_rank.get(1), Some(&0));
    assert_eq!(crafting.max_rank.get(3), Some(&2));
    assert_eq!(crafting.aptitude_weight, 10);
    let storage = registry
        .room(&id("test:storage"))
        .map(|r| r.crafting.clone());
    assert_eq!(storage, None, "valid_phase3 has no storage room");

    let equipment = registry.rules().equipment.as_ref().unwrap();
    assert_eq!(equipment.scrap_resource, id("test:scrap"));
    assert_eq!(equipment.inventory_base_capacity, 4);
    assert_eq!(equipment.xp_per_craft, 40);
    assert_eq!(equipment.plan_duplicate_scrap, Milli::from_units(15));
}

#[test]
fn storage_rooms_can_hold_items() {
    let registry = load_valid("test_equipment").registry;
    let storage = registry.room(&id("test:storage")).unwrap();
    let bonus = storage.inventory_bonus.as_ref().unwrap();
    assert_eq!((bonus.get(1), bonus.get(3)), (Some(&10), Some(&18)));
}

#[test]
fn a_phase_two_pack_has_no_equipment() {
    let registry = load_valid("valid_phase2").registry;
    assert_eq!(registry.rules().equipment, None);
    assert_eq!(registry.items().count(), 0);
    assert_eq!(registry.recipes().count(), 0);
    assert_eq!(registry.themes().count(), 0);
    assert!(registry.rooms().all(|r| r.crafting.is_none()));
}

#[test]
fn invalid_items_are_refused() {
    let coverall = "test/items/coverall.json";
    assert_errors(
        "invalid_items",
        &[
            error(
                "test/items/blade.json",
                "weapon",
                DataErrorKind::MissingBlock { block: "weapon" },
            ),
            error(
                "test/items/wire.json",
                "weapon",
                DataErrorKind::UnexpectedBlock { block: "weapon" },
            ),
            error(
                "test/items/club.json",
                "weapon.damage",
                DataErrorKind::InvalidDamage { min: 3, max: 2 },
            ),
            error(coverall, "rarity", unknown("rarity", "test:mythic")),
            error(
                coverall,
                "outfit.aptitude_bonus.luck",
                unknown("aptitude", "test:luck"),
            ),
            error(
                coverall,
                "outfit.aptitude_bonus.vigor",
                DataErrorKind::InvalidBonus { value: 6, max: 5 },
            ),
            error(
                "test/items/gear.json",
                "outfit.aptitude_bonus",
                DataErrorKind::NoBonus,
            ),
        ],
    );
}

#[test]
fn invalid_recipes_are_refused() {
    let blade = "test/recipes/blade.json";
    let coverall = "test/recipes/coverall.json";
    assert_errors(
        "invalid_recipes",
        &[
            error(blade, "result", DataErrorKind::WrongResultKind),
            error(blade, "cost.gold", unknown("resource", "test:gold")),
            error(
                blade,
                "ingredients[1].item",
                DataErrorKind::DuplicateIngredient {
                    id: "test:wire".to_owned(),
                },
            ),
            error(blade, "ingredients[2].item", unknown("item", "test:plank")),
            error(blade, "ingredients[3].count", DataErrorKind::ZeroValue),
            error(coverall, "result", unknown("item", "test:hat")),
            error(coverall, "base_seconds", DataErrorKind::ZeroValue),
            error(
                "test/recipes/calm.json",
                "result",
                unknown("theme", "test:noisy"),
            ),
        ],
    );
}

#[test]
fn invalid_themes_are_refused() {
    let calm = "test/themes/calm.json";
    assert_errors(
        "invalid_themes",
        &[
            error(calm, "rarity", unknown("rarity", "test:mythic")),
            error(
                calm,
                "rooms.dormitory.2",
                DataErrorKind::WrongSpriteCount {
                    level: "2".to_owned(),
                    expected: 3,
                    found: 0,
                },
            ),
            error(calm, "rooms.sauna", unknown("room", "test:sauna")),
            error("test/themes/void.json", "rooms", DataErrorKind::NoThemeRoom),
        ],
    );
}

#[test]
fn invalid_workshops_are_refused() {
    let workshop = "test/rooms/workshop.json";
    let forge = "test/rooms/forge.json";
    assert_errors(
        "invalid_workshops",
        &[
            error(forge, "-", DataErrorKind::ConflictingRoomFunctions),
            error(workshop, "aptitude", DataErrorKind::MissingAptitude),
            error(forge, "crafting.kinds", DataErrorKind::NoCraftKind),
            error(
                workshop,
                "crafting.kinds",
                DataErrorKind::DuplicateCraftKind,
            ),
            error(
                workshop,
                "crafting.max_rank",
                DataErrorKind::DecreasingRanks,
            ),
            error(
                workshop,
                "crafting.max_rank[2]",
                DataErrorKind::UnknownRank { rank: 7 },
            ),
        ],
    );
}

#[test]
fn equipment_needs_its_rules_and_rarities() {
    assert_errors(
        "invalid_equipment_rules",
        &[
            error(
                "test/pack.json",
                "rules.equipment",
                DataErrorKind::MissingEquipmentRules,
            ),
            error(
                "test/items/blade.json",
                "rarity",
                DataErrorKind::MissingRarities,
            ),
        ],
    );
    assert_errors(
        "invalid_scrap_resource",
        &[error(
            "test/pack.json",
            "rules.equipment.scrap_resource",
            unknown("resource", "test:dust"),
        )],
    );
}
