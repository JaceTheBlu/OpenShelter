//! Converts `rarities.json` (`docs/DATA_FORMAT.md` § 12.1).

use std::collections::BTreeMap;

use crate::data::convert::{Ctx, Rarities};
use crate::data::defs::RarityDef;
use crate::data::loader::Sourced;
use crate::data::raw::{RawRarities, RawRarity};
use crate::error::DataError;
use crate::ids::ContentId;
use crate::units::Milli;

/// Converts the rarities of pack `pack`; `None` if the default rarity is not readable.
pub(super) fn convert(
    pack: &str,
    file: &Sourced<RawRarities>,
    errors: &mut Vec<DataError>,
) -> Option<Sourced<Rarities>> {
    let mut ctx = Ctx {
        pack,
        file: &file.file,
        errors,
    };
    let default = ctx.id("default", &file.value.default);
    let rarities = file
        .value
        .rarities
        .iter()
        .enumerate()
        .filter_map(|(index, raw)| rarity(&mut ctx, index, raw))
        .collect();
    Some(Sourced {
        file: file.file.clone(),
        value: Rarities {
            default: default?,
            rarities,
        },
    })
}

/// Converts one rarity, the `index`-th of the file.
fn rarity(ctx: &mut Ctx<'_>, index: usize, raw: &RawRarity) -> Option<RarityDef> {
    let id = ctx.id(&format!("rarities[{index}].id"), &raw.id);
    let field = format!("rarities[{index}].child_weights");
    let child_weights = weights(ctx, &field, &raw.child_weights);
    let [aptitude_min, aptitude_max] = raw.aptitude_range;
    Some(RarityDef {
        id: id?,
        name_key: raw.name_key.clone(),
        rank: raw.rank,
        color: raw.color.clone(),
        aptitude_min,
        aptitude_max,
        child_weights: child_weights?,
        sell_value: Milli::from_units(i64::from(raw.sell_value)),
    })
}

/// Reads weights by rarity identifier.
pub(super) fn weights(
    ctx: &mut Ctx<'_>,
    field: &str,
    raw: &BTreeMap<String, u32>,
) -> Option<BTreeMap<ContentId, u32>> {
    let entries: Vec<_> = raw
        .iter()
        .map(|(rarity, weight)| Some((ctx.id(&format!("{field}.{rarity}"), rarity)?, *weight)))
        .collect();
    entries.into_iter().collect()
}
