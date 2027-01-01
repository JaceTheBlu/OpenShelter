#!/usr/bin/env bash
# Instructions of a 24 h offline catch-up of the reference shelter, counted by callgrind
# (docs/PERFORMANCE.md § 9): far more stable than the time. Needs `valgrind`.
# Usage: tools/bench_instructions.sh [SAVE] (SAVE defaults to the reference shelter).
# The profile is kept in target/callgrind.offline.out for `callgrind_annotate`.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v valgrind > /dev/null 2>&1; then
    echo 'error: `valgrind` is not installed.' >&2
    exit 1
fi

cargo build --quiet --release -p openshelter-core --example offline_instructions
out="target/callgrind.offline.out"
valgrind --tool=callgrind --collect-atstart=no --toggle-collect='*measured_catch_up*' \
    --callgrind-out-file="$out" \
    target/release/examples/offline_instructions "$@" > /dev/null 2>&1
awk '$1 == "summary:" || $1 == "totals:" { total = $2 } END { print total " instructions" }' "$out"
