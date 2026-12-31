//! Migrations of the saves from an older `save_version` (docs/ARCHITECTURE.md § 5).
//!
//! One function per version: `MIGRATIONS[i]` turns a save of version `i + 1` into a save of
//! version `i + 2`, on its `serde_json::Value`. Each one has a test with a save of the old
//! version kept in `crates/core/tests/fixtures/saves/`.

use serde_json::{Map, Value, json};

use crate::error::SaveError;
use crate::save::SAVE_VERSION;

/// A migration from one version to the next.
type Migration = fn(Value) -> Result<Value, SaveError>;

/// Migrations, from version 1 up.
const MIGRATIONS: &[Migration] = &[migrate_v1_to_v2];

/// Version 2 (phase 2, GAME_RULES § 9.13): the life of the residents. Adds each new field
/// with its default value. A field already there is kept: saves written while phase 2 was
/// being built hold the fields that did not have their default. A save of another shape is
/// left as it is and refused by the strict reading that follows.
#[allow(clippy::unnecessary_wraps)] // the signature of every migration
fn migrate_v1_to_v2(mut value: Value) -> Result<Value, SaveError> {
    let Some(state) = value.get_mut("state").and_then(Value::as_object_mut) else {
        return Ok(value);
    };
    insert_absent(state, "courtships", json!({}));
    insert_absent(state, "fallen", json!({}));
    let residents = state.get_mut("residents").and_then(Value::as_object_mut);
    for resident in residents.into_iter().flat_map(Map::values_mut) {
        let Some(resident) = resident.as_object_mut() else {
            continue;
        };
        for (field, default) in [
            ("health_gained", json!(0)),
            ("rarity", Value::Null),
            ("training_elapsed", json!(0)),
            ("stage", json!("adult")),
            ("parents", Value::Null),
            ("bond", Value::Null),
            ("pregnancy", Value::Null),
        ] {
            insert_absent(resident, field, default);
        }
    }
    Ok(value)
}

/// Adds `field` to `object` unless it is already there.
fn insert_absent(object: &mut Map<String, Value>, field: &str, default: Value) {
    object.entry(field).or_insert(default);
}

/// Migrates `value`, a save of version `from`, up to [`SAVE_VERSION`].
///
/// # Errors
/// [`SaveError::UnsupportedVersion`] if `from` is 0 or a migration is missing, or the error
/// of a migration.
pub(crate) fn migrate(mut value: Value, from: u32) -> Result<Value, SaveError> {
    if from == 0 {
        return Err(SaveError::UnsupportedVersion { found: from });
    }
    for version in from..SAVE_VERSION {
        let index = usize::try_from(version - 1).unwrap_or(usize::MAX);
        let Some(migration) = MIGRATIONS.get(index) else {
            return Err(SaveError::UnsupportedVersion { found: from });
        };
        value = migration(value)?;
        if let Some(object) = value.as_object_mut() {
            object.insert("save_version".to_owned(), Value::from(version + 1));
        }
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_version_is_unchanged() {
        let value = serde_json::json!({ "save_version": SAVE_VERSION, "x": 1 });
        assert_eq!(migrate(value.clone(), SAVE_VERSION).unwrap(), value);
    }

    #[test]
    fn version_1_gets_the_fields_of_phase_two() {
        let old = json!({
            "save_version": 1,
            "state": { "residents": { "3": { "xp": 7 }, "4": { "rarity": "test:rare" } } }
        });
        let resident = json!({
            "health_gained": 0, "rarity": null, "training_elapsed": 0, "stage": "adult",
            "parents": null, "bond": null, "pregnancy": null
        });
        let mut first = resident.clone();
        first["xp"] = json!(7);
        let mut second = resident;
        second["rarity"] = json!("test:rare");
        assert_eq!(
            migrate(old, 1).unwrap(),
            json!({
                "save_version": 2,
                "state": {
                    "courtships": {}, "fallen": {},
                    "residents": { "3": first, "4": second }
                }
            })
        );
    }

    #[test]
    fn version_zero_is_unsupported() {
        let value = serde_json::json!({ "save_version": 0 });
        assert_eq!(
            migrate(value, 0),
            Err(SaveError::UnsupportedVersion { found: 0 })
        );
    }
}
