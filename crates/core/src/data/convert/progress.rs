//! Converts the objectives, modes, seasons and their rules (`docs/DATA_FORMAT.md` § 15.4 to
//! § 15.7).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::{Ctx, seconds, units};
use crate::data::defs::{
    ModeDef, ModesDef, Modifiers, MonthDay, ObjectiveDef, ObjectiveKind, ObjectiveRulesDef,
    RewardDef, SeasonDef, VisitorRulesDef,
};
use crate::data::raw::{
    RawDecimal, RawMode, RawModes, RawObjective, RawObjectiveKind, RawObjectivesRules, RawReward,
    RawSeason, RawVisitor,
};
use crate::error::DataErrorKind;
use crate::ids::ContentId;
use crate::model::{StatKey, StatKind};
use crate::units::Bp;

/// Most slots of daily objectives.
const MAX_SLOTS: u32 = 5;
/// Highest multiplier of a mode: 10.
const MAX_MULTIPLIER: Bp = Bp::from_bp(100_000);
/// Names that `arrivals:<source>` can take.
const SOURCES: [&str; 4] = ["birth", "radio", "wanderer", "crate"];

/// Number of days of each month, February without the leap day.
const DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/// A map of identifiers to numbers.
fn counts(
    ctx: &mut Ctx<'_>,
    field: &str,
    raw: &BTreeMap<String, u32>,
) -> Option<BTreeMap<ContentId, u32>> {
    let entries: Vec<_> = raw
        .iter()
        .map(|(id, &count)| {
            let field = format!("{field}.{id}");
            if count == 0 {
                ctx.error(&field, DataErrorKind::ZeroValue);
            }
            Some((ctx.id(&field, id)?, count))
        })
        .collect();
    entries.into_iter().collect()
}

fn reward(ctx: &mut Ctx<'_>, raw: &RawReward) -> Option<RewardDef> {
    let resources: Vec<_> = raw
        .resources
        .iter()
        .map(|(resource, &amount)| {
            let field = format!("reward.resources.{resource}");
            Some((ctx.id(&field, resource)?, units(amount)))
        })
        .collect();
    let crates = counts(ctx, "reward.crates", &raw.crates);
    let loot = match raw.loot.as_deref() {
        Some(table) => Some(ctx.id("reward.loot", table)?),
        None => None,
    };
    Some(RewardDef {
        resources: resources.into_iter().collect::<Option<_>>()?,
        crates: crates?,
        loot,
    })
}

/// A counter name: `kind`, or `kind:identifier` for the kinds that take one.
fn stat(ctx: &mut Ctx<'_>, text: &str) -> Option<StatKey> {
    let (name, detail) = match text.split_once(':') {
        Some((name, detail)) => (name, Some(detail)),
        None => (text, None),
    };
    let invalid = |ctx: &mut Ctx<'_>| {
        let stat = text.to_owned();
        ctx.error("stat", DataErrorKind::InvalidStat { stat });
        None
    };
    let Some(kind) = StatKind::parse(name) else {
        return invalid(ctx);
    };
    let detail = match (kind, detail) {
        (StatKind::Collected, None) => return invalid(ctx),
        (_, None) => None,
        (StatKind::Arrivals, Some(source)) if SOURCES.contains(&source) => Some(source.to_owned()),
        (
            StatKind::Collected
            | StatKind::RoomsBuilt
            | StatKind::RoomsUpgraded
            | StatKind::IncidentsResolved
            | StatKind::AptitudePoints
            | StatKind::QuestsCompleted,
            Some(id),
        ) => Some(ctx.id("stat", id)?.as_str().to_owned()),
        _ => return invalid(ctx),
    };
    Some(StatKey::new(kind, detail.as_deref()))
}

/// Converts one objective.
pub(super) fn objective(ctx: &mut Ctx<'_>, raw: &RawObjective) -> Option<ObjectiveDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let stat = stat(ctx, &raw.stat);
    let reward = reward(ctx, &raw.reward);
    let kind = objective_kind(ctx, raw);
    Some(ObjectiveDef {
        id: id?,
        text_key: raw.text_key.clone(),
        stat: stat?,
        kind: kind?,
        reward: reward?,
    })
}

