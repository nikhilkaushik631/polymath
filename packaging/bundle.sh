#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
app=${POLYMATH_BUNDLE_PATH:-"$root/dist/Polymath.app"}
binary="$root/../reader/target/release/polymath"
[ -f "$binary" ] || { echo 'Build Polymath with cargo build --locked --release first.' >&2; exit 1; }
# An ad-hoc signature identifies each build by its hash. macOS then treats an
# update as a different app for microphone, Input Monitoring and Accessibility.
# Prefer a persistent local signing identity when one has been installed.
signing_identity=${POLYMATH_CODESIGN_IDENTITY:-Polymath Local Code Signing}
if [ "$signing_identity" = 'Polymath Local Code Signing' ] &&
    ! /usr/bin/security find-certificate -c "$signing_identity" -p 2>/dev/null | /usr/bin/grep -q 'BEGIN CERTIFICATE'; then
    signing_identity=-
fi
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/licenses"
cp "$binary" "$app/Contents/MacOS/Polymath"
"$root/packaging/android-helper.sh" "$app/Contents"
/usr/bin/swiftc -O "$root/packaging/PolymathRecorder.swift" -o "$app/Contents/MacOS/PolymathRecorder"
/usr/bin/swiftc -O -parse-as-library "$root/packaging/PolymathAI.swift" -o "$app/Contents/MacOS/PolymathAI"
/usr/bin/swiftc -O "$root/packaging/PolymathGlobalDictation.swift" "$root/packaging/PolymathClipboard.swift" "$root/packaging/PolymathReadAloud.swift" -o "$app/Contents/MacOS/PolymathGlobalDictation"
/usr/bin/swiftc -O "$root/packaging/default-documents.swift" -o "$app/Contents/MacOS/PolymathDefaults"
# These helpers use the app's designated requirement so that macOS recognizes
# the same privacy grant when Polymath launches them as child processes.
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathGlobalDictation"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathRecorder"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.ai "$app/Contents/MacOS/PolymathAI"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.defaults "$app/Contents/MacOS/PolymathDefaults"
speech="$root/../speech-engine"
model="$speech/models/ggml-small-q5_1.bin"
cli="$speech/build/bin/whisper-cli"
[ -f "$model" ] && [ -f "$cli" ] || { echo 'Build speech-engine and download its small-q5_1 model before bundling.' >&2; exit 1; }
mkdir -p "$app/Contents/Resources/models" "$app/Contents/Resources/licenses/whisper"
cp "$cli" "$app/Contents/MacOS/PolymathWhisper"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app/Contents/MacOS/PolymathWhisper"
cp "$model" "$app/Contents/Resources/models/ggml-small-q5_1.bin"
cp "$speech/LICENSE" "$app/Contents/Resources/licenses/whisper/LICENSE"
cp "$root/assets/licenses/Whisper-MIT.txt" "$app/Contents/Resources/licenses/whisper/OPENAI-LICENSE"
# The published Voicebox server is a local on-demand TTS engine. Its model
# weights live in the user's Polymath support folder and download on first use.
voicebox_binary="$root/../installers/voicebox/voicebox-server-0.5.0"
[ -f "$voicebox_binary" ] || { echo 'Download the pinned Voicebox 0.5.0 macOS release and extract its voicebox-server first.' >&2; exit 1; }
voicebox_sha=$(/usr/bin/shasum -a 256 "$voicebox_binary" | /usr/bin/awk '{print $1}')
[ "$voicebox_sha" = 'c8e7fd28b0177ad2c0bd9feb8de5f5415f73fbf3588afedd0f03a0621263967a' ] || { echo 'Voicebox server checksum does not match the pinned release.' >&2; exit 1; }
cp "$voicebox_binary" "$app/Contents/MacOS/PolymathVoiceboxRuntime"
/usr/bin/swiftc -O "$root/packaging/PolymathVoicebox.swift" -o "$app/Contents/MacOS/PolymathVoicebox"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.voice-supervisor "$app/Contents/MacOS/PolymathVoicebox"
mkdir -p "$app/Contents/Resources/licenses/voicebox"
cp "$root/../voicebox/LICENSE" "$root/../voicebox/RESPONSIBLE_USE.md" "$app/Contents/Resources/licenses/voicebox/"
pocket="$root/../installers/pocket-tts/pocket-tts-3.3.0"
[ "$(/usr/bin/shasum -a 256 "$pocket" | /usr/bin/awk '{print $1}')" = '447d95181e133b3fda268d248126041722cf1bdf767093f44f2a0d047ab192be' ] || { echo 'Pocket runtime checksum mismatch.' >&2; exit 1; }
cp "$pocket" "$app/Contents/MacOS/PolymathPocketRuntime"
/usr/bin/swiftc -O "$root/packaging/PolymathPocketSpeech.swift" -o "$app/Contents/MacOS/PolymathPocketSpeech"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.pocket-runtime "$app/Contents/MacOS/PolymathPocketRuntime"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.pocket-speech "$app/Contents/MacOS/PolymathPocketSpeech"
mkdir -p "$app/Contents/Resources/licenses/pocket-tts"
cp "$root/../installers/pocket-tts/LICENSE" "$app/Contents/Resources/licenses/pocket-tts/LICENSE"
if [ -d "$root/../reader/assets/models" ]; then
    /usr/bin/ditto "$root/../reader/assets/models" "$app/Contents/Resources/models"
fi
cp "$root/assets/icons/polymath.icns" "$app/Contents/Resources/Polymath.icns"
cp "$root/assets/icons/polymath-menubar.png" "$app/Contents/Resources/PolymathMenuBar.png"
mkdir -p "$app/Contents/Resources/licenses/polymath/fonts"
cp "$root/../reader/assets/fonts/OFL-Inter.txt" "$app/Contents/Resources/licenses/polymath/fonts/"
mkdir -p "$app/Contents/Resources/licenses/egui-shadcn"
cp "$root/vendor/egui-shadcn/LICENSE-MIT" "$app/Contents/Resources/licenses/egui-shadcn/LICENSE-MIT"
mkdir -p "$app/Contents/Resources/licenses/craft-quit"
cp "$root/assets/licenses/craft-quit/LICENSE-MIT" "$root/assets/licenses/craft-quit/LICENSE-APACHE" "$app/Contents/Resources/licenses/craft-quit/"
python3 "$root/packaging/plist.py" "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
for source in reader writer sheets slides lightcraft; do
    target="$app/Contents/Resources/licenses/$source"
    mkdir -p "$target"
    for name in LICENSE LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md ATTRIBUTION.toml; do
        [ ! -f "$root/../$source/$name" ] || cp "$root/../$source/$name" "$target/"
    done
    for name in assets/licenses licenses docs/licenses; do
        [ ! -d "$root/../$source/$name" ] || /usr/bin/ditto "$root/../$source/$name" "$target/$name"
    done
done
python3 "$root/packaging/copy_licenses.py" "$app/Contents/Resources/licenses"
cp "$root/NOTICE" "$root/LICENSE-MIT" "$root/LICENSE-APACHE" "$root/ATTRIBUTION.md" "$app/Contents/Resources/licenses/"
/usr/bin/codesign --force --sign "$signing_identity" --identifier local.polymath.app "$app"
/usr/bin/codesign --verify --deep --strict "$app"
printf '%s\n' "$app"
