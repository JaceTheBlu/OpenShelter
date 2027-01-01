//! Converts the locations, quests, office and the `rules` of the outside
//! (`docs/DATA_FORMAT.md` § 14.5 and § 14.6).

use std::collections::BTreeMap;

use crate::data::convert::outside::{check_fields, integer, positive_seconds};
use crate::data::convert::{Ctx, hours, seconds, units};
use crate::data::defs::{
    AcceleratorDef, CheckDef, DialogueDef, DialogueOption, EnemyCount, LocationDef,
    OutsideRulesDef, QuestDef, QuestEffect, QuestOfficeDef, QuestRequires, QuestRoomDef,
    QuestRulesDef, Rewards, RiskRulesDef,
};
use crate::data::raw::{
    RawAccelerator, RawDecimal, RawDialogue, RawDialogueOption, RawEnemyCount, RawLocation,
    RawOutside, RawQuest, RawQuestEffect, RawQuestEffectType, RawQuestOffice, RawQuestRoom,
    RawQuests, RawRewards, RawRisk,
};
use crate::error::DataErrorKind;
use crate::ids::ContentId;
use crate::units::{Bp, Ms};

/// Highest coordinate of the map.
const MAP_SIZE: u32 = 100;
/// Largest team of a quest.
const MAX_TEAM: u32 = 3;
/// Highest level of a room, so of the office.
const MAX_LEVEL: u32 = 3;
/// Highest multiplier of a critical attack: 10.
const MAX_MULTIPLIER: Bp = Bp::from_bp(100_000);

fn at_most(ctx: &mut Ctx<'_>, field: &str, value: u32, max: u32) {
    if value > max {
        let (value, max) = (u64::from(value), u64::from(max));
        ctx.error(field, DataErrorKind::OutOfRange { value, max });
    }
}

fn above_zero(ctx: &mut Ctx<'_>, field: &str, value: u32) {
    if value == 0 {
        ctx.error(field, DataErrorKind::ZeroValue);
    }
}

/// Converts one location.
pub(super) fn location(ctx: &mut Ctx<'_>, raw: &RawLocation) -> Option<LocationDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    for value in raw.map {
        at_most(ctx, "map", value, MAP_SIZE);
    }
    above_zero(ctx, "travel_seconds", raw.travel_seconds);
    let [x, y] = raw.map;
    let map = [ctx.small("map", x), ctx.small("map", y)];
    Some(LocationDef {
        id: id?,
        name_key: raw.name_key.clone(),
        map: [map[0]?, map[1]?],
        travel: seconds(raw.travel_seconds),
        icon: raw.icon.clone(),
    })
}

/// Converts one quest.
pub(super) fn quest(ctx: &mut Ctx<'_>, raw: &RawQuest) -> Option<QuestDef> {
    ctx.file_named_after(&raw.id);
    let id = ctx.id("id", &raw.id);
    let location = ctx.id("location", &raw.location);
    above_zero(ctx, "team_size", raw.team_size);
    if raw.daily && raw.weekly {
        ctx.error("weekly", DataErrorKind::DailyAndWeekly);
    }
    if (raw.daily || raw.weekly) && raw.repeat_after_hours.is_some() {
        ctx.error("repeat_after_hours", DataErrorKind::DailyWithDelay);
    }
    at_most(ctx, "team_size", raw.team_size, MAX_TEAM);
    let office_level = raw.requires.office_level;
    at_most(ctx, "requires.office_level", office_level, MAX_LEVEL);
    let required = ids(ctx, "requires.quests", &raw.requires.quests);
    if raw.rooms.is_empty() {
        ctx.error("rooms", DataErrorKind::EmptyList);
    }
    let rooms: Vec<Option<QuestRoomDef>> = raw
        .rooms
        .iter()
        .enumerate()
        .map(|(index, room)| quest_room(ctx, &format!("rooms[{index}]"), room))
        .collect();
    let rewards = rewards(ctx, &raw.rewards);
    Some(QuestDef {
        id: id?,
        name_key: raw.name_key.clone(),
        description_key: raw.description_key.clone(),
        location: location?,
        team_size: raw.team_size,
        recommended_level: raw.recommended_level,
        requires: QuestRequires {
            population: raw.requires.population,
            office_level: ctx.small("requires.office_level", office_level)?,
            quests: required?,
        },
        repeat_after: raw.repeat_after_hours.map(hours),
        daily: raw.daily,
        weekly: raw.weekly,
        rooms: rooms.into_iter().collect::<Option<_>>()?,
        rewards: rewards?,
    })
}

