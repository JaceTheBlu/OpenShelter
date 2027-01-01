//! Cross-checks of the legendary residents (`docs/DATA_FORMAT.md` § 16.4): unique, every
//! aptitude within the bounds, and the quests rewards that name one.

use std::collections::BTreeSet;

use crate::data::convert::PackContent;
use crate::data::defs::LegendDef;
use crate::data::validate::insert_unique;
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;

/// Checks the legendary residents of every pack.
pub(super) fn check(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let mut legends = BTreeSet::new();
    for content in contents {
        for legend in &content.residents {
            insert_unique(&mut legends, &legend.value.id, &legend.file, errors);
        }
    }
    let aptitudes: BTreeSet<&ContentId> = contents
        .iter()
        .flat_map(|c| &c.aptitudes)
        .map(|a| &a.value.id)
        .collect();
    let bounds = contents.iter().find_map(|c| c.aptitude_bounds.as_ref());
    let range = bounds.map_or((0, u32::MAX), |b| (b.value.base_min, b.value.base_max));
    for content in contents {
        for legend in &content.residents {
            check_aptitudes(&legend.value, &legend.file, &aptitudes, range, errors);
        }
        for quest in &content.quests {
            for legend in &quest.value.rewards.legends {
                if !legends.contains(legend) {
                    let kind = DataErrorKind::UnknownReference {
                        kind: "legendary resident",
                        id: legend.to_string(),
                    };
                    push(&quest.file, "rewards.legends", kind, errors);
                }
            }
        }
    }
}

/// Every aptitude of the packs, and only them, within `[min, max]`.
fn check_aptitudes(
    legend: &LegendDef,
    file: &str,
    aptitudes: &BTreeSet<&ContentId>,
    (min, max): (u32, u32),
    errors: &mut Vec<DataError>,
) {
    for (aptitude, &value) in &legend.aptitudes {
        let field = format!("aptitudes.{}", aptitude.thing());
        if !aptitudes.contains(aptitude) {
            let kind = DataErrorKind::UnknownReference {
                kind: "aptitude",
                id: aptitude.to_string(),
            };
            push(file, &field, kind, errors);
        } else if value < min || value > max {
            let kind = DataErrorKind::OutOfRange {
                value: value.into(),
                max: max.into(),
            };
            push(file, &field, kind, errors);
        }
    }
    for aptitude in aptitudes {
        if !legend.aptitudes.contains_key(*aptitude) {
            let kind = DataErrorKind::MissingAptitudeValue;
            let field = format!("aptitudes.{}", aptitude.thing());
            push(file, &field, kind, errors);
        }
    }
}

fn push(file: &str, field: &str, kind: DataErrorKind, errors: &mut Vec<DataError>) {
    errors.push(DataError {
        file: file.to_owned(),
        field: field.to_owned(),
        kind,
    });
}
