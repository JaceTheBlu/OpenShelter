//! Migrations of the saves from an older `save_version` (docs/ARCHITECTURE.md § 5).
//!
//! One function per version: `MIGRATIONS[i]` turns a save of version `i + 1` into a save of
//! version `i + 2`, on its `serde_json::Value`. Each one has a test with a save of the old
//! version kept in `crates/core/tests/fixtures/saves/`.

use serde_json::Value;

use crate::error::SaveError;
use crate::save::SAVE_VERSION;

/// A migration from one version to the next.
type Migration = fn(Value) -> Result<Value, SaveError>;

/// Migrations, from version 1 up (none yet: version 1 is the first format).
const MIGRATIONS: &[Migration] = &[];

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
    fn version_zero_is_unsupported() {
        let value = serde_json::json!({ "save_version": 0 });
        assert_eq!(
            migrate(value, 0),
            Err(SaveError::UnsupportedVersion { found: 0 })
        );
    }
}
