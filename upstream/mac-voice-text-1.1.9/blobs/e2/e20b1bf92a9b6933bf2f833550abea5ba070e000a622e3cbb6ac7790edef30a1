# Frozen speech target source reconciliation

Voicebox is staged at `052924ef494a5d22ac94c4a8c8b8a317c84ec7c6` (all 317 commits since `a24f8ad99e024c6668bd74a536d5f5a97ed301a0`); speech-engine is staged at `c331e9ca30b539cb5104150cabd654b6d6cd011c` (all 124 commits since `79b11911d9d38c4be2fc7dc8b4efeff3324c090f`). This is final-tree coverage, not a claim that each historical commit is a distinct shipped feature: superseded fixes/reverts and other platforms remain represented by the final source tree. These ranges contain no merge commits. Full ordered commit IDs, Git target blobs, candidate SHA-256 hashes, modes, and per-file dispositions are in each repository's `target-coverage.json`.

All 844 Voicebox target files are present: 837 target-identical and 7 deliberate local adapters. The focused policy test and dedicated embedded metadata route are two additional files. Speech-engine has 2,328 target-identical files; 12 tracked test-model binary artifacts were deliberately excluded and individually recorded in `speech-targets.manifest.json`. Model-management source/scripts, licenses, tests and other-platform implementations remain. Neither source export copies runtime environments, installed models, downloads, caches, build directories, user data, or credentials. Existing live source dirty work is snapshotted under `_review/voicebox/preserved` and remains untouched. Raphael/Pocket runtime and model data are untouched.

## Reconciled embedded runtime behavior

Three Voicebox conflicts are resolved in staged source. `backend/app.py` retains the upstream lifecycle/body-size/security work and restores the Polymath profile guards: no MCP/frontend mount, LLM bootstrap, automatic accelerator self-test/download/update, or excluded STT/LLM shutdown imports. `backend/routes/__init__.py` registers only the existing lean local route set for Polymath; new standalone setup, discovery, dubbing, OpenAI-compatible, cloud, STT and LLM integrations remain in source but are not activated in the embedded runtime. `backend/backends/__init__.py` keeps upstream factory locking/router improvements, allows only the selected bundled TTS engines, and rejects excluded STT/LLM/experimental factories before importing them. Existing lazy/no-MCP modifications in `backend/mcp_server/__init__.py` merge cleanly.

`backend/routes/generations.py` now forces `require_downloaded=true` for the Polymath profile before model validation, so a generation request cannot opt into fetching a missing model. `backend/services/generation.py` stores engine-specific, sanitized failure text for the Polymath profile: Qwen 1.7B memory failures suggest 0.6B; Chatterbox, OmniVoice and other selected engines receive their own names and general installed-model memory guidance. Exceptions containing local sample paths or dictated text are not echoed into the user-facing generation error. The upstream standalone behavior remains intact.

The full target already includes Qwen's missing-reference/no-silent-fallback checks, traceback-frame cleanup and model release on failure. These are retained. It also includes speech-engine's allocation-failure fix: failed KV-cache reallocation does not free the caller-owned whisper state, restores the default cache where possible, and returns an error; failed tensor-buffer allocation releases its context. No additional C++ patch was needed to acquire that upstream fix.

Validation: all 269 staged backend Python files parse; five focused standard-library tests pass without ML imports or a server. Tests exercise sanitized engine-specific errors, excluded router imports, and rejected backend factories. The actual 0.7.1 runtime now passes frozen imports, isolated FastAPI/export smoke, and installed-model LuxTTS/Qwen0.6B generation/cancellation tests. No models were fetched; source metadata/sample migration and host integration remain pending.

## Native host API adaptations

Existing routes remain usable: `/profiles`, profile sample upload, `/generate`, cancellation, `/history/{id}`, WAV export and `/models/status`. The following changes apply to the native host rather than importing Voicebox's web UI:

