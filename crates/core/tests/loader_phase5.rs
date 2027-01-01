//! Loading of the phase 5 content (`docs/DATA_FORMAT.md` § 15): conversion and one case per
//! validation rule, on copies of `test_minimal` with a few lines changed.

use std::fs;
use std::path::{Path, PathBuf};

use openshelter_core::data::defs::{ItemData, LootKind, Modifiers, ObjectiveKind, PetBonus};
use openshelter_core::data::load_packs;
use openshelter_core::error::{DataError, DataErrorKind};
use openshelter_core::test_support::{fixture_dir, fixture_registry, id, units};
use openshelter_core::units::{Bp, Milli, Ms};

/// A change of a file of the pack: the file, the text replaced, the new text.
type Patch<'a> = (&'a str, &'a str, &'a str);

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// The errors of `test_minimal` with `patches` applied, in a temporary directory `name`.
fn errors_of(name: &str, patches: &[Patch<'_>]) -> Vec<DataError> {
    let root: PathBuf =
        std::env::temp_dir().join(format!("openshelter_phase5_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy(&fixture_dir("test_minimal"), &root);
    for (file, from, to) in patches {
        let path = root.join("test").join(file);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "{file}: {from}");
        fs::write(path, text.replacen(from, to, 1)).unwrap();
    }
    let errors = load_packs(&root).err().unwrap_or_default();
    fs::remove_dir_all(&root).unwrap();
    errors
}

fn error(file: &str, field: &str, kind: DataErrorKind) -> DataError {
    DataError {
        file: format!("test/{file}"),
        field: field.to_owned(),
        kind,
    }
}

fn unknown(kind: &'static str, id: &str) -> DataErrorKind {
    DataErrorKind::UnknownReference {
        kind,
        id: id.to_owned(),
    }
}

#[test]
fn pets_robots_crates_and_door_are_converted() {
    let registry = fixture_registry("test_minimal");
    let hound = registry.item(&id("test:hound")).unwrap();
    assert_eq!(
        hound.data,
        ItemData::Pet {
            bonus: PetBonus::Damage,
            min: Bp::from_bp(1_000),
            max: Bp::from_bp(2_000),
            sprite: "assets/pets/hound_walk.png".to_owned(),
        }
    );
    let bot = registry.robot(&id("test:bot")).unwrap();
    assert_eq!(
        (bot.health, bot.collect_interval, bot.combat_dps),
        (units(100), Ms::from_seconds(5), units(4))
    );
    let explore = bot.explore.unwrap();
    assert_eq!((explore.cells_min, explore.cells_max), (3, 8));
    assert_eq!(explore.max_time, Ms::from_seconds(12 * 3_600));
    let supply = registry.supply_crate(&id("test:box")).unwrap();
    assert_eq!(supply.cards, 3);
    assert_eq!(supply.guaranteed.as_ref().unwrap().min_rank, 1);
    let table = registry.loot_table(&id("test:box")).unwrap();
    assert_eq!(
        table.entries[4].result,
        LootKind::Crate {
            supply: id("test:kennel"),
            count: 1
        }
    );
    // The rank of a resident or of a robot is that of its rarity.
    assert_eq!((table.entries[2].rank, table.entries[3].rank), (1, 1));
    let door = registry.entrance().unwrap().door.as_ref().unwrap();
    assert_eq!(*door.get(2).unwrap(), Milli::from_units(600));
    let rules = registry.rules();
    assert_eq!(rules.robots.unwrap().max_count, 2);
    assert_eq!(rules.crates.unwrap().resident_fallback, units(30));
}

#[test]
fn unchanged_copies_load() {
    assert_eq!(errors_of("unchanged", &[]), []);
}

#[test]
fn values_of_pets_robots_crates_and_door_are_checked() {
    let errors = errors_of(
        "values",
        &[
            ("items/hound.json", "0.1", "0.3"),
            ("robots/bot.json", "\"health\": 100", "\"health\": 0"),
            ("robots/bot.json", "\"max_hours\": 12", "\"max_hours\": 0"),
            ("crates/kennel.json", "\"cards\": 1", "\"cards\": 0"),
            ("rooms/entrance.json", "      600,", "      0,"),
        ],
    );
    let range = DataErrorKind::InvalidRange {
        min: 3_000,
        max: 2_000,
    };
    for expected in [
        error("items/hound.json", "pet.value", range),
        error("robots/bot.json", "health", DataErrorKind::ZeroValue),
        error(
            "robots/bot.json",
            "explore.max_hours",
            DataErrorKind::ZeroValue,
        ),
        error("crates/kennel.json", "cards", DataErrorKind::ZeroValue),
        error(
            "rooms/entrance.json",
            "door.health[1]",
            DataErrorKind::ZeroValue,
        ),
    ] {
        assert!(
            errors.contains(&expected),
            "{expected:?} not in {errors:#?}"
        );
    }
}

#[test]
fn a_pet_needs_its_block_and_a_door_the_entrance() {
    let block = errors_of(
        "block",
        &[(
            "items/hound.json",
            "\"kind\": \"pet\"",
            "\"kind\": \"junk\"",
        )],
    );
    let expected = error(
        "items/hound.json",
        "pet",
        DataErrorKind::UnexpectedBlock { block: "pet" },
    );
    assert!(block.contains(&expected), "{block:#?}");
    let door = errors_of(
        "door",
        &[(
            "rooms/gym.json",
            "\"sprites\"",
            "\"door\": {\"health\": [1, 2, 3]}, \"sprites\"",
        )],
    );
    let kind = DataErrorKind::UnexpectedField { field: "door" };
    assert_eq!(door, [error("rooms/gym.json", "door", kind)]);
}

#[test]
fn references_of_phase_5_are_checked() {
    let errors = errors_of(
        "references",
        &[
            ("robots/bot.json", "\"rare\"", "\"epic\""),
            (
                "crates/kennel.json",
                "\"table\": \"kennel\"",
                "\"table\": \"nope\"",
            ),
            (
                "loot_tables/box.json",
                "\"robot\": \"bot\"",
                "\"robot\": \"nope\"",
            ),
            ("loot_tables/box.json", "\"count\": 1", "\"count\": 0"),
            (
                "loot_tables/box.json",
                "\"rarity\": \"rare\"",
                "\"rarity\": \"epic\"",
            ),
        ],
    );
    let file = "loot_tables/box.json";
    for expected in [
        error("robots/bot.json", "rarity", unknown("rarity", "test:epic")),
        error(
            "crates/kennel.json",
            "table",
            unknown("loot table", "test:nope"),
        ),
        error(file, "entries[3].robot", unknown("robot", "test:nope")),
        error(file, "entries[4].count", DataErrorKind::ZeroValue),
        error(file, "entries[2].rarity", unknown("rarity", "test:epic")),
    ] {
        assert!(
            errors.contains(&expected),
            "{expected:?} not in {errors:#?}"
        );
    }
    assert_eq!(errors.len(), 5, "{errors:#?}");
}

#[test]
fn robots_and_crates_need_their_rules() {
    let errors = errors_of(
        "rules_absent",
        &[(
            "pack.json",
            ",\n    \"robots\": {\n      \"max_count\": 2,\n      \"robot_fallback_cells\": 50\n    },\n    \"crates\": {\n      \"resident_fallback_cells\": 30\n    }",
            "",
        )],
    );
    for block in ["robots", "crates"] {
        let expected = error(
            "pack.json",
            &format!("rules.{block}"),
            DataErrorKind::MissingRulesBlock { block },
        );
        assert!(
            errors.contains(&expected),
            "{expected:?} not in {errors:#?}"
        );
    }
}

#[test]
fn a_crate_cannot_contain_itself() {
    // box → table box → crate kennel → table kennel → crate box.
    let errors = errors_of(
        "cycle",
        &[(
            "loot_tables/kennel.json",
            "\"entries\": [",
            "\"entries\": [{\"weight\": 1, \"type\": \"crate\", \"crate\": \"box\", \"count\": 1},",
        )],
    );
    let crates = vec!["test:box".to_owned(), "test:kennel".to_owned()];
    assert_eq!(
        errors,
        [error(
            "crates/box.json",
            "table",
            DataErrorKind::CrateCycle { crates }
        )]
    );
}

#[test]
fn objectives_modes_and_seasons_are_converted() {
    let registry = fixture_registry("test_minimal");
    let gather = registry.objective(&id("test:gather")).unwrap();
    assert_eq!(gather.stat.as_str(), "collected:test:food");
    assert_eq!(
        gather.kind,
        ObjectiveKind::Daily {
            target_min: 10,
            target_max: 30,
            step: 10,
            weight: 2,
            min_population: 100,
            season: None,
        }
    );
    assert_eq!(gather.reward.resources[&id("test:cells")], units(40));
    let builder = registry.objective(&id("test:builder")).unwrap();
    assert_eq!(builder.kind, ObjectiveKind::Achievement { target: 30 });
    assert_eq!(registry.modifiers(None), Modifiers::NEUTRAL);
    let hard = registry.modifiers(Some(&id("test:hard")));
    assert!(!hard.revive_allowed && hard.accelerator_allowed);
    assert_eq!(
        (
            hard.incident_chance,
            hard.enemy_damage,
            hard.rush_fail_bonus
        ),
        (Bp::from_bp(15_000), Bp::from_bp(12_500), Bp::from_bp(1_000))
    );
    let winter = registry.season(&id("test:winter")).unwrap();
    assert_eq!((winter.start.month, winter.start.day), (12, 15));
    assert_eq!((winter.end.month, winter.end.day), (1, 5));
    assert_eq!(winter.visitor_reward, Bp::from_bp(20_000));
    assert_eq!(registry.rules().objectives.unwrap().slots, 2);
    assert_eq!(registry.rules().visitor, None);
}

#[test]
fn counter_names_and_dates_are_checked() {
    let errors = errors_of(
        "stats",
        &[
            ("objectives/gather.json", "collected:food", "collected"),
            (
                "objectives/build.json",
                "\"rooms_built\"",
                "\"rooms_painted\"",
            ),
            (
                "objectives/builder.json",
                "\"rooms_built\"",
                "\"level_ups:gym\"",
            ),
            ("seasons/winter.json", "12-15", "02-29"),
        ],
    );
    let stat = |stat: &str| DataErrorKind::InvalidStat {
        stat: stat.to_owned(),
    };
    let date = DataErrorKind::InvalidMonthDay {
        date: "02-29".to_owned(),
    };
    for expected in [
        error("objectives/gather.json", "stat", stat("collected")),
        error("objectives/build.json", "stat", stat("rooms_painted")),
        error("objectives/builder.json", "stat", stat("level_ups:gym")),
        error("seasons/winter.json", "start", date),
    ] {
        assert!(
            errors.contains(&expected),
            "{expected:?} not in {errors:#?}"
        );
    }
}

#[test]
fn values_of_objectives_and_visitor_are_checked() {
    let visitor = "\"visitor\": {\"check_interval_seconds\": 0, \"chance_base\": 0.02, \
        \"chance_per_fortune\": 0.002, \"stay_seconds\": 8, \"cells\": [5, 4], \
        \"cells_fortune_weight\": 5, \"crate_chance\": 0.05, \"crate\": \"nope\"}, ";
    let errors = errors_of(
        "progress",
        &[
            (
                "objectives/gather.json",
                "\"target_step\": 10",
                "\"target_step\": 15",
            ),
            (
                "objectives/builder.json",
                "\"target\": 3",
                "\"target\": 3, \"weight\": 2",
            ),
            (
                "modes.json",
                "\"default\": \"normal\"",
                "\"default\": \"nope\"",
            ),
            ("pack.json", "\"slots\": 2", "\"slots\": 6"),
            (
                "pack.json",
                "\"objectives\": {",
                &format!("{visitor}\"objectives\": {{"),
            ),
        ],
    );
    for expected in [
        error(
            "objectives/gather.json",
            "target_step",
            DataErrorKind::UnevenRange {
                min: 10,
                max: 30,
                step: 15,
            },
        ),
        error(
            "objectives/builder.json",
            "weight",
            DataErrorKind::UnexpectedField { field: "weight" },
        ),
        error("modes.json", "default", unknown("mode", "test:nope")),
        error(
            "pack.json",
            "rules.objectives.slots",
            DataErrorKind::OutOfRange { value: 6, max: 5 },
        ),
        error(
            "pack.json",
            "rules.visitor.check_interval_seconds",
            DataErrorKind::ZeroValue,
        ),
        error(
            "pack.json",
            "rules.visitor.cells",
            DataErrorKind::InvalidRange { min: 5, max: 4 },
        ),
    ] {
        assert!(
            errors.contains(&expected),
            "{expected:?} not in {errors:#?}"
        );
    }
}

#[test]
fn references_of_objectives_and_seasons_are_checked() {
    let errors = errors_of(
        "progress_references",
        &[
            ("objectives/gather.json", "collected:food", "collected:gold"),
            ("objectives/build.json", "\"box\": 1", "\"nope\": 1"),
            ("seasons/winter.json", "\"box\": 1", "\"nope\": 1"),
        ],
    );
    assert_eq!(
        errors,
        [
            error(
                "objectives/build.json",
                "reward.crates",
                unknown("crate", "test:nope")
            ),
            error(
                "objectives/gather.json",
                "stat",
                unknown("resource", "test:gold")
            ),
            error(
                "seasons/winter.json",
                "gift.crates",
                unknown("crate", "test:nope")
            ),
        ]
    );
}
