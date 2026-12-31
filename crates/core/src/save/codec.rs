//! `SaveFile` <-> JSON text, with the version checks and the migrations.

use serde_json::Value;

use crate::error::SaveError;
use crate::save::{SAVE_VERSION, SaveFile, migrations};

/// JSON text of `save`.
///
/// # Errors
/// [`SaveError::InvalidFormat`] if the save cannot be serialized (it only holds integers,
/// strings and maps with string keys, so this does not happen).
pub fn to_json(save: &SaveFile) -> Result<String, SaveError> {
    serde_json::to_string(save).map_err(|error| SaveError::InvalidFormat {
        message: error.to_string(),
    })
}

/// Reads a save from its JSON text, migrating it from an older version if needed.
///
/// # Errors
/// [`SaveError::InvalidFormat`] if the text is not a save, [`SaveError::FutureVersion`] if
/// it was written by a newer engine, [`SaveError::UnsupportedVersion`] if no migration
/// leads from its version to [`SAVE_VERSION`].
pub fn from_json(text: &str) -> Result<SaveFile, SaveError> {
    let value: Value = serde_json::from_str(text).map_err(|error| invalid(&error))?;
    let version = value
        .get("save_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| SaveError::InvalidFormat {
            message: "no `save_version`".to_owned(),
        })?;
    let version = u32::try_from(version).unwrap_or(u32::MAX);
    if version > SAVE_VERSION {
        return Err(SaveError::FutureVersion {
            found: version,
            supported: SAVE_VERSION,
        });
    }
    let value = migrations::migrate(value, version)?;
    serde_json::from_value(value).map_err(|error| invalid(&error))
}

/// A JSON error as an [`SaveError::InvalidFormat`].
fn invalid(error: &serde_json::Error) -> SaveError {
    SaveError::InvalidFormat {
        message: error.to_string(),
    }
}