/// The fields of the kind of the objective: those it needs, and no other.
fn objective_kind(ctx: &mut Ctx<'_>, raw: &RawObjective) -> Option<ObjectiveKind> {
    let daily = raw.kind == RawObjectiveKind::Daily;
    let mut is_valid = true;
    // Name, allowed, needed, present.
    let fields = [
        ("target_range", daily, daily, raw.target_range.is_some()),
        ("target_step", daily, daily, raw.target_step.is_some()),
        ("target", !daily, !daily, raw.target.is_some()),
        ("weight", daily, false, raw.weight.is_some()),
        ("min_population", daily, false, raw.min_population.is_some()),
        ("season", daily, false, raw.season.is_some()),
    ];
    for (name, allowed, needed, present) in fields {
        let kind = match (present, allowed, needed) {
            (true, false, _) => DataErrorKind::UnexpectedField { field: name },
            (false, _, true) => DataErrorKind::MissingField { field: name },
            _ => continue,
        };
        ctx.error(name, kind);
        is_valid = false;
    }
    if !is_valid {
        return None;
    }
    if !daily {
        let target = raw.target?;
        if target == 0 {
            ctx.error("target", DataErrorKind::ZeroValue);
        }
        return Some(ObjectiveKind::Achievement { target });
    }
    let [min, max] = raw.target_range?;
    let step = raw.target_step?;
    if min > max {
        ctx.error("target_range", DataErrorKind::InvalidRange { min, max });
        return None;
    }
    if min == 0 || step == 0 {
        let field = if min == 0 {
            "target_range"
        } else {
            "target_step"
        };
        ctx.error(field, DataErrorKind::ZeroValue);
        return None;
    }
    if !(max - min).is_multiple_of(step) {
        ctx.error("target_step", DataErrorKind::UnevenRange { min, max, step });
    }
    let season = match raw.season.as_deref() {
        Some(season) => Some(ctx.id("season", season)?),
        None => None,
    };
    Some(ObjectiveKind::Daily {
        target_min: min,
        target_max: max,
        step,
        weight: raw.weight.unwrap_or(1),
        min_population: raw.min_population.unwrap_or(0),
        season,
    })
}

/// An optional fraction, `default` when absent.
fn fraction_or(
    ctx: &mut Ctx<'_>,
    field: &str,
    value: Option<&RawDecimal>,
    default: Bp,
) -> Option<Bp> {
    value.map_or(Some(default), |value| ctx.fraction(field, value))
}

/// An optional multiplier from 0 to 10, 1 when absent.
fn multiplier(ctx: &mut Ctx<'_>, field: &str, value: Option<&RawDecimal>) -> Option<Bp> {
    let multiplier = fraction_or(ctx, field, value, Bp::ONE)?;
    if multiplier > MAX_MULTIPLIER {
        let (value, max) = (multiplier.as_bp().into(), MAX_MULTIPLIER.as_bp().into());
        ctx.error(field, DataErrorKind::OutOfRange { value, max });
    }
    Some(multiplier)
}

/// Converts `modes.json`.
pub(super) fn modes(ctx: &mut Ctx<'_>, raw: &RawModes) -> Option<ModesDef> {
    let default = ctx.id("default", &raw.default);
    let modes: Vec<Option<ModeDef>> = raw
        .modes
        .iter()
        .enumerate()
        .map(|(index, entry)| mode(ctx, &format!("modes[{index}]"), entry))
        .collect();
    let modes: Vec<ModeDef> = modes.into_iter().collect::<Option<_>>()?;
    let default = default?;
    let mut seen = BTreeSet::new();
    for (index, mode) in modes.iter().enumerate() {
        if !seen.insert(&mode.id) {
            let id = mode.id.to_string();
            let field = format!("modes[{index}].id");
            ctx.error(&field, DataErrorKind::DuplicateId { id });
        }
    }
    if !seen.contains(&default) {
        let id = default.to_string();
        let kind = "mode";
        ctx.error("default", DataErrorKind::UnknownReference { kind, id });
    }
    Some(ModesDef { default, modes })
}

fn mode(ctx: &mut Ctx<'_>, field: &str, raw: &RawMode) -> Option<ModeDef> {
    let id = ctx.id(&format!("{field}.id"), &raw.id);
    let named = |name: &str| format!("{field}.{name}");
    let incident_chance = multiplier(ctx, &named("incident_chance"), raw.incident_chance.as_ref());
    let raid_chance = multiplier(ctx, &named("raid_chance"), raw.raid_chance.as_ref());
    let incident_damage = multiplier(ctx, &named("incident_damage"), raw.incident_damage.as_ref());
    let enemy_damage = multiplier(ctx, &named("enemy_damage"), raw.enemy_damage.as_ref());
    let consumption = multiplier(ctx, &named("consumption"), raw.consumption.as_ref());
    let reward = multiplier(ctx, &named("reward"), raw.reward.as_ref());
    let rush_fail_bonus = fraction_or(
        ctx,
        &named("rush_fail_bonus"),
        raw.rush_fail_bonus.as_ref(),
        Bp::from_bp(0),
    );
    Some(ModeDef {
        id: id?,
        name_key: raw.name_key.clone(),
        description_key: raw.description_key.clone(),
        modifiers: Modifiers {
            revive_allowed: raw.revive_allowed.unwrap_or(true),
            incident_chance: incident_chance?,
            raid_chance: raid_chance?,
            incident_damage: incident_damage?,
            enemy_damage: enemy_damage?,
            consumption: consumption?,
            rush_fail_bonus: rush_fail_bonus?,
            accelerator_allowed: raw.accelerator_allowed.unwrap_or(true),
            reward: reward?,
        },
    })
}

