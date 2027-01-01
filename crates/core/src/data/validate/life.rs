//! Cross-checks of the phase 2 content (`docs/DATA_FORMAT.md` § 12).

use std::collections::BTreeSet;

use crate::data::convert::{PackContent, Rarities};
use crate::data::defs::{AptitudeBounds, RoomCategory, RoomDef};
use crate::data::loader::{Sourced, WHOLE_FILE};
use crate::data::validate::{Known, check_ref};
use crate::error::{DataError, DataErrorKind, DataWarning, DataWarningKind};
use crate::ids::ContentId;
use crate::units::Ms;

/// Checks the functions of a room: at most one of production, training, recruitment and
/// crafting, an aptitude for the last three, no zero duration, no rush without production.
pub(super) fn check_room(room: &Sourced<RoomDef>, errors: &mut Vec<DataError>) {
    let def = &room.value;
    let mut report = |field: &str, kind| {
        errors.push(DataError {
            file: room.file.clone(),
            field: field.to_owned(),
            kind,
        });
    };
    let functions = [
        def.production.is_some(),
        def.training.is_some(),
        def.recruitment.is_some(),
        def.crafting.is_some(),
    ];
    if functions.into_iter().filter(|present| *present).count() > 1 {
        report(WHOLE_FILE, DataErrorKind::ConflictingRoomFunctions);
    }
    let needs_aptitude =
        def.training.is_some() || def.recruitment.is_some() || def.crafting.is_some();
    if needs_aptitude && def.aptitude.is_none() {
        report("aptitude", DataErrorKind::MissingAptitude);
    }
    let is_zero = |time: &Ms| *time == Ms::ZERO;
    if def
        .training
        .as_ref()
        .is_some_and(|t| t.time_per_point.iter().any(is_zero))
    {
        report("training.seconds_per_point", DataErrorKind::ZeroValue);
    }
    if def
        .recruitment
        .as_ref()
        .is_some_and(|r| r.base_cycle.iter().any(is_zero))
    {
        report("recruitment.base_cycle_seconds", DataErrorKind::ZeroValue);
    }
    if def.production.is_none() && !def.rush_incidents.is_empty() {
        report("rush_incidents", DataErrorKind::RushWithoutProduction);
    }
}