fn ids(ctx: &mut Ctx<'_>, field: &str, texts: &[String]) -> Option<Vec<ContentId>> {
    let ids: Vec<Option<ContentId>> = texts
        .iter()
        .enumerate()
        .map(|(index, text)| ctx.id(&format!("{field}[{index}]"), text))
        .collect();
    ids.into_iter().collect()
}

fn quest_room(ctx: &mut Ctx<'_>, field: &str, raw: &RawQuestRoom) -> Option<QuestRoomDef> {
    if raw.enemies.is_empty() && raw.dialogue.is_none() {
        ctx.error(field, DataErrorKind::EmptyQuestRoom);
    }
    let enemies = enemy_counts(ctx, &format!("{field}.enemies"), &raw.enemies);
    let loot_field = format!("{field}.loot");
    let loot = raw.loot.as_deref().map(|t| ctx.id(&loot_field, t));
    let dialogue = match &raw.dialogue {
        Some(raw) => Some(dialogue(ctx, &format!("{field}.dialogue"), raw)?),
        None => None,
    };
    Some(QuestRoomDef {
        enemies: enemies?,
        loot: loot.map_or(Some(None), |id| id.map(Some))?,
        dialogue,
    })
}

fn enemy_counts(ctx: &mut Ctx<'_>, field: &str, raw: &[RawEnemyCount]) -> Option<Vec<EnemyCount>> {
    let counts: Vec<Option<EnemyCount>> = raw
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            above_zero(ctx, &format!("{field}[{index}].count"), entry.count);
            let enemy = ctx.id(&format!("{field}[{index}].enemy"), &entry.enemy)?;
            Some(EnemyCount {
                enemy,
                count: entry.count,
            })
        })
        .collect();
    counts.into_iter().collect()
}

fn dialogue(ctx: &mut Ctx<'_>, field: &str, raw: &RawDialogue) -> Option<DialogueDef> {
    if raw.options.is_empty() {
        ctx.error(&format!("{field}.options"), DataErrorKind::EmptyList);
    } else {
        let found = raw.options.iter().filter(|o| o.default).count();
        if found != 1 {
            let kind = DataErrorKind::DefaultOptionCount { found };
            ctx.error(&format!("{field}.options"), kind);
        }
    }
    let options: Vec<Option<DialogueOption>> = raw
        .options
        .iter()
        .enumerate()
        .map(|(index, o)| option(ctx, &format!("{field}.options[{index}]"), o))
        .collect();
    Some(DialogueDef {
        text_key: raw.text_key.clone(),
        options: options.into_iter().collect::<Option<_>>()?,
    })
}

fn option(ctx: &mut Ctx<'_>, field: &str, raw: &RawDialogueOption) -> Option<DialogueOption> {
    let check = match &raw.check {
        Some(check) => {
            let aptitude = ctx.id(&format!("{field}.check.aptitude"), &check.aptitude)?;
            Some(CheckDef {
                aptitude,
                difficulty: check.difficulty,
            })
        }
        None => None,
    };
    let success = effects(ctx, &format!("{field}.success"), &raw.success);
    let failure = effects(ctx, &format!("{field}.failure"), &raw.failure);
    Some(DialogueOption {
        text_key: raw.text_key.clone(),
        is_default: raw.default,
        check,
        success: success?,
        failure: failure?,
    })
}

fn effects(ctx: &mut Ctx<'_>, field: &str, raw: &[RawQuestEffect]) -> Option<Vec<QuestEffect>> {
    let effects: Vec<Option<QuestEffect>> = raw
        .iter()
        .enumerate()
        .map(|(index, e)| effect(ctx, &format!("{field}[{index}]"), e))
        .collect();
    effects.into_iter().collect()
}

fn effect(ctx: &mut Ctx<'_>, field: &str, raw: &RawQuestEffect) -> Option<QuestEffect> {
    use RawQuestEffectType as Type;
    let kind = raw.kind;
    let fields = [
        ("enemies", kind == Type::AddEnemies, raw.enemies.is_some()),
        (
            "resources",
            kind == Type::Resources,
            raw.resources.is_some(),
        ),
        ("table", kind == Type::Loot, raw.table.is_some()),
        (
            "amount",
            matches!(kind, Type::Xp | Type::Damage),
            raw.amount.is_some(),
        ),
    ];
    if !check_fields(ctx, field, &fields) {
        return None;
    }
    let amount = format!("{field}.amount");
    Some(match kind {
        Type::SkipCombat => QuestEffect::SkipCombat,
        Type::AddEnemies => {
            let field = format!("{field}.enemies");
            QuestEffect::AddEnemies(enemy_counts(ctx, &field, raw.enemies.as_deref()?)?)
        }
        Type::Resources => {
            let field = format!("{field}.resources");
            QuestEffect::Resources(quantities(ctx, &field, raw.resources.as_ref()?)?)
        }
        Type::Loot => QuestEffect::Loot(ctx.id(&format!("{field}.table"), raw.table.as_ref()?)?),
        Type::Xp => QuestEffect::Xp(integer(ctx, &amount, raw.amount.as_ref()?)?),
        Type::Damage => QuestEffect::Damage(ctx.quantity(&amount, raw.amount.as_ref()?)?),
    })
}

