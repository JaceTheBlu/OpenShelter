//! Converts the enemies, loot tables, exploration and journal (`docs/DATA_FORMAT.md`
//! § 14.1 to § 14.4).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::{Ctx, item_kind, seconds};
use crate::data::defs::{
    EncounterWeights, EnemyDef, EventDef, EventEffect, ExplorationDef, ExplorationEnemy, FindTable,
    JournalDef, JournalKind, LootEntry, LootKind, LootTableDef,
};
use crate::data::raw::{
    RawEnemy, RawEventEffect, RawEventEffectType, RawExploration, RawExplorationEvent, RawJournal,
    RawLootEntry, RawLootTable, RawLootType,
};
use crate::error::DataErrorKind;
use crate::ids::ContentId;
use crate::units::{Milli, Ms};

/// Converts one enemy type.
pub(super) fn enemy(ctx: &mut Ctx<'_>, raw: &RawEnemy) -> Option<EnemyDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    if raw.health == 0 {
        ctx.error("health", DataErrorKind::ZeroValue);
    }
    let [damage_min, damage_max] = raw.damage;
    if damage_min > damage_max {
        let (min, max) = (damage_min, damage_max);
        ctx.error("damage", DataErrorKind::InvalidDamage { min, max });
    }
    let interval = positive_seconds(ctx, "attack_interval_seconds", &raw.attack_interval_seconds);
    let loot = raw.loot.as_deref().map(|table| ctx.id("loot", table));
    Some(EnemyDef {
        id: id?,
        name_key: raw.name_key.clone(),
        health: raw.health,
        damage_min,
        damage_max,
        attack_interval: interval?,
        xp_reward: raw.xp_reward,
        loot: match loot {
            Some(table) => Some(table?),
            None => None,
        },
        sprite: raw.sprite.clone(),
    })
}

/// Reads a duration in decimal seconds, above 0, as milliseconds.
pub(super) fn positive_seconds(
    ctx: &mut Ctx<'_>,
    field: &str,
    value: &crate::data::raw::RawDecimal,
) -> Option<Ms> {
    // 3 decimal places: the milli-units of the text are milliseconds.
    let millis = ctx.quantity(field, value)?.as_millis();
    // Kept when 0, so that what refers to the definition is not reported too.
    if millis == 0 {
        ctx.error(field, DataErrorKind::ZeroValue);
    }
    u64::try_from(millis).ok().map(Ms::from_millis)
}

/// Converts one loot table.
pub(super) fn loot_table(ctx: &mut Ctx<'_>, raw: &RawLootTable) -> Option<LootTableDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    if raw.rolls == 0 {
        ctx.error("rolls", DataErrorKind::ZeroValue);
    }
    if raw.entries.iter().all(|entry| entry.weight == 0) {
        ctx.error("entries", DataErrorKind::NoWeight);
    }
    let entries: Vec<Option<LootEntry>> = raw
        .entries
        .iter()
        .enumerate()
        .map(|(index, entry)| loot_entry(ctx, &format!("entries[{index}]"), entry))
        .collect();
    Some(LootTableDef {
        id: id?,
        rolls: raw.rolls,
        entries: entries.into_iter().collect::<Option<_>>()?,
    })
}