/// Checks the rarities and the phase 2 objects of the rules.
pub(super) fn check(
    contents: &[PackContent],
    known: &Known,
    errors: &mut Vec<DataError>,
    warnings: &mut Vec<DataWarning>,
) {
    let files: Vec<(&str, &Sourced<Rarities>)> = contents
        .iter()
        .filter_map(|c| Some((c.pack.value.id.as_str(), c.rarities.as_ref()?)))
        .collect();
    if let [_, (_, second), ..] = files.as_slice() {
        errors.push(DataError {
            file: second.file.clone(),
            field: WHOLE_FILE.to_owned(),
            kind: DataErrorKind::MultipleRarities {
                packs: files.iter().map(|(pack, _)| (*pack).to_owned()).collect(),
            },
        });
    }
    let bounds = contents.iter().find_map(|c| c.aptitude_bounds.as_ref());
    for (_, file) in &files {
        check_rarities(file, bounds.map(|b| b.value), errors);
    }
    let rarities: BTreeSet<ContentId> = files
        .iter()
        .flat_map(|(_, file)| &file.value.rarities)
        .map(|rarity| rarity.id.clone())
        .collect();
    let has_housing = contents
        .iter()
        .flat_map(|c| &c.rooms)
        .any(|room| room.value.category == RoomCategory::Housing);
    for rules in contents.iter().filter_map(|c| c.rules.as_ref()) {
        let (def, file) = (&rules.value, rules.file.as_str());
        if let Some(progression) = &def.progression {
            let field = "rules.progression.health_aptitude";
            let id = &progression.health_aptitude;
            check_ref(&known.aptitudes, "aptitude", id, file, field, errors);
        }
        if let Some(family) = &def.family {
            let field = "rules.family.courtship_aptitude";
            let id = &family.courtship_aptitude;
            check_ref(&known.aptitudes, "aptitude", id, file, field, errors);
            if !has_housing {
                warnings.push(DataWarning {
                    file: file.to_owned(),
                    field: "rules.family".to_owned(),
                    kind: DataWarningKind::FamilyWithoutHousing,
                });
            }
        }
        if let Some(healing) = &def.healing {
            let named = [
                ("rules.healing.medkit_resource", &healing.medkit_resource),
                ("rules.healing.antirad_resource", &healing.antirad_resource),
            ];
            for (field, id) in named {
                check_ref(&known.resources, "resource", id, file, field, errors);
            }
        }
        let Some(recruitment) = &def.recruitment else {
            continue;
        };
        if files.is_empty() {
            errors.push(DataError {
                file: file.to_owned(),
                field: "rules.recruitment".to_owned(),
                kind: DataErrorKind::MissingRarities,
            });
            continue;
        }
        let tables = [
            ("rules.recruitment.radio_rarity", &recruitment.radio_rarity),
            (
                "rules.recruitment.wanderer_rarity",
                &recruitment.wanderer_rarity,
            ),
        ];
        for (name, table) in tables {
            for id in table.keys() {
                let field = format!("{name}.{}", id.thing());
                check_ref(&rarities, "rarity", id, file, &field, errors);
            }
            if table.values().all(|weight| *weight == 0) {
                errors.push(DataError {
                    file: file.to_owned(),
                    field: name.to_owned(),
                    kind: DataErrorKind::NoWeight,
                });
            }
        }
    }
}

/// Checks one `rarities.json`: unique identifiers and ranks, references, ranges, weights
/// and colors.
fn check_rarities(
    file: &Sourced<Rarities>,
    bounds: Option<AptitudeBounds>,
    errors: &mut Vec<DataError>,
) {
    let name = file.file.as_str();
    let ids: BTreeSet<ContentId> = file.value.rarities.iter().map(|r| r.id.clone()).collect();
    check_ref(&ids, "rarity", &file.value.default, name, "default", errors);
    let mut seen = BTreeSet::new();
    let mut ranks = BTreeSet::new();
    for (index, rarity) in file.value.rarities.iter().enumerate() {
        let field = |part: &str| format!("rarities[{index}].{part}");
        for id in rarity.child_weights.keys() {
            let field = field(&format!("child_weights.{}", id.thing()));
            check_ref(&ids, "rarity", id, name, &field, errors);
        }
        let mut report = |part: &str, kind| {
            errors.push(DataError {
                file: name.to_owned(),
                field: field(part),
                kind,
            });
        };
        if !seen.insert(&rarity.id) {
            let id = rarity.id.to_string();
            report("id", DataErrorKind::DuplicateId { id });
        }
        if !ranks.insert(rarity.rank) {
            let rank = rarity.rank;
            report("rank", DataErrorKind::DuplicateRank { rank });
        }
        let (min, max) = (rarity.aptitude_min, rarity.aptitude_max);
        if let Some(bounds) = bounds {
            let (base_min, base_max) = (bounds.base_min, bounds.base_max);
            if min < base_min || min > max || max > base_max {
                report(
                    "aptitude_range",
                    DataErrorKind::InvalidAptitudeRange {
                        min,
                        max,
                        base_min,
                        base_max,
                    },
                );
            }
        }
        if rarity.child_weights.values().all(|weight| *weight == 0) {
            report("child_weights", DataErrorKind::NoWeight);
        }
        if !is_color(&rarity.color) {
            let color = rarity.color.clone();
            report("color", DataErrorKind::InvalidColor { color });
        }
    }
}

/// True for `#rrggbb` in lowercase hexadecimal.
pub(crate) fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|digits| {
        digits.len() == 6
            && digits
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}
