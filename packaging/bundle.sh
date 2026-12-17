#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app=${POLYMATH_BUNDLE_PATH:-"$root/dist/Polymath.app"}
target=$(python3 "$root/packaging/build-path.py")
binary=${POLYMATH_BINARY:-"$target/release/polymath"}
python3 "$root/packaging/source-provenance.py" verify --binary "$binary"
if [ -n "${POLYMATH_SOURCE_SNAPSHOT:-}" ]; then
    : "${POLYMATH_RUNTIME_ROOT:?Snapshot release requires an explicit reviewed runtime root}"
    : "${POLYMATH_SPEECH_CLI:?Snapshot release requires the explicitly built target Whisper CLI}"
    : "${POLYMATH_SPEECH_MODEL:?Snapshot release requires an explicit approved speech model}"
    : "${POLYMATH_VOICEBOX_BINARY:?Snapshot release requires the newly validated Voicebox runtime}"
    : "${POLYMATH_VOICEBOX_LICENSES:?Snapshot release requires matching Voicebox dependency notices}"
    : "${POLYMATH_VOICEBOX_SHA256:?Snapshot release requires the reviewed Voicebox runtime checksum}"
fi
runtimes=${POLYMATH_RUNTIME_ROOT:-"$root/../../installers"}
speech=${POLYMATH_SPEECH_ROOT:-"$root/../speech-engine"}
model=${POLYMATH_SPEECH_MODEL:-"$root/../../speech-engine/models/ggml-small-q5_1.bin"}
cli=${POLYMATH_SPEECH_CLI:-"$speech/build/bin/whisper-cli"}
voicebox_binary=${POLYMATH_VOICEBOX_BINARY:-"$runtimes/voicebox/voicebox-server-0.7.0-polymath-lean"}
voicebox_expected_sha=${POLYMATH_VOICEBOX_SHA256:-6cc2cbb42e4b173c94db4e8df433e9605f4ee8af2775c305f1a695e6489759d2}
voicebox_licenses=${POLYMATH_VOICEBOX_LICENSES:-"$runtimes/voicebox/voicebox-0.7.0-polymath-lean-licenses"}
pocket=${POLYMATH_POCKET_BINARY:-"$runtimes/pocket-tts/pocket-tts-3.3.0"}
latex=${POLYMATH_TECTONIC_RUNTIME:-"$runtimes/tectonic"}
# Validate inputs before creating a partially populated bundle. Never download models here.
for input in "$binary" "$model" "$cli" "$voicebox_binary" "$pocket"; do
    [ -f "$input" ] || { echo "Missing bundle input: $input. See docs/MIGRATION_PACKAGING.md." >&2; exit 1; }
done
[ -f "$voicebox_licenses/manifest.json" ] || { echo "Missing Voicebox dependency notices: $voicebox_licenses" >&2; exit 1; }
check_sha() {
    actual=$(/usr/bin/shasum -a 256 "$1" | /usr/bin/awk '{print $1}')
    [ "$actual" = "$2" ] || { echo "Bundle input checksum mismatch: $1" >&2; exit 1; }
}
check_sha "$model" ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb
check_sha "$voicebox_binary" "$voicebox_expected_sha"
check_sha "$pocket" 447d95181e133b3fda268d248126041722cf1bdf767093f44f2a0d047ab192be
python3 "$root/packaging/latex-runtime.py" verify --runtime "$latex"
# An ad-hoc signature identifies each build by its hash. macOS then treats an
# update as a different app for microphone, Input Monitoring and Accessibility.
# Prefer a persistent local signing identity when one has been installed.
signing_identity=${POLYMATH_CODESIGN_IDENTITY:-Polymath Local Code Signing}
if [ "$signing_identity" = 'Polymath Local Code Signing' ] &&
    ! /usr/bin/security find-certificate -c "$signing_identity" -p 2>/dev/null | /usr/bin/grep -q 'BEGIN CERTIFICATE'; then
    signing_identity=-
fi
# This macOS-only bundle uses APFS copy-on-write clones for ordinary files.
# Clones retain independent file identities: signing the candidate cannot modify
# the source. cp falls back to a full copy when cloning is unavailable.
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/licenses"
python3 "$root/packaging/source-provenance.py" include --binary "$binary" --app "$app"
/bin/cp -c "$binary" "$app/Contents/MacOS/Polymath"
"$root/packaging/android-helper.sh" "$app/Contents"
/usr/bin/swiftc -O "$root/packaging/PolymathRecorder.swift" -o "$app/Contents/MacOS/PolymathRecorder"
/usr/bin/swiftc -O "$root/packaging/PolymathCamera.swift" -o "$app/Contents/MacOS/PolymathCamera"
/usr/bin/swiftc -O "$root/packaging/PolymathIconText.swift" -o "$app/Contents/MacOS/PolymathIconText"
/usr/bin/swiftc -O -parse-as-library "$root/packaging/PolymathAI.swift" -o "$app/Contents/MacOS/PolymathAI"
# Declare agent status before AppKit starts, rather than only switching to
# accessory mode afterwards (which can leave extra Recent Apps Dock entries).
/usr/bin/swiftc -O "$root/packaging/PolymathGlobalDictation.swift" "$root/packaging/PolymathClipboard.swift" "$root/packaging/PolymathReadAloud.swift" \
    -Xlinker -sectcreate -Xlinker __TEXT -Xlinker __info_plist -Xlinker "$root/packaging/shortcuts-info.plist" \
    -o "$app/Contents/MacOS/PolymathGlobalDictation"
