#!/bin/bash
# Package the existing local engines and helpers for the separate GPUI candidate.
set -euo pipefail
script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
project_dir="$(cd -- "$script_dir/.." && pwd)"
workspace_dir="$(cd -- "$project_dir/.." && pwd)"
bundle="$project_dir/dist/Polymath-GPUI.app"
macos="$bundle/Contents/MacOS"
resources="$bundle/Contents/Resources"
mkdir -p "$macos" "$resources/models" "$resources/licenses"
for helper in PolymathRecorder PolymathVoicebox PolymathPocketSpeech; do
    /usr/bin/swiftc -O "$project_dir/packaging/$helper.swift" -o "$macos/$helper"
done
/usr/bin/swiftc -O -parse-as-library "$project_dir/packaging/PolymathAI.swift" -o "$macos/PolymathAI"
/usr/bin/swiftc -O "$project_dir/packaging/PolymathGlobalDictation.swift" "$project_dir/packaging/PolymathClipboard.swift" "$project_dir/packaging/PolymathReadAloud.swift" -o "$macos/PolymathGlobalDictation"
/usr/bin/swiftc -O "$project_dir/packaging/default-documents.swift" -o "$macos/PolymathDefaults"
python3 - "$workspace_dir" "$macos" <<'PY'
import hashlib,shutil,sys
from pathlib import Path
workspace,destination=map(Path,sys.argv[1:])
for source,name,expected in [
    ('installers/pocket-tts/pocket-tts-3.3.0','PolymathPocketRuntime','447d95181e133b3fda268d248126041722cf1bdf767093f44f2a0d047ab192be'),
    ('installers/voicebox/voicebox-server-0.5.0','PolymathVoiceboxRuntime','c8e7fd28b0177ad2c0bd9feb8de5f5415f73fbf3588afedd0f03a0621263967a')]:
    path=workspace/source
    if hashlib.file_digest(path.open('rb'),'sha256').hexdigest()!=expected:
        raise SystemExit(f'Runtime checksum mismatch: {path.name}')
    shutil.copy2(path,destination/name)
shutil.copy2(workspace/'speech-engine/build/bin/whisper-cli',destination/'PolymathWhisper')
PY
cp "$workspace_dir/speech-engine/models/ggml-small-q5_1.bin" "$resources/models/"
/usr/bin/ditto "$workspace_dir/reader/assets/models" "$resources/models"
cp "$project_dir/assets/icons/polymath-menubar.png" "$resources/PolymathMenuBar.png"
for source in reader writer sheets slides lightcraft speech-engine voicebox; do
    destination="$resources/licenses/$source"
    mkdir -p "$destination"
    for name in LICENSE LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md ATTRIBUTION.toml RESPONSIBLE_USE.md; do
        if [[ -f "$workspace_dir/$source/$name" ]]; then cp "$workspace_dir/$source/$name" "$destination/"; fi
    done
    for name in assets/licenses licenses docs/licenses; do
        if [[ -d "$workspace_dir/$source/$name" ]]; then /usr/bin/ditto "$workspace_dir/$source/$name" "$destination/$name"; fi
    done
done
mkdir -p "$resources/licenses/pocket-tts"
cp "$workspace_dir/installers/pocket-tts/LICENSE" "$resources/licenses/pocket-tts/"
cp "$project_dir/assets/licenses/Whisper-MIT.txt" "$resources/licenses/speech-engine/"
cp "$project_dir/NOTICE" "$project_dir/ATTRIBUTION.md" "$resources/licenses/"
for helper in "$macos"/*; do
    if [[ -f "$helper" ]]; then /usr/bin/codesign --force --sign - "$helper"; fi
done
