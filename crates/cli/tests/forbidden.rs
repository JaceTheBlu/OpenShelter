//! Runs `openshelter-cli forbidden` on temporary directories.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Made-up terms, so that this file holds no real forbidden term.
const TERMS: &str = "word zorblax\nexact QUIX\n";

/// Creates an empty directory under Cargo's temporary directory for integration tests.
fn fresh_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if dir.exists() {
        fs::remove_dir_all(&dir).unwrap();
    }
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(root: &Path, relative: &str, content: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

/// Runs the subcommand on `root` with its default terms file; returns (success, stdout).
fn run(root: &Path) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_openshelter-cli"))
        .args(["forbidden", "--root"])
        .arg(root)
        .output()
        .unwrap();
    (
        output.status.success(),
        String::from_utf8(output.stdout).unwrap(),
    )
}

#[test]
fn clean_tree_passes() {
    let root = fresh_dir("forbidden_clean");
    write(&root, "tools/forbidden_terms.txt", TERMS.as_bytes());
    write(
        &root,
        "packs/base/rooms/generator.json",
        b"{ \"id\": \"generator\" }\n",
    );
    let (success, stdout) = run(&root);
    assert!(success, "{stdout}");
}

#[test]
fn terms_in_contents_and_names_fail_with_file_and_line() {
    let root = fresh_dir("forbidden_found");
    write(&root, "tools/forbidden_terms.txt", TERMS.as_bytes());
    write(
        &root,
        "packs/base/rooms/a.json",
        b"{\n  \"id\": \"zorblax_room\"\n}\n",
    );
    write(
        &root,
        "crates/x/src/lib.rs",
        b"// fine\nconst QUIX: u8 = 1;\n",
    );
    write(&root, "assets/zorblax.png", &[0x89, 0x50, 0xff, 0xfe]);
    write(
        &root,
        "localization/en.json",
        b"{ \"room.a.name\": \"Zorblaxes\" }\n",
    );
    let (success, stdout) = run(&root);
    assert!(!success);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines,
        [
            "assets/zorblax.png: forbidden term `zorblax` in the file name",
            "crates/x/src/lib.rs:2: forbidden term `QUIX`",
            "localization/en.json:1: forbidden term `zorblax`",
            "packs/base/rooms/a.json:2: forbidden term `zorblax`",
        ]
    );
}

#[test]
fn documentation_and_generated_paths_are_excluded() {
    let root = fresh_dir("forbidden_excluded");
    write(&root, "tools/forbidden_terms.txt", TERMS.as_bytes());
    for excluded in [
        "CLAUDE.md",
        "README.md",
        "docs/PARITY.md",
        "target/debug/out.txt",
        ".git/config",
        "godot/.godot/editor/cache.cfg",
        "godot/android/build/build.gradle",
        "build/android/logcat.txt",
        "godot/addons/gut/fonts/OFL.txt",
    ] {
        write(&root, excluded, b"zorblax\n");
    }
    let (success, stdout) = run(&root);
    assert!(success, "{stdout}");
}

#[test]
fn rest_of_the_godot_addons_is_scanned() {
    let root = fresh_dir("forbidden_addons");
    write(&root, "tools/forbidden_terms.txt", TERMS.as_bytes());
    write(&root, "godot/addons/gut/fonts/OFL.txt", b"zorblax\n");
    write(&root, "godot/addons/gut/gut.gd", b"zorblax\n");
    let (success, stdout) = run(&root);
    assert!(!success);
    assert_eq!(
        stdout.lines().next(),
        Some("godot/addons/gut/gut.gd:1: forbidden term `zorblax`")
    );
}

#[test]
fn missing_terms_file_is_an_error() {
    let root = fresh_dir("forbidden_no_terms");
    let (success, _) = run(&root);
    assert!(!success);
}
