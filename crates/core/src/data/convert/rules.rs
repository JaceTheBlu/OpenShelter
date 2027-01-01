//! Converts the `rules` of a manifest (GAME_RULES § 5 and § 6).

use crate::data::convert::extras;
use std::collections::BTreeMap;

use crate::data::convert::{Ctx, equipment, hours, percent, progress, quests, seconds, units};
use crate::data::defs::RulesDef;
use crate::data::raw::RawRules;
use crate::ids::ContentId;
use crate::units::Milli;

mod life;

/// Resources named by the rules.
struct RuleResources {
    starting_stock: BTreeMap<ContentId, Milli>,
    currency: ContentId,
    food: ContentId,
    water: ContentId,
    power: ContentId,
}

/// Converts `rules`; `None` if a value is invalid (the problems are recorded).
pub(super) fn convert(ctx: &mut Ctx<'_>, raw: &RawRules) -> Option<RulesDef> {
    let resources = resources(ctx, raw);
    let rush_base_fail = ctx.fraction("rules.rush_base_fail", &raw.rush_base_fail);
    let rush_heat_fail = ctx.fraction("rules.rush_heat_fail", &raw.rush_heat_fail);
    let rush_fortune_reduction =
        ctx.fraction("rules.rush_fortune_reduction", &raw.rush_fortune_reduction);
    let incident_chance = ctx.fraction("rules.incident_chance", &raw.incident_chance);
    let raid_chance = ctx.fraction("rules.raid_chance", &raw.raid_chance);
    let fortune_aptitude = raw
        .fortune_aptitude
        .as_deref()
        .map(|text| ctx.id("rules.fortune_aptitude", text));
    let grid_columns = ctx.small("rules.grid_columns", raw.grid_columns);
    let grid_floors = ctx.small("rules.grid_floors", raw.grid_floors);
    let progression = raw.progression.as_ref().map(|p| life::progression(ctx, p));
    let family = raw.family.as_ref().map(|f| life::family(ctx, f));
    let recruitment = raw.recruitment.as_ref().map(|r| life::recruitment(ctx, r));
    let healing = raw.healing.as_ref().map(|h| life::healing(ctx, h));
    let revive = raw.revive.as_ref().map(life::revive);
    let equipment = raw
        .equipment
        .as_ref()
        .map(|e| equipment::equipment_rules(ctx, e));
    let infestation = raw.infestation.as_ref().map(|i| life::infestation(ctx, i));
    let resources = resources?;
    let outside = raw.outside.as_ref().map(|o| quests::outside(ctx, o));
    let quest_rules = raw.quests.as_ref().map(|q| quests::quests(ctx, q));
    let accelerator = raw
        .accelerator
        .as_ref()
        .map(|a| quests::accelerator(ctx, a));
    let objective_rules = raw.objectives.map(|o| progress::objective_rules(ctx, o));
    let visitor_rules = raw
        .visitor
        .as_ref()
        .map(|v| progress::visitor_rules(ctx, v));
    let risk = raw.risk.as_ref().map(|r| quests::risk(ctx, r));
    Some(RulesDef {
        starting_cells: units(raw.starting_cells),
        starting_population: raw.starting_population,
        starting_population_capacity: raw.starting_population_capacity,
        max_population: raw.max_population,
        starting_stock: resources.starting_stock,
        currency: resources.currency,
        food_resource: resources.food,
        water_resource: resources.water,
        power_resource: resources.power,
        // A present but invalid identifier was recorded: no rules.
        fortune_aptitude: match fortune_aptitude {
            Some(id) => Some(id?),
            None => None,
        },
        food_per_resident_per_hour: units(raw.food_per_resident_per_hour),
        water_per_resident_per_hour: units(raw.water_per_resident_per_hour),
        starvation_damage_per_hour: units(raw.starvation_damage_per_hour),
        dehydration_rad_per_hour: units(raw.dehydration_rad_per_hour),
        base_max_health: units(raw.base_max_health),
        regen_per_hour: units(raw.regen_per_hour),
        elevator_cost: units(raw.elevator_cost),
        refund: percent(raw.refund_percent),
        max_offline: hours(raw.max_offline_hours),
        xp_per_collect: raw.xp_per_collect,
        xp_per_rush: raw.xp_per_rush,
        rush_success_cells: units(raw.rush_success_cells),
        rush_base_fail: rush_base_fail?,
        rush_heat_fail: rush_heat_fail?,
        rush_fortune_reduction: rush_fortune_reduction?,
        rush_heat_window: seconds(raw.rush_heat_window_seconds),
        incident_check_interval: seconds(raw.incident_check_interval_seconds),
        incident_chance: incident_chance?,
        incident_grace: seconds(raw.incident_grace_seconds),
        raid_check_interval: seconds(raw.raid_check_interval_seconds),
        infestation: infestation.map_or(Some(None), |i| i.map(Some))?,
        raid_chance: raid_chance?,
        raid_min_population: raw.raid_min_population,
        door_health: units(raw.door_health),
        grid_columns: grid_columns?,
        grid_floors: grid_floors?,
        // A present but invalid object was recorded: no rules.
        progression: progression.map_or(Some(None), |p| p.map(Some))?,
        family: family.map_or(Some(None), |f| f.map(Some))?,
        recruitment: recruitment.map_or(Some(None), |r| r.map(Some))?,
        healing: healing.map_or(Some(None), |h| h.map(Some))?,
        revive,
        equipment: equipment.map_or(Some(None), |e| e.map(Some))?,
        outside: outside.map_or(Some(None), |o| o.map(Some))?,
        quests: quest_rules.map_or(Some(None), |q| q.map(Some))?,
        accelerator: accelerator.map_or(Some(None), |a| a.map(Some))?,
        robots: raw.robots.map(extras::robot_rules),
        objectives: objective_rules,
        visitor: visitor_rules.map_or(Some(None), |v| v.map(Some))?,
        crates: raw.crates.map(extras::crate_rules),
        risk: risk.map_or(Some(None), |r| r.map(Some))?,
    })
}

/// Reads the resource identifiers of the rules.
fn resources(ctx: &mut Ctx<'_>, raw: &RawRules) -> Option<RuleResources> {
    let mut starting_stock = BTreeMap::new();
    let mut is_valid = true;
    for (resource, amount) in &raw.starting_stock {
        match ctx.id(&format!("rules.starting_stock.{resource}"), resource) {
            Some(id) => {
                starting_stock.insert(id, units(*amount));
            }
            None => is_valid = false,
        }
    }
    let currency = ctx.id("rules.currency", &raw.currency);
    let food = ctx.id("rules.food_resource", &raw.food_resource);
    let water = ctx.id("rules.water_resource", &raw.water_resource);
    let power = ctx.id("rules.power_resource", &raw.power_resource);
    let resources = RuleResources {
        starting_stock,
        currency: currency?,
        food: food?,
        water: water?,
        power: power?,
    };
    is_valid.then_some(resources)
}
