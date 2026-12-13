# Migration packaging

The installed Mac app and verified DMG are **0.9.6/build74**, delivered on
**14 December 2026**. Android remains **0.9.1/code69** and Windows **0.9.2/build70**.
See [Mac delivery](validation/macos-0.9.6.json),
[APK delivery](validation/android-0.9.1.json), [Windows delivery](validation/windows-0.9.2.json)
and [release records](RELEASES.md). GPUI was already absent from Applications.

## Mac delivery and remaining gates

The current [selected tool scope](tool-scope/README.md) contains 67 Utilities,
27 Image tools, 21 Media tools, 15 PDF directory entries (13 runnable) and one
business generator. Four exact duplicate shortcuts reuse existing Utilities;
manual choices remain 341 reject, ten keep and 197 pending. Shared engines and
existing document access are retained. The final signed 0.9.6/build74 app passed
273 retained runtime cases, 477 rejected-route checks and focused native
UI/document checks, including the compact sidebar and bounded short-window menu.
Its installed signature and normal launch verified, with no TCP listener.
`/Applications/Polymath.app` is installed and running; the canonical
`../../installers/Polymath.dmg` was replaced after all 1,353 mounted files matched.
The DMG is 995,883,404 bytes. Old app/DMG copies, test binaries and loose
executables were removed; 7.645 GB was free at delivery. An optimized release,
comprehensive UI acceptance and full security audit remain pending; see
[scope validation](tool-scope/VALIDATION.md).

The existing Android 0.9.1 APK includes the portrait redesign, compact Reader
controls and contextual read-aloud/local Raphael narration. Focused emulator
checks passed; physical-phone voice likeness/speed and broader device acceptance
remain pending. See [Android validation](ANDROID_VALIDATION.md) and the
[0.9.1 emulator receipt](validation/android-emulator-0.9.1.json). Keep private
Raphael assets outside Git and follow the existing
[asset packaging instructions](ANDROID.md). Preserve existing deliverables and
receipts until replacements are verified. The separate security audit remains
incomplete; functional checks do not provide security clearance.

## Shared storage

Run commands from `upstream-migration/polymath`. `packaging/build-path.py` reads
`.cargo/config.toml` without starting Cargo. macOS, Windows and Android scripts
share `../../reader/target`; `CARGO_TARGET_DIR` overrides that location, and
`POLYMATH_ANDROID_TARGET` can override Android alone. Use one build at a time and
one worker. Do not clean this cache between checks.

Android tooling stays in `.toolchains` (or `POLYMATH_ANDROID_TOOLS`); the SDK can
be selected with `ANDROID_HOME`. No desktop Android Transfer helper is packaged
inside the APK. Build outputs are `dist/android/Polymath-arm64-debug.apk` and
`dist/windows/Polymath-Windows-x64.zip`. The APK uses development signing.
Gradle uses one worker, a 768 MiB heap and a 384 MiB metaspace cap on this Mac.
The APK script verifies its signature, ZIP checksums, ARM64 library, 16 KiB
ZIP alignment and every native library's ELF load-segment alignment before
atomically replacing the previous deliverable. Device behavior requires separate
validation.
All platform packages include the patched egui_dock license, embedded egui font
notices and hayro-cmap's own licenses, including the CMap data notice. Packaging
fails if a required embedded-asset notice is missing.

## macOS bundle inputs

`packaging/bundle.sh` checks inputs before creating the bundle. It reuses the
existing Whisper model and Pocket executable; it never downloads speech models.

| Override | Default in this migration checkout |
| --- | --- |
| `POLYMATH_BINARY` | Shared target's `release/polymath` |
| `POLYMATH_RUNTIME_ROOT` | `../../installers` |
| `POLYMATH_SPEECH_ROOT` | `../speech-engine` (migrated source) |
| `POLYMATH_SPEECH_CLI` | Migrated speech source's `build/bin/whisper-cli` |
| `POLYMATH_SPEECH_MODEL` | `../../speech-engine/models/ggml-small-q5_1.bin` |
| `POLYMATH_OCR_MODELS` | `../../reader/assets/models` |
| `POLYMATH_VOICEBOX_BINARY` | Runtime root's `voicebox/voicebox-server-0.7.0-polymath-lean` |
| `POLYMATH_VOICEBOX_LICENSES` | Runtime root's `voicebox/voicebox-0.7.0-polymath-lean-licenses` |
| `POLYMATH_POCKET_BINARY` | Runtime root's `pocket-tts/pocket-tts-3.3.0` |

