//! Runs `openshelter-cli validate` on the fixture packs of the core.

use std::path::{Path, PathBuf};
use std::process::Command;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../core/tests/fixtures/packs")
        .join(name)
}

/// Runs `validate <dir>`; returns (success, stdout, stderr).
fn run(dir: &Path) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_openshelter-cli"))
        .arg("validate")
        .arg(dir)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn valid_packs_pass_and_warnings_are_shown() {
    let (success, stdout, stderr) = run(&fixture("valid_single"));
    assert!(success, "{stdout}{stderr}");
    assert!(stdout.contains("1 pack(s) valid: test"), "{stdout}");
    assert!(
        stdout.contains("warning: test/incidents/fire.json"),
        "{stdout}"
    );
}

#[test]
fn invalid_packs_fail_and_every_error_is_listed() {
    let (success, stdout, stderr) = run(&fixture("invalid_several_errors"));
    assert!(!success);
    assert!(
        stdout.contains("test/rooms/generator.json: aptitude: unknown aptitude `test:luck`"),
        "{stdout}"
    );
    assert!(
        stdout.contains("test/incidents/fire.json: resolve_aptitude"),
        "{stdout}"
    );
    assert!(stderr.contains("2 error(s)"), "{stderr}");
}

#[test]
fn missing_directory_fails() {
    let (success, stdout, _) = run(&fixture("does_not_exist"));
    assert!(!success, "{stdout}");
}
