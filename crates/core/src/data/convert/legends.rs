//! Converts the legendary residents (`docs/DATA_FORMAT.md` § 16.4).

use crate::data::convert::Ctx;
use crate::data::defs::LegendDef;
use crate::data::raw::{RawLegend, RawSex};
use crate::error::DataErrorKind;
use crate::model::Sex;

/// Converts one legendary resident.
pub(super) fn legend(ctx: &mut Ctx<'_>, raw: &RawLegend) -> Option<LegendDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    for (field, name) in [
        ("first_name", &raw.first_name),
        ("last_name", &raw.last_name),
    ] {
        if name.trim().is_empty() {
            ctx.error(field, DataErrorKind::EmptyName);
        }
    }
    let aptitudes: Vec<_> = raw
        .aptitudes
        .iter()
        .map(|(aptitude, &value)| {
            let field = format!("aptitudes.{aptitude}");
            Some((ctx.id(&field, aptitude)?, value))
        })
        .collect();
    Some(LegendDef {
        id: id?,
        first_name: raw.first_name.clone(),
        last_name: raw.last_name.clone(),
        sex: match raw.sex {
            RawSex::Female => Sex::Female,
            RawSex::Male => Sex::Male,
        },
        description_key: raw.description_key.clone(),
        aptitudes: aptitudes.into_iter().collect::<Option<_>>()?,
    })
}
