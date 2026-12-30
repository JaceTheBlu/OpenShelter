//! Runs `openshelter-cli simulate` on the test pack of the core.

use std::path::Path;
use std::process::Command;

fn run(extra: &[&str]) -> (bool, String) {
    let packs =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../core/tests/fixtures/packs/test_minimal");
    let output = Command::new(env!("CARGO_BIN_EXE_openshelter-cli"))
        .arg("simulate")
        .arg("--packs")
        .arg(packs)
        .args(extra)
        .output()
        .unwrap();
    let text =
        String::from_utf8(output.stdout).unwrap() + &String::from_utf8(output.stderr).unwrap();
    (output.status.success(), text)
}

#[test]
fn one_hour_is_simulated_and_summarized() {
    let (success, text) = run(&["--hours", "1", "--seed", "42"]);
    assert!(success, "{text}");
    assert!(text.contains("Packs: test"), "{text}");
    assert!(text.contains("Seed: 42"), "{text}");
    assert!(text.contains("Game time: 3600 s"), "{text}");
    // Starting stocks of the fixture: 50 food, 1 000 cells; 6 residents eat 3 per hour.
    assert!(text.contains("test:food: 32.000"), "{text}");
    assert!(text.contains("test:cells: 1000.000"), "{text}");
    assert!(text.contains("State hash: "), "{text}");
}

#[test]
fn same_seed_prints_the_same_summary() {
    let (_, a) = run(&["--hours", "2", "--seed", "7"]);
    let (_, b) = run(&["--hours", "2", "--seed", "7"]);
    assert_eq!(a, b);
}
