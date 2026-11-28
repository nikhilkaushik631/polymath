#!/bin/sh
# Build one ARM64 debug APK. Tooling and Gradle caches stay inside this checkout.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
SDK_ROOT=${ANDROID_HOME:-"$ROOT/.toolchains/android-sdk"}
NDK_ROOT="$SDK_ROOT/ndk/28.2.13676358"
LLVM="$NDK_ROOT/toolchains/llvm/prebuilt/darwin-x86_64/bin"
GRADLE="$ROOT/.toolchains/gradle-8.13/bin/gradle"
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
export ANDROID_HOME="$SDK_ROOT" ANDROID_NDK_HOME="$NDK_ROOT"
export GRADLE_USER_HOME="$ROOT/.toolchains/gradle-cache"
export CARGO_TARGET_DIR="$ROOT/artifacts/platform-build" CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CC_aarch64_linux_android="$LLVM/aarch64-linux-android26-clang"
export CXX_aarch64_linux_android="$LLVM/aarch64-linux-android26-clang++"
export AR_aarch64_linux_android="$LLVM/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
for tool in "$GRADLE" "$CC_aarch64_linux_android" "$JAVA_HOME/bin/java"; do
    if [ ! -x "$tool" ]; then echo "Missing build tool: $tool" >&2; exit 1; fi
done
cargo build --locked --manifest-path android/native/Cargo.toml --target aarch64-linux-android --release
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp "$CARGO_TARGET_DIR/aarch64-linux-android/release/libpolymath_android.so" android/app/src/main/jniLibs/arm64-v8a/
mkdir -p android/app/src/main/res/drawable-nodpi
cp assets/icons/polymath-1024.png android/app/src/main/res/drawable-nodpi/polymath.png
python3 packaging/platform-notices.py android/app/src/main/assets/licenses
"$GRADLE" -p android --no-daemon --max-workers=1 :app:assembleDebug
mkdir -p dist/android
cp android/app/build/outputs/apk/debug/app-debug.apk dist/android/Polymath-arm64-debug.apk
shasum -a 256 dist/android/Polymath-arm64-debug.apk
