//! Converts the phase 2 objects of `rules` (`docs/DATA_FORMAT.md` § 12.3).

use crate::data::convert::{Ctx, rarities, seconds, units};
use crate::data::defs::{
    FamilyDef, HealingDef, InfestationRules, ProgressionDef, RecruitmentRulesDef, ReviveDef,
};
use crate::data::raw::{
    RawFamily, RawHealing, RawInfestation, RawProgression, RawRecruitmentRules, RawRevive,
};
use crate::error::DataErrorKind;
use crate::units::Bp;

/// Converts `rules.progression` and computes the experience of each level.
pub(super) fn progression(ctx: &mut Ctx<'_>, raw: &RawProgression) -> Option<ProgressionDef> {
    let field = "rules.progression.max_level";
    let max_level = ctx.small(field, raw.max_level);
    if max_level == Some(0) {
        ctx.error(field, DataErrorKind::ZeroValue);
    }
    let health_aptitude = ctx.id("rules.progression.health_aptitude", &raw.health_aptitude);
    let base = ctx.quantity(
        "rules.progression.health_per_level_base",
        &raw.health_per_level_base,
    );
    let per_aptitude = ctx.quantity(
        "rules.progression.health_per_level_per_aptitude",
        &raw.health_per_level_per_aptitude,
    );
    let max_level = max_level.filter(|level| *level > 0)?;
    let thresholds = thresholds(raw, max_level);
    if thresholds.is_none() {
        let max_level = raw.max_level;
        ctx.error(field, DataErrorKind::XpThresholdOverflow { max_level });
    }
    Some(ProgressionDef {
        max_level,
        health_aptitude: health_aptitude?,
        health_per_level_base: base?,
        health_per_level_per_aptitude: per_aptitude?,
        thresholds: thresholds?,
    })
}

/// Total experience of each level from 1 to `max_level` (GAME_RULES § 9.1):
/// `seuil(n) = Σ (base + step × (k − 1) + square × (k − 1)²)` for k from 1 to n − 1.
/// `None` if one of them does not fit in a `u32`.
fn thresholds(raw: &RawProgression, max_level: u8) -> Option<Vec<u32>> {
    let (base, step, square) = (
        u64::from(raw.xp_level_base),
        u64::from(raw.xp_level_step),
        u64::from(raw.xp_level_square),
    );
    let mut total: u64 = 0;
    let mut values = vec![0];
    for k in 0..u64::from(max_level).saturating_sub(1) {
        let needed = base
            .saturating_add(step.saturating_mul(k))
            .saturating_add(square.saturating_mul(k.saturating_mul(k)));
        total = total.saturating_add(needed);
        values.push(u32::try_from(total).ok()?);
    }
    Some(values)
}

/// Reports a duration of 0.
fn not_zero(ctx: &mut Ctx<'_>, field: &str, value: u32) {
    if value == 0 {
        ctx.error(field, DataErrorKind::ZeroValue);
    }
}

/// Converts `rules.family`.
pub(super) fn family(ctx: &mut Ctx<'_>, raw: &RawFamily) -> Option<FamilyDef> {
    let aptitude = ctx.id("rules.family.courtship_aptitude", &raw.courtship_aptitude);
    for (field, value) in [
        ("rules.family.couple_bond_seconds", raw.couple_bond_seconds),
        ("rules.family.pregnancy_seconds", raw.pregnancy_seconds),
        ("rules.family.childhood_seconds", raw.childhood_seconds),
    ] {
        not_zero(ctx, field, value);
    }
    Some(FamilyDef {
        courtship_aptitude: aptitude?,
        courtship_base: Bp::from_bp(raw.courtship_base),
        courtship_per_aptitude: Bp::from_bp(raw.courtship_per_aptitude),
        couple_bond: seconds(raw.couple_bond_seconds),
        pregnancy: seconds(raw.pregnancy_seconds),
        childhood: seconds(raw.childhood_seconds),
    })
}

/// Converts `rules.recruitment`.
pub(super) fn recruitment(
    ctx: &mut Ctx<'_>,
    raw: &RawRecruitmentRules,
) -> Option<RecruitmentRulesDef> {
    not_zero(
        ctx,
        "rules.recruitment.wanderer_check_interval_seconds",
        raw.wanderer_check_interval_seconds,
    );
    let chance = ctx.fraction("rules.recruitment.wanderer_chance", &raw.wanderer_chance);
    let radio = rarities::weights(ctx, "rules.recruitment.radio_rarity", &raw.radio_rarity);
    let wanderer = rarities::weights(
        ctx,
        "rules.recruitment.wanderer_rarity",
        &raw.wanderer_rarity,
    );
    Some(RecruitmentRulesDef {
        wanderer_check_interval: seconds(raw.wanderer_check_interval_seconds),
        wanderer_chance: chance?,
        radio_rarity: radio?,
        wanderer_rarity: wanderer?,
        radio_morale_cap: raw.radio_morale_cap,
    })
}

/// Converts `rules.healing`.
pub(super) fn healing(ctx: &mut Ctx<'_>, raw: &RawHealing) -> Option<HealingDef> {
    let medkit = ctx.id("rules.healing.medkit_resource", &raw.medkit_resource);
    let antirad = ctx.id("rules.healing.antirad_resource", &raw.antirad_resource);
    let heal = ctx.fraction("rules.healing.medkit_heal", &raw.medkit_heal);
    let remove = ctx.fraction("rules.healing.antirad_remove", &raw.antirad_remove);
    Some(HealingDef {
        medkit_resource: medkit?,
        antirad_resource: antirad?,
        medkit_heal: heal?,
        antirad_remove: remove?,
    })
}

/// Converts `rules.revive`.
pub(super) fn revive(raw: &RawRevive) -> ReviveDef {
    ReviveDef {
        cost_base: units(raw.revive_cost_base),
        cost_per_level: units(raw.revive_cost_per_level),
    }
}

/// Converts `rules.infestation`.
pub(super) fn infestation(ctx: &mut Ctx<'_>, raw: &RawInfestation) -> Option<InfestationRules> {
    if raw.check_interval_seconds == 0 {
        let field = "rules.infestation.check_interval_seconds";
        ctx.error(field, DataErrorKind::ZeroValue);
    }
    let chance = ctx.fraction("rules.infestation.chance", &raw.chance)?;
    Some(InfestationRules {
        check_interval: seconds(raw.check_interval_seconds),
        chance,
    })
}