Build migrated whisper.cpp with `./packaging/speech-build.sh`. It uses static
libraries, CPU/Apple Accelerate, Metal disabled, and `-j 1`. It does not download
or copy a model into the worktree. After the speech build, use
`./packaging/verify.sh release` for the signed candidate and DMG; that command
does not replace Applications. Required font/PDF licenses come from the actual
local framework dependencies, including patched sources.

## Voice runtime boundaries

The bundle default selects **lean Voicebox 0.7.0 built locally** from source
commit `a24f8ad99e024c6668bd74a536d5f5a97ed301a0` and the reviewed local runtime
patch. This is not a published upstream release; the recorded latest published
macOS release was 0.6.1. The accepted lean executable is **491,204,352 bytes**,
SHA-256 `6cc2cbb42e4b173c94db4e8df433e9605f4ee8af2775c305f1a695e6489759d2`.
It saves **128,659,344 bytes (20.8%)** against the validated full 0.7 runtime.

The durable runtime, matching dependency notices, exact build inputs/freeze,
API/import/export checks and synthetic 0.5-to-0.7 profile-migration evidence are
under `../../installers/voicebox/`. Promotion receipt:
`voicebox-0.7.0-polymath-lean-promotion.json`. Bundle overrides remain supported;
a custom runtime needs matching `POLYMATH_VOICEBOX_SHA256` and
`POLYMATH_VOICEBOX_LICENSES` values. Application bundle and mounted DMG verification
passed on 2026-11-29; see [the package receipt](validation/macos-0.8.8.json).
The delivered installer does not replace the installed app automatically.

Qwen/base/trained, Qwen CustomVoice/VoiceDesign, LuxTTS, MLX multilingual
Chatterbox and OmniVoice remain available. Unused Kokoro, TADA and Chatterbox
Turbo are explicitly unavailable, with no silent engine remapping. Existing
local profiles were inventoried before pruning; all actual profile engines
remain. Synthetic upgrade tests preserve Lux/Qwen profile IDs, language,
metadata and reference-sample bytes. New cloning defaults remain LuxTTS for
English and Chatterbox for other supported languages. Raphael Pocket uses its
separate runtime and retains the same reference and pace.

The current lean 0.7.0 runtime and user voice models remain intact. The superseded
0.5.0 rollback runtime and installed 0.8.6 app were removed after replacement verification. The superseded 0.6.1 binary was previously removed after hash verification
(618,027,232 bytes); its receipt remains at
`artifacts/upstream-migration/superseded-voicebox-cleanup.json`.

The migrated host adds designed profile creation/editing, capability-gated
OmniVoice cloning, and chaptered audiobook assembly/export. Profile metadata
operations and capability discovery do not download weights. First generation
still requires the chosen model; model availability does not imply cached
weights. Download status is marked unknown while a trained profile's isolated
cache is active. Actual synthesized voice quality has not been tested with new
weights. Raphael remains on the existing fast Pocket runtime.

### Source runtime recipe

