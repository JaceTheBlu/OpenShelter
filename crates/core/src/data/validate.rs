//! Cross-checks of the converted packs (`docs/DATA_FORMAT.md`).
//!
//! The checks that need several files or several packs live here: unique identifiers,
//! references, sprites, the single entrance, the single `rules`, aptitude bounds and
//! localization. Every problem is collected.

use std::collections::BTreeSet;

use crate::data::convert::PackContent;
use crate::data::defs::{LEVEL_COUNT, RoomCategory, RoomDef};
use crate::data::loader::{Sourced, WHOLE_FILE};
use crate::error::{DataError, DataErrorKind, DataWarning, DataWarningKind};
use crate::ids::ContentId;
use crate::model::MODULE_COLUMNS;

mod equipment;
mod extras;
mod legends;
mod life;
mod localization;
mod outside;
mod progress;
mod quests;

pub(crate) use life::is_color;

pub(crate) use localization::REFERENCE_LANGUAGE;

/// Label of the packs directory itself, for problems that concern no single file.
pub(crate) const PACKS_DIR: &str = ".";

/// Identifiers defined by every loaded pack, by kind.
#[derive(Debug, Default)]
struct Known {
    resources: BTreeSet<ContentId>,
    hud_groups: BTreeSet<ContentId>,
    aptitudes: BTreeSet<ContentId>,
    incidents: BTreeSet<ContentId>,
}

/// Runs every cross-check on the packs, in load order.
pub(crate) fn validate(
    contents: &[PackContent],
    errors: &mut Vec<DataError>,
    warnings: &mut Vec<DataWarning>,
) {
    let known = collect_known(contents, errors);
    for content in contents {
        for room in &content.rooms {
            check_room(room, &known, errors);
            life::check_room(room, errors);
        }
        for incident in &content.incidents {
            let id = &incident.value.resolve_aptitude;
            let file = incident.file.as_str();
            check_ref(
                &known.aptitudes,
                "aptitude",
                id,
                file,
                "resolve_aptitude",
                errors,
            );
            if let Some(resource) = &incident.value.steal_resource {
                let field = "steal_resource";
                check_ref(&known.resources, "resource", resource, file, field, errors);
            }
        }
        if let Some(rules) = &content.rules {
            check_rules(rules, &known, errors);
        }
    }
    check_hud_groups(contents, &known, warnings);
    check_entrance(contents, errors);
    check_single_rules(contents, errors);
    check_aptitude_bounds(contents, errors);
    life::check(contents, &known, errors, warnings);
    equipment::check(contents, &known, errors);
    outside::check(contents, &known, errors);
    quests::check(contents, &known, errors);
    extras::check(contents, errors);
    legends::check(contents, errors);
    progress::check(contents, &known, errors);
    localization::check(contents, errors, warnings);
}

/// A resource naming a group that no loaded pack defines is shown ungrouped.
fn check_hud_groups(contents: &[PackContent], known: &Known, warnings: &mut Vec<DataWarning>) {
    for content in contents {
        for (index, resource) in content.resources.iter().enumerate() {
            let group = resource.value.hud_group.as_ref();
            if let Some(id) = group.filter(|id| !known.hud_groups.contains(id)) {
                warnings.push(DataWarning {
                    file: resource.file.clone(),
                    field: format!("resources[{index}].hud_group"),
                    kind: DataWarningKind::UnknownHudGroup { id: id.to_string() },
                });
            }
        }
    }
}

/// Collects the defined identifiers; a second definition of an identifier is reported.
fn collect_known(contents: &[PackContent], errors: &mut Vec<DataError>) -> Known {
    let mut known = Known::default();
    let mut rooms = BTreeSet::new();
    for content in contents {
        for r in &content.resources {
            insert_unique(&mut known.resources, &r.value.id, &r.file, errors);
        }
        for g in &content.hud_groups {
            insert_unique(&mut known.hud_groups, &g.value.id, &g.file, errors);
        }
        for a in &content.aptitudes {
            insert_unique(&mut known.aptitudes, &a.value.id, &a.file, errors);
        }
        for i in &content.incidents {
            insert_unique(&mut known.incidents, &i.value.id, &i.file, errors);
        }
        for r in &content.rooms {
            insert_unique(&mut rooms, &r.value.id, &r.file, errors);
        }
    }
    known
}

