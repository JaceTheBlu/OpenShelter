#!/usr/bin/env bash
# Long games played by the automatic player of `openshelter-cli simulate --player`, for
# docs/BALANCE.md (docs/ROADMAP.md R.10): ten seeds, 1, 3, 7 and 30 days of game time, both
# profiles. Prints the tables of the report.
# Usage: tools/balance.sh [OUTPUT_DIR]   (default: target/balance; SEEDS, JOBS)

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

out="${1:-target/balance}"
seeds="${SEEDS:-10}"
jobs="${JOBS:-$(nproc)}"
mkdir -p "$out"
rm -f "$out"/*.csv

cargo build --release -p openshelter-cli
for profile in continuous sessions; do
    for days in 1 3 7 30; do
        for ((seed = 1; seed <= seeds; seed++)); do
            printf '%s %s %s\n' "$profile" "$days" "$seed"
        done
    done
done | xargs -P "$jobs" -n 3 bash -c \
    'target/release/openshelter-cli simulate --player "$1" --days "$2" --seed "$3" > "$0/$1_$2_$3.csv"' \
    "$out"

python3 tools/balance_report.py "$out"