/// Reports the fields present although the type does not take them, and those absent
/// although it does; `true` if the entry has exactly its fields.
pub(super) fn check_fields(
    ctx: &mut Ctx<'_>,
    field: &str,
    fields: &[(&'static str, bool, bool)],
) -> bool {
    let mut is_valid = true;
    for &(name, expected, present) in fields {
        if expected == present {
            continue;
        }
        let kind = if present {
            DataErrorKind::UnexpectedField { field: name }
        } else {
            DataErrorKind::MissingField { field: name }
        };
        ctx.error(&format!("{field}.{name}"), kind);
        is_valid = false;
    }
    is_valid
}

fn loot_entry(ctx: &mut Ctx<'_>, field: &str, raw: &RawLootEntry) -> Option<LootEntry> {
    let kind = raw.kind;
    let of = |wanted: RawLootType| kind == wanted;
    let fields = [
        (
            "resource",
            of(RawLootType::Resource),
            raw.resource.is_some(),
        ),
        ("amount", of(RawLootType::Resource), raw.amount.is_some()),
        ("item", of(RawLootType::Item), raw.item.is_some()),
        ("kind", of(RawLootType::ItemRarity), raw.item_kind.is_some()),
        (
            "rarity",
            of(RawLootType::ItemRarity) || of(RawLootType::Resident),
            raw.rarity.is_some(),
        ),
        ("robot", of(RawLootType::Robot), raw.robot.is_some()),
        ("crate", of(RawLootType::Crate), raw.supply.is_some()),
        ("count", of(RawLootType::Crate), raw.count.is_some()),
        ("recipe", of(RawLootType::Plan), raw.recipe.is_some()),
        ("table", of(RawLootType::Table), raw.table.is_some()),
    ];
    if !check_fields(ctx, field, &fields) {
        return None;
    }
    let mut id =
        |name: &str, text: &Option<String>| ctx.id(&format!("{field}.{name}"), text.as_deref()?);
    let result = match kind {
        RawLootType::Nothing => LootKind::Nothing,
        RawLootType::Item => LootKind::Item {
            item: id("item", &raw.item)?,
        },
        RawLootType::ItemRarity => LootKind::ItemRarity {
            rarity: id("rarity", &raw.rarity)?,
            kind: item_kind(raw.item_kind?),
        },
        RawLootType::Plan => LootKind::Plan {
            recipe: id("recipe", &raw.recipe)?,
        },
        RawLootType::Table => LootKind::Table {
            table: id("table", &raw.table)?,
        },
        RawLootType::Legend => LootKind::Legend,
        RawLootType::Resident => LootKind::Resident {
            rarity: id("rarity", &raw.rarity)?,
        },
        RawLootType::Robot => LootKind::Robot {
            robot: id("robot", &raw.robot)?,
        },
        RawLootType::Crate => LootKind::Crate {
            supply: id("crate", &raw.supply)?,
            count: raw.count?,
        },
        RawLootType::Resource => {
            let resource = id("resource", &raw.resource)?;
            let (min, max) = range(ctx, &format!("{field}.amount"), raw.amount?)?;
            LootKind::Resource { resource, min, max }
        }
    };
    Some(LootEntry {
        weight: raw.weight,
        result,
        rank: 0,
    })
}

/// A `[min, max]` range.
fn range(ctx: &mut Ctx<'_>, field: &str, [min, max]: [u32; 2]) -> Option<(u32, u32)> {
    if min > max {
        ctx.error(field, DataErrorKind::InvalidRange { min, max });
        return None;
    }
    Some((min, max))
}

/// Converts `exploration.json`.
pub(super) fn exploration(ctx: &mut Ctx<'_>, raw: &RawExploration) -> Option<ExplorationDef> {
    for (field, value) in [
        ("round_seconds", raw.round_seconds),
        ("combat_max_seconds", raw.combat_max_seconds),
    ] {
        if value == 0 {
            ctx.error(field, DataErrorKind::ZeroValue);
        }
    }
    let combat_aptitude = ctx.id("combat_aptitude", &raw.combat_aptitude);
    let rad_aptitude = ctx.id("rad_aptitude", &raw.rad_aptitude);
    let find_aptitude = ctx.id("find_aptitude", &raw.find_aptitude);
    let cells_aptitude = ctx.id("cells_aptitude", &raw.cells_aptitude);
    let rad_per_round = ctx.quantity("rad_per_round", &raw.rad_per_round);
    let cells = range(ctx, "cells", raw.cells);
    let weights = raw.encounter_weights;
    if [weights.quiet, weights.combat, weights.find, weights.event] == [0; 4] {
        ctx.error("encounter_weights", DataErrorKind::NoWeight);
    }
    let find_tables = find_tables(ctx, raw);
    let enemies = enemies(ctx, raw);
    let events = events(ctx, &raw.events);
    let (cells_min, cells_max) = cells?;
    Some(ExplorationDef {
        round: seconds(raw.round_seconds),
        combat_aptitude: combat_aptitude?,
        combat_max_seconds: raw.combat_max_seconds,
        rad_per_round: rad_per_round?,
        rad_aptitude: rad_aptitude?,
        rad_aptitude_weight: raw.rad_aptitude_weight,
        find_aptitude: find_aptitude?,
        find_aptitude_weight: raw.find_aptitude_weight,
        cells_min,
        cells_max,
        cells_aptitude: cells_aptitude?,
        cells_aptitude_weight: raw.cells_aptitude_weight,
        encounters: EncounterWeights {
            quiet: weights.quiet,
            combat: weights.combat,
            find: weights.find,
            event: weights.event,
        },
        find_tables: find_tables?,
        enemies: enemies?,
        events: events?,
    })
}

fn find_tables(ctx: &mut Ctx<'_>, raw: &RawExploration) -> Option<Vec<FindTable>> {
    let hours: Vec<u32> = raw.find_tables.iter().map(|t| t.min_hours).collect();
    let increasing = hours.first() == Some(&0) && hours.is_sorted_by(|a, b| a < b);
    if !increasing {
        ctx.error("find_tables", DataErrorKind::InvalidHourSteps);
    }
    let tables: Vec<Option<FindTable>> = raw
        .find_tables
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let table = ctx.id(&format!("find_tables[{index}].table"), &entry.table)?;
            Some(FindTable {
                min_hours: entry.min_hours,
                table,
            })
        })
        .collect();
    tables.into_iter().collect()
}