/// Inserts `id`, or reports it if it is already defined.
fn insert_unique(
    set: &mut BTreeSet<ContentId>,
    id: &ContentId,
    file: &str,
    errors: &mut Vec<DataError>,
) {
    if !set.insert(id.clone()) {
        errors.push(DataError {
            file: file.to_owned(),
            field: "id".to_owned(),
            kind: DataErrorKind::DuplicateId { id: id.to_string() },
        });
    }
}

/// Reports `id` if it is not in `set`.
fn check_ref(
    set: &BTreeSet<ContentId>,
    kind: &'static str,
    id: &ContentId,
    file: &str,
    field: &str,
    errors: &mut Vec<DataError>,
) {
    if !set.contains(id) {
        errors.push(DataError {
            file: file.to_owned(),
            field: field.to_owned(),
            kind: DataErrorKind::UnknownReference {
                kind,
                id: id.to_string(),
            },
        });
    }
}

/// Checks the references and the sprites of a room type.
fn check_room(room: &Sourced<RoomDef>, known: &Known, errors: &mut Vec<DataError>) {
    let (def, file) = (&room.value, room.file.as_str());
    if let Some(aptitude) = &def.aptitude {
        check_ref(
            &known.aptitudes,
            "aptitude",
            aptitude,
            file,
            "aptitude",
            errors,
        );
    }
    if let Some(production) = &def.production {
        let resource = &production.resource;
        let field = "production.resource";
        check_ref(&known.resources, "resource", resource, file, field, errors);
        let mut produced = BTreeSet::from([resource]);
        for (index, extra) in production.extra_outputs.iter().enumerate() {
            let field = format!("production.extra_outputs[{index}].resource");
            let resource = &extra.resource;
            check_ref(&known.resources, "resource", resource, file, &field, errors);
            if !produced.insert(resource) {
                let kind = DataErrorKind::DuplicateOutput;
                errors.push(DataError {
                    file: file.to_owned(),
                    field,
                    kind,
                });
            }
        }
    }
    if let Some(bonus) = &def.storage_bonus {
        for (index, resource) in bonus.resources.iter().enumerate() {
            let field = format!("storage_bonus.resources[{index}]");
            check_ref(&known.resources, "resource", resource, file, &field, errors);
        }
        for resource in bonus.extra_amounts.keys() {
            let field = format!("storage_bonus.extra_amounts.{resource}");
            check_ref(&known.resources, "resource", resource, file, &field, errors);
        }
    }
    let tables = [
        ("random_incidents", &def.random_incidents),
        ("rush_incidents", &def.rush_incidents),
    ];
    for (name, table) in tables {
        for (index, entry) in table.iter().enumerate() {
            let field = format!("{name}[{index}].incident");
            check_ref(
                &known.incidents,
                "incident",
                &entry.incident,
                file,
                &field,
                errors,
            );
        }
    }
    check_sprites(room, errors);
}

/// A mergeable room has one sprite per width (1 to 3 modules) and per level; another, one.
fn check_sprites(room: &Sourced<RoomDef>, errors: &mut Vec<DataError>) {
    let expected = if room.value.mergeable { LEVEL_COUNT } else { 1 };
    for (level, sprites) in (1..).zip(room.value.sprites.iter()) {
        if sprites.len() != expected {
            errors.push(DataError {
                file: room.file.clone(),
                field: format!("sprites.{level}"),
                kind: DataErrorKind::WrongSpriteCount {
                    level: level.to_string(),
                    expected,
                    found: sprites.len(),
                },
            });
        }
    }
}

