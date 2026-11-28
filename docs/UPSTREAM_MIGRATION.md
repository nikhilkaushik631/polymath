# Full upstream migration

## Current delivery and source publication — 2026-11-29

Android 0.8.8/code66 and the Mac 0.8.8/build66 DMG are built and verified.
See [current validation](VALIDATION.md) and [Android validation](ANDROID_VALIDATION.md).
Source, exact sibling pins and integration overlays are pushed to `main`; the
earlier egui/GPUI source is preserved on `egui-gpui-baseline`.
The dated implementation notes below are historical; pending-build statements
in those notes have been superseded by the current receipts. Physical-phone
acceptance, Windows packaging and full GPUI parity remain unfinished.

Status: in progress, started 2026-11-28. The installed egui 0.8.6 and GPUI apps remain the working baseline. Fetching upstream source does **not** mean its features are available in those installed apps.

## Source revisions

| Component | Upstream revision | Incoming commits |
| --- | --- | ---: |
| Reader / pdfcraft | `c34c6c5a0` | 7,267 |
| Writer / wordcraft | `72ca96a2` | 3,543 |
| Sheets / gridcraft | `97f2754c` | 3,926 |
| Slides / deckcraft | `62b8306b` | 2,270 |
| Images / lightcraft | `5973d956d` | 4,224 |
| Motion / spark | `2697021` | 2 |
| Voicebox | `a24f8ad` | 79 |
| Speech / whisper.cpp | `79b1191` | 633 |

All eight fetches succeeded. Latest upstream sources live in detached Git worktrees under `../../upstream-migration/`. Original working trees, including uncommitted and untracked work, remain intact. `local-changes/` contains binary-capable patches, merge reports and conflict comparisons. `manifest.json` records full upstream hashes. These are local working artifacts, not published commits.

## Integration sequence

1. Reconcile the shared craft-libs framework and egui 0.37 dependency graph. Keep one Cargo operation at a time and reuse the shared cache.
2. Port the combined host and each editor's embedding hooks, then restore shared tabs, themes, 125% scale, file routing, undo preservation and save guards.
3. Keep normal launches server-free and document processing local. Upstream update checks, branding and cloud integrations must not reappear.
4. Integrate the new engine features and expose them through the embedded editor interfaces. Verify representative new features and existing EPUB, Android-file, voice, Reader and slideshow behavior.
5. Build a signed macOS candidate and validate it before replacing the installed app. Reconcile Windows and Android dependency/build changes; document any platform validation limitations.
6. Run the requested security audit against the final migrated source/build. Locate the requested Cloudflare skill; otherwise clearly identify the available security-audit workflow used. Report evidence and unresolved validation separately.

## Feature families identified upstream

- Reader: expanded PDF forms/XFA, text layout and editing, attachment handling, printing and keyboard accessibility.
- Writer: ruby/phonetic guides, enclosed characters, editable charts, drawing canvas, document grids, content controls, tracked moves and expanded import/export.
- Sheets: expanded spreadsheet calculations, chart/format preservation, filters and hyperlinks, XLSX/ODS interoperability and printing.
- Slides: richer slideshow/presenter navigation, diagrams, shape geometry, chart and text rendering, editing and import/export.
- Images: slideshow composition/export, print layouts and color management, additional RAW cameras/formats, mask controls and rendering optimizations.
- Voicebox: the pinned 0.7.0 source runtime built locally and passed isolated profile creation/editing, synthetic reference-audio processing, story ordering, and WAV/MP3/chaptered-M4B export checks without speech-model downloads. Host voice-design, optional OmniVoice and audiobook controls are implemented; combined-app validation and packaging remain pending. Raphael Pocket defaults are preserved. Speech: updated whisper.cpp built and transcribed the public JFK fixture with the existing model. Motion's two changes affect CI only.

These are upstream discoveries, not claims of completed Polymath integration. Feature-level acceptance results will be recorded after the combined build works.

## Baseline regression fixed during migration

The existing Slides fullscreen show now observes native fullscreen exit and accepts Escape in the presenter window. The focused `tests::slideshow_ends_when_native_fullscreen_exits_but_waits_for_entry` regression passes. A native keyboard check also returned from the show to the editor with the same deck still open (`artifacts/slideshow-escape/result.json`). The installed bundle has not yet been replaced. The migrated candidate subsequently passed both native Slides audience and single-display presenter-fallback cases (`artifacts/upstream-migration/slideshow-display-hook-verified/results.json`). The user's latest presenter/Escape screenshot is from installed 0.8.6, not that tested candidate. The process-local macOS automatic-window-tabbing guard is now compiled: the debug build passed in 37.11 seconds (`artifacts/upstream-migration/slideshow-window-policy-build.log`), and both Slides cases passed again with real HID Escape, no hidden/minimized window and no deck loss (`artifacts/upstream-migration/slideshow-window-policy-native/results.json`; binary SHA-256 `e104bf26d62bf683b22f5c1be5aa375e04e29e042282730458b01b790d46a5cb`). Physical two-display presentation remains unverified; installed 0.8.6 is unchanged.

## Integration checks

The migrated 0.8.7 desktop candidate builds against egui 0.37. The latest full host run executed **120 tests: 119 passed and one failed**. The short Images tools regression exposed a negative filmstrip child height; after its focused fix, that exact test passed with 119 filtered out. All 120 cases have passing results across these runs, but the full suite has **not** been rerun after the fix. Evidence: `artifacts/android-design/host-tests-final.log`, `images-short-backtrace.log` and `images-short-fixed.log`.

