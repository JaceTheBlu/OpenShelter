#!/usr/bin/env bash
# Compiles the GDExtension bridge `openshelter-godot` for Godot (docs/ARCHITECTURE.md § 8).
# Usage: tools/build.sh [debug|release]            (default: debug)
#        tools/build.sh android [debug|release]    (default: debug)
# Desktop: the library goes to target/<profile>/, where godot/openshelter.gdextension looks
# for it.
# Android: cross-compiles with cargo-ndk (needs the Android NDK, found through
# ANDROID_NDK_HOME) to target/<rust-triple>/<profile>/. ABIs: $ANDROID_ABIS (Android names,
# separated by spaces), default `arm64-v8a x86_64` (x86_64 for
# emulators such as BlueStacks); `armeabi-v7a` does not compile yet with
# godot 0.5.6 (docs/ARCHITECTURE.md § 8); API level: $ANDROID_API, default 28 (Android 9, minimum SDK of the APK, godot/export_presets.cfg).
# It then builds the notification plugin (tools/build_android_plugin.sh: ANDROID_HOME, Gradle).

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

usage() {
    printf 'usage: %s [debug|release] | android [debug|release]\n' "$0" >&2
    exit 2
}

android=false
if [[ "${1:-}" == android ]]; then
    android=true
    shift
fi
[[ $# -le 1 ]] || usage

profile="${1:-debug}"
case "$profile" in
    debug) flags=() ;;
    release) flags=(--release) ;;
    *) usage ;;
esac

if [[ "$android" == false ]]; then
    cargo build -p openshelter-godot ${flags[@]+"${flags[@]}"}
    exit 0
fi

if ! cargo ndk --version > /dev/null 2>&1; then
    printf 'error: cargo-ndk not found: cargo install cargo-ndk --locked\n' >&2
    exit 1
fi
targets=()
for abi in ${ANDROID_ABIS:-arm64-v8a x86_64}; do
    targets+=(--target "$abi")
done
cargo ndk "${targets[@]}" --platform "${ANDROID_API:-28}" \
    build -p openshelter-godot ${flags[@]+"${flags[@]}"}
# The Java part of the Android package: the notification plugin (ADR-013).
./tools/build_android_plugin.sh
