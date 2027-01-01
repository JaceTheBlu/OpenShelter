//! Loading of the phase 4 content (`docs/DATA_FORMAT.md` § 14): conversion and one test per
//! validation rule.

use std::path::{Path, PathBuf};

use openshelter_core::data::defs::{EventEffect, ItemKind, JournalKind, LootKind, QuestEffect};
use openshelter_core::data::{LoadedPacks, load_packs};
use openshelter_core::error::{DataError, DataErrorKind, DecimalError};
use openshelter_core::ids::ContentId;
use openshelter_core::units::{Bp, Milli, Ms};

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

    assert_eq!(registry.loot_tables().count(), 6);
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

#[test]
fn locations_quests_office_and_rules_are_converted() {
    let registry = load_valid("test_minimal").registry;
    let near = registry.location(&id("test:near")).unwrap();
    assert_eq!((near.map, near.travel), ([20, 70], Ms::from_seconds(90)));
    let talk = registry.quest(&id("test:talk")).unwrap();
    assert_eq!(talk.location, id("test:far"));
    assert_eq!((talk.team_size, talk.recommended_level), (2, 3));
    assert_eq!(talk.requires.population, 8);
    assert_eq!(talk.requires.office_level, 2);
    assert_eq!(talk.requires.quests, [id("test:first")]);
    assert_eq!(talk.repeat_after, Some(Ms::from_seconds(8 * 3_600)));
    let dialogue = talk.rooms[0].dialogue.as_ref().unwrap();
    assert!(!dialogue.options[0].is_default && dialogue.options[1].is_default);
    assert_eq!(dialogue.options[0].success, [QuestEffect::SkipCombat]);
    let stash = talk.rooms[1].dialogue.as_ref().unwrap();
    // 2.5 points.
    assert_eq!(
        stash.options[0].success[3],
        QuestEffect::Damage(Milli::from_millis(2_500))
    );
    let first = registry.quest(&id("test:first")).unwrap();
    assert_eq!(first.repeat_after, None);
    assert_eq!(first.requires.office_level, 1);
    assert_eq!(
        first.rewards.resources[&id("test:cells")],
        Milli::from_units(150)
    );
    assert_eq!(first.rewards.items, [id("test:coverall")]);

    let office = registry.room(&id("test:office")).unwrap();
    assert_eq!(office.max_count, Some(1));
    assert_eq!(office.residents_per_module, 0);
    let slots = &office.quest_office.as_ref().unwrap().slots;
    assert_eq!(slots.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);

    let rules = registry.rules();
    let outside = rules.outside.as_ref().unwrap();
    assert_eq!(outside.return_ratio, Bp::from_bp(5_000));
    assert_eq!(outside.auto_heal_threshold, Bp::from_bp(3_500));
    let quests = rules.quests.as_ref().unwrap();
    assert_eq!(quests.min_attack, Ms::from_millis(300));
    assert_eq!(quests.damage_per_aptitude, Milli::from_millis(200));
    assert_eq!(quests.crit_per_aptitude, Bp::from_bp(150));
    assert_eq!(quests.crit_cycle, Ms::from_millis(1_200));
    assert_eq!(quests.crit_max_multiplier, Bp::from_bp(30_000));
    let accelerator = rules.accelerator.as_ref().unwrap();
    assert_eq!(accelerator.per_unit, Ms::from_seconds(1_800));
}

fn out_of_range(value: u64, max: u64) -> DataErrorKind {
    DataErrorKind::OutOfRange { value, max }
}

#[test]
fn location_and_quest_values_are_checked() {
    let near = "test/locations/near.json";
    let first = "test/quests/first.json";
    let talk = "test/quests/talk.json";
    assert_errors(
        "invalid_quest_values",
        &[
            error(
                "test/quests/daily.json",
                "repeat_after_hours",
                DataErrorKind::DailyWithDelay,
            ),
            error(
                "test/rooms/kitchen.json",
                "production.extra_outputs[0].resource",
                DataErrorKind::DuplicateOutput,
            ),
            error(near, "map", out_of_range(101, 100)),
            error(near, "travel_seconds", DataErrorKind::ZeroValue),
            error(first, "team_size", out_of_range(4, 3)),
            error(first, "requires.office_level", out_of_range(4, 3)),
            error(first, "rooms[0]", DataErrorKind::EmptyQuestRoom),
            error(first, "rooms[1].enemies[0].count", DataErrorKind::ZeroValue),
            error(talk, "team_size", DataErrorKind::ZeroValue),
            error(talk, "rooms", DataErrorKind::EmptyList),
            error(
                "test/quests/none.json",
                "rooms[0].dialogue.options",
                DataErrorKind::EmptyList,
            ),
            error(
                "test/residents/odd.json",
                "first_name",
                DataErrorKind::EmptyName,
            ),
            error(
                "test/residents/odd.json",
                "aptitudes.fortune",
                out_of_range(11, 10),
            ),
            error(
                "test/residents/odd.json",
                "aptitudes.vigor",
                DataErrorKind::MissingAptitudeValue,
            ),
        ],
    );
}

