//! Reads the packs directory from the disk into `Raw*` structures.
//!
//! This is the only module of the core that touches the disk (CLAUDE.md § 2).
//! Every problem is collected; nothing stops at the first one.

use std::fs;
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::data::raw::{
    RawAppearance, RawAptitudesFile, RawCrate, RawEnemy, RawExploration, RawIncident, RawItem,
    RawJournal, RawLegend, RawLocalization, RawLocation, RawLootTable, RawModes, RawNames,
    RawObjective, RawPack, RawQuest, RawRarities, RawRecipe, RawResourcesFile, RawRobot, RawRoom,
    RawSeason, RawTheme,
};
use crate::error::{DataError, DataErrorKind};

/// Version of the pack format supported by the engine (`docs/DATA_FORMAT.md` § 9).
pub const SUPPORTED_SCHEMA_VERSION: u32 = 2;
/// Name of the manifest of a pack.
const MANIFEST: &str = "pack.json";
/// Extension of the data files.
const JSON_EXTENSION: &str = "json";
/// Field path used when a problem concerns a whole file.
pub(crate) const WHOLE_FILE: &str = "-";

/// A value read from a file, with the file it comes from.
#[derive(Debug, Clone)]
pub(crate) struct Sourced<T> {
    /// File, relative to the packs directory, with `/` separators.
    pub file: String,
    /// Value read.
    pub value: T,
}

/// Every file of one pack, as read from the disk.
#[derive(Debug, Clone)]
pub(crate) struct PackSource {
    /// `pack.json`.
    pub manifest: Sourced<RawPack>,
    /// `resources.json`, if the pack has one.
    pub resources: Option<Sourced<RawResourcesFile>>,
    /// `aptitudes.json`, if the pack has one.
    pub aptitudes: Option<Sourced<RawAptitudesFile>>,
    /// Files of `rooms/`, sorted by name.
    pub rooms: Vec<Sourced<RawRoom>>,
    /// Files of `incidents/`, sorted by name.
    pub incidents: Vec<Sourced<RawIncident>>,
    /// `appearance.json`, if the pack has one.
    pub appearance: Option<Sourced<RawAppearance>>,
    /// `names.json`, if the pack has one.
    pub names: Option<Sourced<RawNames>>,
    /// `rarities.json`, if the pack has one.
    pub rarities: Option<Sourced<RawRarities>>,
    /// Files of `items/`, sorted by name.
    pub items: Vec<Sourced<RawItem>>,
    /// Files of `recipes/`, sorted by name.
    pub recipes: Vec<Sourced<RawRecipe>>,
    /// Files of `themes/`, sorted by name.
    pub themes: Vec<Sourced<RawTheme>>,
    /// Files of `enemies/`, sorted by name.
    pub enemies: Vec<Sourced<RawEnemy>>,
    /// Files of `loot_tables/`, sorted by name.
    pub loot_tables: Vec<Sourced<RawLootTable>>,
    /// `exploration.json`, if the pack has one.
    pub exploration: Option<Sourced<RawExploration>>,
    /// `journal.json`, if the pack has one.
    pub journal: Option<Sourced<RawJournal>>,
    /// Files of `locations/`, sorted by name.
    pub locations: Vec<Sourced<RawLocation>>,
    /// Files of `quests/`, sorted by name.
    pub quests: Vec<Sourced<RawQuest>>,
    /// Files of `residents/`, sorted by name.
    pub residents: Vec<Sourced<RawLegend>>,
    /// Files of `robots/`, sorted by name.
    pub robots: Vec<Sourced<RawRobot>>,
    /// Files of `crates/`, sorted by name.
    pub crates: Vec<Sourced<RawCrate>>,
    /// Files of `objectives/`, sorted by name.
    pub objectives: Vec<Sourced<RawObjective>>,
    /// `modes.json`, if the pack has one.
    pub modes: Option<Sourced<RawModes>>,
    /// Files of `seasons/`, sorted by name.
    pub seasons: Vec<Sourced<RawSeason>>,
    /// Files of `localization/`, sorted by language code (file name without extension).
    pub localization: Vec<(String, Sourced<RawLocalization>)>,
}

/// Builds a [`DataError`] about a whole file.
pub(crate) fn file_error(file: &str, kind: DataErrorKind) -> DataError {
    DataError {
        file: file.to_owned(),
        field: WHOLE_FILE.to_owned(),
        kind,
    }
}

/// Reads every pack of `root` (one sub-directory per pack), sorted by directory name.
///
/// Files that are not directories are ignored. A pack whose manifest cannot be read, or
/// whose `schema_version` is not supported, is skipped after reporting the problem.
pub(crate) fn read_packs(root: &Path, errors: &mut Vec<DataError>) -> Vec<PackSource> {
    let Some(names) = sorted_entries(root, ".", errors) else {
        return Vec::new();
    };
    names
        .into_iter()
        .filter(|name| root.join(name).is_dir())
        .filter_map(|name| read_pack(root, &name, errors))
        .collect()
}

