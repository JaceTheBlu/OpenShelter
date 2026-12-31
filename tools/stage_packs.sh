#!/usr/bin/env bash
# Copies packs/ into the Godot project (godot/packs/, ignored by git) before an export
# (docs/DECISIONS.md ADR-012, docs/ARCHITECTURE.md § 8). The exported game copies them to
# user://packs at start (godot/platform/pack_installer.gd), where the core reads them.
# Writes godot/packs/packs_hash.txt: SHA-256 of the paths and contents of every file, the
# version compared at start. Every file but the JSON ones gets a `.import` file with the
# importer `keep`: the export takes it unchanged (an image must stay a PNG for the game to read
# it from user://packs), through the include filter of godot/export_presets.cfg.
# Usage: tools/stage_packs.sh

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

target=godot/packs
rm -rf "$target"
mkdir -p "$target"
cp -R packs/. "$target/"
find "$target" -type f ! -name '*.json' -print0 | while IFS= read -r -d '' file; do
    printf '[remap]\n\nimporter="keep"\n' > "$file.import"
done
(cd packs && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) \
    | sha256sum | cut -d ' ' -f 1 > "$target/packs_hash.txt"
printf '%s: packs %s\n' "$target" "$(cat "$target/packs_hash.txt")"
