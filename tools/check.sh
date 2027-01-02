#!/usr/bin/env bash
# Full local check, to run before every commit (CLAUDE.md § 5, docs/QUALITY.md § 3).
# Same steps and order as the CI. The first failing step stops the script.
# A step whose prerequisite does not exist yet (its ROADMAP task is not done) is
# skipped with a message; a missing tool for an existing step is an error (Godot included:
# set GODOT to its executable if it is not in the PATH as `godot`).

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

step() {
    printf '\n==> %s\n' "$1"
}

skip() {
    printf '\n--> skipped: %s\n' "$1"
}

require() {
    if ! command -v "$1" > /dev/null 2>&1; then
        printf 'error: `%s` is not installed. %s\n' "$1" "$2" >&2
        exit 1
    fi
}

step "cargo fmt --all --check"
cargo fmt --all --check

step "cargo clippy --workspace --all-targets -- -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

step "cargo deny check"
require cargo-deny "Install it with: cargo install cargo-deny --locked"
cargo deny check

step "openshelter-cli forbidden"
cargo run --quiet -p openshelter-cli -- forbidden

if [[ -d schemas ]]; then
    step "openshelter-cli schema --check"
    cargo run --quiet -p openshelter-cli -- schema --check
else
    skip "schema check (no schemas/ directory yet, task T0.07)"
fi

if [[ -d packs ]]; then
    step "openshelter-cli validate packs"
    cargo run --quiet -p openshelter-cli -- validate packs
else
    skip "pack validation (no packs/ directory yet, tasks T0.08 and T0.10)"
fi

step "tools/make_notices.py --check"
require python3 "Python 3 is needed by the scripts of tools/."
python3 tools/make_notices.py --check

step "tools/room_art.py --check (beds of the dormitory drawings)"
python3 tools/room_art.py --check

step "cargo test --workspace"
cargo test --workspace

step "cargo doc --workspace --no-deps (no warning)"
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --quiet

if [[ -x tools/build.sh ]]; then
    step "tools/build.sh debug"
    ./tools/build.sh debug
else
    skip "bridge build (no tools/build.sh yet, task T0.11)"
fi

if [[ -f godot/project.godot ]]; then
    step "gdformat --check godot && gdlint godot"
    require gdformat "Install the version of requirements-dev.txt: pip install -r requirements-dev.txt"
    require gdlint "Install the version of requirements-dev.txt: pip install -r requirements-dev.txt"
    gdformat --check godot
    gdlint godot
else
    skip "GDScript lint (no Godot project yet, task T0.11)"
fi

if [[ -x tools/test_godot.sh ]]; then
    step "tools/test_godot.sh (Godot: \$GODOT, else godot from the PATH)"
    ./tools/test_godot.sh
    step "tools/test_godot_selftest.sh (the tests fail on a broken test script)"
    ./tools/test_godot_selftest.sh
else
    skip "Godot smoke tests (no tools/test_godot.sh yet, task T0.11)"
fi

printf '\nAll checks passed.\n'
