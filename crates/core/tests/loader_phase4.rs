//! Loading of the phase 4 content (`docs/DATA_FORMAT.md` § 14): conversion and one test per
//! validation rule.

use std::path::{Path, PathBuf};

use openshelter_core::data::defs::{EventEffect, ItemKind, JournalKind, LootKind};
use openshelter_core::data::{LoadedPacks, load_packs};
use openshelter_core::error::{DataError, DataErrorKind, DecimalError};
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
fn enemies_and_loot_tables_are_converted_to_simulation_units() {
    let loaded = load_valid("test_minimal");
    assert_eq!(loaded.warnings, []);
    let registry = loaded.registry;

    assert_eq!(registry.enemies().count(), 2);
    let brute = registry.enemy(&id("test:brute")).unwrap();
    assert_eq!(
        (
            brute.health,
            brute.damage_min,
            brute.damage_max,
            brute.xp_reward
        ),
        (45, 3, 6, 25)
    );
    // 2.2 s.
    assert_eq!(brute.attack_interval, Ms::from_millis(2_200));
    assert_eq!(brute.loot, Some(id("test:junk")));
    assert_eq!(registry.enemy(&id("test:dog")).unwrap().loot, None);

    assert_eq!(registry.loot_tables().count(), 3);
    let early = registry.loot_table(&id("test:early")).unwrap();
    assert_eq!((early.rolls, early.entries.len()), (1, 5));
    assert_eq!(
        early.entries[1].result,
        LootKind::Table {
            table: id("test:junk")
        }
    );
    assert_eq!(
        early.entries[2].result,
        LootKind::ItemRarity {
            kind: ItemKind::Outfit,
            rarity: id("test:common")
        }
    );
    assert_eq!(
        early.entries[4].result,
        LootKind::Resource {
            resource: id("test:scrap"),
            min: 2,
            max: 6
        }
    );
}

#[test]
fn exploration_and_journal_are_converted_to_simulation_units() {
    let registry = load_valid("test_minimal").registry;
    let exploration = registry.exploration().unwrap();
    assert_eq!(exploration.round, Ms::from_seconds(60));
    assert_eq!(exploration.combat_max_seconds, 120);
    assert_eq!(exploration.rad_per_round, Milli::from_millis(800));
    assert_eq!((exploration.cells_min, exploration.cells_max), (1, 4));
    assert_eq!(exploration.combat_aptitude, id("test:vigor"));
    let weights = exploration.encounters;
    assert_eq!(
        [weights.quiet, weights.combat, weights.find, weights.event],
        [45, 25, 22, 8]
    );
    assert_eq!(exploration.find_tables[1].min_hours, 4);
    assert_eq!(exploration.enemies[1].enemy, id("test:brute"));
    let storm = &exploration.events[1];
    assert_eq!(storm.id, id("test:storm"));
    assert_eq!(
        storm.effects,
        [
            EventEffect::Radiation(Milli::from_units(5)),
            EventEffect::Damage(Milli::from_units(8)),
            EventEffect::Heal(Milli::from_millis(1_500)),
        ]
    );
    let journal = registry.journal().unwrap();
    assert_eq!(journal.entries.len(), JournalKind::ALL.len());
    assert_eq!(
        journal.entries[&JournalKind::CombatWon],
        ["journal.combat_won.1", "journal.combat_won.2"]
    );
}

#[test]
fn a_pack_without_outside_content_still_loads() {
    let registry = load_valid("valid_phase3").registry;
    assert!(registry.exploration().is_none());
    assert!(registry.journal().is_none());
    assert_eq!(registry.enemies().count(), 0);
}

#[test]
fn enemy_values_are_checked() {
    let file = |name: &str| format!("test/enemies/{name}.json");
    assert_errors(
        "invalid_enemies",
        &[
            error(&file("zero"), "health", DataErrorKind::ZeroValue),
            error(
                &file("zero"),
                "attack_interval_seconds",
                DataErrorKind::ZeroValue,
            ),
            error(
                &file("wild"),
                "damage",
                DataErrorKind::InvalidDamage { min: 3, max: 1 },
            ),
            error(&file("wild"), "loot", unknown("loot table", "test:gone")),
            error(
                &file("slow"),
                "attack_interval_seconds",
                DecimalError::TooManyDecimals {
                    text: "1.2345".to_owned(),
                    max: 3,
                }
                .into(),
            ),
        ],
    );
}

#[test]
fn loot_entries_are_checked() {
    let file = |name: &str| format!("test/loot_tables/{name}.json");
    let refs = file("refs");
    assert_errors(
        "invalid_loot_tables",
        &[
            error(&file("empty"), "rolls", DataErrorKind::ZeroValue),
            error(&file("empty"), "entries", DataErrorKind::NoWeight),
            error(
                &file("fields"),
                "entries[0].amount",
                DataErrorKind::UnexpectedField { field: "amount" },
            ),
            error(
                &file("fields"),
                "entries[0].item",
                DataErrorKind::MissingField { field: "item" },
            ),
            error(
                &refs,
                "entries[0].amount",
                DataErrorKind::InvalidRange { min: 3, max: 2 },
            ),
        ],
    );
}

