#!/usr/bin/env bash
# Proves that tools/test_godot.sh fails on a broken test script (docs/ROADMAP.md T1.40): runs it
# on a temporary directory of tests, first with a valid test only (must pass), then with one
# broken file added at a time (must fail). The bridge must be built first.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

mkdir -p godot/.godot
dir="$(mktemp -d godot/.godot/gut_selftest.XXXXXX)"
out="$(mktemp)"
trap 'rm -rf "$dir" "$out"' EXIT

printf 'extends GutTest\n\n\nfunc test_passes() -> void:\n\tassert_true(true)\n' > "$dir/test_valid.gd"

run() {
    OPENSHELTER_GUT_DIR="res://${dir#godot/}" ./tools/test_godot.sh > "$out" 2>&1
}

if ! run; then
    cat "$out"
    printf 'error: the valid test should pass.\n' >&2
    exit 1
fi

# Expects a failure with `$2` as the content of the broken test file.
expect_failure() {
    printf '%b' "$2" > "$dir/test_broken.gd"
    if run; then
        cat "$out"
        printf 'error: tools/test_godot.sh accepted %s.\n' "$1" >&2
        exit 1
    fi
    printf 'ok: fails on %s\n' "$1"
}

expect_failure "a syntax error" 'extends GutTest\n\n\nfunc test_broken() -> void:\n\t(((\n'
expect_failure "a type error" 'extends GutTest\n\n\nfunc test_broken() -> void:\n\tvar x: int = "a"\n'
expect_failure "a script error while running" \
    'extends GutTest\n\n\nfunc test_broken() -> void:\n\tvar a: Array = []\n\tassert_null(a[1])\n'