fn quantities(
    ctx: &mut Ctx<'_>,
    field: &str,
    raw: &BTreeMap<String, u32>,
) -> Option<BTreeMap<ContentId, crate::units::Milli>> {
    let quantities: Vec<_> = raw
        .iter()
        .map(|(resource, &amount)| {
            let id = ctx.id(&format!("{field}.{resource}"), resource)?;
            Some((id, units(amount)))
        })
        .collect();
    quantities.into_iter().collect()
}

fn rewards(ctx: &mut Ctx<'_>, raw: &RawRewards) -> Option<Rewards> {
    let resources = quantities(ctx, "rewards.resources", &raw.resources);
    let items = ids(ctx, "rewards.items", &raw.items);
    let plans = ids(ctx, "rewards.plans", &raw.plans);
    let loot = raw.loot.as_deref().map(|t| ctx.id("rewards.loot", t));
    let legends = ids(ctx, "rewards.legends", &raw.legends);
    let crates: Vec<_> = raw
        .crates
        .iter()
        .map(|(supply, &count)| {
            let field = format!("rewards.crates.{supply}");
            Some((ctx.id(&field, supply)?, count))
        })
        .collect();
    Some(Rewards {
        resources: resources?,
        xp: raw.xp,
        items: items?,
        plans: plans?,
        crates: crates.into_iter().collect::<Option<_>>()?,
        legends: legends?,
        loot: loot.map_or(Some(None), |id| id.map(Some))?,
    })
}

/// Converts the `quest_office` of a room type.
pub(super) fn office(ctx: &mut Ctx<'_>, raw: &RawQuestOffice) -> Option<QuestOfficeDef> {
    let slots = ctx.levels("quest_office.slots", &raw.slots, |v| v)?;
    Some(QuestOfficeDef { slots })
}

/// A fraction at most 1.
fn share(ctx: &mut Ctx<'_>, field: &str, value: &RawDecimal) -> Option<Bp> {
    let bp = ctx.fraction(field, value)?;
    at_most(ctx, field, bp.as_bp(), Bp::ONE.as_bp());
    Some(bp)
}

/// Converts `rules.risk`.
pub(super) fn risk(ctx: &mut Ctx<'_>, raw: &RawRisk) -> Option<RiskRulesDef> {
    above_zero(ctx, "rules.risk.high_score", raw.high_score);
    let min_health = share(ctx, "rules.risk.min_health", &raw.min_health);
    Some(RiskRulesDef {
        min_level: raw.min_level,
        min_health: min_health?,
        min_medkits: raw.min_medkits,
        min_antirads: raw.min_antirads,
        quest_min_medkits: raw.quest_min_medkits,
        low_level_weight: raw.weights.low_level,
        low_health_weight: raw.weights.low_health,
        few_medkits_weight: raw.weights.few_medkits,
        few_antirads_weight: raw.weights.few_antirads,
        unarmed_weight: raw.weights.unarmed,
        short_team_weight: raw.weights.short_team,
        high_score: raw.high_score,
    })
}

/// Converts `rules.outside`.
pub(super) fn outside(ctx: &mut Ctx<'_>, raw: &RawOutside) -> Option<OutsideRulesDef> {
    above_zero(
        ctx,
        "rules.outside.journal_max_entries",
        raw.journal_max_entries,
    );
    let return_ratio = share(ctx, "rules.outside.return_ratio", &raw.return_ratio);
    let heal = share(
        ctx,
        "rules.outside.auto_heal_threshold",
        &raw.auto_heal_threshold,
    );
    let antirad = share(
        ctx,
        "rules.outside.auto_antirad_threshold",
        &raw.auto_antirad_threshold,
    );
    Some(OutsideRulesDef {
        max_explorers: raw.max_explorers,
        max_carried: raw.max_carried,
        return_ratio: return_ratio?,
        auto_heal_threshold: heal?,
        auto_antirad_threshold: antirad?,
        journal_max_entries: raw.journal_max_entries,
        loot_fortune_weight: raw.loot_fortune_weight,
    })
}

