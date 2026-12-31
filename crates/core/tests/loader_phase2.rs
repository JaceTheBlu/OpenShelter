//! Loading of the phase 2 content (`docs/DATA_FORMAT.md` § 12): conversion and one test per
//! validation rule.

use std::path::{Path, PathBuf};

use openshelter_core::data::{LoadedPacks, load_packs};
use openshelter_core::error::{DataError, DataErrorKind, DataWarningKind, DecimalError};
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

/// Asserts that the errors of fixture `name` are exactly `expected`, in any order.
fn assert_errors(name: &str, expected: &[DataError]) {
    let errors = load_invalid(name);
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

/// Follows any invalid value of `rules`: no pack is left with rules.
fn missing_rules() -> DataError {
    error(".", "-", DataErrorKind::MissingRules)
}

const RARITIES: &str = "test/rarities.json";
const PACK: &str = "test/pack.json";
const GYM: &str = "test/rooms/gym.json";
const RADIO: &str = "test/rooms/radio.json";

#[test]
fn phase_two_content_is_converted_to_simulation_units() {
    let loaded = load_valid("valid_phase2");
    assert_eq!(loaded.warnings, []);
    let registry = loaded.registry;
    let ids: Vec<_> = registry.rarities().map(|r| r.id.to_string()).collect();
    assert_eq!(ids, ["test:common", "test:rare", "test:legendary"]);
    assert_eq!(
        registry.default_rarity().map(|r| r.id.clone()),
        Some(id("test:common"))
    );
    let rare = registry.rarity(&id("test:rare")).unwrap();
    assert_eq!((rare.rank, rare.color.as_str()), (1, "#4f8fd6"));
    assert_eq!((rare.aptitude_min, rare.aptitude_max), (3, 6));
    assert_eq!(rare.child_weights[&id("test:legendary")], 3);
    assert_eq!(registry.rarity(&id("test:mythic")), None);

    let gym = registry.room(&id("test:gym")).unwrap();
    let training = gym.training.as_ref().unwrap();
    assert_eq!(training.time_per_point.get(1), Some(&Ms::from_seconds(600)));
    assert_eq!(training.time_per_point.get(3), Some(&Ms::from_seconds(450)));
    assert_eq!(gym.recruitment, None);
    let radio = registry.room(&id("test:radio")).unwrap();
    let recruitment = radio.recruitment.as_ref().unwrap();
    assert_eq!(recruitment.base_cycle.get(2), Some(&Ms::from_seconds(540)));
    assert_eq!(recruitment.aptitude_weight, 10);
    assert_eq!(recruitment.morale_bonus.get(3), Some(&4));

    let rules = registry.rules();
    let progression = rules.progression.as_ref().unwrap();
    assert_eq!(progression.max_level, 50);
    assert_eq!(progression.health_aptitude, id("test:stamina"));
    assert_eq!(progression.health_per_level_base, Milli::from_millis(2_000));
    assert_eq!(
        progression.health_per_level_per_aptitude,
        Milli::from_millis(500)
    );
    // GAME_RULES § 9.1, pack values (100, 60, 6): seuil(1) = 0, seuil(2) = 100,
    // seuil(3) = 100 + 166 = 266, seuil(10) = 900 + 60 × 36 + 6 × 204 = 4 284,
    // seuil(50) = 4 900 + 60 × 1 176 + 6 × 38 024 = 303 604.
    assert_eq!(progression.thresholds.len(), 50);
    for (level, expected) in [(1, 0), (2, 100), (3, 266), (10, 4_284), (50, 303_604)] {
        assert_eq!(progression.threshold(level), Some(expected), "{level}");
    }
    assert_eq!(progression.threshold(0), None);
    assert_eq!(progression.threshold(51), None);

    let family = rules.family.as_ref().unwrap();
    assert_eq!(family.courtship_aptitude, id("test:charm"));
    assert_eq!(family.courtship_base, Bp::from_bp(20));
    assert_eq!(family.courtship_per_aptitude, Bp::from_bp(6));
    assert_eq!(family.couple_bond, Ms::from_seconds(21_600));
    assert_eq!(family.pregnancy, Ms::from_seconds(9_000));
    assert_eq!(family.childhood, Ms::from_seconds(7_200));
    let recruitment = rules.recruitment.as_ref().unwrap();
    assert_eq!(recruitment.wanderer_check_interval, Ms::from_seconds(2_400));
    assert_eq!(recruitment.wanderer_chance, Bp::from_bp(2_000));
    assert_eq!(recruitment.radio_rarity[&id("test:common")], 88);
    assert_eq!(recruitment.wanderer_rarity[&id("test:rare")], 6);
    assert_eq!(recruitment.radio_morale_cap, 10);
    let healing = rules.healing.as_ref().unwrap();
    assert_eq!(healing.medkit_resource, id("test:medkit"));
    assert_eq!(healing.antirad_resource, id("test:antirad"));
    assert_eq!(healing.medkit_heal, Bp::from_bp(4_000));
    assert_eq!(healing.antirad_remove, Bp::from_bp(3_500));
    let revive = rules.revive.as_ref().unwrap();
    assert_eq!(revive.cost_base, Milli::from_units(150));
    assert_eq!(revive.cost_per_level, Milli::from_units(30));
}

#[test]
fn a_phase_one_pack_has_no_phase_two_content() {
    let registry = load_valid("valid_single").registry;
    let rules = registry.rules();
    assert_eq!(registry.rarities().count(), 0);
    assert_eq!(registry.default_rarity(), None);
    assert_eq!(rules.progression, None);
    assert_eq!(rules.family, None);
    assert_eq!(rules.recruitment, None);
    assert_eq!(rules.healing, None);
    assert_eq!(rules.revive, None);
}

#[test]
fn unknown_default_and_child_weight_rarities_are_errors() {
    assert_errors(
        "invalid_rarity_default",
        &[error(RARITIES, "default", unknown("rarity", "test:mythic"))],
    );
    assert_errors(
        "invalid_child_weight_rarity",
        &[error(
            RARITIES,
            "rarities[0].child_weights.mythic",
            unknown("rarity", "test:mythic"),
        )],
    );
}

#[test]
fn a_rarity_defined_twice_is_an_error() {
    let kind = DataErrorKind::DuplicateId {
        id: "test:rare".to_owned(),
    };
    assert_errors(
        "invalid_duplicate_rarity",
        &[error(RARITIES, "rarities[3].id", kind)],
    );
}

#[test]
fn ranks_are_unique() {
    assert_errors(
        "invalid_duplicate_rank",
        &[error(
            RARITIES,
            "rarities[2].rank",
            DataErrorKind::DuplicateRank { rank: 1 },
        )],
    );
}

#[test]
fn aptitude_range_stays_within_the_bounds() {
    let kind = DataErrorKind::InvalidAptitudeRange {
        min: 5,
        max: 11,
        base_min: 1,
        base_max: 10,
    };
    assert_errors(
        "invalid_rarity_range",
        &[error(RARITIES, "rarities[2].aptitude_range", kind)],
    );
}

#[test]
fn child_weights_need_a_weight() {
    assert_errors(
        "invalid_no_child_weight",
        &[error(
            RARITIES,
            "rarities[1].child_weights",
            DataErrorKind::NoWeight,
        )],
    );
}

#[test]
fn color_is_lowercase_hexadecimal() {
    let kind = DataErrorKind::InvalidColor {
        color: "#B8B8B8".to_owned(),
    };
    assert_errors(
        "invalid_rarity_color",
        &[error(RARITIES, "rarities[0].color", kind)],
    );
}

#[test]
fn only_one_pack_gives_the_rarities() {
    let kind = DataErrorKind::MultipleRarities {
        packs: vec!["test".to_owned(), "extra".to_owned()],
    };
    assert_errors(
        "invalid_two_rarities",
        &[error("extra/rarities.json", "-", kind)],
    );
}

#[test]
fn a_room_has_one_function() {
    assert_errors(
        "invalid_room_functions",
        &[error(GYM, "-", DataErrorKind::ConflictingRoomFunctions)],
    );
}

#[test]
fn training_and_recruitment_need_an_aptitude() {
    assert_errors(
        "invalid_training_aptitude",
        &[
            error(GYM, "aptitude", DataErrorKind::MissingAptitude),
            error(RADIO, "aptitude", DataErrorKind::MissingAptitude),
        ],
    );
}

#[test]
fn durations_of_rooms_are_not_zero() {
    assert_errors(
        "invalid_zero_duration",
        &[
            error(GYM, "training.seconds_per_point", DataErrorKind::ZeroValue),
            error(
                RADIO,
                "recruitment.base_cycle_seconds",
                DataErrorKind::ZeroValue,
            ),
        ],
    );
}

#[test]
fn rush_incidents_need_a_production() {
    assert_errors(
        "invalid_rush_without_production",
        &[error(
            GYM,
            "rush_incidents",
            DataErrorKind::RushWithoutProduction,
        )],
    );
}

#[test]
fn aptitudes_and_resources_of_the_rules_exist() {
    assert_errors(
        "invalid_phase2_reference",
        &[
            error(
                PACK,
                "rules.progression.health_aptitude",
                unknown("aptitude", "test:luck"),
            ),
            error(
                PACK,
                "rules.family.courtship_aptitude",
                unknown("aptitude", "test:grace"),
            ),
            error(
                PACK,
                "rules.healing.medkit_resource",
                unknown("resource", "test:bandage"),
            ),
            error(
                PACK,
                "rules.healing.antirad_resource",
                unknown("resource", "test:serum"),
            ),
        ],
    );
}

#[test]
fn rarities_of_the_recruitment_exist_and_have_a_weight() {
    assert_errors(
        "invalid_recruitment_rarity",
        &[
            error(
                PACK,
                "rules.recruitment.radio_rarity.mythic",
                unknown("rarity", "test:mythic"),
            ),
            error(
                PACK,
                "rules.recruitment.wanderer_rarity.epic",
                unknown("rarity", "test:epic"),
            ),
        ],
    );
    assert_errors(
        "invalid_recruitment_no_weight",
        &[
            error(
                PACK,
                "rules.recruitment.radio_rarity",
                DataErrorKind::NoWeight,
            ),
            error(
                PACK,
                "rules.recruitment.wanderer_rarity",
                DataErrorKind::NoWeight,
            ),
        ],
    );
}

#[test]
fn recruitment_needs_the_rarities() {
    assert_errors(
        "invalid_recruitment_without_rarities",
        &[error(
            PACK,
            "rules.recruitment",
            DataErrorKind::MissingRarities,
        )],
    );
}

#[test]
fn levels_and_durations_of_the_rules_are_not_zero() {
    let zero = |field| error(PACK, field, DataErrorKind::ZeroValue);
    assert_errors(
        "invalid_zero_rule",
        &[
            zero("rules.progression.max_level"),
            zero("rules.family.couple_bond_seconds"),
            zero("rules.family.pregnancy_seconds"),
            zero("rules.family.childhood_seconds"),
            zero("rules.recruitment.wanderer_check_interval_seconds"),
            missing_rules(),
        ],
    );
}

#[test]
fn level_and_experience_stay_in_range() {
    let kind = DataErrorKind::OutOfRange {
        value: 256,
        max: 255,
    };
    assert_errors(
        "invalid_max_level",
        &[
            error(PACK, "rules.progression.max_level", kind),
            missing_rules(),
        ],
    );
    // seuil(50) holds 100 000 000 × 38 024, far above u32::MAX.
    assert_errors(
        "invalid_xp_overflow",
        &[
            error(
                PACK,
                "rules.progression.max_level",
                DataErrorKind::XpThresholdOverflow { max_level: 50 },
            ),
            missing_rules(),
        ],
    );
}

#[test]
fn decimals_of_the_rules_are_bounded() {
    let too_many = |text: &str, max| {
        DataErrorKind::InvalidDecimal(DecimalError::TooManyDecimals {
            text: text.to_owned(),
            max,
        })
    };
    assert_errors(
        "invalid_phase2_decimals",
        &[
            error(PACK, "rules.healing.medkit_heal", too_many("0.12345", 4)),
            error(
                PACK,
                "rules.progression.health_per_level_base",
                too_many("1.2345", 3),
            ),
            missing_rules(),
        ],
    );
}

#[test]
fn family_without_housing_is_a_warning() {
    let loaded = load_valid("warning_family_without_housing");
    let found: Vec<_> = loaded
        .warnings
        .iter()
        .map(|w| (w.file.as_str(), w.field.as_str(), &w.kind))
        .collect();
    assert_eq!(
        found,
        [(PACK, "rules.family", &DataWarningKind::FamilyWithoutHousing)]
    );
}