| Target capability | Native integration location | Required handling |
| --- | --- | --- |
| Per-profile `default_model_size` on create/update/response | `src/voicebox.rs` Profile, create/update payloads and generation_body; `src/settings.rs` voice/create settings | Add optional model-size persistence/selection for supported engines. Keep existing fast Qwen 0.6B default and the separate Raphael/Pocket selection; do not blindly replace it with upstream's historical 1.7B default. Backend priority is explicit request, then valid profile preference, then legacy default. |
| `GenerationRequest.require_downloaded` | `src/voicebox.rs::generation_body` | Set true explicitly; staged backend enforces it independently. Existing request validation now rejects unsupported instruction/language/personality combinations, so send only engine-supported controls. |
| `generation_seconds`, `sample_rate`, `queue_position` on history | `src/voicebox.rs` history polling and `src/settings.rs` voice status | Parse as optional fields; show queue/time when available without treating absence as an error. |
| `/profiles/design/starting-points`, `/profiles/design/describe` | `src/voicebox.rs` design request helpers; `src/settings.rs` create/edit voice controls | Offer local prompt starting points and locally derived voice-description attributes. Route does not require adopting the excluded LLM backend. |
| Sanitized generation failure and engine-specific OOM | `src/voicebox.rs` history failure notices | Existing error field receives safe text from rebuilt staged backend. Do not claim this fix is active in the currently bundled old binary. |
| Slovene `sl` language and expanded engine capability validation | Native language/control menus | Expose only options supported by the installed selected engine. Zonos3, Parakeet STT, dubbing, capture/video transcription, cloud and standalone setup remain excluded from this lean profile. |

The host's speech recognition remains the bundled whisper CLI, and PDF narration remains macOS voices. Existing whisper arguments `-m`, `-f`, `-l`, `-nt`, `-np`, `-otxt`, `-of` are unchanged. The target CLI changes DTW JSON timestamp representation and shell quoting for generated karaoke output; neither changes this host's text-output path. Validate actual multilingual dictation, failure exit/cleanup and existing model compatibility before changing the bundled CLI.

Normal application launch must continue to avoid starting this server. The existing explicit local voice action manages a loopback child process; preserve that scope, parent-pid lifecycle and request security. Host `ensure_server` currently sets Hugging Face offline variables only for an external model directory. Generation's downloaded-model requirement and target cached-model offline loading are therefore the relevant protections for the ordinary managed-model path; do not mistake the environment setting for a blanket global network policy.

## Reconstructable build inputs and current evidence

The staged host recipe supports the legacy exact Git HEAD+reviewed patch route and a gitless target route. The latter verifies every expected source path, mode and SHA-256 against `packaging/voicebox-source-manifest.json`, whose digest is pinned independently in the attestation helper. Missing/extra sources and escaping symlinks fail. The manifest covers 846 source files. Source checks run before and after packaging.

The reviewed 232-pin freeze, review receipt, official package metadata inventory and intentional dependency override audit are durable inputs under `packaging/voicebox-locks/052924ef494a5d22ac94c4a8c8b8a317c84ec7c6/` (about 417 KiB). A source-only relocation regression confirms `--check` passes without an artifacts directory. See `SPEECH_DEPENDENCIES.md` for exact hashes, dependency evidence and the completed preparation receipt. All six attestation tests, nine packaging profile checks and five backend policy tests pass. The prepared environment matches every exact version and both Git commit pins. The candidate runtime has been built and tested; existing installed binaries remain unchanged.

The dedicated embedded `GET /engines` returns only metadata for the six selected engines, without model construction, download or accelerator probing. Native code reads model sizes/languages/instruction and voice-type capabilities alongside OpenAPI; the profile schema's missing Slovene `sl` has been corrected. Standalone discovery/cloud/LLM surfaces remain excluded.

## Completed candidate runtime acceptance

The exact source-pinned **0.7.1** runtime was built successfully on December 16, 2026. Binary size is **492,579,264 bytes** and SHA-256 is `0973eb032fa641232b21935992eec5985a3311c9d5ce686ac31eb8e68c711035`. The build receipt remains `built-not-promoted`; the separate [runtime validation record](SPEECH_RUNTIME_VALIDATION.json) carries actual API/inference results, evidence hashes, model hashes and remaining limits.