#[test]
fn loot_references_are_checked() {
    // The range error of the first entry stops the conversion of the table `refs`: the
    // references are checked in a second fixture.
    let file = "test/loot_tables/refs.json";
    assert_errors(
        "invalid_loot_references",
        &[
            error(
                file,
                "entries[0].resource",
                unknown("resource", "test:gold"),
            ),
            error(file, "entries[1].item", unknown("item", "test:sword")),
            error(
                file,
                "entries[2].rarity",
                DataErrorKind::NoMatchingItem {
                    rarity: "test:common".to_owned(),
                },
            ),
            error(file, "entries[3].rarity", unknown("rarity", "test:mythic")),
            error(
                file,
                "entries[4].recipe",
                DataErrorKind::NotAPlanRecipe {
                    recipe: "test:coverall".to_owned(),
                },
            ),
            error(file, "entries[5].recipe", unknown("recipe", "test:nothing")),
            error(file, "entries[6].table", unknown("loot table", "test:gone")),
        ],
    );
}

#[test]
fn cycles_between_loot_tables_are_refused() {
    let tables = vec!["test:alpha".to_owned(), "test:beta".to_owned()];
    assert_errors(
        "invalid_loot_cycle",
        &[error(
            "test/loot_tables/alpha.json",
            "entries",
            DataErrorKind::TableCycle { tables },
        )],
    );
}

#[test]
fn chains_of_more_than_four_loot_tables_are_refused() {
    // a → b → c → d → e: five tables.
    assert_errors(
        "invalid_loot_depth",
        &[error(
            "test/loot_tables/t_a.json",
            "entries",
            DataErrorKind::TableTooDeep { max: 4 },
        )],
    );
}

const EXPLORATION: &str = "test/exploration.json";

#[test]
fn exploration_values_are_checked() {
    assert_errors(
        "invalid_exploration_values",
        &[
            error(EXPLORATION, "round_seconds", DataErrorKind::ZeroValue),
            error(EXPLORATION, "combat_max_seconds", DataErrorKind::ZeroValue),
            error(
                EXPLORATION,
                "cells",
                DataErrorKind::InvalidRange { min: 4, max: 1 },
            ),
            error(EXPLORATION, "encounter_weights", DataErrorKind::NoWeight),
            error(EXPLORATION, "find_tables", DataErrorKind::InvalidHourSteps),
            error(EXPLORATION, "enemies", DataErrorKind::NoEarlyEnemy),
        ],
    );
}

#[test]
fn exploration_events_are_checked() {
    assert_errors(
        "invalid_exploration_events",
        &[
            error(EXPLORATION, "events[0].journal", DataErrorKind::EmptyList),
            error(
                EXPLORATION,
                "events[0].effects[0].amount",
                DecimalError::InvalidSyntax {
                    text: "1.5".to_owned(),
                }
                .into(),
            ),
            error(
                EXPLORATION,
                "events[0].effects[1].resources",
                DataErrorKind::UnexpectedField { field: "resources" },
            ),
            error(
                EXPLORATION,
                "events[0].effects[1].amount",
                DataErrorKind::MissingField { field: "amount" },
            ),
            error(
                EXPLORATION,
                "events[0].effects[2].resources.cells",
                DataErrorKind::InvalidRange { min: 2, max: 1 },
            ),
            error(
                EXPLORATION,
                "events[1].id",
                DataErrorKind::DuplicateId {
                    id: "test:cache".to_owned(),
                },
            ),
        ],
    );
}

#[test]
fn exploration_references_are_checked() {
    assert_errors(
        "invalid_exploration_references",
        &[
            error(
                EXPLORATION,
                "combat_aptitude",
                unknown("aptitude", "test:luck"),
            ),
            error(
                EXPLORATION,
                "find_tables[0].table",
                unknown("loot table", "test:gone"),
            ),
            error(
                EXPLORATION,
                "enemies[1].enemy",
                unknown("enemy", "test:wolf"),
            ),
            error(
                EXPLORATION,
                "events[0].effects[0].resources",
                unknown("resource", "test:gold"),
            ),
        ],
    );
}

#[test]
fn journal_variants_texts_and_markers_are_checked() {
    let marker = |marker: &str| DataErrorKind::UnknownMarker {
        marker: marker.to_owned(),
        language: "en".to_owned(),
    };
    let en = "test/localization/en.json";
    assert_errors(
        "invalid_journal",
        &[
            error(
                "test/journal.json",
                "entries.healed",
                DataErrorKind::EmptyList,
            ),
            error(
                "test/journal.json",
                "journal.fell.1",
                DataErrorKind::MissingEnglishText {
                    key: "journal.fell.1".to_owned(),
                },
            ),
            error(en, "journal.departed.1", marker("{hero}")),
            error(en, "journal.departed.1", marker("{")),
        ],
    );
}

#[test]
fn only_one_pack_may_define_the_exploration_and_the_journal() {
    let packs = || vec!["test".to_owned(), "other".to_owned()];
    assert_errors(
        "invalid_two_explorations",
        &[
            error(
                "other/exploration.json",
                "-",
                DataErrorKind::MultipleExploration { packs: packs() },
            ),
            error(
                "other/journal.json",
                "-",
                DataErrorKind::MultipleJournals { packs: packs() },
            ),
        ],
    );
}