All five host `mobile::tests`, the live display-count presenter test and Windows voice-availability gating passed in that run. Separately, **all five shared mobile-ui tests pass**, including short-layout reservation, Back and keyboard activation (`artifacts/android-design/mobile-ui-tests.log`). Lint passed, and the debug candidate rebuilt in **38.22 seconds** using the existing cache (`artifacts/android-design/lint.log`, `preview-build.log`). The native desktop phone matrix passed **119 checks** across light/dark themes and 412×850/360×520 layouts, including session preservation (`artifacts/android-design/native-final/report.json`). This is desktop `--mobile-preview` evidence; Android device acceptance is pending. Two earlier Android content-inset regressions also pass against the actual shared egui types.

Repeated fullscreen Escape failures were traced to lost native key-up events leaving Escape held and misclassifying the next fresh press as a repeat. The source fix recovers that state on a fresh native press. All **16 `held_keys::tests` pass** against actual egui-winit source and current dependencies, compiled separately rather than mocked. Results and source hashes: `artifacts/upstream-migration/native-key-tests/result.json` and `result.log`. Native Reader presentation fullscreen now passes all three wide, standard and portrait cases, each using one native Escape to restore the window and reading layout/zoom after completed rendering. Screenshots were inspected; evidence is `artifacts/upstream-migration/presentation-fullscreen-final/results.json` and adjacent images. Separately, the Slides display-count hook passed both native audience and single-display presenter-fallback cases; real HID Escape restored the editor without minimizing or losing the deck (`artifacts/upstream-migration/slideshow-display-hook-verified/results.json`). Physical multi-monitor presentation remains unverified.

The Reader/PDF Tools nested-scroll panic is fixed. The final full-height detail regression passed 1/1 and debug build completed in 42.10 seconds (`artifacts/android-design/reader-detail-fullheight-regression.log`, `reader-detail-fullheight-build.log`). Targeted native acceptance passed **49 checks**: full-height Export, Back, Edit/Done, light/dark at widths 360/412, filename menus and source preservation, with no refused-input retries (`artifacts/android-design/reader-tools-fullheight-verified/report.json`; SHA-256 `c16def856344f6a63a527810c207968bfa49487564af35068c46d1de382695f7`). The prior intermediate native failure was safely refused input targeting Finder, not a new renderer panic. After capture, only copy changed: milestone codes became “Planned” and tooltips no longer expose command IDs; that change will compile in APK/release packaging.

Five native engine checks passed: Reader page layout, Writer phonetic-guide DOCX save/reopen, Sheets dynamic-array XLSX save/reopen, legacy PowerPoint-to-PPTX save/reopen, and Images slideshow PNG composition/reopen (`target/native-qa/upstream-1795814015661841000/results.json`). The earlier 0.8.7 candidate also passed 16 native Settings checks, including first-Escape shortcut cancellation and second native-Escape dismissal, theme contrast and narrow layout (`artifacts/settings-native/report.json`; screenshots and details in `docs/VALIDATION.md`). Those five engine and Settings runs predate the final input changes; the Reader fullscreen result above is newer. Final overall acceptance and platform packaging remain pending; no migrated bundle has been installed, and no Windows package or Android APK build is claimed. Writer uses the upstream multi-document session instead of swapping separate host sessions.

The Android keyboard-composition adapter has been carried onto the pinned upstream winit fork. Its four isolated regressions pass (composition, deletion/correction, UTF-16 indices and focus reset). Phone editor toolbars, scroll/edit controls, bounded dialogs and compact File views have been adapted at the rewritten shell boundaries. The Android native target passed `cargo check`, and the Java host passed compilation. These are compile checks, not device validation; later integration edits and final packaging still require validation.

## Windows deliverable

The migrated 0.8.7 Windows cross-build and ZIP are pending; no Windows launch is
claimed. Local read-only preflight found the Rust Windows GNU target, MinGW
compiler/runtime DLLs, CMake and required notices. The script uses bundled aws-lc
assembly objects when NASM is absent. This verifies prerequisites only, not
compilation or Windows runtime behavior. Run the single-job cross-build after
other Cargo work finishes and sufficient disk space is available; then verify
PE imports, package integrity and the application on Windows.

## Android deliverable

The user explicitly requested a new Android app during migration. Build the egui Android APK from the migrated engines, retaining the mobile layout, touch/IME input and system file picker. Run one Cargo operation at a time. The post-build security audit covers the Android entry points and manifest as well as desktop control and document handling. The desktop Android Transfer/USB worker is excluded from Android compilation, and mobile navigation redirects restored transfer tabs to Home. Native Android import/export uses the system document picker. The final APK pipeline is running (`artifacts/android-design/apk-final-build.log`); no successful candidate package or device result is claimed yet.

## Voice runtime validation

The locally built Voicebox 0.7.0 server is an unreleased source build, not the published 0.6.1 binary. Its provenance and dependency freeze live under `artifacts/voicebox-build/a24f8ad99e024c6668bd74a536d5f5a97ed301a0/`; offline runtime results are in `artifacts/upstream-migration/voicebox-07-runtime-patched/result.json`. The generated M4B retained both synthetic chapters. These checks validate local API/audio processing, not speech quality or inference with newly downloaded models. Synthetic profile upgrades from 0.5.0 to the patched 0.7.0 runtime passed, preserving IDs, engine/language metadata, reference text and sample audio bytes. The earlier 0.6.1 upgrade also passed. The selected runtime omits its independent MCP endpoint when launched by Polymath; its patched API/export checks passed with `/mcp/` returning 404. Actual trained weights and speech inference remain untested.

The superseded 0.6.1 Voicebox binary (618,027,232 bytes) was removed after hash verification; its receipt remains. Installed 0.8.6, the 0.5.0 rollback runtime and validated 0.7.0 runtime were retained. Evidence: `artifacts/upstream-migration/superseded-voicebox-cleanup.json`.
