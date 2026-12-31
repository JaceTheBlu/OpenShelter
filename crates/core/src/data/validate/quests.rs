//! Cross-checks of the locations, quests, office and `rules` of the outside
//! (`docs/DATA_FORMAT.md` § 14.5 and § 14.6).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::PackContent;
use crate::data::defs::{EnemyCount, QuestDef, QuestEffect, RecipeDef, RulesDef};
use crate::data::loader::{Sourced, WHOLE_FILE};
use crate::data::validate::{Known, check_ref, insert_unique};
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;

/// The identifiers the quests refer to.
struct Content<'a> {
    known: &'a Known,
    enemies: BTreeSet<ContentId>,
    tables: BTreeSet<ContentId>,
    locations: BTreeSet<ContentId>,
    items: BTreeSet<ContentId>,
    quests: BTreeSet<ContentId>,
    recipes: BTreeMap<&'a ContentId, &'a RecipeDef>,
}

/// Checks the locations, quests, office and the `rules` of the outside.
pub(super) fn check(contents: &[PackContent], known: &Known, errors: &mut Vec<DataError>) {
    let mut locations = BTreeSet::new();
    let mut quests = BTreeSet::new();
    for content in contents {
        for l in &content.locations {
            insert_unique(&mut locations, &l.value.id, &l.file, errors);
        }
        for q in &content.quests {
            insert_unique(&mut quests, &q.value.id, &q.file, errors);
        }
    }
    let all = Content {
        known,
        enemies: contents
            .iter()
            .flat_map(|c| &c.enemies)
            .map(|e| e.value.id.clone())
            .collect(),
        tables: contents
            .iter()
            .flat_map(|c| &c.loot_tables)
            .map(|t| t.value.id.clone())
            .collect(),
        locations,
        items: contents
            .iter()
            .flat_map(|c| &c.items)
            .map(|i| i.value.id.clone())
            .collect(),
        quests,
        recipes: contents
            .iter()
            .flat_map(|c| &c.recipes)
            .map(|r| (&r.value.id, &r.value))
            .collect(),
    };
    for quest in contents.iter().flat_map(|c| &c.quests) {
        check_quest(&all, quest, errors);
    }
    check_cycles(contents, errors);
    check_office(contents, errors);
    check_rules(contents, known, errors);
}

fn push(file: &str, field: &str, kind: DataErrorKind, errors: &mut Vec<DataError>) {
    errors.push(DataError {
        file: file.to_owned(),
        field: field.to_owned(),
        kind,
    });
}

fn check_enemies(
    all: &Content<'_>,
    enemies: &[EnemyCount],
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    for (index, entry) in enemies.iter().enumerate() {
        let field = format!("{field}[{index}].enemy");
        check_ref(&all.enemies, "enemy", &entry.enemy, file, &field, errors);
    }
}

fn check_quest(all: &Content<'_>, quest: &Sourced<QuestDef>, errors: &mut Vec<DataError>) {
    let (def, file) = (&quest.value, quest.file.as_str());
    let location = &def.location;
    check_ref(
        &all.locations,
        "location",
        location,
        file,
        "location",
        errors,
    );
    for (index, id) in def.requires.quests.iter().enumerate() {
        let field = format!("requires.quests[{index}]");
        check_ref(&all.quests, "quest", id, file, &field, errors);
    }
    for (index, room) in def.rooms.iter().enumerate() {
        let field = format!("rooms[{index}]");
        check_enemies(
            all,
            &room.enemies,
            file,
            &format!("{field}.enemies"),
            errors,
        );
        if let Some(table) = &room.loot {
            let field = format!("{field}.loot");
            check_ref(&all.tables, "loot table", table, file, &field, errors);
        }
        let options = room.dialogue.iter().flat_map(|d| &d.options);
        for (i, option) in options.enumerate() {
            let field = format!("{field}.dialogue.options[{i}]");
            if let Some(check) = &option.check {
                let field = format!("{field}.check.aptitude");
                let known = &all.known.aptitudes;
                check_ref(known, "aptitude", &check.aptitude, file, &field, errors);
            }
            check_effects(
                all,
                &option.success,
                file,
                &format!("{field}.success"),
                errors,
            );
            check_effects(
                all,
                &option.failure,
                file,
                &format!("{field}.failure"),
                errors,
            );
        }
    }
    check_rewards(all, quest, errors);
}

fn check_effects(
    all: &Content<'_>,
    effects: &[QuestEffect],
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    for (index, effect) in effects.iter().enumerate() {
        let field = format!("{field}[{index}]");
        match effect {
            QuestEffect::AddEnemies(enemies) => {
                check_enemies(all, enemies, file, &format!("{field}.enemies"), errors);
            }
            QuestEffect::Resources(resources) => {
                for resource in resources.keys() {
                    let known = &all.known.resources;
                    let field = format!("{field}.resources");
                    check_ref(known, "resource", resource, file, &field, errors);
                }
            }
            QuestEffect::Loot(table) => {
                let field = format!("{field}.table");
                check_ref(&all.tables, "loot table", table, file, &field, errors);
            }
            QuestEffect::SkipCombat | QuestEffect::Xp(_) | QuestEffect::Damage(_) => {}
        }
    }
}