- Frozen imports pass for all selected engines; excluded packages are absent and the build model cache is empty.
- Exact-version API smoke passes: metadata capabilities, profile creation/edit, omitted-engine rejection without history/tasks, synthetic audio processing, story reorder and WAV/MP3/M4B export with chapters. Successful receipt: `artifacts/voicebox-071-runtime-v3/result.json`. Two earlier failed harness receipts remain preserved; only obsolete inventory/error-wording expectations changed, with generation restrictions retained.
- LuxTTS generated **3.115 seconds at 48 kHz in 14.737 seconds** including model load. Active generation cancellation reached its cancelled terminal result. Peak owned process-group RSS: **826,540,032 bytes**.
- Qwen 0.6B generated **4.4 seconds at 24 kHz in 46.207 seconds** including model load. Active generation cancellation passed. Peak owned process-group RSS: **531,447,808 bytes**.
- Both tests verified unchanged approved model-file hashes and complete process-group cleanup. RSS excludes separate accounting for unified/GPU memory. No user voice database or recordings were opened and no models were downloaded.
- Notices preserve 232 installed distributions, 409 notice files (2,435,372 bytes), and the target Voicebox source license. The isolated 232-pin venv and candidate binary remain available.

Only the completed successful attempt's regenerable `build-cache` and `build-temp` were removed after parent authorization and process cleanup: 1,502,855,168 allocated bytes, with `.toc`, warning and cross-reference diagnostics preserved alongside hashes. Original build logs/receipt, notices, environment and runtime remain. `_review/voicebox/completed-build-cleanup.json` records exact paths and sizes.

No promotion/install has occurred. The synthetic exact **0.7.0→0.7.1** migration passed: LuxTTS/Qwen clone profiles and legacy designed-profile metadata survived with identical IDs, engine/language fields, sample reference text and stored audio hashes. Both owned runtimes stopped and model caches stayed empty. Receipt: `artifacts/voicebox-070-to-071/result.json`. User databases and recordings were never opened.

## Serial runtime acceptance commands

Run only after the parent releases the build slot. Keep at least 10 GiB free and use one build job. The build, notices, no-model smoke and both installed-model generation commands have been executed successfully. The old-to-new metadata migration and Whisper commands below have also passed. None promotes binaries or changes installed app metadata.

From the reconstructed/staged host directory:

```sh
./packaging/voicebox-build.sh --check
./packaging/voicebox-build.sh
```

The default recipe reuses the recorded exact prepared environment, packages with PyInstaller and performs frozen import checks for all selected engines. Work files live under the attempt's `build-cache/pyinstaller-work`; the explicit spec remains source. The resulting attempt must say `built-not-promoted` with source revision `052924ef494a5d22ac94c4a8c8b8a317c84ec7c6`, version `0.7.1`, binary hash and empty build model cache. It intentionally leaves `runtime_verified=false` and `promotion_allowed=false`.

Preserve notices from the actual prepared environment, then run the existing no-model API/import/audio-export smoke with an exact version assertion:

```sh
python3 packaging/voicebox-licenses.py \
  ../voicebox/backend/venv/lib/python3.12/site-packages \
  artifacts/voicebox-071-licenses
PYTHONDONTWRITEBYTECODE=1 python3 tests/voicebox_runtime_native.py --lean \
  --expected-version 0.7.1 --binary ../voicebox/backend/dist/voicebox-server \
  --output artifacts/voicebox-071-runtime
```

The generation test requires an explicit successful build receipt; replace `ATTEMPT` with the directory printed by the recipe, not the dependency-preparation receipt. It checks that the binary hash matches that exact build, validates dependency notice hashes, uses an isolated database and synthetic macOS speech reference, and permits only already-installed local model files. It samples owned process-group RSS every half second, stops its own group above 6 GiB RSS or below 10 GiB free disk, and verifies the complete group exits. It records generation/WAV/cancellation results and confirms model file hashes are unchanged. It sets Hugging Face/Transformers offline mode and uses a separate writable cache view; it neither reads user voices nor downloads weights.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/voicebox_generation_native.py \
  --binary ../voicebox/backend/dist/voicebox-server \
  --build-receipt artifacts/voicebox-build/052924ef494a5d22ac94c4a8c8b8a317c84ec7c6/polymath-lean/attempts/ATTEMPT/receipt.json \
  --licenses artifacts/voicebox-071-licenses \
  --models "$HOME/Library/Application Support/Polymath/Voicebox/models" \
  --engine luxtts --output artifacts/voicebox-071-luxtts