#[test]
fn dialogues_are_checked() {
    let talk = "test/quests/talk.json";
    let option = "rooms[0].dialogue.options[0]";
    let field = |part: &str| format!("{option}.{part}");
    assert_errors(
        "invalid_dialogues",
        &[
            error(
                talk,
                "rooms[0].dialogue.options",
                DataErrorKind::DefaultOptionCount { found: 2 },
            ),
            error(
                talk,
                "rooms[1].dialogue.options",
                DataErrorKind::DefaultOptionCount { found: 0 },
            ),
            error(
                talk,
                &field("success[0].amount"),
                DataErrorKind::UnexpectedField { field: "amount" },
            ),
            error(
                talk,
                &field("success[1].amount"),
                DecimalError::InvalidSyntax {
                    text: "1.5".to_owned(),
                }
                .into(),
            ),
            error(
                talk,
                &field("failure[0].enemies"),
                DataErrorKind::MissingField { field: "enemies" },
            ),
            error(
                talk,
                &field("failure[1].table"),
                DataErrorKind::UnexpectedField { field: "table" },
            ),
            error(
                talk,
                &field("failure[1].amount"),
                DataErrorKind::MissingField { field: "amount" },
            ),
        ],
    );
}

#[test]
fn quest_references_are_checked() {
    let first = "test/quests/first.json";
    let talk = "test/quests/talk.json";
    assert_errors(
        "invalid_quest_references",
        &[
            error(first, "location", unknown("location", "test:gone")),
            error(
                first,
                "rooms[0].enemies[0].enemy",
                unknown("enemy", "test:wolf"),
            ),
            error(first, "rooms[1].loot", unknown("loot table", "test:gone")),
            error(first, "rewards.resources", unknown("resource", "test:gold")),
            error(first, "rewards.items[0]", unknown("item", "test:sword")),
            error(
                first,
                "rewards.plans[0]",
                DataErrorKind::NotAPlanRecipe {
                    recipe: "test:coverall".to_owned(),
                },
            ),
            error(first, "rewards.plans[1]", unknown("recipe", "test:nothing")),
            error(first, "rewards.loot", unknown("loot table", "test:gone")),
            error(
                talk,
                "requires.quests[0]",
                unknown("quest", "test:ghost_quest"),
            ),
            error(
                talk,
                "rooms[0].dialogue.options[0].check.aptitude",
                unknown("aptitude", "test:luck"),
            ),
            error(
                talk,
                "rooms[0].dialogue.options[0].failure[0].enemies[0].enemy",
                unknown("enemy", "test:wolf"),
            ),
            error(
                talk,
                "rooms[1].dialogue.options[0].success[0].resources",
                unknown("resource", "test:gold"),
            ),
            error(
                talk,
                "rooms[1].dialogue.options[0].success[1].table",
                unknown("loot table", "test:gone"),
            ),
        ],
    );
}

#[test]
fn quests_cannot_require_each_other() {
    let quests = vec!["test:first".to_owned(), "test:talk".to_owned()];
    assert_errors(
        "invalid_quest_cycle",
        &[error(
            "test/quests/first.json",
            "requires.quests",
            DataErrorKind::QuestCycle { quests },
        )],
    );
}

#[test]
fn offices_are_checked() {
    let office = "test/rooms/office.json";
    assert_errors(
        "invalid_offices",
        &[
            error(office, "max_count", DataErrorKind::ZeroValue),
            error(
                office,
                "quest_office.slots",
                DataErrorKind::WrongLevelCount {
                    expected: 3,
                    found: 2,
                },
            ),
        ],
    );
    let rooms = vec!["test:office".to_owned(), "test:office_two".to_owned()];
    assert_errors(
        "invalid_two_offices",
        &[error(
            "test/rooms/office_two.json",
            "quest_office",
            DataErrorKind::MultipleQuestOffices { rooms },
        )],
    );
}

const MANIFEST: &str = "test/pack.json";

#[test]
fn rules_of_the_outside_are_checked() {
    assert_errors(
        "invalid_outside_values",
        &[
            error(
                MANIFEST,
                "rules.outside.journal_max_entries",
                DataErrorKind::ZeroValue,
            ),
            error(
                MANIFEST,
                "rules.outside.return_ratio",
                out_of_range(15_000, 10_000),
            ),
            error(
                MANIFEST,
                "rules.quests.room_walk_seconds",
                DataErrorKind::ZeroValue,
            ),
            error(
                MANIFEST,
                "rules.quests.unarmed_damage",
                DataErrorKind::InvalidDamage { min: 3, max: 1 },
            ),
            error(
                MANIFEST,
                "rules.quests.crit_perfect_seconds",
                DataErrorKind::PerfectWindowTooWide,
            ),
            error(
                MANIFEST,
                "rules.quests.crit_max_multiplier",
                out_of_range(120_000, 100_000),
            ),
            error(
                MANIFEST,
                "rules.accelerator.seconds_per_unit",
                DataErrorKind::ZeroValue,
            ),
        ],
    );
    assert_errors(
        "invalid_crit_range",
        &[
            error(
                MANIFEST,
                "rules.quests.crit_min_multiplier",
                DataErrorKind::InvalidRange {
                    min: 35_000,
                    max: 30_000,
                },
            ),
            error(
                MANIFEST,
                "rules.quests.attack_aptitude",
                unknown("aptitude", "test:luck"),
            ),
            error(
                MANIFEST,
                "rules.accelerator.resource",
                unknown("resource", "test:gold"),
            ),
        ],
    );
    assert_errors(
        "invalid_missing_outside_rules",
        &[
            error(
                MANIFEST,
                "-",
                DataErrorKind::MissingRulesBlock { block: "outside" },
            ),
            error(
                MANIFEST,
                "-",
                DataErrorKind::MissingRulesBlock { block: "quests" },
            ),
        ],
    );
}
