//! Cross-checks of the objectives, modes, seasons and visitor (`docs/DATA_FORMAT.md` § 15.4
//! to § 15.7).

use std::collections::BTreeSet;

use crate::data::convert::PackContent;
use crate::data::defs::{ObjectiveKind, RewardDef};
use crate::data::loader::WHOLE_FILE;
use crate::data::validate::{Known, insert_unique};
use crate::error::{DataError, DataErrorKind};
use crate::ids::ContentId;
use crate::model::StatKind;

/// Every identifier that the phase 5 progress content can name.
#[derive(Default)]
struct Names {
    rooms: BTreeSet<ContentId>,
    quests: BTreeSet<ContentId>,
    crates: BTreeSet<ContentId>,
    tables: BTreeSet<ContentId>,
    themes: BTreeSet<ContentId>,
    seasons: BTreeSet<ContentId>,
}

fn names(contents: &[PackContent], errors: &mut Vec<DataError>) -> Names {
    let mut names = Names::default();
    let mut objectives = BTreeSet::new();
    for content in contents {
        names
            .rooms
            .extend(content.rooms.iter().map(|r| r.value.id.clone()));
        names
            .quests
            .extend(content.quests.iter().map(|q| q.value.id.clone()));
        names
            .crates
            .extend(content.crates.iter().map(|c| c.value.id.clone()));
        names
            .tables
            .extend(content.loot_tables.iter().map(|t| t.value.id.clone()));
        names
            .themes
            .extend(content.themes.iter().map(|t| t.value.id.clone()));
        for s in &content.seasons {
            insert_unique(&mut names.seasons, &s.value.id, &s.file, errors);
        }
        for o in &content.objectives {
            insert_unique(&mut objectives, &o.value.id, &o.file, errors);
        }
    }
    names
}

/// Checks the references of the objectives, seasons and visitor.
pub(super) fn check(contents: &[PackContent], known: &Known, errors: &mut Vec<DataError>) {
    let names = names(contents, errors);
    let rules = contents.iter().find_map(|c| c.rules.as_ref());
    for content in contents {
        for objective in &content.objectives {
            let file = objective.file.as_str();
            let def = &objective.value;
            check_stat(&names, known, def.stat.as_str(), file, errors);
            check_reward(&names, known, &def.reward, file, errors);
            if let ObjectiveKind::Daily {
                season: Some(season),
                ..
            } = &def.kind
                && !names.seasons.contains(season)
            {
                unknown("season", season, file, "season", errors);
            }
        }
        for season in &content.seasons {
            let file = season.file.as_str();
            for supply in season.value.gift.keys() {
                if !names.crates.contains(supply) {
                    unknown("crate", supply, file, "gift.crates", errors);
                }
            }
            for theme in &season.value.themes {
                if !names.themes.contains(theme) {
                    unknown("theme", theme, file, "themes", errors);
                }
            }
        }
    }
    if let Some(rules) = rules {
        let file = rules.file.as_str();
        if rules.value.objectives.is_none() && contents.iter().any(|c| !c.objectives.is_empty()) {
            let kind = DataErrorKind::MissingRulesBlock {
                block: "objectives",
            };
            push(file, "rules.objectives", kind, errors);
        }
        let visitor = rules.value.visitor.as_ref();
        if let Some(supply) = visitor.and_then(|v| v.supply.as_ref())
            && !names.crates.contains(supply)
        {
            unknown("crate", supply, file, "rules.visitor.crate", errors);
        }
    }
    check_single_modes(contents, errors);
}

/// The identifier of a counter names existing content.
fn check_stat(names: &Names, known: &Known, stat: &str, file: &str, errors: &mut Vec<DataError>) {
    let Some((kind, detail)) = stat.split_once(':') else {
        return;
    };
    let (Some(kind), Ok(id)) = (StatKind::parse(kind), ContentId::parse(detail)) else {
        return;
    };
    let (label, set) = match kind {
        StatKind::Collected => ("resource", &known.resources),
        StatKind::RoomsBuilt | StatKind::RoomsUpgraded => ("room", &names.rooms),
        StatKind::IncidentsResolved => ("incident", &known.incidents),
        StatKind::AptitudePoints => ("aptitude", &known.aptitudes),
        StatKind::QuestsCompleted => ("quest", &names.quests),
        _ => return,
    };
    if !set.contains(&id) {
        unknown(label, &id, file, "stat", errors);
    }
}

fn check_reward(
    names: &Names,
    known: &Known,
    reward: &RewardDef,
    file: &str,
    errors: &mut Vec<DataError>,
) {
    for resource in reward.resources.keys() {
        if !known.resources.contains(resource) {
            unknown("resource", resource, file, "reward.resources", errors);
        }
    }
    for supply in reward.crates.keys() {
        if !names.crates.contains(supply) {
            unknown("crate", supply, file, "reward.crates", errors);
        }
    }
    if let Some(table) = &reward.loot
        && !names.tables.contains(table)
    {
        unknown("loot table", table, file, "reward.loot", errors);
    }
}

/// At most one pack has a `modes.json`.
fn check_single_modes(contents: &[PackContent], errors: &mut Vec<DataError>) {
    let with: Vec<(&str, &str)> = contents
        .iter()
        .filter_map(|c| Some((c.pack.value.id.as_str(), c.modes.as_ref()?.file.as_str())))
        .collect();
    if let [_, (_, file), ..] = with.as_slice() {
        let packs = with.iter().map(|(p, _)| (*p).to_owned()).collect();
        push(
            file,
            WHOLE_FILE,
            DataErrorKind::MultipleModes { packs },
            errors,
        );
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