fn check_rewards(all: &Content<'_>, quest: &Sourced<QuestDef>, errors: &mut Vec<DataError>) {
    let (rewards, file) = (&quest.value.rewards, quest.file.as_str());
    for resource in rewards.resources.keys() {
        let field = "rewards.resources";
        check_ref(
            &all.known.resources,
            "resource",
            resource,
            file,
            field,
            errors,
        );
    }
    for (index, item) in rewards.items.iter().enumerate() {
        let field = format!("rewards.items[{index}]");
        check_ref(&all.items, "item", item, file, &field, errors);
    }
    for (index, plan) in rewards.plans.iter().enumerate() {
        let field = format!("rewards.plans[{index}]");
        match all.recipes.get(plan) {
            None => {
                let (kind, id) = ("recipe", plan.to_string());
                let error = DataErrorKind::UnknownReference { kind, id };
                push(file, &field, error, errors);
            }
            Some(recipe) if !recipe.requires_plan => {
                let recipe = plan.to_string();
                push(
                    file,
                    &field,
                    DataErrorKind::NotAPlanRecipe { recipe },
                    errors,
                );
            }
            Some(_) => {}
        }
    }
    if let Some(table) = &rewards.loot {
        let field = "rewards.loot";
        check_ref(&all.tables, "loot table", table, file, field, errors);
    }
}

/// `requires.quests` has no cycle: the quests are resolved in the order of their
/// requirements; those never resolved are in a cycle or require one.
fn check_cycles(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let quests: BTreeMap<&ContentId, &Sourced<QuestDef>> = contents
        .iter()
        .flat_map(|c| &c.quests)
        .map(|q| (&q.value.id, q))
        .collect();
    let mut resolved = BTreeSet::new();
    loop {
        let before = resolved.len();
        for (id, quest) in &quests {
            let mut required = quest.value.requires.quests.iter();
            if required.all(|r| resolved.contains(r) || !quests.contains_key(r)) {
                resolved.insert(*id);
            }
        }
        if resolved.len() == before {
            break;
        }
    }
    let cycle: Vec<&Sourced<QuestDef>> = quests
        .iter()
        .filter(|(id, _)| !resolved.contains(*id))
        .map(|(_, quest)| *quest)
        .collect();
    if let Some(first) = cycle.first() {
        let quests = cycle.iter().map(|q| q.value.id.to_string()).collect();
        let kind = DataErrorKind::QuestCycle { quests };
        push(&first.file, "requires.quests", kind, errors);
    }
}

/// At most one room type is the office of the quests.
fn check_office(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let offices: Vec<_> = contents
        .iter()
        .flat_map(|c| &c.rooms)
        .filter(|r| r.value.quest_office.is_some())
        .collect();
    if let [_, second, ..] = offices.as_slice() {
        let rooms = offices.iter().map(|r| r.value.id.to_string()).collect();
        let kind = DataErrorKind::MultipleQuestOffices { rooms };
        push(&second.file, "quest_office", kind, errors);
    }
}

/// The blocks of `rules` needed by the content are there, and their references exist.
fn check_rules(contents: &[PackContent], known: &Known, errors: &mut Vec<DataError>) {
    let has_exploration = contents.iter().any(|c| c.exploration.is_some());
    let has_quest = contents.iter().any(|c| !c.quests.is_empty());
    let Some(rules) = contents.iter().find_map(|c| c.rules.as_ref()) else {
        return;
    };
    let needed = [
        (
            "outside",
            rules.value.outside.is_none(),
            has_exploration || has_quest,
        ),
        ("quests", rules.value.quests.is_none(), has_quest),
    ];
    for (block, absent, is_needed) in needed {
        if absent && is_needed {
            let kind = DataErrorKind::MissingRulesBlock { block };
            push(&rules.file, WHOLE_FILE, kind, errors);
        }
    }
    check_rule_references(&rules.value, &rules.file, known, errors);
}

fn check_rule_references(rules: &RulesDef, file: &str, known: &Known, errors: &mut Vec<DataError>) {
    if let Some(quests) = &rules.quests {
        let aptitudes = [
            ("rules.quests.attack_aptitude", &quests.attack_aptitude),
            ("rules.quests.damage_aptitude", &quests.damage_aptitude),
            ("rules.quests.defense_aptitude", &quests.defense_aptitude),
            ("rules.quests.crit_aptitude", &quests.crit_aptitude),
        ];
        for (field, id) in aptitudes {
            check_ref(&known.aptitudes, "aptitude", id, file, field, errors);
        }
    }
    if let Some(accelerator) = &rules.accelerator {
        let field = "rules.accelerator.resource";
        let resource = &accelerator.resource;
        check_ref(&known.resources, "resource", resource, file, field, errors);
    }
}
