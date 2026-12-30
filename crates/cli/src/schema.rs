//! `schema` subcommand: writes the JSON Schemas of the pack files, or checks they are current.
//!
//! The schemas are generated from the `Raw*` structures of the core (docs/ARCHITECTURE.md § 4.2).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use openshelter_core::data::raw::{SchemaFile, schemas};

/// Extension of the schema files.
const SCHEMA_EXTENSION: &str = ".schema.json";

/// Writes every schema into `dir`, creating it if needed.
pub(crate) fn write(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    for SchemaFile { name, content } in schemas()? {
        let path = dir.join(name);
        fs::write(&path, content).with_context(|| format!("cannot write {}", path.display()))?;
    }
    Ok(())
}

/// Compares `dir` with the generated schemas; returns one line per difference.
///
/// A schema that is missing, different, or present in `dir` without being generated
/// is a difference.
pub(crate) fn check(dir: &Path) -> Result<Vec<String>> {
    let generated = schemas()?;
    let mut problems = Vec::new();
    for SchemaFile { name, content } in &generated {
        let path = dir.join(name);
        match fs::read_to_string(&path) {
            Ok(current) if current == *content => {}
            Ok(_) => problems.push(format!("{}: outdated", path.display())),
            Err(_) => problems.push(format!("{}: missing", path.display())),
        }
    }
    let expected: BTreeSet<&str> = generated.iter().map(|s| s.name).collect();
    for name in existing_schema_names(dir)? {
        if !expected.contains(name.as_str()) {
            problems.push(format!("{}: not generated", dir.join(&name).display()));
        }
    }
    Ok(problems)
}

/// Names of the `*.schema.json` files of `dir`, sorted; none if `dir` does not exist.
fn existing_schema_names(dir: &Path) -> Result<BTreeSet<String>> {
    if !dir.exists() {
        return Ok(BTreeSet::new());
    }
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if name.ends_with(SCHEMA_EXTENSION) {
            names.insert(name);
        }
    }
    Ok(names)
}