/// Checks the resources named by the rules.
fn check_rules(
    rules: &Sourced<crate::data::defs::RulesDef>,
    known: &Known,
    errors: &mut Vec<DataError>,
) {
    let (def, file) = (&rules.value, rules.file.as_str());
    let named = [
        ("rules.currency", &def.currency),
        ("rules.food_resource", &def.food_resource),
        ("rules.water_resource", &def.water_resource),
        ("rules.power_resource", &def.power_resource),
    ];
    for (field, id) in named {
        check_ref(&known.resources, "resource", id, file, field, errors);
    }
    for id in def.starting_stock.keys() {
        let field = format!("rules.starting_stock.{}", id.thing());
        check_ref(&known.resources, "resource", id, file, &field, errors);
    }
    if let Some(aptitude) = &def.fortune_aptitude {
        let field = "rules.fortune_aptitude";
        check_ref(&known.aptitudes, "aptitude", aptitude, file, field, errors);
    }
    check_grid(def, file, errors);
    check_max_population(def, file, errors);
}

/// A population limit leaves room for the residents of a new game (GAME_RULES § 3.3).
fn check_max_population(
    def: &crate::data::defs::RulesDef,
    file: &str,
    errors: &mut Vec<DataError>,
) {
    let min = def
        .starting_population
        .max(def.starting_population_capacity);
    let Some(value) = def.max_population.filter(|&value| value < min) else {
        return;
    };
    errors.push(DataError {
        file: file.to_owned(),
        field: "rules.max_population".to_owned(),
        kind: DataErrorKind::MaxPopulationTooSmall { value, min },
    });
}

/// The grid holds the entrance (one module) and the first elevator side by side on floor 0
/// (GAME_RULES § 1.1).
fn check_grid(def: &crate::data::defs::RulesDef, file: &str, errors: &mut Vec<DataError>) {
    let min_columns = MODULE_COLUMNS.saturating_add(1);
    let min_floors = 1;
    if def.grid_columns >= min_columns && def.grid_floors >= min_floors {
        return;
    }
    errors.push(DataError {
        file: file.to_owned(),
        field: "rules".to_owned(),
        kind: DataErrorKind::GridTooSmall {
            columns: def.grid_columns,
            floors: def.grid_floors,
            min_columns,
            min_floors,
        },
    });
}

/// Exactly one room type of category `entrance` among the loaded packs.
fn check_entrance(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let entrances: Vec<&Sourced<RoomDef>> = contents
        .iter()
        .flat_map(|c| &c.rooms)
        .filter(|r| r.value.category == RoomCategory::Entrance)
        .collect();
    if entrances.len() == 1 {
        return;
    }
    let file = entrances.get(1).map_or(PACKS_DIR, |r| r.file.as_str());
    errors.push(DataError {
        file: file.to_owned(),
        field: if entrances.is_empty() {
            WHOLE_FILE
        } else {
            "category"
        }
        .to_owned(),
        kind: DataErrorKind::EntranceCount {
            found: entrances.len(),
        },
    });
}

/// Exactly one loaded pack defines `rules` (phase 1).
fn check_single_rules(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let with_rules: Vec<&PackContent> = contents.iter().filter(|c| c.rules.is_some()).collect();
    let error = match with_rules.as_slice() {
        [_] => return,
        [] => DataError {
            file: PACKS_DIR.to_owned(),
            field: WHOLE_FILE.to_owned(),
            kind: DataErrorKind::MissingRules,
        },
        [_, second, ..] => DataError {
            file: second.pack.file.clone(),
            field: "rules".to_owned(),
            kind: DataErrorKind::MultipleRules {
                packs: with_rules.iter().map(|c| c.pack.value.id.clone()).collect(),
            },
        },
    };
    errors.push(error);
}

/// Packs that define aptitude bounds all define the same ones.
fn check_aptitude_bounds(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let mut first: Option<(&str, _)> = None;
    for content in contents {
        let Some(bounds) = &content.aptitude_bounds else {
            continue;
        };
        match first {
            None => first = Some((content.pack.value.id.as_str(), bounds.value)),
            Some((pack, value)) if value != bounds.value => errors.push(DataError {
                file: bounds.file.clone(),
                field: WHOLE_FILE.to_owned(),
                kind: DataErrorKind::ConflictingAptitudeBounds {
                    pack: pack.to_owned(),
                },
            }),
            Some(_) => {}
        }
    }
}