/// Reads the pack of directory `dir`.
fn read_pack(root: &Path, dir: &str, errors: &mut Vec<DataError>) -> Option<PackSource> {
    let manifest_file = format!("{dir}/{MANIFEST}");
    if !root.join(&manifest_file).is_file() {
        errors.push(file_error(dir, DataErrorKind::MissingManifest));
        return None;
    }
    let manifest: RawPack = read_json(root, &manifest_file, errors)?;
    if manifest.schema_version != SUPPORTED_SCHEMA_VERSION {
        let kind = DataErrorKind::UnsupportedSchemaVersion {
            found: manifest.schema_version,
            supported: SUPPORTED_SCHEMA_VERSION,
        };
        errors.push(DataError {
            file: manifest_file,
            field: "schema_version".to_owned(),
            kind,
        });
        return None;
    }
    let files = manifest.files.clone();
    let file = |path: Option<String>| path.map(|p| format!("{dir}/{p}"));
    let source = PackSource {
        resources: read_optional(root, file(files.resources), errors),
        aptitudes: read_optional(root, file(files.aptitudes), errors),
        rooms: read_all(root, file(files.rooms), errors),
        incidents: read_all(root, file(files.incidents), errors),
        appearance: read_optional(root, file(files.appearance), errors),
        names: read_optional(root, file(files.names), errors),
        rarities: read_optional(root, file(files.rarities), errors),
        items: read_all(root, file(files.items), errors),
        recipes: read_all(root, file(files.recipes), errors),
        themes: read_all(root, file(files.themes), errors),
        enemies: read_all(root, file(files.enemies), errors),
        loot_tables: read_all(root, file(files.loot_tables), errors),
        exploration: read_optional(root, file(files.exploration), errors),
        journal: read_optional(root, file(files.journal), errors),
        locations: read_all(root, file(files.locations), errors),
        quests: read_all(root, file(files.quests), errors),
        residents: read_all(root, file(files.residents), errors),
        robots: read_all(root, file(files.robots), errors),
        crates: read_all(root, file(files.crates), errors),
        objectives: read_all(root, file(files.objectives), errors),
        modes: read_optional(root, file(files.modes), errors),
        seasons: read_all(root, file(files.seasons), errors),
        localization: read_languages(root, file(files.localization), errors),
        manifest: Sourced {
            file: manifest_file,
            value: manifest,
        },
    };
    Some(source)
}

/// Reads one file if the manifest names it.
fn read_optional<T: DeserializeOwned>(
    root: &Path,
    file: Option<String>,
    errors: &mut Vec<DataError>,
) -> Option<Sourced<T>> {
    let file = file?;
    let value = read_json(root, &file, errors)?;
    Some(Sourced { file, value })
}

/// Reads every `.json` file of a directory, if the manifest names it.
fn read_all<T: DeserializeOwned>(
    root: &Path,
    dir: Option<String>,
    errors: &mut Vec<DataError>,
) -> Vec<Sourced<T>> {
    let Some(dir) = dir else {
        return Vec::new();
    };
    let dir = dir.trim_end_matches('/');
    let Some(names) = sorted_entries(root, dir, errors) else {
        return Vec::new();
    };
    names
        .into_iter()
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|e| e == JSON_EXTENSION)
        })
        .filter_map(|name| read_optional(root, Some(format!("{dir}/{name}")), errors))
        .collect()
}

/// Reads the localization directory: one file per language, `<language>.json`.
fn read_languages(
    root: &Path,
    dir: Option<String>,
    errors: &mut Vec<DataError>,
) -> Vec<(String, Sourced<RawLocalization>)> {
    read_all(root, dir, errors)
        .into_iter()
        .map(|texts: Sourced<RawLocalization>| (file_stem(&texts.file), texts))
        .collect()
}

/// File name without directory and extension (`base/rooms/generator.json` is `generator`).
pub(crate) fn file_stem(file: &str) -> String {
    Path::new(file)
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned())
}

/// Names of the entries of directory `dir` (relative to `root`), sorted.
fn sorted_entries(root: &Path, dir: &str, errors: &mut Vec<DataError>) -> Option<Vec<String>> {
    let unreadable = |error: std::io::Error| {
        let message = error.to_string();
        file_error(dir, DataErrorKind::Unreadable { message })
    };
    let entries = match fs::read_dir(root.join(dir)) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(unreadable(error));
            return None;
        }
    };
    let mut names = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => names.push(entry.file_name().to_string_lossy().into_owned()),
            Err(error) => errors.push(unreadable(error)),
        }
    }
    names.sort();
    Some(names)
}

/// Reads and deserializes one JSON file.
fn read_json<T: DeserializeOwned>(
    root: &Path,
    file: &str,
    errors: &mut Vec<DataError>,
) -> Option<T> {
    let text = match fs::read_to_string(root.join(file)) {
        Ok(text) => text,
        Err(error) => {
            let message = error.to_string();
            errors.push(file_error(file, DataErrorKind::Unreadable { message }));
            return None;
        }
    };
    match serde_json::from_str(&text) {
        Ok(value) => Some(value),
        Err(error) => {
            let message = error.to_string();
            errors.push(file_error(file, DataErrorKind::InvalidJson { message }));
            None
        }
    }
}
