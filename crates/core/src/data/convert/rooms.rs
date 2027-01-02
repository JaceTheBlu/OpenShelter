//! Converts the room types of a pack (`docs/DATA_FORMAT.md` § 5).

use crate::data::convert::extras;
use crate::data::convert::{Ctx, category, equipment, quests, seconds, units};
use crate::data::defs::{
    ByLevel, ExtraOutput, LEVEL_COUNT, ProductionDef, RoomDef, RoomRecruitmentDef, SalonDef,
    StorageBonusDef, TrainingDef, WeightedIncident,
};
use crate::data::loader::Sourced;
use crate::data::raw::{
    RawExtraOutput, RawProduction, RawRecruitment, RawRoom, RawStorageBonus, RawTraining,
    RawWeightedIncident,
};
use crate::error::{DataError, DataErrorKind};

/// Level keys of `sprites`, in order.
const SPRITE_LEVELS: [&str; LEVEL_COUNT] = ["1", "2", "3"];

/// Converts the files of `rooms/`.
pub(super) fn convert_all(
    pack: &str,
    files: &[Sourced<RawRoom>],
    errors: &mut Vec<DataError>,
) -> Vec<Sourced<RoomDef>> {
    files
        .iter()
        .filter_map(|file| {
            let mut ctx = Ctx {
                pack,
                file: &file.file,
                errors: &mut *errors,
            };
            let value = convert(&mut ctx, &file.value)?;
            Some(Sourced {
                file: file.file.clone(),
                value,
            })
        })
        .collect()
}

/// Converts one room type.
fn convert(ctx: &mut Ctx<'_>, raw: &RawRoom) -> Option<RoomDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let upgrade_cost = ctx.levels("upgrade_cost", &raw.upgrade_cost, units);
    let power_per_hour = ctx.levels("power_per_hour", &raw.power_per_hour, units);
    let aptitude = raw.aptitude.as_ref().map(|a| ctx.id("aptitude", a));
    let production = raw.production.as_ref().map(|p| production(ctx, p));
    let storage_bonus = raw.storage_bonus.as_ref().map(|s| storage_bonus(ctx, s));
    let population_bonus = raw
        .population_bonus
        .as_ref()
        .map(|values| ctx.levels("population_bonus", values, |v| v));
    let training = raw.training.as_ref().map(|t| training(ctx, t));
    let recruitment = raw.recruitment.as_ref().map(|r| recruitment(ctx, r));
    let crafting = raw.crafting.as_ref().map(|c| equipment::crafting(ctx, c));
    let inventory_bonus = raw
        .inventory_bonus
        .as_ref()
        .map(|values| ctx.levels("inventory_bonus", values, |v| v));
    let random_incidents = incidents(ctx, "random_incidents", &raw.random_incidents);
    let rush_incidents = incidents(ctx, "rush_incidents", &raw.rush_incidents);
    let sprites = sprites(ctx, raw);
    let quest_office = raw.quest_office.as_ref().map(|o| quests::office(ctx, o));
    let door = raw.door.as_ref().map(|d| extras::door(ctx, d));
    let salon = raw
        .salon
        .as_ref()
        .map(|salon| ctx.levels("salon.cost", &salon.cost, units));
    if raw.max_count == Some(0) {
        ctx.error("max_count", DataErrorKind::ZeroValue);
    }
    Some(RoomDef {
        id: id?,
        name_key: raw.name_key.clone(),
        description_key: raw.description_key.clone(),
        category: category(raw.category),
        unlock_population: raw.unlock_population,
        mergeable: raw.mergeable,
        work_gesture: raw.work_gesture,
        destructible: raw.destructible,
        residents_per_module: raw.residents_per_module,
        build_cost_base: units(raw.build_cost_base),
        build_cost_step: units(raw.build_cost_step),
        upgrade_cost: upgrade_cost?,
        power_per_hour: power_per_hour?,
        aptitude: aptitude.map_or(Some(None), |a| a.map(Some))?,
        production: production.map_or(Some(None), |p| p.map(Some))?,
        storage_bonus: storage_bonus.map_or(Some(None), |s| s.map(Some))?,
        population_bonus: population_bonus.map_or(Some(None), |p| p.map(Some))?,
        training: training.map_or(Some(None), |t| t.map(Some))?,
        recruitment: recruitment.map_or(Some(None), |r| r.map(Some))?,
        crafting: crafting.map_or(Some(None), |c| c.map(Some))?,
        inventory_bonus: inventory_bonus.map_or(Some(None), |b| b.map(Some))?,
        random_incidents: random_incidents?,
        rush_incidents: rush_incidents?,
        sprites: sprites?,
        max_count: raw.max_count,
        quest_office: quest_office.map_or(Some(None), |o| o.map(Some))?,
        door: door.map_or(Some(None), |d| d.map(Some))?,
        salon: salon.map_or(Some(None), |cost| cost.map(|cost| Some(SalonDef { cost })))?,
    })
}

