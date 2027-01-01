#!/usr/bin/env bash
# Godot smoke tests (docs/QUALITY.md § 3, step 11): imports the project in headless mode,
# then runs the GUT tests of godot/tests/ against the compiled bridge.
# The bridge must be built first (tools/build.sh debug, done by tools/check.sh).
# Godot executable: $GODOT if set, else `godot` from the PATH. Its version must match
# .godot-version.
#
# Fails on a failing test, on a test script that GUT cannot load (GUT only warns and goes on)
# and on any script error printed during the import or the tests.
# OPENSHELTER_GUT_DIR (a res:// directory, default res://tests) is for
# tools/test_godot_selftest.sh.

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

tests_dir="${OPENSHELTER_GUT_DIR:-res://tests}"

log="$(mktemp)"
trap 'rm -f "$log"' EXIT

# The first import builds godot/.godot/ (class cache needed by GUT).
"$godot" --headless --path godot --import 2>&1 | tee "$log"
status=0
"$godot" --headless --path godot -s res://addons/gut/gut_cmdln.gd \
    -gdir="$tests_dir" -ginclude_subdirs -gprefix=test_ -gexit \
    -gpre_run_script=res://tests/pre_run.gd 2>&1 | tee -a "$log" || status=$?
if [[ "$status" -ne 0 ]]; then
    exit "$status"
fi
# GUT exits with 0 when it cannot load a script: look for what it and Godot print then.
if grep -En 'SCRIPT ERROR|Parse Error|Failed to load script|Ignoring script' "$log" >&2; then
    printf 'error: script errors were reported (lines above).\n' >&2
    exit 1
fi
# GUT exits with 0 when it finds no test: make sure tests did run.
if ! grep -Eq '^Passing Tests +[1-9]' "$log"; then
    printf 'error: no passing GUT test was reported.\n' >&2
    exit 1
fi
# Every test file must have run.
files="$(find "godot/${tests_dir#res://}" -name 'test_*.gd' | wc -l | tr -d '[:space:]')"
scripts="$(sed -n 's/^Scripts  *\([0-9][0-9]*\).*$/\1/p' "$log" | tail -n 1)"
if [[ "$files" != "$scripts" ]]; then
    printf 'error: %s test files but GUT ran %s scripts.\n' "$files" "${scripts:-none}" >&2
    exit 1
fi
