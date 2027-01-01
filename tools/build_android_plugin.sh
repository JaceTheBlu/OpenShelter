#!/usr/bin/env bash
# Builds the Android notification plugin (godot/android/plugins/notifications/, ADR-013) and
# puts its library where the export plugin expects it (godot/addons/openshelter_notifications/,
# ignored by git). Needs a JDK 17 or later, the Android SDK (ANDROID_HOME) and Gradle 8.13 or
# later: $GRADLE, else `gradle` from the PATH.
# Usage: tools/build_android_plugin.sh

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

gradle="${GRADLE:-gradle}"
if ! command -v "$gradle" > /dev/null 2>&1; then
    printf 'error: Gradle not found (`%s`): install it or set GRADLE.\n' "$gradle" >&2
    exit 1
fi
if [[ -z "${ANDROID_HOME:-}" ]]; then
    printf 'error: ANDROID_HOME must point to the Android SDK.\n' >&2
    exit 1
fi

"$gradle" --project-dir godot/android/plugins/notifications \
    --project-cache-dir "$PWD/build/android-plugin/.gradle" --console=plain assembleRelease

target=godot/addons/openshelter_notifications/bin
mkdir -p "$target"
cp build/android-plugin/outputs/aar/openshelter-notifications-release.aar \
    "$target/openshelter-notifications.aar"
printf '%s/openshelter-notifications.aar built\n' "$target"