`./packaging/voicebox-build.sh` builds only the server from the pinned source
commit. It reuses the existing uv-managed Python 3.12.12 interpreter, creates an
isolated `../voicebox/backend/venv`, and requires at least 12 GiB free for
a fresh dependency install. An existing Python 3.12 environment is reused only
when `pip freeze --all` exactly matches both the recorded freeze and the current
filtered install profile, including receipt hashes. That verified reuse path
skips pip installation and requires 6 GiB free for packaging and extraction
checks. All other cases retain the 12 GiB preflight. Unexpected extra or missing
installed dependencies stop packaging; the environment is preserved. Do not run
this recipe alongside Cargo or another compiler on this Mac.
Use `POLYMATH_VOICEBOX_PYTHON` to select another existing Python 3.12 interpreter.
The source can be selected with `POLYMATH_VOICEBOX_SOURCE`, but its HEAD must match
`POLYMATH_VOICEBOX_SOURCE_PIN`. The only permitted local changes are the exact,
hash-checked `packaging/voicebox-local-runtime.patch`; staged changes and any
other tracked diff are rejected. The host entrypoint selects
`VOICEBOX_RUNTIME_PROFILE=polymath`, disables MCP/cloud and preserves upstream's
server CLI and parent watchdog. Standalone upstream defaults remain unchanged.

The lean recipe retains Qwen base/trained, CustomVoice, VoiceDesign, Lux, MLX
multilingual Chatterbox and OmniVoice. Pocket Raphael is a separate runtime and
is unaffected. Profiles, generation, history, effects and audiobook exports stay
available. Voicebox's unused transcription, LLM, agent, cloud, capture and web
integration routes are omitted. Polymath dictation continues using whisper.cpp.

The reviewed local metadata inventory contained three cloned profiles (two Qwen,
one Lux); no Kokoro, TADA or Turbo profiles or generation history. Those unexposed
engines are excluded, with explicit unavailable status and generation errors;
requests are never remapped to another engine. Their unused dependencies include
Kokoro/Misaki's UniDic and English spaCy model, PyTorch Chatterbox and its Perth
watermark payload. MLX Chatterbox still needs `pykakasi` and `spacy_pkuseg`;
Lux still needs ONNX Runtime, Piper and Jieba. Torch, MLX and audio processing
libraries remain required. No user profile, voice sample or model is deleted.

The recipe filters the recorded full dependency freeze into an isolated install
profile using `--no-cache-dir --no-deps`; it never changes the original freeze.
Set `POLYMATH_VOICEBOX_LOCK` only to another reviewed complete freeze. It does not
use the unpinned Qwen Git-head developer override or download TTS weights. The
host-owned PyInstaller spec excludes unused modules/data and explicitly enumerates
retained MLX model source modules without importing them during discovery.

Commands, input hashes, retained engines, omitted dependencies, final dependency
freeze, build log and binary hash are recorded separately under
`artifacts/voicebox-build/<commit>/polymath-lean/attempts/<unique-attempt>/`.
Earlier receipts, logs and freezes remain unchanged, including failed attempts.
The executable's actual version
must match source metadata. The result remains at
`../voicebox/backend/dist/voicebox-server`, `built-not-promoted`.

**Lean build status: validated and promoted.** Earlier frozen import checks
found dependencies reached through Chatterbox's `scripts.convert` and Lux's
`zipvoice.bin.infer_zipvoice`; both required paths are now retained. The accepted
build attempt is `20261128T161500.577364Z-d20cd78a`. Prior failed attempts and their
receipts remain historical; their executables were never promoted.

`artifacts/upstream-migration/voicebox-07-lean-lux-verified/result.json` passes
retained engine imports, explicit omitted-engine errors, MCP endpoint absence,
profile APIs, synthetic audio preprocessing and WAV/MP3/M4B chapter exports.
`voicebox-05-to-07-lean-verified/result.json` in the same parent directory passes
synthetic legacy profile migration. Both tested the promoted binary hash, left
model caches empty and reaped owned processes. These tests do not establish
neural inference quality or latency; no TTS weights were downloaded.

After durable promotion and checksum verification, only the completed
`../voicebox/backend/build/polymath-lean` directory was removed: 628,012,539
logical bytes. The measured free-space increase was 630,009,856 bytes while
other work continued. The reusable venv, backend/dist, build receipts/logs,
Cargo caches and all installed/full/rollback runtimes remain. Cleanup receipt:
`artifacts/upstream-migration/voicebox-lean-accepted-workdir-cleanup.json`.

