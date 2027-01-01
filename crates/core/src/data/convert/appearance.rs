//! Converts `appearance.json` (`docs/DATA_FORMAT.md` § 17).

use std::collections::BTreeSet;

use crate::data::defs::{AppearanceDef, HairStyleDef};
use crate::data::loader::Sourced;
use crate::data::raw::{RawAppearance, RawHairStyle};
use crate::data::validate::is_color;
use crate::error::{DataError, DataErrorKind};

/// Most entries of a list: an index of the state is a byte.
const MOST: usize = 256;

/// Converts the appearances of a pack.
pub(super) fn convert(
    file: &Sourced<RawAppearance>,
    errors: &mut Vec<DataError>,
) -> Sourced<AppearanceDef> {
    let raw = &file.value;
    let mut report = |field: &str, kind: DataErrorKind| {
        errors.push(DataError {
            file: file.file.clone(),
            field: field.to_owned(),
            kind,
        });
    };
    for (field, count) in [
        ("hair_styles.female", raw.hair_styles.female.len()),
        ("hair_styles.male", raw.hair_styles.male.len()),
        ("hair_colors", raw.hair_colors.len()),
        ("outfit_colors", raw.outfit_colors.len()),
    ] {
        if count == 0 {
            report(field, DataErrorKind::EmptyList);
        } else if count > MOST {
            let (value, max) = (u64::try_from(count).unwrap_or(u64::MAX), 256);
            report(field, DataErrorKind::OutOfRange { value, max });
        }
    }
    for (field, colors) in [
        ("hair_colors", &raw.hair_colors),
        ("outfit_colors", &raw.outfit_colors),
    ] {
        for color in colors.iter().filter(|color| !is_color(color)) {
            let color = color.clone();
            report(field, DataErrorKind::InvalidColor { color });
        }
    }
    let mut styles = |field: &str, list: &[RawHairStyle]| {
        let mut seen = BTreeSet::new();
        for style in list {
            if !seen.insert(style.id.as_str()) {
                let id = style.id.clone();
                report(field, DataErrorKind::DuplicateStyle { id });
            }
        }
        list.iter()
            .map(|style| HairStyleDef {
                id: style.id.clone(),
                name_key: style.name_key.clone(),
            })
            .collect()
    };
    let female_styles = styles("hair_styles.female", &raw.hair_styles.female);
    let male_styles = styles("hair_styles.male", &raw.hair_styles.male);
    Sourced {
        file: file.file.clone(),
        value: AppearanceDef {
            female_styles,
            male_styles,
            hair_colors: raw.hair_colors.clone(),
            outfit_colors: raw.outfit_colors.clone(),
        },
    }
}