```

Run the same command serially with `--engine qwen --output artifacts/voicebox-071-qwen-06` to cover the installed Qwen 0.6B model. Never silently fall back to another engine or larger model. Current approved cache snapshots are LuxTTS `527f245a276a0eb42ea103a7a512bcfd771eb9b6`, Lux's Whisper-base dependency `e37978b90ca9030d5170a5c07aadb050351a65bb`, and MLX Qwen 0.6B Base `1eccf1cb2519b5a4e8a95b5f0544f3303568164f`. Other retained engines get import/API coverage only until their approved weights exist; no model downloads are authorized by this procedure. Cancellation coverage records the actual queued/running response; it does not claim all timing races or voice likeness.

For synthetic metadata/sample migration from the currently installed 0.7.0 runtime, reuse the existing isolated harness:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/voicebox_upgrade_native.py \
  --previous-binary /Users/nikhilkaushik/Projects/polymath/installers/voicebox/voicebox-server-0.7.0-polymath-lean \
  --previous-version 0.7.0 --binary ../voicebox/backend/dist/voicebox-server \
  --expected-version 0.7.1 \
  --output artifacts/voicebox-070-to-071
```

This migration test uses only generated tone samples and a temporary database. It never opens the user's voice library or trained packs.

## Bundled Whisper CLI acceptance

The pinned target **1.9.6-dev** CLI has been built and validated. SHA-256 is `4ef0ea502b8156e10460294ec08effd5fdc6bec7af19655c5137fd7283d67c50` (2,566,472 bytes). Its CPU/Accelerate static build took 50 seconds with one job. The recipe embeds upstream CMake through an artifact-owned wrapper, preventing generated JavaScript metadata in source; Git discovery ceilings prevent a Gitless export from falsely reporting its ancestor host checkout's commit. The build reports unknown Git metadata, while the source receipt attests the exact frozen target and rechecks all 2,328 included source files after compilation.

The existing multilingual model is `/Users/nikhilkaushik/Projects/polymath/speech-engine/models/ggml-small-q5_1.bin` (190,085,487 bytes), SHA-256 `ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb`. The tracked `../speech-engine/samples/jfk.wav` fixture is 352,078 bytes. Neither was downloaded or replaced. The fixture transcribed correctly in **5.092 seconds**, maximum resident size **500,613,120 bytes**. A missing input exited **2** without creating a transcript. Both owned process groups stopped, and binary/model/fixture hashes remained unchanged. Build and runtime free disk stayed above 17 GiB.

From the reconstructed/staged host directory, with an unused output directory:

```sh
./packaging/speech-build.sh
PYTHONDONTWRITEBYTECODE=1 python3 tests/speech_runtime_native.py \
  --binary artifacts/speech-build/bin/whisper-cli \
  --model /Users/nikhilkaushik/Projects/polymath/speech-engine/models/ggml-small-q5_1.bin \
  --fixture ../speech-engine/samples/jfk.wav \
  --output artifacts/speech-acceptance
```

`artifacts/speech-acceptance/result.json` preserves actual arguments, exit codes, text, hashes and RSS. `source-build-receipt.json` preserves exact target coverage, version, recipe hash, build evidence and the source/OpenAI MIT license hashes; copies are under `licenses/`. This English fixture checks the existing multilingual model's compatibility; it does not establish microphone capture or every language. CUDA/Vulkan/RVV/SVE source is preserved but not built on this Mac.

Only after all relevant acceptance succeeds may candidate bundle inputs point to the new binary/hash/licenses/receipt. The old runtime's metadata remains accurate until then. This source migration alone does not replace the bundled runtime, Raphael/Pocket, installed models or app.
