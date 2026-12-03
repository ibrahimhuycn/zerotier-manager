#!/usr/bin/env bash
# Build with the system-wide Android toolchain (see README.md).
set -euo pipefail
cd "$(dirname "$0")"

export JAVA_HOME="${JAVA_HOME:-/opt/jdk-21}"
export ANDROID_HOME="${ANDROID_HOME:-/opt/android-sdk}"
export ANDROID_SDK_ROOT="$ANDROID_HOME"

if [ "$#" -eq 0 ]; then
  set -- assembleDebug
fi
exec ./gradlew "$@"