/// A valid `MM-DD`; the 29th of February is refused.
fn month_day(ctx: &mut Ctx<'_>, field: &str, text: &str) -> Option<MonthDay> {
    let two = |part: &str| {
        let digits = part.len() == 2 && part.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| part.parse::<u8>().ok()).flatten()
    };
    let parsed = text.split_once('-').and_then(|(month, day)| {
        let (month, day) = (two(month)?, two(day)?);
        let last = DAYS.get(usize::from(month).checked_sub(1)?)?;
        (day >= 1 && day <= *last).then_some(MonthDay { month, day })
    });
    if parsed.is_none() {
        let date = text.to_owned();
        ctx.error(field, DataErrorKind::InvalidMonthDay { date });
    }
    parsed
}

/// Converts one season.
pub(super) fn season(ctx: &mut Ctx<'_>, raw: &RawSeason) -> Option<SeasonDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let start = month_day(ctx, "start", &raw.start);
    let end = month_day(ctx, "end", &raw.end);
    let gift = counts(ctx, "gift.crates", &raw.gift.crates);
    let themes: Vec<_> = raw
        .themes
        .iter()
        .enumerate()
        .map(|(index, theme)| ctx.id(&format!("themes[{index}]"), theme))
        .collect();
    let visitor_reward = multiplier(ctx, "visitor_reward", raw.visitor_reward.as_ref());
    Some(SeasonDef {
        id: id?,
        name_key: raw.name_key.clone(),
        start: start?,
        end: end?,
        decor: raw.decor.clone(),
        gift: gift?,
        themes: themes.into_iter().collect::<Option<_>>()?,
        visitor_reward: visitor_reward?,
    })
}

/// Converts `rules.objectives`.
pub(super) fn objective_rules(ctx: &mut Ctx<'_>, raw: RawObjectivesRules) -> ObjectiveRulesDef {
    if raw.slots == 0 {
        ctx.error("rules.objectives.slots", DataErrorKind::ZeroValue);
    }
    if raw.slots > MAX_SLOTS {
        let (value, max) = (raw.slots.into(), MAX_SLOTS.into());
        let kind = DataErrorKind::OutOfRange { value, max };
        ctx.error("rules.objectives.slots", kind);
    }
    if raw.reroll_cooldown_seconds == 0 {
        let field = "rules.objectives.reroll_cooldown_seconds";
        ctx.error(field, DataErrorKind::ZeroValue);
    }
    ObjectiveRulesDef {
        slots: raw.slots,
        reroll_cooldown: seconds(raw.reroll_cooldown_seconds),
    }
}

/// Converts `rules.visitor`.
pub(super) fn visitor_rules(ctx: &mut Ctx<'_>, raw: &RawVisitor) -> Option<VisitorRulesDef> {
    for (field, value) in [
        (
            "rules.visitor.check_interval_seconds",
            raw.check_interval_seconds,
        ),
        ("rules.visitor.stay_seconds", raw.stay_seconds),
    ] {
        if value == 0 {
            ctx.error(field, DataErrorKind::ZeroValue);
        }
    }
    let [min, max] = raw.cells;
    if min > max {
        ctx.error(
            "rules.visitor.cells",
            DataErrorKind::InvalidRange { min, max },
        );
    }
    let chance_base = ctx.fraction("rules.visitor.chance_base", &raw.chance_base);
    let per_fortune = ctx.fraction("rules.visitor.chance_per_fortune", &raw.chance_per_fortune);
    let crate_chance = ctx.fraction("rules.visitor.crate_chance", &raw.crate_chance);
    let supply = match raw.supply.as_deref() {
        Some(supply) => Some(ctx.id("rules.visitor.crate", supply)?),
        None => None,
    };
    Some(VisitorRulesDef {
        check_interval: seconds(raw.check_interval_seconds),
        chance_base: chance_base?,
        chance_per_fortune: per_fortune?,
        stay: seconds(raw.stay_seconds),
        cells_min: min,
        cells_max: max.max(min),
        cells_fortune_weight: raw.cells_fortune_weight,
        crate_chance: crate_chance?,
        supply,
    })
}
