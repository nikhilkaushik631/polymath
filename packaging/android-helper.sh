#!/bin/bash
# Build the local USB worker; install nothing globally. Requires pkg-config/libusb.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
build="$root/artifacts/android-build"
mkdir -p "$build"
version=1.1.23
archive="$build/libmtp-$version.tar.gz"
expected=74a2b6e8cb4a0304e95b995496ea3ac644c29371649b892b856e22f12a0bdeed
if [[ ! -f "$archive" ]]; then
    curl -fL --max-time 120 "https://downloads.sourceforge.net/project/libmtp/libmtp/$version/libmtp-$version.tar.gz" -o "$archive.partial"
    mv "$archive.partial" "$archive"
fi
[[ "$(shasum -a 256 "$archive" | awk '{print $1}')" = "$expected" ]] || { echo 'libmtp checksum mismatch' >&2; exit 1; }
usb_prefix=$(pkg-config --variable=prefix libusb-1.0)
if [[ ! -f "$build/runtime/lib/libmtp.9.dylib" ]]; then
    tar -xzf "$archive" -C "$build"
    (
        cd "$build/libmtp-$version"
        ./configure --prefix="$build/runtime" --disable-static --disable-mtpz --disable-doxygen --with-udev="$build/runtime/udev" > "$build/configure.log" 2>&1
        make -j1 -C src > "$build/make.log" 2>&1
        make -C src install >> "$build/make.log" 2>&1
    )
fi
mkdir -p "$build/AndroidLibraries" "$build/licenses"
cp "$build/runtime/lib/libmtp.9.dylib" "$build/AndroidLibraries/"
cp -f "$usb_prefix/lib/libusb-1.0.0.dylib" "$build/AndroidLibraries/"
chmod u+w "$build/AndroidLibraries/libusb-1.0.0.dylib"
cp "$build/libmtp-$version/COPYING" "$build/licenses/libmtp-LGPL-2.1.txt"
cp "$usb_prefix/COPYING" "$build/licenses/libusb-LGPL-2.1.txt"
usb_version=$(pkg-config --modversion libusb-1.0)
cat > "$build/licenses/SOURCES.txt" <<EOF
libmtp $version (LGPL-2.1-or-later)
https://downloads.sourceforge.net/project/libmtp/libmtp/$version/libmtp-$version.tar.gz
Source SHA-256: $expected
libusb $usb_version (LGPL-2.1-or-later)
https://github.com/libusb/libusb/releases/tag/v$usb_version
Both libraries are dynamically linked and may be replaced by compatible builds.
Build recipe: packaging/android-helper.sh; worker source: packaging/PolymathAndroid.c.
EOF
clang -std=c11 -O2 -Wall -Wextra -Werror "$root/packaging/PolymathAndroid.c" \
    -I"$build/runtime/include" -L"$build/runtime/lib" -lmtp -o "$build/PolymathAndroid"
install_name_tool -change "$build/runtime/lib/libmtp.9.dylib" '@executable_path/AndroidLibraries/libmtp.9.dylib' "$build/PolymathAndroid"
install_name_tool -id '@executable_path/AndroidLibraries/libmtp.9.dylib' "$build/AndroidLibraries/libmtp.9.dylib"
usb_link=$(otool -L "$build/AndroidLibraries/libmtp.9.dylib" | awk '/libusb-1.0.0.dylib/{print $1}')
install_name_tool -change "$usb_link" '@loader_path/libusb-1.0.0.dylib' "$build/AndroidLibraries/libmtp.9.dylib"
install_name_tool -id '@loader_path/libusb-1.0.0.dylib' "$build/AndroidLibraries/libusb-1.0.0.dylib"
for file in "$build/AndroidLibraries/"*.dylib "$build/PolymathAndroid"; do codesign --force --sign - "$file"; done
# Optional argument is an app's Contents directory; only packaging calls this.
if [[ $# -gt 0 ]]; then
    mkdir -p "$1/MacOS/AndroidLibraries" "$1/Resources/licenses/android"
    cp "$build/PolymathAndroid" "$1/MacOS/"
    cp "$build/AndroidLibraries/"*.dylib "$1/MacOS/AndroidLibraries/"
    cp "$build/licenses/"* "$1/Resources/licenses/android/"
fi
printf '%s\n' "$build/PolymathAndroid"