/// Converts `rules.quests`.
pub(super) fn quests(ctx: &mut Ctx<'_>, raw: &RawQuests) -> Option<QuestRulesDef> {
    let duration = |ctx: &mut Ctx<'_>, field: &str, value: &RawDecimal| {
        positive_seconds(ctx, &format!("rules.quests.{field}"), value)
    };
    let room_walk = duration(ctx, "room_walk_seconds", &raw.room_walk_seconds);
    let timeout = duration(
        ctx,
        "dialogue_timeout_seconds",
        &raw.dialogue_timeout_seconds,
    );
    let attack_base = duration(ctx, "attack_base_seconds", &raw.attack_base_seconds);
    let min_attack = duration(ctx, "min_attack_seconds", &raw.min_attack_seconds);
    let cycle = duration(ctx, "crit_cycle_seconds", &raw.crit_cycle_seconds);
    let perfect = duration(ctx, "crit_perfect_seconds", &raw.crit_perfect_seconds);
    let attack = ctx.id("rules.quests.attack_aptitude", &raw.attack_aptitude);
    let damage = ctx.id("rules.quests.damage_aptitude", &raw.damage_aptitude);
    let defense = ctx.id("rules.quests.defense_aptitude", &raw.defense_aptitude);
    let crit = ctx.id("rules.quests.crit_aptitude", &raw.crit_aptitude);
    let per_point = ctx.quantity("rules.quests.damage_per_aptitude", &raw.damage_per_aptitude);
    let crit_base = share(ctx, "rules.quests.crit_base", &raw.crit_base);
    let crit_per = share(
        ctx,
        "rules.quests.crit_per_aptitude",
        &raw.crit_per_aptitude,
    );
    let [unarmed_min, unarmed_max] = raw.unarmed_damage;
    if unarmed_min > unarmed_max {
        let (min, max) = (unarmed_min, unarmed_max);
        let kind = DataErrorKind::InvalidDamage { min, max };
        ctx.error("rules.quests.unarmed_damage", kind);
    }
    let (min_multiplier, max_multiplier) = multipliers(ctx, raw)?;
    let (cycle, perfect): (Ms, Ms) = (cycle?, perfect?);
    if perfect.as_millis() > cycle.as_millis() / 2 {
        ctx.error(
            "rules.quests.crit_perfect_seconds",
            DataErrorKind::PerfectWindowTooWide,
        );
    }
    Some(QuestRulesDef {
        room_walk: room_walk?,
        dialogue_timeout: timeout?,
        attack_base: attack_base?,
        min_attack: min_attack?,
        attack_aptitude: attack?,
        attack_aptitude_weight: raw.attack_aptitude_weight,
        damage_aptitude: damage?,
        damage_per_aptitude: per_point?,
        defense_aptitude: defense?,
        defense_aptitude_weight: raw.defense_aptitude_weight,
        unarmed_min,
        unarmed_max,
        max_carried: raw.max_carried,
        daily_slots: raw.daily_slots,
        weekly_slots: raw.weekly_slots,
        crit_base: crit_base?,
        crit_aptitude: crit?,
        crit_per_aptitude: crit_per?,
        crit_cycle: cycle,
        crit_perfect: perfect,
        crit_min_multiplier: min_multiplier,
        crit_max_multiplier: max_multiplier,
    })
}

/// The multipliers of a critical attack: `min ≤ max ≤ 10`.
fn multipliers(ctx: &mut Ctx<'_>, raw: &RawQuests) -> Option<(Bp, Bp)> {
    let min = ctx.fraction("rules.quests.crit_min_multiplier", &raw.crit_min_multiplier);
    let field = "rules.quests.crit_max_multiplier";
    let max = ctx.fraction(field, &raw.crit_max_multiplier);
    let (min, max) = (min?, max?);
    at_most(ctx, field, max.as_bp(), MAX_MULTIPLIER.as_bp());
    if min > max {
        let (min, max) = (min.as_bp(), max.as_bp());
        let kind = DataErrorKind::InvalidRange { min, max };
        ctx.error("rules.quests.crit_min_multiplier", kind);
    }
    Some((min, max))
}

/// Converts `rules.accelerator`.
pub(super) fn accelerator(ctx: &mut Ctx<'_>, raw: &RawAccelerator) -> Option<AcceleratorDef> {
    above_zero(
        ctx,
        "rules.accelerator.seconds_per_unit",
        raw.seconds_per_unit,
    );
    let resource = ctx.id("rules.accelerator.resource", &raw.resource);
    Some(AcceleratorDef {
        resource: resource?,
        per_unit: seconds(raw.seconds_per_unit),
    })
}
