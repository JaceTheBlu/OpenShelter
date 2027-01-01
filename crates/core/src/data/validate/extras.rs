//! Cross-checks of the phase 5 content (`docs/DATA_FORMAT.md` § 15.1 to § 15.3 and § 15.7).

use std::collections::{BTreeMap, BTreeSet};

use crate::data::convert::PackContent;
use crate::data::defs::{CrateDef, LootKind, LootTableDef, RoomCategory};
use crate::data::loader::Sourced;
use crate::data::validate::insert_unique;
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;

/// What the checks of phase 5 read.
struct Content<'a> {
    robots: BTreeSet<ContentId>,
    crates: BTreeMap<&'a ContentId, &'a Sourced<CrateDef>>,
    tables: BTreeMap<&'a ContentId, &'a LootTableDef>,
    rarities: BTreeSet<&'a ContentId>,
}

/// Checks the robots, crates, doors, phase 5 loot entries and quest rewards.
pub(super) fn check(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let mut robots = BTreeSet::new();
    let mut crate_ids = BTreeSet::new();
    for content in contents {
        for r in &content.robots {
            insert_unique(&mut robots, &r.value.id, &r.file, errors);
        }
        for c in &content.crates {
            insert_unique(&mut crate_ids, &c.value.id, &c.file, errors);
        }
    }
    let all = Content {
        robots,
        crates: contents
            .iter()
            .flat_map(|c| &c.crates)
            .map(|c| (&c.value.id, c))
            .collect(),
        tables: contents
            .iter()
            .flat_map(|c| &c.loot_tables)
            .map(|t| (&t.value.id, &t.value))
            .collect(),
        rarities: contents
            .iter()
            .filter_map(|c| c.rarities.as_ref())
            .flat_map(|file| &file.value.rarities)
            .map(|r| &r.id)
            .collect(),
    };
    for content in contents {
        check_definitions(&all, content, errors);
    }
    check_rules_blocks(contents, errors);
    check_crate_cycles(&all, errors);
}

fn check_definitions(all: &Content<'_>, content: &PackContent, errors: &mut Vec<DataError>) {
    for robot in &content.robots {
        if !all.rarities.contains(&robot.value.rarity) {
            unknown("rarity", &robot.value.rarity, &robot.file, "rarity", errors);
        }
    }
    for supply in &content.crates {
        let def = &supply.value;
        if !all.tables.contains_key(&def.table) {
            unknown("loot table", &def.table, &supply.file, "table", errors);
        }
        if let Some(guarantee) = &def.guaranteed
            && !all.tables.contains_key(&guarantee.table)
        {
            let field = "guaranteed.table";
            unknown("loot table", &guarantee.table, &supply.file, field, errors);
        }
    }
    for table in &content.loot_tables {
        check_entries(all, table, errors);
    }
    for room in &content.rooms {
        if room.value.door.is_some() && room.value.category != RoomCategory::Entrance {
            let kind = DataErrorKind::UnexpectedField { field: "door" };
            push(&room.file, "door", kind, errors);
        }
    }
    for quest in &content.quests {
        for supply in quest.value.rewards.crates.keys() {
            if !all.crates.contains_key(supply) {
                unknown("crate", supply, &quest.file, "rewards.crates", errors);
            }
        }
    }
}

fn check_entries(all: &Content<'_>, table: &Sourced<LootTableDef>, errors: &mut Vec<DataError>) {
    let file = table.file.as_str();
    for (index, entry) in table.value.entries.iter().enumerate() {
        let field = |name: &str| format!("entries[{index}].{name}");
        match &entry.result {
            LootKind::Resident { rarity } if !all.rarities.contains(rarity) => {
                unknown("rarity", rarity, file, &field("rarity"), errors);
            }
            LootKind::Robot { robot } if !all.robots.contains(robot) => {
                unknown("robot", robot, file, &field("robot"), errors);
            }
            LootKind::Crate { supply, count } => {
                if !all.crates.contains_key(supply) {
                    unknown("crate", supply, file, &field("crate"), errors);
                }
                if *count == 0 {
                    push(file, &field("count"), DataErrorKind::ZeroValue, errors);
                }
            }
            _ => {}
        }
    }
}

/// Robots need `rules.robots`, crates `rules.crates`.
fn check_rules_blocks(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let rules = contents.iter().find_map(|c| c.rules.as_ref());
    let Some(rules) = rules else {
        return;
    };
    let blocks = [
        (
            "robots",
            contents.iter().any(|c| !c.robots.is_empty()),
            rules.value.robots.is_some(),
        ),
        (
            "crates",
            contents.iter().any(|c| !c.crates.is_empty()),
            rules.value.crates.is_some(),
        ),
    ];
    for (block, needed, present) in blocks {
        if needed && !present {
            let kind = DataErrorKind::MissingRulesBlock { block };
            push(&rules.file, &format!("rules.{block}"), kind, errors);
        }
    }
}

/// The crates that the tables of `def` can give, nested tables included.
fn contained<'a>(all: &Content<'a>, def: &'a CrateDef) -> BTreeSet<&'a ContentId> {
    let mut crates = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut pending: Vec<&ContentId> = vec![&def.table];
    pending.extend(def.guaranteed.as_ref().map(|g| &g.table));
    while let Some(table) = pending.pop() {
        if !seen.insert(table) {
            continue;
        }
        let Some(table) = all.tables.get(table) else {
            continue;
        };
        for entry in &table.entries {
            match &entry.result {
                LootKind::Table { table } => pending.push(table),
                LootKind::Crate { supply, .. } => {
                    crates.insert(supply);
                }
                _ => {}
            }
        }
    }
    crates
}

/// No crate contains itself, even through other crates.
fn check_crate_cycles(all: &Content<'_>, errors: &mut Vec<DataError>) {
    let inside: BTreeMap<&ContentId, BTreeSet<&ContentId>> = all
        .crates
        .iter()
        .map(|(id, supply)| (*id, contained(all, &supply.value)))
        .collect();
    let contains_itself = |start: &ContentId| {
        let mut seen = BTreeSet::new();
        let mut pending: Vec<&ContentId> =
            inside.get(start).into_iter().flatten().copied().collect();
        while let Some(next) = pending.pop() {
            if next == start {
                return true;
            }
            if seen.insert(next) {
                pending.extend(inside.get(next).into_iter().flatten().copied());
            }
        }
        false
    };
    let cycle: Vec<&Sourced<CrateDef>> = all
        .crates
        .iter()
        .filter(|(id, _)| contains_itself(id))
        .map(|(_, supply)| *supply)
        .collect();
    if let Some(first) = cycle.first() {
        let crates = cycle.iter().map(|c| c.value.id.to_string()).collect();
        let kind = DataErrorKind::CrateCycle { crates };
        push(&first.file, "table", kind, errors);
    }
}

fn unknown(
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
