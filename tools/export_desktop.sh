#!/usr/bin/env bash
# Exports the game for a desktop (docs/ARCHITECTURE.md § 8, docs/ROADMAP.md R.09): release
# build of the bridge, packs copied into the project, export of the preset, then a start of the
# exported game to check that it loads its packs (Linux on Linux, Windows on Windows).
# Usage: tools/export_desktop.sh linux|windows
# Output: build/linux/ or build/windows/. Godot: $GODOT, else `godot` from the PATH; its export
# templates for .godot-version must be installed.
# Windows from another system needs the Rust target x86_64-pc-windows-gnu and MinGW-w64: the
# script says what is missing and installs nothing.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() {
    printf 'error: %s\n' "$1" >&2
    exit 1
}

[[ $# -eq 1 && ("$1" == linux || "$1" == windows) ]] || {
    printf 'usage: %s linux|windows\n' "$0" >&2
    exit 2
}
platform="$1"

case "$(uname -s)" in
    Linux) host=linux ;;
    MINGW* | MSYS* | CYGWIN*) host=windows ;;
    *) host=other ;;
esac

godot="${GODOT:-godot}"
command -v "$godot" > /dev/null 2>&1 ||
    fail "Godot not found (\`$godot\`): put it in the PATH or set GODOT."
version="$(tr -d '[:space:]' < .godot-version)"
case "$host" in
    windows) data="${APPDATA:?}/Godot" ;;
    linux) data="${XDG_DATA_HOME:-$HOME/.local/share}/godot" ;;
    *) data="$HOME/Library/Application Support/Godot" ;;
esac
templates="$data/export_templates/$version.stable"

# Everything that is missing is checked before anything is built.
cross=false
case "$platform" in
    linux)
        [[ "$host" == linux ]] || fail "the Linux build is made on Linux."
        preset=Linux
        output=build/linux/openshelter.x86_64
        template="$templates/linux_release.x86_64"
        ;;
    windows)
        preset=Windows
        output=build/windows/openshelter.exe
        template="$templates/windows_release_x86_64.exe"
        if [[ "$host" != windows ]]; then
            cross=true
            target=x86_64-pc-windows-gnu
            rustup target list --installed | grep -qx "$target" ||
                fail "Rust target $target missing: rustup target add $target"
            command -v x86_64-w64-mingw32-gcc > /dev/null 2>&1 ||
                fail "MinGW-w64 missing (x86_64-w64-mingw32-gcc), e.g. package gcc-mingw-w64-x86-64."
        fi
        ;;
esac
[[ -f "$template" ]] || fail "export template missing: $template"

# The import of the project loads the debug bridge; the export takes the release one.
./tools/build.sh debug
if [[ "$cross" == true ]]; then
    cargo build -p openshelter-godot --release --target "$target"
    # Where godot/openshelter.gdextension looks for the Windows library.
    mkdir -p target/release
    cp "target/$target/release/openshelter_godot.dll" target/release/
else
    ./tools/build.sh release
fi

# The copy of the packs is only needed by the export.
user_data=""
cleanup() {
    rm -rf godot/packs
    if [[ -n "$user_data" ]]; then
        rm -rf "$user_data"
    fi
}
trap cleanup EXIT
./tools/stage_packs.sh

rm -rf "$(dirname "$output")"
mkdir -p "$(dirname "$output")"
"$godot" --headless --path godot --import
"$godot" --headless --path godot --export-release "$preset" "$PWD/$output"
[[ -s "$output" ]] || fail "$output was not written."

if [[ "$host" != "$platform" ]]; then
    printf '%s written; not started (this system cannot run it).\n' "$output"
    exit 0
fi
# A new user directory: the packs must be copied from the exported game.
user_data="$(mktemp -d)"
log="$user_data/log.txt"
if [[ "$platform" == windows ]]; then
    run=(env "APPDATA=$(cygpath -w "$user_data")")
else
    run=(env "XDG_DATA_HOME=$user_data")
fi
# A game that cannot load its scripts would not quit by itself: hence the time limit.
status=0
"${run[@]}" timeout 120 "$PWD/$output" --headless -- --smoke-test > "$log" 2>&1 || status=$?
cat "$log"
[[ "$status" -eq 0 ]] || fail "the exported game exited with $status."
if grep -Eq 'SCRIPT ERROR|Parse Error|Failed to load' "$log"; then
    fail "the exported game reported script errors."
fi
result="$(find "$user_data" -name smoke_test.txt | head -n 1)"
[[ -n "$result" ]] || fail "the exported game did not play its check."
[[ -n "$(find "$user_data" -path '*packs/base/pack.json')" ]] ||
    fail "the packs were not copied from the exported game."
printf '%s: starts, loads its packs (%s).\n' "$output" "$(cat "$result")"
