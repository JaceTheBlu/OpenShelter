#!/usr/bin/env bash
# Compiles the GDExtension bridge `openshelter-godot` for Godot (docs/ARCHITECTURE.md § 8).
# Usage: tools/build.sh [debug|release]   (default: debug)
# The library goes to target/<profile>/, where godot/openshelter.gdextension looks for it.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

profile="${1:-debug}"
case "$profile" in
    debug) cargo build -p openshelter-godot ;;
    release) cargo build -p openshelter-godot --release ;;
    *)
        printf 'usage: %s [debug|release]\n' "$0" >&2
        exit 2
        ;;
esac