/usr/bin/swiftc -O "$root/packaging/default-documents.swift" -o "$app/Contents/MacOS/PolymathDefaults"
# These helpers use the app's designated requirement so that macOS recognizes
# the same privacy grant when Polymath launches them as child processes.
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathGlobalDictation"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathRecorder"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathCamera"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.icon-text "$app/Contents/MacOS/PolymathIconText"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.ai "$app/Contents/MacOS/PolymathAI"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.defaults "$app/Contents/MacOS/PolymathDefaults"
mkdir -p "$app/Contents/Resources/models" "$app/Contents/Resources/licenses/whisper"
/bin/cp -c "$cli" "$app/Contents/MacOS/PolymathWhisper"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathWhisper"
/bin/cp -c "$model" "$app/Contents/Resources/models/ggml-small-q5_1.bin"
/bin/cp -c "$speech/LICENSE" "$app/Contents/Resources/licenses/whisper/LICENSE"
/bin/cp -c "$root/assets/licenses/Whisper-MIT.txt" "$app/Contents/Resources/licenses/whisper/OPENAI-LICENSE"
# The source-pinned Voicebox server is a local on-demand TTS engine. Its model
# weights live in the user's Polymath support folder and download on first use.
/bin/cp -c "$voicebox_binary" "$app/Contents/MacOS/PolymathVoiceboxRuntime"
/usr/bin/swiftc -O "$root/packaging/PolymathVoicebox.swift" -o "$app/Contents/MacOS/PolymathVoicebox"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.voice-supervisor "$app/Contents/MacOS/PolymathVoicebox"
mkdir -p "$app/Contents/Resources/licenses/voicebox"
/bin/cp -c "$root/../voicebox/LICENSE" "$root/../voicebox/RESPONSIBLE_USE.md" "$app/Contents/Resources/licenses/voicebox/"
/usr/bin/ditto "$voicebox_licenses" "$app/Contents/Resources/licenses/voicebox/dependencies"
/bin/cp -c "$pocket" "$app/Contents/MacOS/PolymathPocketRuntime"
/usr/bin/swiftc -O "$root/packaging/PolymathPocketSpeech.swift" -o "$app/Contents/MacOS/PolymathPocketSpeech"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.pocket-runtime "$app/Contents/MacOS/PolymathPocketRuntime"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.pocket-speech "$app/Contents/MacOS/PolymathPocketSpeech"
mkdir -p "$app/Contents/Resources/licenses/pocket-tts"
/bin/cp -c "$runtimes/pocket-tts/LICENSE" "$app/Contents/Resources/licenses/pocket-tts/LICENSE"
# A compact, explicit offline TeX bundle. No document-triggered downloads or
# dependency on a system TeX Live installation; preparation is a separate step.
mkdir -p "$app/Contents/Resources/tectonic" "$app/Contents/Resources/licenses/tectonic"
/bin/cp -c "$latex/tectonic" "$app/Contents/MacOS/PolymathTectonic"
/bin/cp -c "$latex/resources.zip" "$latex/manifest.json" "$app/Contents/Resources/tectonic/"
/usr/bin/ditto "$latex/licenses" "$app/Contents/Resources/licenses/tectonic"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.latex-runtime "$app/Contents/MacOS/PolymathTectonic"
ocr_models=${POLYMATH_OCR_MODELS:-"$root/../../reader/assets/models"}
if [ -d "$ocr_models" ]; then
    /usr/bin/ditto "$ocr_models" "$app/Contents/Resources/models"
fi
/bin/cp -c "$root/assets/icons/polymath.icns" "$app/Contents/Resources/Polymath.icns"
/bin/cp -c "$root/assets/icons/polymath-menubar.png" "$app/Contents/Resources/PolymathMenuBar.png"
mkdir -p "$app/Contents/Resources/licenses/polymath/fonts"
/bin/cp -c "$root/../reader/assets/fonts/OFL-Inter.txt" "$app/Contents/Resources/licenses/polymath/fonts/"
mkdir -p "$app/Contents/Resources/licenses/egui-shadcn"
/bin/cp -c "$root/vendor/egui-shadcn/LICENSE-MIT" "$app/Contents/Resources/licenses/egui-shadcn/LICENSE-MIT"
mkdir -p "$app/Contents/Resources/licenses/craft-quit"
/bin/cp -c "$root/assets/licenses/craft-quit/LICENSE-MIT" "$root/assets/licenses/craft-quit/LICENSE-APACHE" "$app/Contents/Resources/licenses/craft-quit/"
python3 "$root/packaging/plist.py" "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
for source in reader writer sheets slides lightcraft; do
    target="$app/Contents/Resources/licenses/$source"
    mkdir -p "$target"
    for name in LICENSE LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md ATTRIBUTION.toml; do
        [ ! -f "$root/../$source/$name" ] || /bin/cp -c "$root/../$source/$name" "$target/"
    done
    for name in assets/licenses licenses docs/licenses; do
        [ ! -d "$root/../$source/$name" ] || /usr/bin/ditto "$root/../$source/$name" "$target/$name"
    done
done
python3 "$root/packaging/platform-notices.py" "$app/Contents/Resources/licenses"
python3 "$root/packaging/copy_licenses.py" "$app/Contents/Resources/licenses"
python3 "$root/packaging/icon-notices.py" "$app/Contents/Resources/licenses"
/bin/cp -c "$root/NOTICE" "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/ATTRIBUTION.md" "$app/Contents/Resources/licenses/"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app"
/usr/bin/codesign --verify --deep --strict "$app"
python3 "$root/packaging/source-provenance.py" seal --binary "$binary" --app "$app"
printf '%s\n' "$app"