For a future rebuild, collect notices from its **filtered build environment**
and preserve its dependency freeze and receipt before cleanup:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 packaging/voicebox-profile-check.py
./packaging/voicebox-build.sh
python3 tests/voicebox_runtime_native.py --lean \
  --binary ../voicebox/backend/dist/voicebox-server \
  --output artifacts/upstream-migration/voicebox-07-lean-corrected-runtime
python3 packaging/voicebox-licenses.py \
  ../voicebox/backend/venv/lib/python3.12/site-packages \
  artifacts/voicebox-notices-lean-candidate
```

The accepted lean notices were collected at the path above and copied to the
durable `voicebox-0.7.0-polymath-lean-licenses` directory; the
collector deliberately refuses an existing output. Reuse that verified collection
only if the corrected build's dependency freeze remains identical; otherwise
collect into a new directory. Compare it with packaged notices before promotion.

The collector reads distribution metadata without importing ML packages, excludes
compiled Python bytecode,
rejects an existing output, and bounds individual notices to 8 MiB and the
collection to 128 MiB. The preserved full-runtime collection contains 389 notice files from
243 distributions (2.38 MB), including build-only packages. Ten installed wheels
provide no separate notice file; their available license metadata is retained
in `manifest.json`. This inventory is not a claim of complete upstream license
compliance. Vendored Higgs codec source notices are preserved separately; no
model weights are included.

The lean collection contains 365 notice files from 230 distributions (2,293,382
notice bytes), matching its dependency freeze and retaining every required engine
dependency. Eight wheels provide metadata only: espeakng-loader, flatbuffers,
jieba, linacodec, ordered-set, tensorboard-data-server, tokenizers and Zipvoice.
The espeakng-loader, LinaCodec and Zipvoice wheel metadata also lacks a license
declaration; these gaps remain unresolved by this local collection.

`artifacts/voicebox-notices-lean-candidate/source-notices.json` separately records
four source additions (16,246 bytes): pinned Voicebox `LICENSE` and
`RESPONSIBLE_USE.md`, plus the vendored Higgs codec's license and notice. The
codec notice was checked against the pinned source header; its Apache license
is byte-identical to the retained Transformers distribution license. The original
collector `manifest.json` remains unchanged. This is a provenance record, not a
claim of complete upstream license compliance.

## Font coverage limitation

Lightcraft accepts `CRAFT_FONTS_DIR` containing `fonts/manifest.txt` and embedded
faces. The local Noto/CJK test fonts are subsets and do not provide complete
production-language coverage. Do not substitute those subsets, proprietary
system fonts, or an unreviewed font repository merely to suppress the warning.
Full CJK coverage in Images remains unverified pending licensed complete fonts.

## Runtime validation (2026-11-28)

The locally built Voicebox 0.7.0 runtime passed isolated, offline checks for
version/OpenAPI, designed profile create/edit, OmniVoice profile creation,
synthetic sample upload and frozen librosa preprocessing, story assembly/reorder,
and WAV/MP3/M4B exports. MP3 and M4B chapter metadata round-tripped. Startup took
43.683 seconds; this is not Pocket latency or synthesized speech quality.
No model files were created, and the server process was reaped after shutdown.
See `artifacts/upstream-migration/voicebox-07-runtime-patched/result.json` and the durable
copy under `../../installers/voicebox/voicebox-0.7.0-licenses/provenance/`.
The 0.5.0-to-patched-0.7.0 upgrade preserved synthetic clone/designed profile
identities, engine/language metadata, reference text and sample audio bytes.
The earlier 0.6.1-to-0.7.0 check also passed. These checks do not validate trained
weights or new-model speech inference. The complete app is not yet installed or
release-validated. Temporary runtime build environments were removed after the
verified binary, dependency notices and receipts were preserved. These results
cover the full runtime; the lean packaging profile needs its own validation.

The migrated whisper.cpp CLI built successfully with static libraries and only
macOS system/Accelerate dynamic dependencies. It transcribed the bundled public
JFK sample with the existing small-q5_1 model in 4.22 seconds using one CPU
thread. This checks model/runtime compatibility, not live microphone capture or
all-language accuracy. Provenance and logs are in
`artifacts/upstream-migration/speech-runtime.json` and `speech-smoke.log`.
