//! Runs `openshelter-cli schema` and `schema --check` on temporary directories.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Creates an empty directory under Cargo's temporary directory for integration tests.
fn fresh_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs `schema --dir <dir>` with `extra` arguments; returns (success, stdout + stderr).
fn run(dir: &Path, extra: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_openshelter-cli"))
        .arg("schema")
        .arg("--dir")
        .arg(dir)
        .args(extra)
        .output()
        .unwrap();
    let text =
        String::from_utf8(output.stdout).unwrap() + &String::from_utf8(output.stderr).unwrap();
    (output.status.success(), text)
}

#[test]
fn schema_writes_one_file_per_type() {
    let dir = fresh_dir("schema_write");
    let (success, text) = run(&dir, &[]);
    assert!(success, "{text}");
    for name in [
        "pack",
        "resources",
        "aptitudes",
        "room",
        "incident",
        "names",
        "localization",
    ] {
        let path = dir.join(format!("{name}.schema.json"));
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("\"$schema\""), "{}", path.display());
    }
}

#[test]
fn check_passes_on_fresh_schemas() {
    let dir = fresh_dir("schema_fresh");
    assert!(run(&dir, &[]).0);
    let (success, text) = run(&dir, &["--check"]);
    assert!(success, "{text}");
}

#[test]
fn check_fails_on_an_outdated_schema() {
    let dir = fresh_dir("schema_outdated");
    assert!(run(&dir, &[]).0);
    fs::write(dir.join("room.schema.json"), "{}\n").unwrap();
    let (success, text) = run(&dir, &["--check"]);
    assert!(!success);
    assert!(text.contains("room.schema.json"), "{text}");
}

#[test]
fn check_fails_on_a_missing_schema() {
    let dir = fresh_dir("schema_missing");
    assert!(run(&dir, &[]).0);
    fs::remove_file(dir.join("names.schema.json")).unwrap();
    let (success, text) = run(&dir, &["--check"]);
    assert!(!success);
    assert!(text.contains("names.schema.json"), "{text}");
}

#[test]
fn check_fails_on_a_stale_extra_schema() {
    let dir = fresh_dir("schema_extra");
    assert!(run(&dir, &[]).0);
    fs::write(dir.join("old.schema.json"), "{}\n").unwrap();
    let (success, text) = run(&dir, &["--check"]);
    assert!(!success);
    assert!(text.contains("old.schema.json"), "{text}");
}
