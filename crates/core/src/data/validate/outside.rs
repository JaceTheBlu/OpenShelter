//! Cross-checks of the outside content (`docs/DATA_FORMAT.md` § 14.1 to § 14.4).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::PackContent;
use crate::data::defs::{
    EventEffect, ExplorationDef, ItemDef, ItemKind, LootKind, LootTableDef, RecipeDef,
};
use crate::data::loader::{Sourced, WHOLE_FILE};
use crate::data::validate::{Known, check_ref, insert_unique};
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;

/// Deepest nesting of loot tables: a chain of tables counts at most this many (Q-120).
const MAX_TABLE_DEPTH: u32 = 4;

/// Markers of the journal texts.
const MARKERS: [&str; 6] = ["resident", "enemy", "item", "resource", "amount", "hours"];

/// What the checks of the outside read.
struct Content<'a> {
    known: &'a Known,
    enemies: BTreeSet<ContentId>,
    tables: BTreeMap<&'a ContentId, &'a Sourced<LootTableDef>>,
    items: Vec<&'a ItemDef>,
    recipes: BTreeMap<&'a ContentId, &'a RecipeDef>,
    rarities: BTreeSet<ContentId>,
}

/// Checks the enemies, loot tables, exploration and journal.
pub(super) fn check(contents: &[PackContent], known: &Known, errors: &mut Vec<DataError>) {
    let mut ids = [BTreeSet::new(), BTreeSet::new()];
    let [enemies, table_ids] = &mut ids;
    for content in contents {
        for e in &content.enemies {
            insert_unique(enemies, &e.value.id, &e.file, errors);
        }
        for t in &content.loot_tables {
            insert_unique(table_ids, &t.value.id, &t.file, errors);
        }
    }
    let all = Content {
        known,
        enemies: enemies.clone(),
        tables: contents
            .iter()
            .flat_map(|c| &c.loot_tables)
            .map(|t| (&t.value.id, t))
            .collect(),
        items: contents
            .iter()
            .flat_map(|c| &c.items)
            .map(|i| &i.value)
            .collect(),
        recipes: contents
            .iter()
            .flat_map(|c| &c.recipes)
            .map(|r| (&r.value.id, &r.value))
            .collect(),
        rarities: contents
            .iter()
            .filter_map(|c| c.rarities.as_ref())
            .flat_map(|file| &file.value.rarities)
            .map(|r| r.id.clone())
            .collect(),
    };
    for content in contents {
        for enemy in &content.enemies {
            if let Some(table) = &enemy.value.loot {
                check_table_ref(&all, table, &enemy.file, "loot", errors);
            }
        }
        for table in &content.loot_tables {
            check_table(&all, table, errors);
        }
        if let Some(exploration) = &content.exploration {
            check_exploration(&all, exploration, errors);
        }
    }
    check_nesting(&all, errors);
    check_single(contents, errors);
    check_markers(contents, errors);
}

fn check_table_ref(
    all: &Content<'_>,
    table: &ContentId,
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    if !all.tables.contains_key(table) {
        push_unknown("loot table", table, file, field, errors);
    }
}

fn push_unknown(
    kind: &'static str,
    id: &ContentId,
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    let id = id.to_string();
    push(
        file,
        field,
        DataErrorKind::UnknownReference { kind, id },
        errors,
    );
}

fn push(file: &str, field: &str, kind: DataErrorKind, errors: &mut Vec<DataError>) {
    errors.push(DataError {
        file: file.to_owned(),
        field: field.to_owned(),
        kind,
    });
}

