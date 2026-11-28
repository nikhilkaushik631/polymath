#!/bin/bash
# Development commands for the isolated GPUI application.
set -euo pipefail

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
workspace_dir="$(cd -- "$script_dir/../.." && pwd)"
export CARGO_BUILD_JOBS=1
export CARGO_TARGET_DIR="$workspace_dir/reader/target"
cd -- "$script_dir"

build_preview() {
    cargo build --locked --offline
}

bundle_preview() {
    build_preview
    local dist_dir="$script_dir/../dist"
    local bundle="$dist_dir/Polymath-GPUI.app"
    local executable="$bundle/Contents/MacOS/Polymath-GPUI"
    if [[ -f "$executable" ]] && /usr/sbin/lsof "$executable" >/dev/null 2>&1; then
        echo "Close the GPUI preview before rebuilding its bundle." >&2
        return 1
    fi
    mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources/licenses"
    cp "$CARGO_TARGET_DIR/debug/polymath-gpui" "$executable"
    cp "$script_dir/../assets/icons/polymath.icns" "$bundle/Contents/Resources/Polymath.icns"
    cp "$script_dir/resources/licenses/EGUI-MIT.txt" "$bundle/Contents/Resources/licenses/"
    cp "$script_dir/resources/licenses/GPUI-APACHE.txt" "$bundle/Contents/Resources/licenses/"
    cp "$workspace_dir/reader/assets/fonts/OFL-Inter.txt" "$bundle/Contents/Resources/licenses/"
    cp "$script_dir/../LICENSE-APACHE" "$script_dir/../LICENSE-MIT" "$bundle/Contents/Resources/licenses/"
    cp "$script_dir/README.md" "$bundle/Contents/Resources/README.md"
    cp "$script_dir/Cargo.lock" "$bundle/Contents/Resources/Cargo.lock"
    cat > "$bundle/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Polymath GPUI</string>
  <key>CFBundleDisplayName</key><string>Polymath GPUI</string>
  <key>CFBundleExecutable</key><string>Polymath-GPUI</string>
  <key>CFBundleIdentifier</key><string>app.polymath.gpui-preview</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>CFBundleIconFile</key><string>Polymath.icns</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>Polymath uses the microphone for local dictation.</string>
  <key>CFBundleDocumentTypes</key><array><dict>
    <key>CFBundleTypeName</key><string>Local document</string>
    <key>CFBundleTypeRole</key><string>Viewer</string>
    <key>LSHandlerRank</key><string>None</string>
    <key>LSItemContentTypes</key><array><string>public.data</string></array>
  </dict></array>
</dict>
</plist>
PLIST
    "$script_dir/bundle-resources.sh"
    /usr/bin/plutil -lint "$bundle/Contents/Info.plist"
    /usr/bin/codesign --force --sign - "$bundle"
    /usr/bin/codesign --verify --deep --strict "$bundle"
    echo "$bundle"
}

command="${1:-run}"
if [[ $# -gt 0 ]]; then shift; fi
case "$command" in
    fetch) cargo fetch --locked ;;
    build) build_preview ;;
    check)
        cargo fmt --all -- --check
        cargo check --locked --offline
        ;;
    test) cargo test --locked --offline "$@" ;;
    run)
        build_preview
        exec "$CARGO_TARGET_DIR/debug/polymath-gpui" "$@"
        ;;
    bundle) bundle_preview ;;
    *)
        echo "Usage: $0 {fetch|build|check|test|run [--dark|--light|--settings] [file ...]|bundle}" >&2
        exit 2
        ;;
esac
