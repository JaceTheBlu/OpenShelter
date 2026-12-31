#!/usr/bin/env bash
# Benchmarks of the simulation and their budgets (docs/PERFORMANCE.md § 3, docs/QUALITY.md
# § 3 step 12). Runs the `criterion` benchmarks of crates/core (release profile) on the
# reference shelter (crates/core/benches/fixtures/reference_save.json), then fails if the
# median of one of them is above its PC budget: the budget of the reference device ÷ 5.
# Extra arguments go to criterion (for example `./tools/bench.sh offline` runs only the
# benchmarks whose name contains `offline`; the others are then reported as not run;
# without arguments, every benchmark must run).

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

if ! command -v python3 > /dev/null 2>&1; then
    echo 'error: `python3` is not installed (it reads the results of criterion).' >&2
    exit 1
fi

# Results older than this run are not read.
stamp="$(mktemp)"
trap 'rm -f "$stamp"' EXIT

cargo bench -p openshelter-core --benches -- "$@"

# Name of the benchmark, PC budget in microseconds (reference device ÷ 5).
python3 - "$stamp" "target/criterion" "$#" <<'EOF'
import json
import os
import sys

BUDGETS_US = [
    ("tick", 100),            # 0.5 ms
    ("frame", 400),           # 2 ms
    ("offline_24h", 20_000),  # 100 ms
    ("offline_outside", 20_000),  # 100 ms
    ("load_packs", 40_000),   # 200 ms
    ("save_serialize", 4_000),  # 20 ms
    ("save_load", 10_000),    # 50 ms
]

stamp, root, filtered = sys.argv[1], sys.argv[2], sys.argv[3] != "0"
since = os.path.getmtime(stamp)
failed = False
missing = 0
print()
print(f"{'benchmark':<16} {'median':>12} {'PC budget':>12}  result")
for name, budget_us in BUDGETS_US:
    path = os.path.join(root, name, "new", "estimates.json")
    if not os.path.exists(path) or os.path.getmtime(path) < since:
        print(f"{name:<16} {'-':>12} {budget_us:>10} us  not run")
        missing += 1
        continue
    with open(path, encoding="utf-8") as file:
        median_us = json.load(file)["median"]["point_estimate"] / 1000
    over = median_us > budget_us
    failed |= over
    share = 100 * median_us / budget_us
    verdict = "OVER BUDGET" if over else f"ok ({share:.0f} % of the budget)"
    print(f"{name:<16} {median_us:>9.1f} us {budget_us:>10} us  {verdict}")

if failed:
    print("\nerror: a median is above its PC budget (docs/PERFORMANCE.md § 3).", file=sys.stderr)
    sys.exit(1)
if missing == len(BUDGETS_US) or (missing and not filtered):
    print("\nerror: a benchmark did not run.", file=sys.stderr)
    sys.exit(1)
print("\nEvery benchmark that ran is within its budget.")
EOF