/// References of the entries of one table.
fn check_table(all: &Content<'_>, table: &Sourced<LootTableDef>, errors: &mut Vec<DataError>) {
    let file = table.file.as_str();
    for (index, entry) in table.value.entries.iter().enumerate() {
        let field = |name: &str| format!("entries[{index}].{name}");
        match &entry.result {
            // Phase 5 results are checked in `extras`.
            LootKind::Nothing
            | LootKind::Legend
            | LootKind::Resident { .. }
            | LootKind::Robot { .. }
            | LootKind::Crate { .. } => {}
            LootKind::Resource { resource, .. } => {
                let field = field("resource");
                check_ref(
                    &all.known.resources,
                    "resource",
                    resource,
                    file,
                    &field,
                    errors,
                );
            }
            LootKind::Item { item } => {
                if !all.items.iter().any(|def| &def.id == item) {
                    push_unknown("item", item, file, &field("item"), errors);
                }
            }
            LootKind::ItemRarity { kind, rarity } => {
                check_item_rarity(all, *kind, rarity, file, &field("rarity"), errors);
            }
            LootKind::Plan { recipe } => match all.recipes.get(recipe) {
                None => push_unknown("recipe", recipe, file, &field("recipe"), errors),
                Some(def) if !def.requires_plan => {
                    let recipe = recipe.to_string();
                    let kind = DataErrorKind::NotAPlanRecipe { recipe };
                    push(file, &field("recipe"), kind, errors);
                }
                Some(_) => {}
            },
            LootKind::Table { table } => {
                check_table_ref(all, table, file, &field("table"), errors);
            }
        }
    }
}

fn check_item_rarity(
    all: &Content<'_>,
    kind: ItemKind,
    rarity: &ContentId,
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    if !all.rarities.contains(rarity) {
        push_unknown("rarity", rarity, file, field, errors);
    } else if !all
        .items
        .iter()
        .any(|item| item.kind() == kind && &item.rarity == rarity)
    {
        let rarity = rarity.to_string();
        push(
            file,
            field,
            DataErrorKind::NoMatchingItem { rarity },
            errors,
        );
    }
}

/// The tables contained in `table`.
fn children(table: &LootTableDef) -> impl Iterator<Item = &ContentId> {
    table.entries.iter().filter_map(|e| match &e.result {
        LootKind::Table { table } => Some(table),
        _ => None,
    })
}

/// No cycle between the tables, and no chain of more than [`MAX_TABLE_DEPTH`] tables.
///
/// Tables are resolved leaves first: the depth of a table is one more than the deepest of
/// those it contains. The tables never resolved are in a cycle or contain one.
fn check_nesting(all: &Content<'_>, errors: &mut Vec<DataError>) {
    let mut depths: BTreeMap<&ContentId, u32> = BTreeMap::new();
    loop {
        let before = depths.len();
        for (id, table) in &all.tables {
            if depths.contains_key(id) {
                continue;
            }
            let deepest = children(&table.value)
                .filter(|child| all.tables.contains_key(child))
                .try_fold(0, |deepest: u32, child| {
                    depths.get(child).map(|&depth| deepest.max(depth))
                });
            if let Some(deepest) = deepest {
                depths.insert(id, deepest.saturating_add(1));
            }
        }
        if depths.len() == before {
            break;
        }
    }
    let cycle: Vec<&Sourced<LootTableDef>> = all
        .tables
        .iter()
        .filter(|(id, _)| !depths.contains_key(*id))
        .map(|(_, table)| *table)
        .collect();
    if let Some(first) = cycle.first() {
        let tables = cycle.iter().map(|t| t.value.id.to_string()).collect();
        let kind = DataErrorKind::TableCycle { tables };
        push(&first.file, "entries", kind, errors);
    }
    // Only the table where the limit is first passed is reported.
    for (id, depth) in &depths {
        if *depth != MAX_TABLE_DEPTH.saturating_add(1) {
            continue;
        }
        if let Some(table) = all.tables.get(*id) {
            let max = MAX_TABLE_DEPTH;
            push(
                &table.file,
                "entries",
                DataErrorKind::TableTooDeep { max },
                errors,
            );
        }
    }
}