fn enemies(ctx: &mut Ctx<'_>, raw: &RawExploration) -> Option<Vec<ExplorationEnemy>> {
    if !raw.enemies.iter().any(|e| e.min_hours == 0 && e.weight > 0) {
        ctx.error("enemies", DataErrorKind::NoEarlyEnemy);
    }
    let enemies: Vec<Option<ExplorationEnemy>> = raw
        .enemies
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let enemy = ctx.id(&format!("enemies[{index}].enemy"), &entry.enemy)?;
            Some(ExplorationEnemy {
                enemy,
                weight: entry.weight,
                min_hours: entry.min_hours,
            })
        })
        .collect();
    enemies.into_iter().collect()
}

fn events(ctx: &mut Ctx<'_>, raw: &[RawExplorationEvent]) -> Option<Vec<EventDef>> {
    let mut seen = BTreeSet::new();
    let events: Vec<Option<EventDef>> = raw
        .iter()
        .enumerate()
        .map(|(index, event)| {
            let field = format!("events[{index}]");
            let id = ctx.id(&format!("{field}.id"), &event.id);
            if let Some(id) = &id
                && !seen.insert(id.clone())
            {
                let id = id.to_string();
                ctx.error(&format!("{field}.id"), DataErrorKind::DuplicateId { id });
            }
            if event.journal.is_empty() {
                ctx.error(&format!("{field}.journal"), DataErrorKind::EmptyList);
            }
            let effects: Vec<Option<EventEffect>> = event
                .effects
                .iter()
                .enumerate()
                .map(|(i, effect)| event_effect(ctx, &format!("{field}.effects[{i}]"), effect))
                .collect();
            Some(EventDef {
                id: id?,
                weight: event.weight,
                min_hours: event.min_hours,
                effects: effects.into_iter().collect::<Option<_>>()?,
                journal: event.journal.clone(),
            })
        })
        .collect();
    events.into_iter().collect()
}

fn event_effect(ctx: &mut Ctx<'_>, field: &str, raw: &RawEventEffect) -> Option<EventEffect> {
    let is_resources = raw.kind == RawEventEffectType::Resources;
    let fields = [
        ("resources", is_resources, raw.resources.is_some()),
        ("amount", !is_resources, raw.amount.is_some()),
    ];
    if !check_fields(ctx, field, &fields) {
        return None;
    }
    let amount_field = format!("{field}.amount");
    Some(match raw.kind {
        RawEventEffectType::Resources => {
            let resources = resource_ranges(ctx, field, raw.resources.as_ref()?)?;
            EventEffect::Resources(resources)
        }
        RawEventEffectType::Xp => {
            EventEffect::Xp(integer(ctx, &amount_field, raw.amount.as_ref()?)?)
        }
        RawEventEffectType::Radiation => EventEffect::Radiation(points(ctx, &amount_field, raw)?),
        RawEventEffectType::Damage => EventEffect::Damage(points(ctx, &amount_field, raw)?),
        RawEventEffectType::Heal => EventEffect::Heal(points(ctx, &amount_field, raw)?),
    })
}

fn points(ctx: &mut Ctx<'_>, field: &str, raw: &RawEventEffect) -> Option<Milli> {
    ctx.quantity(field, raw.amount.as_ref()?)
}

/// A whole, non-negative number.
pub(super) fn integer(
    ctx: &mut Ctx<'_>,
    field: &str,
    value: &crate::data::raw::RawDecimal,
) -> Option<u32> {
    let text = value.as_text();
    text.parse()
        .map_err(|_| {
            let text = text.to_owned();
            ctx.error(
                field,
                crate::error::DecimalError::InvalidSyntax { text }.into(),
            );
        })
        .ok()
}

fn resource_ranges(
    ctx: &mut Ctx<'_>,
    field: &str,
    raw: &BTreeMap<String, [u32; 2]>,
) -> Option<BTreeMap<ContentId, (u32, u32)>> {
    let ranges: Vec<Option<(ContentId, (u32, u32))>> = raw
        .iter()
        .map(|(resource, &amounts)| {
            let field = format!("{field}.resources.{resource}");
            let id = ctx.id(&field, resource);
            let amounts = range(ctx, &field, amounts);
            Some((id?, amounts?))
        })
        .collect();
    ranges.into_iter().collect()
}

/// Converts `journal.json`: every kind has at least one variant.
pub(super) fn journal(ctx: &mut Ctx<'_>, raw: &RawJournal) -> JournalDef {
    let entries = &raw.entries;
    let lists = [
        &entries.departed,
        &entries.combat_won,
        &entries.combat_fled,
        &entries.fell,
        &entries.found_item,
        &entries.found_plan,
        &entries.found_resource,
        &entries.healed,
        &entries.antirad_used,
        &entries.recalled,
        &entries.returned,
    ];
    let mut kinds = BTreeMap::new();
    for (kind, list) in JournalKind::ALL.into_iter().zip(lists) {
        if list.is_empty() {
            let field = format!("entries.{}", kind.name());
            ctx.error(&field, DataErrorKind::EmptyList);
        }
        kinds.insert(kind, list.clone());
    }
    JournalDef { entries: kinds }
}
