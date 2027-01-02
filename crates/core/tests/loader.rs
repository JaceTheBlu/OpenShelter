//! Loading of the fixture packs: conversion, ordering and one test per validation rule.

use std::path::{Path, PathBuf};

use openshelter_core::data::{LoadedPacks, load_packs};
use openshelter_core::error::{DataError, DataErrorKind, DataWarningKind, DecimalError, IdError};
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

fn load_invalid(name: &str) -> Vec<DataError> {
    match load_packs(&fixture(name)) {
        Ok(_) => panic!("{name} loaded without error"),
        Err(errors) => errors,
    }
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

/// Asserts that `errors` holds exactly `expected`.
fn assert_errors(errors: &[DataError], expected: &[DataError]) {
    assert_eq!(errors, expected, "{errors:#?}");
}

/// Asserts that `errors` holds `expected` (other errors may follow from it).
fn assert_has(errors: &[DataError], expected: &DataError) {
    assert!(errors.contains(expected), "{expected:?} not in {errors:#?}");
}

fn unknown(kind: &'static str, id: &str) -> DataErrorKind {
    DataErrorKind::UnknownReference {
        kind,
        id: id.to_owned(),
    }
}

// --- Valid packs -------------------------------------------------------------------------

#[test]
fn single_pack_is_converted_to_simulation_units() {
    let registry = load_valid("valid_single").registry;
    let generator = registry.room(&id("test:generator")).unwrap();
    let production = generator.production.as_ref().unwrap();
    assert_eq!(production.resource, id("test:power"));
    assert_eq!(production.output.get(1), Some(&Milli::from_millis(10_000)));
    assert_eq!(production.base_cycle.get(3), Some(&Ms::from_millis(26_000)));
    assert_eq!(
        generator.upgrade_cost.get(2),
        Some(&Milli::from_millis(400_000))
    );
    assert_eq!(generator.aptitude, Some(id("test:vigor")));
    assert_eq!(generator.random_incidents[0].incident, id("test:fire"));
    let fire = registry.incident(&id("test:fire")).unwrap();
    // 1.5 units of damage = 1 500 milli-points.
    assert_eq!(fire.damage_per_second, Milli::from_millis(1_500));
    assert_eq!(fire.spread_after, Some(Ms::from_millis(20_000)));
}

#[test]
fn rules_are_converted_to_simulation_units() {
    let registry = load_valid("valid_single").registry;
    let rules = registry.rules();
    assert_eq!(rules.starting_cells, Milli::from_millis(500_000));
    assert_eq!(
        rules.starting_stock[&id("test:food")],
        Milli::from_millis(20_000)
    );
    assert_eq!(rules.currency, id("test:cells"));
    // 0.40 = 4 000 basis points; 50 % = 5 000.
    assert_eq!(rules.rush_base_fail, Bp::from_bp(4_000));
    assert_eq!(rules.refund, Bp::from_bp(5_000));
    // 24 h = 24 * 3 600 * 1 000 ms = 86 400 000 ms.
    assert_eq!(rules.max_offline, Ms::from_millis(86_400_000));
    assert_eq!(rules.incident_check_interval, Ms::from_millis(600_000));
    assert_eq!((rules.grid_columns, rules.grid_floors), (27, 24));
    // `fortune_aptitude` is absent from valid_single: no luck.
    assert_eq!(rules.fortune_aptitude, None);
    let minimal = load_valid("test_minimal").registry;
    assert_eq!(minimal.rules().fortune_aptitude, Some(id("test:fortune")));
}

#[test]
fn registry_lists_content_in_identifier_order() {
    let registry = load_valid("valid_single").registry;
    let rooms: Vec<_> = registry.rooms().map(|r| r.id.to_string()).collect();
    assert_eq!(rooms, ["test:entrance", "test:generator"]);
    let resources: Vec<_> = registry.resources().map(|r| r.id.to_string()).collect();
    assert_eq!(
        resources,
        ["test:cells", "test:food", "test:power", "test:water"]
    );
    assert_eq!(
        registry.resource(&id("test:cells")).unwrap().base_capacity,
        None
    );
    assert_eq!(registry.aptitudes().count(), 2);
    assert_eq!(registry.aptitude_bounds().unwrap().base_max, 10);
    assert_eq!(registry.names().last, ["Brask", "Lunde", "Orvan"]);
    assert_eq!(registry.room(&id("test:nothing")), None);
}

#[test]
fn missing_text_in_another_language_is_a_warning_and_falls_back_to_english() {
    let loaded = load_valid("valid_single");
    let kinds: Vec<_> = loaded.warnings.iter().map(|w| &w.kind).collect();
    assert_eq!(
        kinds,
        [&DataWarningKind::MissingText {
            language: "fr".to_owned(),
            key: "incident.fire.name".to_owned()
        }]
    );
    assert_eq!(loaded.warnings[0].file, "test/incidents/fire.json");
    let registry = loaded.registry;
    assert_eq!(
        registry.text("fr", "room.generator.name"),
        Some("Générateur")
    );
    assert_eq!(registry.text("fr", "incident.fire.name"), Some("Fire"));
    assert_eq!(registry.languages().collect::<Vec<_>>(), ["en", "fr"]);
}

#[test]
fn dependent_pack_is_loaded_after_its_dependency_and_resolves_references() {
    let loaded = load_valid("valid_two_packs");
    let registry = loaded.registry;
    let packs: Vec<_> = registry.packs().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(packs, ["test", "extra"]);
    let oven = registry.room(&id("extra:oven")).unwrap();
    let production = oven.production.as_ref().unwrap();
    assert_eq!(production.resource, id("test:food"));
    // Absent `bonus_cells` is `[0, 0, 0]` (Q-004).
    assert_eq!(production.bonus_cells.get(1), Some(&Milli::ZERO));
    let incidents: Vec<_> = oven
        .random_incidents
        .iter()
        .map(|e| e.incident.to_string())
        .collect();
    assert_eq!(incidents, ["extra:mold", "test:fire"]);
}

// --- Reading and format ------------------------------------------------------------------

#[test]
fn invalid_json_is_reported_with_its_file() {
    let errors = load_invalid("invalid_json");
    assert_eq!(errors.len(), 1, "{errors:#?}");
    assert_eq!(errors[0].file, "test/rooms/generator.json");
    assert!(matches!(errors[0].kind, DataErrorKind::InvalidJson { .. }));
}

#[test]
fn unknown_field_is_an_error() {
    let errors = load_invalid("invalid_unknown_field");
    assert_eq!(errors.len(), 1, "{errors:#?}");
    let DataErrorKind::InvalidJson { message } = &errors[0].kind else {
        panic!("{errors:#?}");
    };
    assert!(message.contains("unknown field `colour`"), "{message}");
}

#[test]
fn unsupported_schema_version_is_an_error() {
    let errors = load_invalid("invalid_schema_version");
    let kind = DataErrorKind::UnsupportedSchemaVersion {
        found: 3,
        supported: 2,
    };
    assert_has(&errors, &error("test/pack.json", "schema_version", kind));
}

#[test]
fn invalid_pack_identifier_is_an_error() {
    let errors = load_invalid("invalid_pack_id");
    let kind = DataErrorKind::InvalidPackId {
        id: "Te".to_owned(),
    };
    assert_has(&errors, &error("test/pack.json", "id", kind));
}

#[test]
fn invalid_version_is_an_error() {
    let errors = load_invalid("invalid_version");
    let kind = DataErrorKind::InvalidVersion {
        version: "1.0".to_owned(),
    };
    assert_has(&errors, &error("test/pack.json", "version", kind));
}

#[test]
fn directory_without_manifest_is_an_error() {
    let errors = load_invalid("invalid_missing_manifest");
    assert_errors(
        &errors,
        &[error("stray", "-", DataErrorKind::MissingManifest)],
    );
}

#[test]
fn missing_content_directory_is_an_error() {
    let errors = load_invalid("invalid_missing_directory");
    assert_eq!(errors[0].file, "test/hazards");
    assert!(matches!(errors[0].kind, DataErrorKind::Unreadable { .. }));
}

// --- Packs and dependencies --------------------------------------------------------------

#[test]
fn duplicated_pack_is_an_error() {
    let errors = load_invalid("invalid_duplicate_pack");
    let kind = DataErrorKind::DuplicatePack {
        id: "test".to_owned(),
    };
    assert_errors(&errors, &[error("test_copy/pack.json", "id", kind)]);
}

#[test]
fn missing_dependency_is_an_error() {
    let errors = load_invalid("invalid_missing_dependency");
    let kind = DataErrorKind::MissingDependency {
        id: "absent".to_owned(),
    };
    assert_errors(&errors, &[error("test/pack.json", "depends_on[0]", kind)]);
}

#[test]
fn dependency_older_than_required_is_an_error() {
    let errors = load_invalid("invalid_dependency_version");
    let kind = DataErrorKind::DependencyTooOld {
        id: "test".to_owned(),
        required: "0.2.0".to_owned(),
        found: "0.1.0".to_owned(),
    };
    assert_errors(&errors, &[error("extra/pack.json", "depends_on[0]", kind)]);
}

#[test]
fn dependency_cycle_is_an_error() {
    let errors = load_invalid("invalid_dependency_cycle");
    let kind = DataErrorKind::DependencyCycle {
        packs: vec!["extra".to_owned(), "test".to_owned()],
    };
    assert_errors(&errors, &[error("extra/pack.json", "depends_on", kind)]);
}

// --- Values ------------------------------------------------------------------------------

#[test]
fn invalid_identifier_is_an_error() {
    let errors = load_invalid("invalid_identifier");
    let kind = DataErrorKind::InvalidId(IdError::InvalidThingId {
        text: "Fire".to_owned(),
    });
    let field = "random_incidents[0].incident";
    assert_errors(&errors, &[error("test/rooms/generator.json", field, kind)]);
}

#[test]
fn quantity_with_too_many_decimals_is_an_error() {
    let errors = load_invalid("invalid_decimal_places");
    let kind = DataErrorKind::InvalidDecimal(DecimalError::TooManyDecimals {
        text: "1.2345".to_owned(),
        max: 3,
    });
    assert_has(
        &errors,
        &error("test/incidents/fire.json", "damage_per_second", kind),
    );
}

#[test]
fn negative_quantity_is_an_error() {
    let errors = load_invalid("invalid_negative_decimal");
    let kind = DataErrorKind::InvalidDecimal(DecimalError::Negative {
        text: "-1".to_owned(),
    });
    assert_has(
        &errors,
        &error("test/incidents/fire.json", "damage_per_second", kind),
    );
}

#[test]
fn fraction_with_too_many_decimals_is_an_error() {
    let errors = load_invalid("invalid_fraction");
    let kind = DataErrorKind::InvalidDecimal(DecimalError::TooManyDecimals {
        text: "0.12345".to_owned(),
        max: 4,
    });
    assert_has(
        &errors,
        &error("test/pack.json", "rules.rush_base_fail", kind),
    );
}

#[test]
fn value_too_large_for_its_type_is_an_error() {
    let errors = load_invalid("invalid_out_of_range");
    let kind = DataErrorKind::OutOfRange {
        value: 300,
        max: 255,
    };
    assert_has(
        &errors,
        &error("test/pack.json", "rules.grid_columns", kind),
    );
}

#[test]
fn population_limit_below_the_starting_shelter_is_an_error() {
    let errors = load_invalid("invalid_max_population");
    let kind = DataErrorKind::MaxPopulationTooSmall { value: 3, min: 4 };
    assert_has(
        &errors,
        &error("test/pack.json", "rules.max_population", kind),
    );
}

#[test]
fn grid_too_small_for_the_entrance_and_the_first_elevator_is_an_error() {
    let errors = load_invalid("invalid_grid_too_small");
    // Entrance (3 columns) + elevator (1 column) on floor 0: at least 4 × 1.
    let kind = DataErrorKind::GridTooSmall {
        columns: 3,
        floors: 0,
        min_columns: 4,
        min_floors: 1,
    };
    assert_errors(&errors, &[error("test/pack.json", "rules", kind)]);
}

#[test]
fn per_level_array_must_have_three_values() {
    let errors = load_invalid("invalid_level_count");
    let kind = DataErrorKind::WrongLevelCount {
        expected: 3,
        found: 2,
    };
    let file = "test/rooms/generator.json";
    assert_errors(&errors, &[error(file, "production.output", kind)]);
}

#[test]
fn file_must_be_named_after_its_identifier() {
    let errors = load_invalid("invalid_file_name");
    let kind = DataErrorKind::FileNameMismatch {
        id: "generator".to_owned(),
        file_name: "power_room".to_owned(),
    };
    assert_errors(&errors, &[error("test/rooms/power_room.json", "id", kind)]);
}

#[test]
fn aptitude_base_min_above_base_max_is_an_error() {
    let errors = load_invalid("invalid_aptitude_bounds");
    let kind = DataErrorKind::InvalidAptitudeBounds {
        base_min: 11,
        base_max: 10,
    };
    assert_errors(&errors, &[error("test/aptitudes.json", "base_min", kind)]);
}

#[test]
fn different_aptitude_bounds_in_two_packs_are_an_error() {
    let errors = load_invalid("invalid_conflicting_bounds");
    let kind = DataErrorKind::ConflictingAptitudeBounds {
        pack: "test".to_owned(),
    };
    assert_errors(&errors, &[error("extra/aptitudes.json", "-", kind)]);
}

// --- References and uniqueness -----------------------------------------------------------

#[test]
fn duplicated_identifier_is_an_error() {
    let errors = load_invalid("invalid_duplicate_id");
    let kind = DataErrorKind::DuplicateId {
        id: "test:power".to_owned(),
    };
    assert_errors(&errors, &[error("test/resources.json", "id", kind)]);
}

#[test]
fn unknown_resource_is_an_error() {
    let errors = load_invalid("invalid_unknown_resource");
    let kind = unknown("resource", "test:steam");
    let file = "test/rooms/generator.json";
    assert_errors(&errors, &[error(file, "production.resource", kind)]);
}

#[test]
fn unknown_aptitude_is_an_error() {
    let errors = load_invalid("invalid_unknown_aptitude");
    let kind = unknown("aptitude", "test:luck");
    assert_errors(
        &errors,
        &[error("test/rooms/generator.json", "aptitude", kind)],
    );
}

#[test]
fn unknown_incident_is_an_error() {
    let errors = load_invalid("invalid_unknown_incident");
    let kind = unknown("incident", "test:flood");
    let field = "random_incidents[0].incident";
    assert_errors(&errors, &[error("test/rooms/generator.json", field, kind)]);
}

#[test]
fn unknown_resource_or_aptitude_in_the_rules_is_an_error() {
    let errors = load_invalid("invalid_rules_reference");
    let coins = unknown("resource", "test:coins");
    let luck = unknown("aptitude", "test:luck");
    assert_errors(
        &errors,
        &[
            error("test/pack.json", "rules.currency", coins),
            error("test/pack.json", "rules.fortune_aptitude", luck),
        ],
    );
}

#[test]
fn every_error_is_collected() {
    let errors = load_invalid("invalid_several_errors");
    assert_errors(
        &errors,
        &[
            error(
                "test/rooms/generator.json",
                "aptitude",
                unknown("aptitude", "test:luck"),
            ),
            error(
                "test/incidents/fire.json",
                "resolve_aptitude",
                unknown("aptitude", "test:nerve"),
            ),
        ],
    );
}

// --- Sprites -----------------------------------------------------------------------------

#[test]
fn mergeable_room_needs_three_sprites_per_level() {
    let errors = load_invalid("invalid_sprite_count_mergeable");
    let kind = DataErrorKind::WrongSpriteCount {
        level: "2".to_owned(),
        expected: 3,
        found: 2,
    };
    assert_errors(
        &errors,
        &[error("test/rooms/generator.json", "sprites.2", kind)],
    );
}

#[test]
fn unmergeable_room_needs_one_sprite_per_level() {
    let errors = load_invalid("invalid_sprite_count_unmergeable");
    let kind = DataErrorKind::WrongSpriteCount {
        level: "1".to_owned(),
        expected: 1,
        found: 3,
    };
    assert_errors(
        &errors,
        &[error("test/rooms/entrance.json", "sprites.1", kind)],
    );
}

#[test]
fn sprites_need_exactly_the_three_levels() {
    let errors = load_invalid("invalid_sprite_level");
    let file = "test/rooms/generator.json";
    let unknown_level = DataErrorKind::UnknownSpriteLevel {
        level: "4".to_owned(),
    };
    let missing_level = DataErrorKind::WrongSpriteCount {
        level: "3".to_owned(),
        expected: 3,
        found: 0,
    };
    assert_errors(
        &errors,
        &[
            error(file, "sprites.4", unknown_level),
            error(file, "sprites.3", missing_level),
        ],
    );
}

// --- Single entrance and rules -----------------------------------------------------------

#[test]
fn two_entrance_rooms_are_an_error() {
    let errors = load_invalid("invalid_two_entrances");
    let kind = DataErrorKind::EntranceCount { found: 2 };
    assert_errors(&errors, &[error("test/rooms/gate.json", "category", kind)]);
}

#[test]
fn no_entrance_room_is_an_error() {
    let errors = load_invalid("invalid_no_entrance");
    let kind = DataErrorKind::EntranceCount { found: 0 };
    assert_errors(&errors, &[error(".", "-", kind)]);
}

#[test]
fn rules_in_two_packs_are_an_error() {
    let errors = load_invalid("invalid_two_rules");
    let kind = DataErrorKind::MultipleRules {
        packs: vec!["test".to_owned(), "extra".to_owned()],
    };
    assert_errors(&errors, &[error("extra/pack.json", "rules", kind)]);
}

#[test]
fn no_rules_is_an_error() {
    let errors = load_invalid("invalid_no_rules");
    assert_errors(&errors, &[error(".", "-", DataErrorKind::MissingRules)]);
}

// --- Localization ------------------------------------------------------------------------

#[test]
fn missing_english_text_is_an_error() {
    let errors = load_invalid("invalid_missing_english");
    let kind = DataErrorKind::MissingEnglishText {
        key: "room.generator.name".to_owned(),
    };
    assert_errors(
        &errors,
        &[error("test/rooms/generator.json", "name_key", kind)],
    );
}

#[test]
fn text_defined_twice_in_a_language_is_an_error() {
    let errors = load_invalid("invalid_duplicate_text");
    let kind = DataErrorKind::DuplicateText {
        language: "en".to_owned(),
        key: "room.generator.name".to_owned(),
    };
    let file = "extra/localization/en.json";
    assert_errors(&errors, &[error(file, "room.generator.name", kind)]);
}

// --- Groups of the top bar ---------------------------------------------------------------

#[test]
fn hud_groups_are_ordered_and_a_mod_can_add_one() {
    let loaded = load_valid("hud_groups");
    let registry = loaded.registry;
    let groups: Vec<_> = registry
        .hud_groups()
        .iter()
        .map(|g| (g.id.to_string(), g.order, g.alert_on_empty, g.prominent))
        .collect();
    assert_eq!(
        groups,
        [
            ("mod:ores".to_owned(), 5, false, true),
            ("test:shelter".to_owned(), 10, true, false),
        ]
    );
    let group = |name: &str| {
        let resource = registry.resource(&id(name)).unwrap();
        (resource.hud_group.clone(), resource.hud_order)
    };
    assert_eq!(group("test:power"), (Some(id("test:shelter")), 2));
    assert_eq!(group("mod:gem"), (Some(id("test:shelter")), 1));
    // No group: ungrouped.
    assert_eq!(group("test:cells"), (None, 0));
    // A group that no pack defines: ungrouped, with a warning.
    assert_eq!(group("test:water"), (None, 0));
    assert_eq!(
        loaded.warnings.iter().map(|w| &w.kind).collect::<Vec<_>>(),
        [&DataWarningKind::UnknownHudGroup {
            id: "mod:nothing".to_owned()
        }]
    );
    assert_eq!(loaded.warnings[0].field, "resources[1].hud_group");
}

#[test]
fn a_hud_group_has_one_definition_and_an_english_name() {
    let errors = load_invalid("invalid_hud_groups");
    let file = "test/resources.json";
    assert_errors(
        &errors,
        &[
            error(
                file,
                "id",
                DataErrorKind::DuplicateId {
                    id: "test:shelter".to_owned(),
                },
            ),
            error(
                file,
                "hud_groups[1].name_key",
                DataErrorKind::MissingEnglishText {
                    key: "hud_group.unnamed.name".to_owned(),
                },
            ),
        ],
    );
}
