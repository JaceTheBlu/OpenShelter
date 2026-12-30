//! Orders the packs by their dependencies (docs/ARCHITECTURE.md § 4.1).
//!
//! A pack comes after every pack it depends on; ties are broken by identifier, so the
//! order is stable. Missing, too old and cyclic dependencies are reported.

use std::collections::{BTreeMap, BTreeSet};

use crate::data::defs::PackDef;
use crate::data::loader::Sourced;
use crate::error::{DataError, DataErrorKind};

/// Returns the indexes of `packs` in load order, without the duplicated packs.
///
/// Packs caught in a dependency cycle are reported and placed last, by identifier, so
/// that their content is still checked.
pub(crate) fn load_order(packs: &[Sourced<PackDef>], errors: &mut Vec<DataError>) -> Vec<usize> {
    let by_id = index_by_id(packs, errors);
    let mut pending: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (id, &index) in &by_id {
        let Some(pack) = packs.get(index) else {
            continue;
        };
        let required = check_dependencies(pack, packs, &by_id, errors);
        pending.insert(id, required);
    }
    let mut order = Vec::new();
    while let Some(next) = pending
        .iter()
        .find(|(_, deps)| deps.is_empty())
        .map(|(id, _)| *id)
    {
        pending.remove(next);
        for deps in pending.values_mut() {
            deps.remove(next);
        }
        order.extend(by_id.get(next));
    }
    if let Some(first) = pending.keys().next().and_then(|id| by_id.get(id)) {
        let file = packs
            .get(*first)
            .map_or_else(String::new, |p| p.file.clone());
        let packs_in_cycle = pending.keys().map(|id| (*id).to_owned()).collect();
        errors.push(DataError {
            file,
            field: "depends_on".to_owned(),
            kind: DataErrorKind::DependencyCycle {
                packs: packs_in_cycle,
            },
        });
        order.extend(pending.keys().filter_map(|id| by_id.get(id)));
    }
    order
}

/// Indexes the packs by identifier; a second pack with the same identifier is reported.
fn index_by_id<'a>(
    packs: &'a [Sourced<PackDef>],
    errors: &mut Vec<DataError>,
) -> BTreeMap<&'a str, usize> {
    let mut by_id = BTreeMap::new();
    for (index, pack) in packs.iter().enumerate() {
        let id = pack.value.id.as_str();
        if by_id.contains_key(id) {
            errors.push(DataError {
                file: pack.file.clone(),
                field: "id".to_owned(),
                kind: DataErrorKind::DuplicatePack { id: id.to_owned() },
            });
        } else {
            by_id.insert(id, index);
        }
    }
    by_id
}

/// Checks the dependencies of `pack`; returns the loaded packs it requires.
fn check_dependencies<'a>(
    pack: &'a Sourced<PackDef>,
    packs: &[Sourced<PackDef>],
    by_id: &BTreeMap<&str, usize>,
    errors: &mut Vec<DataError>,
) -> BTreeSet<&'a str> {
    let mut required = BTreeSet::new();
    for (index, dependency) in pack.value.depends_on.iter().enumerate() {
        let id = dependency.id.as_str();
        let found = by_id.get(id).and_then(|&i| packs.get(i));
        let kind = match found {
            None => DataErrorKind::MissingDependency { id: id.to_owned() },
            Some(found) if found.value.version < dependency.min_version => {
                DataErrorKind::DependencyTooOld {
                    id: id.to_owned(),
                    required: dependency.min_version.to_string(),
                    found: found.value.version.to_string(),
                }
            }
            Some(_) => {
                required.insert(id);
                continue;
            }
        };
        errors.push(DataError {
            file: pack.file.clone(),
            field: format!("depends_on[{index}]"),
            kind,
        });
    }
    required
}