/// Converts the production of a room.
fn production(ctx: &mut Ctx<'_>, raw: &RawProduction) -> Option<ProductionDef> {
    let resource = ctx.id("production.resource", &raw.resource);
    let output = ctx.levels("production.output", &raw.output, units);
    let base_cycle = ctx.levels(
        "production.base_cycle_seconds",
        &raw.base_cycle_seconds,
        seconds,
    );
    let bonus_cells = ctx.levels("production.bonus_cells", &raw.bonus_cells, units);
    let extra_outputs: Vec<_> = raw
        .extra_outputs
        .iter()
        .enumerate()
        .map(|(index, extra)| extra_output(ctx, index, extra))
        .collect();
    Some(ProductionDef {
        extra_outputs: extra_outputs.into_iter().collect::<Option<_>>()?,
        resource: resource?,
        output: output?,
        base_cycle: base_cycle?,
        aptitude_weight: raw.aptitude_weight,
        bonus_cells: bonus_cells?,
    })
}

/// Converts one more resource of a production.
fn extra_output(ctx: &mut Ctx<'_>, index: usize, raw: &RawExtraOutput) -> Option<ExtraOutput> {
    let field = format!("production.extra_outputs[{index}]");
    let resource = ctx.id(&format!("{field}.resource"), &raw.resource);
    let output = ctx.levels(&format!("{field}.output"), &raw.output, units);
    Some(ExtraOutput {
        resource: resource?,
        output: output?,
    })
}

/// Converts the training of a room.
fn training(ctx: &mut Ctx<'_>, raw: &RawTraining) -> Option<TrainingDef> {
    let time_per_point = ctx.levels(
        "training.seconds_per_point",
        &raw.seconds_per_point,
        seconds,
    );
    Some(TrainingDef {
        time_per_point: time_per_point?,
    })
}

/// Converts the recruitment of a room.
fn recruitment(ctx: &mut Ctx<'_>, raw: &RawRecruitment) -> Option<RoomRecruitmentDef> {
    let base_cycle = ctx.levels(
        "recruitment.base_cycle_seconds",
        &raw.base_cycle_seconds,
        seconds,
    );
    let morale_bonus = ctx.levels("recruitment.morale_bonus", &raw.morale_bonus, |v| v);
    Some(RoomRecruitmentDef {
        base_cycle: base_cycle?,
        aptitude_weight: raw.aptitude_weight,
        morale_bonus: morale_bonus?,
    })
}

/// Converts the storage bonus of a room.
fn storage_bonus(ctx: &mut Ctx<'_>, raw: &RawStorageBonus) -> Option<StorageBonusDef> {
    let resources: Vec<_> = raw
        .resources
        .iter()
        .enumerate()
        .map(|(index, r)| ctx.id(&format!("storage_bonus.resources[{index}]"), r))
        .collect();
    let amount = ctx.levels("storage_bonus.amount", &raw.amount, units);
    let extra_amounts: Vec<_> = raw
        .extra_amounts
        .iter()
        .map(|(resource, values)| {
            let field = format!("storage_bonus.extra_amounts.{resource}");
            let id = ctx.id(&field, resource);
            let amounts = ctx.levels(&field, values, units);
            Some((id?, amounts?))
        })
        .collect();
    Some(StorageBonusDef {
        resources: resources.into_iter().collect::<Option<_>>()?,
        amount: amount?,
        extra_amounts: extra_amounts.into_iter().collect::<Option<_>>()?,
    })
}

/// Converts a weighted incident table.
fn incidents(
    ctx: &mut Ctx<'_>,
    field: &str,
    raw: &[RawWeightedIncident],
) -> Option<Vec<WeightedIncident>> {
    let entries: Vec<_> = raw
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let incident = ctx.id(&format!("{field}[{index}].incident"), &entry.incident)?;
            Some(WeightedIncident {
                incident,
                weight: entry.weight,
            })
        })
        .collect();
    entries.into_iter().collect()
}

/// Reads the sprites: exactly the levels `"1"`, `"2"` and `"3"`.
///
/// The number of sprites per level is checked by the validation.
fn sprites(ctx: &mut Ctx<'_>, raw: &RawRoom) -> Option<ByLevel<Vec<String>>> {
    let mut is_valid = true;
    for level in raw.sprites.keys() {
        if !SPRITE_LEVELS.contains(&level.as_str()) {
            let level = level.clone();
            ctx.error(
                &format!("sprites.{level}"),
                DataErrorKind::UnknownSpriteLevel { level },
            );
            is_valid = false;
        }
    }
    let mut levels = SPRITE_LEVELS.map(|level| raw.sprites.get(level).cloned());
    for (level, sprites) in SPRITE_LEVELS.iter().zip(&levels) {
        if sprites.is_none() {
            let kind = DataErrorKind::WrongSpriteCount {
                level: (*level).to_owned(),
                expected: if raw.mergeable { LEVEL_COUNT } else { 1 },
                found: 0,
            };
            ctx.error(&format!("sprites.{level}"), kind);
            is_valid = false;
        }
    }
    let [one, two, three] = &mut levels;
    let levels = [one.take()?, two.take()?, three.take()?];
    is_valid.then(|| ByLevel::new(levels))
}