fn check_exploration(
    all: &Content<'_>,
    exploration: &Sourced<ExplorationDef>,
    errors: &mut Vec<DataError>,
) {
    let (def, file) = (&exploration.value, exploration.file.as_str());
    let aptitudes = [
        ("combat_aptitude", &def.combat_aptitude),
        ("rad_aptitude", &def.rad_aptitude),
        ("find_aptitude", &def.find_aptitude),
        ("cells_aptitude", &def.cells_aptitude),
    ];
    for (field, id) in aptitudes {
        check_ref(&all.known.aptitudes, "aptitude", id, file, field, errors);
    }
    for (index, entry) in def.find_tables.iter().enumerate() {
        let field = format!("find_tables[{index}].table");
        check_table_ref(all, &entry.table, file, &field, errors);
    }
    for (index, entry) in def.enemies.iter().enumerate() {
        let field = format!("enemies[{index}].enemy");
        check_ref(&all.enemies, "enemy", &entry.enemy, file, &field, errors);
    }
    for (index, event) in def.events.iter().enumerate() {
        for (i, effect) in event.effects.iter().enumerate() {
            let EventEffect::Resources(resources) = effect else {
                continue;
            };
            for resource in resources.keys() {
                let field = format!("events[{index}].effects[{i}].resources");
                let known = &all.known.resources;
                check_ref(known, "resource", resource, file, &field, errors);
            }
        }
    }
}

/// At most one pack has an `exploration.json`, and at most one a `journal.json`.
fn check_single(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let exploration: Vec<(&str, &str)> = contents
        .iter()
        .filter_map(|c| {
            Some((
                c.pack.value.id.as_str(),
                c.exploration.as_ref()?.file.as_str(),
            ))
        })
        .collect();
    if let [_, (_, file), ..] = exploration.as_slice() {
        let packs = exploration.iter().map(|(p, _)| (*p).to_owned()).collect();
        let kind = DataErrorKind::MultipleExploration { packs };
        push(file, WHOLE_FILE, kind, errors);
    }
    let journal: Vec<(&str, &str)> = contents
        .iter()
        .filter_map(|c| Some((c.pack.value.id.as_str(), c.journal.as_ref()?.file.as_str())))
        .collect();
    if let [_, (_, file), ..] = journal.as_slice() {
        let packs = journal.iter().map(|(p, _)| (*p).to_owned()).collect();
        let kind = DataErrorKind::MultipleJournals { packs };
        push(file, WHOLE_FILE, kind, errors);
    }
}

/// Keys of the journal texts: the variants of `journal.json` and of the events.
pub(super) fn journal_keys(content: &PackContent) -> impl Iterator<Item = (&str, &str)> {
    let journal = content.journal.iter().flat_map(|journal| {
        let file = journal.file.as_str();
        journal
            .value
            .entries
            .values()
            .flatten()
            .map(move |key| (key.as_str(), file))
    });
    let events = content.exploration.iter().flat_map(|exploration| {
        let file = exploration.file.as_str();
        exploration
            .value
            .events
            .iter()
            .flat_map(|event| &event.journal)
            .map(move |key| (key.as_str(), file))
    });
    journal.chain(events)
}

/// Every marker of every journal text is one the engine knows.
fn check_markers(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let keys: BTreeSet<&str> = contents
        .iter()
        .flat_map(journal_keys)
        .map(|(key, _)| key)
        .collect();
    for (language, file) in contents.iter().flat_map(|c| &c.localization) {
        for (key, text) in &file.value {
            if !keys.contains(key.as_str()) {
                continue;
            }
            for part in text.split('{').skip(1) {
                let marker = match part.split_once('}') {
                    Some((name, _)) if MARKERS.contains(&name) => continue,
                    Some((name, _)) => format!("{{{name}}}"),
                    None => format!("{{{part}"),
                };
                let language = language.clone();
                let kind = DataErrorKind::UnknownMarker { marker, language };
                push(&file.file, key, kind, errors);
            }
        }
    }
}
