#!/bin/sh
# Build one ARM64 debug APK. Tooling and Gradle caches stay inside this checkout.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
cd "$ROOT"
python3 "$ROOT/packaging/source-provenance.py" guard
SDK_ROOT=${ANDROID_HOME:-"$ROOT/.toolchains/android-sdk"}
NDK_ROOT="$SDK_ROOT/ndk/28.2.13676358"
LLVM="$NDK_ROOT/toolchains/llvm/prebuilt/darwin-x86_64/bin"
TOOLS_ROOT=${POLYMATH_ANDROID_TOOLS:-"$ROOT/.toolchains"}
GRADLE="$TOOLS_ROOT/gradle-8.13/bin/gradle"
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
export ANDROID_HOME="$SDK_ROOT" ANDROID_NDK_HOME="$NDK_ROOT"
export GRADLE_USER_HOME="$TOOLS_ROOT/gradle-cache"
CARGO_TARGET_DIR="${POLYMATH_ANDROID_TARGET:-$(python3 "$ROOT/packaging/build-path.py")}"
export CARGO_TARGET_DIR CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
export CC_aarch64_linux_android="$LLVM/aarch64-linux-android26-clang"
export CXX_aarch64_linux_android="$LLVM/aarch64-linux-android26-clang++"
export AR_aarch64_linux_android="$LLVM/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CMAKE_TOOLCHAIN_FILE_aarch64_linux_android="$ROOT/packaging/android-speech-toolchain.cmake"
export CXXSTDLIB_aarch64_linux_android=c++_shared
for tool in "$GRADLE" "$CC_aarch64_linux_android" "$LLVM/llvm-readelf" "$JAVA_HOME/bin/java"; do
    if [ ! -x "$tool" ]; then echo "Missing build tool: $tool" >&2; exit 1; fi
done
python3 packaging/android-voice-assets.py
cargo build --locked --manifest-path android/native/Cargo.toml --target aarch64-linux-android --release
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp "$CARGO_TARGET_DIR/aarch64-linux-android/release/libpolymath_android.so" android/app/src/main/jniLibs/arm64-v8a/
cp "$LLVM/../sysroot/usr/lib/aarch64-linux-android/libc++_shared.so" android/app/src/main/jniLibs/arm64-v8a/
"$LLVM/llvm-strip" --strip-unneeded android/app/src/main/jniLibs/arm64-v8a/libc++_shared.so
mkdir -p android/app/src/main/res/drawable-nodpi
cp assets/icons/polymath-1024.png android/app/src/main/res/drawable-nodpi/polymath.png
python3 packaging/platform-notices.py --target android android/app/src/main/assets/licenses
mkdir -p android/app/src/main/assets/licenses/android-ndk
cp "$NDK_ROOT/NOTICE" "$NDK_ROOT/NOTICE.toolchain" android/app/src/main/assets/licenses/android-ndk/
# Incremental APK updates can retain the old native-library payload as unused
# ZIP space. Recreate the final archive while retaining compilation caches.
APK="$ROOT/android/app/build/outputs/apk/debug/app-debug.apk"
rm -f -- "$APK"
"$GRADLE" -p android --no-daemon --max-workers=1 :app:assembleDebug
BUILD_TOOLS="$SDK_ROOT/build-tools/35.0.0"
"$BUILD_TOOLS/apksigner" verify --verbose "$APK"
"$BUILD_TOOLS/zipalign" -c -P 16 4 "$APK"
python3 - "$APK" "$LLVM/llvm-readelf" <<'PYCODE'
import pathlib
import hashlib
import json
import shutil
import subprocess
import sys
import tempfile
import zipfile
with zipfile.ZipFile(sys.argv[1]) as archive:
    if archive.testzip() is not None:
        raise SystemExit('APK checksum validation failed')
    names = archive.namelist()
    # Headers, signing data and 16 KiB alignment need little space. A large gap
    # indicates stale incremental ZIP payloads that must not ship to phones.
    archive_overhead = pathlib.Path(sys.argv[1]).stat().st_size - sum(
        entry.compress_size for entry in archive.infolist()
    )
    if archive_overhead > 8 * 1024 * 1024:
        raise SystemExit(f'APK contains excessive unused archive space: {archive_overhead} bytes')
    library = 'lib/arm64-v8a/libpolymath_android.so'
    if archive.getinfo(library).file_size == 0:
        raise SystemExit('APK native library is empty')
    if any(name.startswith('lib/') and not name.startswith('lib/arm64-v8a/') for name in names):
        raise SystemExit('Unexpected APK architecture')
    if any('polymathandroid' in name.lower() or 'libmtp' in name.lower() for name in names):
        raise SystemExit('Desktop Android Transfer helper must not be packaged in the APK')
    voice = json.loads(archive.read('assets/raphael/manifest.json'))
    expected_voice = json.loads(pathlib.Path('android/app/src/main/assets/raphael/manifest.json').read_text())
    if voice != expected_voice:
        raise SystemExit('APK Raphael manifest differs from the verified source pack')
    for asset in voice['files']:
        name = 'assets/raphael/' + asset['name']
        if archive.getinfo(name).file_size != asset['size']:
            raise SystemExit(f'APK Raphael size mismatch: {name}')
        with archive.open(name) as source:
            if hashlib.file_digest(source, 'sha256').hexdigest() != asset['sha256']:
                raise SystemExit(f'APK Raphael checksum mismatch: {name}')
    print('Raphael model, tokenizer and private voice checksums verified inside APK')
    # ZIP entry alignment alone cannot establish ELF compatibility. Inspect every
    # shipped native library, including dependencies supplied by Android packages.
    libraries = [name for name in names if name.startswith('lib/') and name.endswith('.so')]
    with tempfile.TemporaryDirectory(prefix='polymath-apk-elf-') as directory:
        extracted = pathlib.Path(directory) / 'library.so'
        for name in libraries:
            with archive.open(name) as source, extracted.open('wb') as target:
                shutil.copyfileobj(source, target)
            result = subprocess.run(
                [sys.argv[2], '-lW', str(extracted)],
                check=True, capture_output=True, text=True, timeout=30,
            )
            loads = [line.split() for line in result.stdout.splitlines()
                     if line.strip().startswith('LOAD ')]
            if not loads:
                raise SystemExit(f'No ELF load segments in {name}')
            for fields in loads:
                offset, address = int(fields[1], 16), int(fields[2], 16)
                alignment = int(fields[-1], 16)
                if alignment < 16384 or offset % 16384 != address % 16384:
                    raise SystemExit(f'ELF 16 KB alignment failed: {name}: {" ".join(fields)}')
            extracted.unlink()
            print(f'ELF 16 KB alignment verified: {name}')
PYCODE
mkdir -p dist/android
APK_STAGE=$(mktemp "$ROOT/dist/android/.polymath-apk.XXXXXX")
trap 'rm -f -- "$APK_STAGE"' EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cp "$APK" "$APK_STAGE"
mv "$APK_STAGE" dist/android/Polymath-arm64-debug.apk
shasum -a 256 dist/android/Polymath-arm64-debug.apk
