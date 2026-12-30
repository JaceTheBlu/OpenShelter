#!/usr/bin/env bash
# Godot smoke tests (docs/QUALITY.md § 3, step 11): imports the project in headless mode,
# then runs the GUT tests of godot/tests/ against the compiled bridge.
# The bridge must be built first (tools/build.sh debug, done by tools/check.sh).
# Godot executable: $GODOT if set, else `godot` from the PATH. Its version must match
# .godot-version.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

godot="${GODOT:-godot}"
if ! command -v "$godot" > /dev/null 2>&1; then
    printf 'error: Godot not found (`%s`). Install the version of .godot-version and put it\n' "$godot" >&2
    printf 'in the PATH as `godot`, or point the GODOT variable to the executable.\n' >&2
    exit 1
fi

expected="$(tr -d '[:space:]' < .godot-version)"
actual="$("$godot" --headless --version | tail -n 1)"
if [[ "$actual" != "$expected.stable."* ]]; then
    printf 'error: Godot %s found, %s expected (.godot-version).\n' "$actual" "$expected" >&2
    exit 1
fi

case "$(uname -s)" in
    Linux) library="target/debug/libopenshelter_godot.so" ;;
    Darwin) library="target/debug/libopenshelter_godot.dylib" ;;
    *) library="target/debug/openshelter_godot.dll" ;;
esac
if [[ ! -f "$library" ]]; then
    printf 'error: %s is missing: run ./tools/build.sh debug first.\n' "$library" >&2
    exit 1
fi

# The first import builds godot/.godot/ (class cache needed by GUT).
"$godot" --headless --path godot --import

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
status=0
"$godot" --headless --path godot -s res://addons/gut/gut_cmdln.gd \
    -gdir=res://tests -ginclude_subdirs -gprefix=test_ -gexit 2>&1 | tee "$log" || status=$?
if [[ "$status" -ne 0 ]]; then
    exit "$status"
fi
# GUT exits with 0 when it finds no test: make sure tests did run.
if ! grep -Eq '^Passing Tests +[1-9]' "$log"; then
    printf 'error: no passing GUT test was reported.\n' >&2
    exit 1
fi
