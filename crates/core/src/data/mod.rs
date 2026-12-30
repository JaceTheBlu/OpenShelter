//! Pack data: raw JSON structures, conversion, validation and the registry.
//!
//! See `docs/ARCHITECTURE.md` § 4 and `docs/DATA_FORMAT.md`. Entry point: [`load_packs`].

use std::path::Path;

use crate::error::{DataError, DataWarning};

mod convert;
pub mod defs;
mod loader;
mod order;
pub mod raw;
mod registry;
mod validate;

pub use loader::SUPPORTED_SCHEMA_VERSION;
pub(crate) use loader::WHOLE_FILE;
pub use registry::Registry;
pub(crate) use validate::PACKS_DIR;

/// Packs loaded without error, with the warnings found on the way.
#[derive(Debug, Clone)]
pub struct LoadedPacks {
    /// The loaded content.
    pub registry: Registry,
    /// Problems that do not prevent the game from starting (missing translations).
    pub warnings: Vec<DataWarning>,
}

/// Loads every pack of directory `root` (one sub-directory per pack).
///
/// Packs are read, ordered by dependencies, converted and cross-checked. Every problem is
/// collected before giving up.
///
/// # Errors
/// Returns every [`DataError`] found, in a stable order, if any.
pub fn load_packs(root: &Path) -> Result<LoadedPacks, Vec<DataError>> {
    let mut errors = Vec::new();
    let sources = loader::read_packs(root, &mut errors);
    let mut manifests = Vec::new();
    let mut kept = Vec::new();
    for source in &sources {
        if let Some(pack) = convert::convert_manifest(&source.manifest, &mut errors) {
            manifests.push(pack);
            kept.push(source);
        }
    }
    let order = order::load_order(&manifests, &mut errors);
    let contents: Vec<_> = order
        .into_iter()
        .filter_map(|index| Some((manifests.get(index)?.clone(), *kept.get(index)?)))
        .map(|(pack, source)| convert::convert_content(pack, source, &mut errors))
        .collect();
    let mut warnings = Vec::new();
    validate::validate(&contents, &mut errors, &mut warnings);
    match Registry::from_contents(contents) {
        Some(registry) if errors.is_empty() => Ok(LoadedPacks { registry, warnings }),
        _ => Err(errors),
    }
}
