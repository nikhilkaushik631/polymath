#!/bin/sh
# macOS bootstrap. Installs only project-local SDK/NDK/Gradle files.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
if [ ! -x "$JAVA_HOME/bin/java" ]; then
    echo 'Install JDK 17 and set JAVA_HOME first (Homebrew: brew install openjdk@17).' >&2
    exit 1
fi
export ANDROID_HOME="$ROOT/.toolchains/android-sdk"
mkdir -p "$ANDROID_HOME/cmdline-tools" "$ROOT/.toolchains/downloads"
if [ ! -x "$ANDROID_HOME/cmdline-tools/12.0/bin/sdkmanager" ]; then
    archive="$ROOT/.toolchains/downloads/commandline-tools.zip"
    curl -fL --retry 3 https://dl.google.com/android/repository/commandlinetools-mac-11076708_latest.zip -o "$archive"
    echo "37fb7dd41005b3b4ca6ea48ac27074b6fc4e3236  $archive" | shasum -a 1 -c -
    unzip -q "$archive" -d "$ROOT/.toolchains/downloads/commandline-tools"
    mv "$ROOT/.toolchains/downloads/commandline-tools/cmdline-tools" "$ANDROID_HOME/cmdline-tools/12.0"
    rm "$archive"
fi
SDKMANAGER="$ANDROID_HOME/cmdline-tools/12.0/bin/sdkmanager"
"$SDKMANAGER" --sdk_root="$ANDROID_HOME" --licenses
"$SDKMANAGER" --sdk_root="$ANDROID_HOME" 'platform-tools' 'platforms;android-35' 'build-tools;35.0.0' 'ndk;28.2.13676358'
if [ ! -x "$ROOT/.toolchains/gradle-8.13/bin/gradle" ]; then
    archive="$ROOT/.toolchains/downloads/gradle.zip"
    curl -fL --retry 3 https://downloads.gradle.org/distributions/gradle-8.13-bin.zip -o "$archive"
    echo "20f1b1176237254a6fc204d8434196fa11a4cfb387567519c61556e8710aed78  $archive" | shasum -a 256 -c -
    unzip -q "$archive" -d "$ROOT/.toolchains"
    rm "$archive"
fi
rustup target add --toolchain 1.95.0 aarch64-linux-android
echo 'Android build tools are ready. Run ./packaging/android-build.sh.'
