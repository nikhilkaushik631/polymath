# Windows development progress

## Objective — 2026-12-04
Build and verify a usable Windows executable comparable to the Mac build's shared document/editor/media workflows, keeping the host at `%USERPROFILE%\Downloads\polymath`. User authorized commits and pushes to origin. Android USB file transfer remains macOS-only. On 2026-12-04 the user explicitly requested continued work until the version is usable, so an executable that merely compiles is not the acceptance criterion.

## Milestones
1. Restore exact pinned sibling engines and establish native Windows tooling.
2. Implement and verify reproducible Windows build support and necessary portability fixes.
3. Build the executable, verify the shared Mac acceptance workflows on Windows, fix observed platform issues, package with notices and record hashes.
4. Commit and push verified source changes and report actual remaining limitations.

## Completed
- Cloned main at 39ab2d3; initial working tree clean.
- Read repository instructions and product/design/build/control documentation.
- Audited Windows paths, runtime helpers and build scripts.
- Confirmed Python 3.12.10, Rustup and Visual Studio Build Tools installation.

## Findings and commands
- `python packaging/bootstrap-upstreams.py --repo reader`: failed with `Patch checksum mismatch: reader` before network activity. System Git has `core.autocrlf=true`, changing frozen bundle bytes.
- Existing Windows script is a macOS/MinGW cross-build; no native PowerShell entry point or Windows runtime acceptance exists.
- 13 pinned sibling checkouts are required and absent. Cargo's inherited target-dir resolves outside Downloads; native script must override it.
- MSVC toolchain components and CMake are not currently discoverable; checking installed components.
- FFmpeg lookup misses `.exe`; recorded as a concrete Windows runtime bug.

## Files being changed
- `docs/CODEX_PROGRESS.md` (this file).
- Bootstrap worker owns `.gitattributes`, `packaging/bootstrap-upstreams.py`, `tests/test_bootstrap_upstreams.py`.

## Current blockers / next action
- Source reconstruction and native compiler provisioning are complete and verified.
- Native Release dependency fetching/build is running; resolve actual compiler failures if encountered, then run the isolated document smoke test and verify the extracted package.
- No Polymath executable has completed building or runtime testing yet. Commit and push remain pending verification.

## Milestone 1 update
- Installed missing Visual C++ x64/x86 compiler and VS CMake components through the existing Visual Studio Installer. Windows SDK is available. Installer completed successfully (exit 0); native environment discovery now finds MSVC 14.44.35207.
- Rust 1.95.0 and Cargo 1.95.0 now respond successfully.
- Three bootstrap regression tests passed again on Windows.
- Restored frozen upstream bytes only after checking every file against its exact committed blob or LF/CRLF equivalent; no pins or source hashes changed.
- Reader was reconstructed and its exact patched tree/source reverified successfully.
- Writer reconstruction exposed an additional source line-ending issue in upstream AGENTS.md; investigating instead of repeating the same bootstrap.
- Created isolated `.toolchains/windows-qa` virtualenv and installed native fixture dependencies successfully.
- Implemented shared `.exe`-aware FFmpeg lookup and hid the macOS-only Android USB Home launcher on other platforms.
- Adapted the existing native smoke harness to avoid macOS activation commands on Windows and store endpoint credentials under user-local application data.
- Source remains uncommitted. Native app build and runtime acceptance remain pending.

## Milestone 2 update
- Native compiler verification: `rustc --edition=2024 --test src/external_tools.rs -o artifacts/platform-build/external-tools-test.exe` followed by the test executable: 1 passed, 0 failed. Standalone dead-code warnings are expected because this omits the application callers.
- Final bootstrap regression rerun: 3 passed after adding explicit `core.eol=lf` alongside `core.autocrlf=false`. The fixture reproduces an upstream `* text=auto` rule under an inherited CRLF configuration.
- Writer offline pinned base/tree/changed-file verification passed. Reader, Writer, Sheets, Slides, Lightcraft, craft-libs and its legacy revision are restored; framework restoration is finishing.
- A failed temporary Writer object-reuse attempt caused recursive Git lazy fetching. All owned descendants were terminated, temporary checkout cleanup completed, and free space recovered to over 48 GiB. Successful recovery reused the exact pinned worktree without URL rewriting. The repository and restored engine sources were preserved.
- `rustfmt --edition 2024 --check --config skip_children=true` on changed Rust files, native smoke Python byte-compilation, PowerShell parser and `git diff --check` passed.
- `packaging/windows-build.ps1` now provides native MSVC release/debug/check/package commands, serial compilation, local target cache, missing-NASM fallback, PE/DLL inspection and validated ZIP replacement. Compiler environment import was verified against this machine. Packaging was also exercised with an isolated real MSVC PE fixture; actual Polymath packaging is still pending.
- Started serial source verification → Cargo formatting → native Release build/package command. It waits for the remaining exact framework checkouts before compiling. Build output will be `artifacts/platform-build/windows-release-build.log`.

## Native build preflight results
- All 10 desktop sibling sources passed the standard bootstrap `--verify-only` command, including final Winit restoration using the explicit LF checkout fix.
- `cargo fmt --all -- --check` reached Windows process command-line limits (OS error 206) because it includes every local engine dependency. Formatting the four Polymath workspace packages explicitly passed: `cargo fmt --package polymath --package polymath-mobile-ui --package polymath-android-platform --package polymath-pocket-voice -- --check`.
- First actual PowerShell build invocation stopped on a harmless Cargo stderr warning under Windows PowerShell 5.1's error-stream behavior. Fixing native-output handling while preserving actual Cargo failure codes before rerunning.
- Real FFmpeg 8.1 isolated two-segment check reproduced the extended Windows concat-manifest-path failure; the relative manifest fix produced a valid FFprobe-readable MP4 with the same protocol/safe settings. Application-level Video validation is pending the executable.
- Fixed and verified PowerShell 5.1 native stderr handling: native compiler fixture writes stdout/stderr, exit 0 is accepted, exit 42 is preserved, and caller error preference is restored. The actual `packaging/windows-build.ps1 -Package` command is now fetching locked Cargo dependencies for x86_64-pc-windows-msvc.

## Dependency fetch update
- GitHub repository permissions check confirmed push access to origin/main.
- Cargo fetched the pinned Windows printing sources and HarfBuzz (121,228,864-byte Git pack).
- Vectorcraft repository history is about 1 GiB. Stopped only the owned Cargo fetch before compilation and started a shallow fetch of the exact locked revision `6b3a6b8788ebcb420d69449199cbdf323888d27e` into Cargo's existing source cache. No lockfile or source pin change.
- Added `tests/windows_video_smoke.py`: pending actual executable, with passing Python compilation and real FFmpeg/FFprobe fixture preflight. It checks two-clip export through the app, codec/audio/duration/color order and unchanged originals, and records candidate/output hashes.
- Exact shallow Vectorcraft fetch completed successfully; `git rev-parse refs/commit/6b3a6b8788ebcb420d69449199cbdf323888d27e` matched the lockfile. Native release resumed and reached registry downloads.
- `python packaging/platform-notices.py artifacts/platform-build/windows-licenses --target windows` passed and collected 82 license/attribution files from the required pinned sources.

## Expanded parity milestones — user requested everything
- Added docs/WINDOWS_PARITY.md to track implemented, independently tested and app-accepted work separately.
- Windows UI now gates absent Mac-only helpers, uses Ctrl/Command formatter in shared ui_kit, preserves the standalone Home renderer, and reserves ordinary Windows editing shortcuts.
- Windows installed-voice narration helper and app wiring implemented. Two installed voices enumerated; silent WAV, malformed UTF-8, invalid voice, existing output and oversized input tests passed. Candidate PDF/selection/Stop acceptance pending.
- Windows recorder implemented with explicit microphone mode, 16 kHz mono PCM16, create-new WAV, stop/newline vs discard/EOF, ten-minute bound and private staging. Synthetic ABI/PCM/stop/EOF tests passed; no microphone opened. Local Whisper model verified (190,085,487 bytes); CLI CMake preflight passed, build queued after Cargo.
- OCR two model files and license downloaded with exact Reader hashes. Three offline cache tests, real fresh provision, and offline verify passed. Runtime OCR acceptance pending.
- Windows Clipboard History helper under test: paused by default, safe standard formats/exclusion markers, bounded private store, conflict-aware global hotkeys. Parent updated Windows preference defaults and capture-state persistence dispatch. Windows normal close continues the unsaved-work/exit path.
- Full Mac Video acceptance script ported to Windows without weakening assertions; helper/fixture preflights passed, actual app suite pending.
- Windows Tectonic 0.17 official archive verified; offline public TeX resource preparation underway. Confinement must be implemented and tested before enabling it.
- Direct OS UI driver is not available through the exposed tools; application control/rendering and egui tests will be used, with OS-level acceptance gaps recorded explicitly.

## Latest user decisions and review corrections
- User requested Inno Setup delivery, not only a portable executable. Installed Inno Setup 6 compiler found; per-user installer script/wrapper are being prepared.
- User explicitly removed custom Windows Clipboard History from scope because Windows provides it. Removed the new custom helper/build source and Windows package references, hid the Windows Clipboard Settings category/toolbar, and preserved the Mac companion and ordinary clipboard. Earlier clipboard work above is superseded and will not ship on Windows.
- User temporarily disabled Defender independently. No security settings were changed by this task; successful packaging must not be described as Defender acceptance.
- Independent review found same-window/wrong-field dictation risk; the Windows helper now also validates focused child HWND and stable writable UI Automation identity. Eleven synthetic focus/layout/job tests passed. Live injection remains unverified.
- Added explicit Windows-only global dictation opt-in persistence (legacy enabled preferences cannot silently activate newly implemented capture), restored opted-in companion startup, and preserved normal Windows guarded close.
- LaTeX AppContainer passed real compile, outside read/source-write/network denial, process-tree cancellation and junction probes. UNC/device and mapped-drive validation were added before host staging; pre-read UI/control entry-point guards added.
- Local AI runtime/model transfers each exhausted two approaches. Source/helper/cache tests exist, but no verified full runtime/model and no real inference. No further automatic retry under AGENTS rule 4.

## Runtime staging and installer verification
- Windows runtime staging passed with normal and trailing-separator output paths on a PATH containing multiple Python executables. Both core-only fixture manifests contained 18 exact-case paths; sizes and SHA-256 values matched every entry. These fixtures are not deliverable app packages.
- Full staging rejected missing Whisper both normally and with `-AllowUnavailableAI`, without issuing a receipt. Core-only packages are rejected by the Inno wrapper.
- The real DLL dependency collector copied the MSVC runtime beside root and nested test executables. Final packaging now records every installed file after dependency collection, sets `packageComplete:true`, and preserves explicit unavailable feature declarations.
- Inno verifier requires the complete final receipt and rejects extra/missing/duplicate files and changed DLLs, licenses or helper configs. Actual ISCC compilation passed directory and ZIP fixtures; same-size tampering and preliminary receipt negatives passed while preserving the previous installer. Fixture installer SHA-256: efe57a9be241da6ce458ccf9260c916f30d6ae69f6eb747d555d285fd5e3de52. No real app installer built or installed yet.
- Latest offline Python regression run: 7 Windows asset tests and 3 bootstrap tests passed. Production Windows dictation opt-in policy extracted and compiled with its test: 1 passed.
- Neural Voicebox investigation stopped with concrete distribution/runtime blockers: Lux requires an unlicensed LinaCodec component; Piper complete corresponding-source/data verification is incomplete; private Raphael embedding is absent. Cached public model downloads are not a tested or distributable voice engine. Neural voices and audiobook are explicitly unavailable in package metadata.
- Current native release build remains active in heavy shared UI crates. Next: finish app compile, build Whisper serially, test actual inference and app/editor behavior, then generate and verify the real Inno installer.

- Release metadata aligned to candidate 0.9.2/build70 per docs/RELEASES.md: Cargo.toml, root Cargo.lock package, packaging/plist.py and README candidate note. Historical Mac/Android delivery labels are retained. Windows launcher/docs describe Inno output and unavailable features.
- Windows migration smoke now uses a private per-run LocalAppData control endpoint and UTF-8 results; fixture portability preflight passed, actual five-case app run pending.
- Latest checks: 7 offline Windows asset tests + 3 bootstrap tests passed; all Windows PowerShell files parsed; ordinary `git diff --check` passed. An attempted diff with autocrlf forcibly disabled falsely treated CRLF lines as whitespace; reran using repository checkout settings.

## Additional Windows parity before app acceptance
- Custom Clipboard History remains Mac-only. The user decision does not exclude global Reader or selected-text read-aloud, so a separate Windows Actions helper is being implemented without clipboard APIs, capture, store or listeners. It uses explicit hotkeys and accessible text selection only.
- Rust platform bridge and Settings wiring now distinguish global actions from Clipboard History. Windows shortcut labels use Ctrl/Alt/Shift; normal Windows window-close still takes the guarded exit path. Runtime staging/Inno inventories now expect the separate Actions helper.
- Compiled and executed the actual bridge module tests against the built Windows egui/serde dependencies: 2 passed, 0 failed (Windows shortcut formatting/validation, read/stop events). Initial standalone metadata check needed both target and host dependency directories; corrected and passed. Full application compile remains pending.
- Added tests/windows_latex_smoke.py: synthetic project compile/preview/recompile, bounded diagnostics, cancellation and source integrity. Fixture/Python preflight passed; actual app and native Save PDF acceptance pending.
- tests/whiteboard_reopen_native.py now supports explicit Windows candidate, isolated persistent profile, note/rectangle fixture, screenshots and two-launch save/reopen checks. Fixture/environment preflight passed; actual app run pending.
- Cold native build passed shared image codecs and Writer RTF and remains active in document/framework dependencies. No final executable or real Inno app installer exists yet.

- Windows Actions helper compiled x64 (19,456 bytes, SHA-256 e90ecee39bb995b11acb545238ff8762fa51a944414d75bff9b3b1db246f9965); eight synthetic checks passed. Live RegisterHotKey Ready/conflict1409/release/re-registration passed. Explicit quit, stdin EOF and parent exit stopped all four fixture helpers; no injected key, user selection, clipboard or microphone access.
- Global read-aloud uses Ctrl+Alt+Shift+R by default on Windows to avoid an AltGr-style default chord. Mac default remains unchanged. Selected text must be accessible through UI Automation; no clipboard fallback. Final live selection/playback acceptance remains pending.
- Final Windows Actions default/reserved-key bridge regression rerun: 2 passed; package-specific Cargo formatting check passed for all four Polymath workspace packages.
- Added tests/windows_ocr_smoke.py. Fixture preflight passed for a deterministic image-only English scan and positive/negative parsing of persisted invisible OCR text. Actual test must recognize GARDEN LANTERN through Reader/PDF Tools, save only a working copy, and preserve source SHA; runtime pending.
- Windows attempts to activate the Mac-only Android transfer workspace now redirect to Home, including automation/restored activation. Native smoke gained the regression assertion; source formatting and Python compilation passed, executable run pending.
- Added a shared CREATE_NO_WINDOW command launcher for Windows FFmpeg/FFprobe, media compression and archive workers, preserving ordinary process arguments and lifecycle handling. Updated src/external_tools.rs, src/video_pipeline.rs, src/compress_engine.rs, src/archive_view.rs, and made the std-only helper module available on all targets. Archive error copy now names the local reader rather than macOS.
- Actual Windows GUI-subsystem Rust fixture imported the production launcher and ran an x64 CUI .NET probe. GetConsoleWindow returned 0 for success and intentional failure; exit 0/42, stdout/stderr, spaces, quotes, empty and Unicode arguments were preserved. Sources/binaries/receipt under artifacts/platform-build/external tools QA e102c86fb57343999eb2e43fc2eba8c2. Production tool resolution test rerun passed (1/1).

## Final global-actions safety review and corrections
- Independent review found and closed five concrete issues: delayed same-HWND selection could bind a new focused field; a hung UIA provider blocked later reads; minimized Reader was not restored; legacy Windows read-aloud defaults bypassed the new default; and the removed Windows history feature still reserved a key.
- Final Actions helper snapshots an atomic accessibility-focus generation at hotkey receipt, requires listener readiness, rechecks generation/native handles/UIA identity before reading and dispatch, and inspects no focus-event payload. Asynchronous Windows focus-notification latency remains a platform limitation. Fresh x64 helper: 23,040 bytes, SHA-256 35c042c81ac59898a56b5a14456b4e4c271ea3bba862b7925288afa88b615c79. Thirteen self-checks passed; production listener registration/disposal and key release/reacquisition passed without injecting keys or reading user selections.
- A provider still pending at 1.5s causes safe status, hotkey unregistration and exit75. Rust bridge retries after250ms, at most three retries per60s, resets after a successful selection and cancels pending restart on shutdown. Stdout disconnect explicitly wakes egui; a25ms follow-up covers EOF occurring before process exit.
- Final production-module fixture: four bridge/storage policy tests and five restart scenarios passed; all owned children exited. Dedicated idle-EOF case consumed the status and idled egui, closed stdout, delayed exit75 by180ms, then verified actual repaint callbacks requested25ms/250ms deadlines and delivered replacement Reader event/status without periodic polling or user input. Evidence: artifacts/platform-build/windows-actions-restart-qa/.
- Windows show_main_window now sends Minimized(false) before Focus. Physical global key/minimized-window behavior remains untested without a desktop-input driver.
- Added one-time windows_actions_version preference migration for the known old default; later deliberate/custom keys remain. All history-key conflict checks now apply only where Polymath provides history (Mac). Recent app test seeds legacy global_dictation=true and old/history-matching shortcuts and will verify microphone stays off, migration saves, and Reader key is retained.
- Latest origin/main fetch remains 39ab2d3 with no upstream commits to integrate. Native compile still active; all real application tests, actual Whisper build and final installer remain pending.

- Aggregate final restart evidence: artifacts/platform-build/windows-actions-restart-qa/results-final.json passed6/6 integration cases; policy-tests-final.exe passed4/4. All15 fixture children were reaped. These are actual bridge/egui/native-pipe tests with synthetic helpers, not live user UIA or full frontend acceptance.
- Archive and Recent Windows suite ports/preflights passed, including a genuine Windows-tar-generated7z fixture; actual frontend runs pending. Standalone compression harness is ready under artifacts/platform-build/windows-compress-qa-171637d52e9b474ea15394c65d8ff2c7; it requires the PDF engine and ZIP3 libraries from the ongoing build before it can execute the five existing production tests.

## Cold-build checkpoint — 5 December 2026, 02:14 IST
- Native Cargo release remains active, now in shared dialogs after completing PDF editing, Writer DOCX, document JavaScript and OCR runtime dependencies. No Polymath executable has been produced yet; no full frontend suite or actual final installer has run.
- The running PowerShell process parsed an older packaging function before the final helpers/receipt checks were added. Any ZIP it produces is intermediate and must not be delivered. After Cargo completes, build Whisper serially, then rerun the current `packaging/windows-build.ps1 -Package -AllowUnavailableAI` to build final version0.9.2 and stage/package all current sources, helpers, models, notices and complete hashes.
- Fresh Windows ClipboardHistory internal default is now false, matching the excluded feature; Mac default remains. Recompiled actual bridge plus extracted policy test executable after this final default change:4 passed,0 failed. Earlier six restart/idle scenarios cover unchanged lifecycle logic.
- Current blockers remain verified local AI transfers, neural redistribution/runtime inputs and missing Windows desktop-input driver. Core application build is in progress rather than externally blocked. Next action is the actual native link, Whisper build/inference, assembled app acceptance and Inno delivery.

## Cold-build checkpoint — 5 December 2026, 03:08 IST
- Native Cargo PID32608 remains active; shared imaging, drawing, theme storage and menu libraries completed, now compiling shared table controls. No compiler error reported. Formatting of all four Polymath workspace packages rechecked separately; real frontend/Whisper/final installer acceptance still pending.
- Source is frozen after the reviewed Windows helper, shortcut/privacy, preference-migration and hidden-process fixes. No custom Windows Clipboard History will ship. Android transfer remains Mac-only, including workspace activation guards.
- The build monitor is separate from Cargo and may be stopped/restarted without interrupting compilation. Original Cargo session is47220; its older parsed packaging function still means any first ZIP is intermediate. Keep compiled cache, build Whisper serially after Cargo, then rerun updated windows-build.ps1 -Package -AllowUnavailableAI for final0.9.2 artifact and execute queued suites before commit/push.

## Cold-build checkpoint — 5 December 2026, 03:44 IST
- Cargo remains active at PID32608.966 compile-start records; actual rustc command identifies current crate as lightcraft_engine (package log lines may precede later compilation units). PDFCraft engine library now exists (12,801,674 bytes); root ZIP3 library and final Polymath executable are not produced yet.38.9GiB free.
- No new compiler error. Core source remains frozen, latest package-specific format and whitespace checks passed at03:08. Compression harness must still wait for its exact ZIP3 dependency. No frontend test or final installer claim is made.
- Continue the existing build/cache. Original exec session47220 remains the source of the final exit status. After completion build Whisper serially and rerun current0.9.2 packaging, then full app acceptance and Inno installer verification.

## Cold-build checkpoint — 5 December 2026, 04:06 IST
- Actual current crate is pdfcraft_ui_egui (Reader UI), Cargo PID32608 still active. Diagnostic review shows upstream/vendor egui deprecation and shorthand-pattern warnings, not a compiler failure. Windows PowerShell5.1 also emits generic RemoteException lines for blank native stderr records; Cargo exit status remains authoritative.
- Inno metadata wrapper/config now safely read literal display version/build counter from the plist AST without executing plist.py, require Cargo display-version match and PE fourth-part range, and compile FileVersion0.9.2.70/ProductVersion0.9.2. Real ISCC complete synthetic ZIP fixture + resource/receipt check passed, as did mismatch, missing/computed value and range negatives. This fixture is not the final app installer; no install occurred. Files: packaging/windows-installer.ps1, packaging/Polymath.iss.
- A read-only restoration check confirmed persisted Android workspace reaches activate(saved.workspace,ctx), so Windows redirects it to Home. Source unchanged for that confirmation.
- Final app executable, Whisper build, full frontend acceptance and actual app Inno installer remain pending. Keep Cargo/cache, finish serially, then execute the recorded acceptance pipeline and commit/push verified work.

## Cold-build checkpoint — 5 December 2026, 05:00 IST
- Reader UI and Images UI compilation units completed; actual active crate is wordcraft_ui_egui, continuing to consume CPU. No new compiler failure. Existing egui deprecation warnings remain. Native Polymath frontend has not been launched or accepted yet.
- Cargo remains the single active native build at PID32608, original exec session47220. The lightweight monitor is separate and can be restarted. Preserve the compiled objects; any first package from the old parsed script is intermediate.
- Next remains: finish native app, build pinned CPU Whisper serially, verify public-sample transcription, run updated0.9.2 full packaging with explicit unavailable AI, execute final-bundle editor/OCR/LaTeX/Whiteboard/media/archive/preference suites, build and verify actual Inno installer, update receipts, commit and push.

## Final version handoff — 5 December 2026, 05:20 IST
- All cached engine/UI dependencies reached the host application. The current Cargo graph explicitly logged Polymath0.9.1 because it began before the required0.9.2/build70 metadata update. Host diagnostics reached warnings only.
- Intentionally stopped only verified Cargo32608 and its polymath_app compiler at the host compilation boundary to avoid completing an obsolete-version host binary. All completed dependency artifacts/fingerprints were preserved; no cargo clean or source reset. This is a planned version handoff, not a reported compiler failure.
- Initial process guard rejected PowerShell's scalar collection shape without stopping anything; normalized to an explicit array, reverified the exact parent/child command pair, then stopped it.
- Next: build the pinned CPU Whisper CLI serially, run prepared production compression/public speech checks, then current windows-build.ps1 -Package -AllowUnavailableAI for final0.9.2/build70 and actual app/installer acceptance. No intermediate0.9.1 package is deliverable.

## Native app and speech runtime milestone — 5 December 2026, 05:39 IST
- Current windows-build.ps1 -Package -AllowUnavailableAI completed native Polymath0.9.2 and the first verified full runtime package. First baseline ZIP was387,017,881 bytes, SHA-256 b063f2ed129a979c75b89fd06b147ecc880ad04f6532bfac83bc28397b859cd4; extracted111 complete inventory files and verified every size/hash. This is superseded by the optimized package now assembling; no frontend acceptance claim yet.
- Pinned CPU Whisper CLI built successfully (static CRT/system DLLs only), baseline executable SHA b9b3db321d9a9693d3f1f67596df73441d7905a3107fc24a9fc2459096dbb9f5. New tests/windows_whisper_smoke.py passed real11s public JFK transcription: direct35.375s, real Speech supervisor37.922s, exact expected transcript, source unchanged, owned audio/transcript/journal/profile cleaned, no microphone or user audio.
- Added optional AVX2 runtime plus baseline native CPU probe without modifying speech-engine pin. Source files: packaging/windows-whisper-build.ps1, PolymathWindowsSpeech.cs, PolymathWindowsDictation.cs, windows-whisper-cpu.c, windows-whisper-cpu/CMakeLists.txt. Native probe checks required CPU flags and OS XMM/YMM state; helpers fail closed to baseline on missing, invalid, rejected or timed-out probe and preserve explicit overrides. Fresh helper selection/recorder/global-dictation regressions passed.
- AVX2 CLI SHA38ec48aef4bc68a7b13434056636ec57d299f44fc5a9bb752d76542a7558ef18, CPU probe SHA5be6107d965080a2317807e69c3abc24b5aa286c0d3dacc91af983520c3fc262. Same public sample:4.000s direct,3.532s supervised, correct transcript/cleanup, baseline hash unchanged. These are single-host English-file measurements, not microphone or all-language acceptance.
- Existing production compression/tool tests executed against exact built dependencies and FFmpeg8.1:5 passed,0 failed,0 ignored. Checks include smaller new Office/image/audio/video copies, duplicate naming, unchanged source bytes, valid output types and Windows tool resolution. Evidence in artifacts/platform-build/windows-compress-qa-171637d52e9b474ea15394c65d8ff2c7.
- Warm offline packaging is assembling optimized CLI+probe+provenance with all verified runtimes; no Rust rebuild was needed. Next: actual Inno compile/install and native app suites. Existing install directory, Start Menu shortcut and Inno registration were absent before testing.

## Installed Windows acceptance — 5 December 2026, 05:50 IST
- Native0.9.2/build70 source committed as ec4ed30. Final optimized ZIP388,163,827B, SHA256 c3e59a6c79a6b962660f74f42f5995966b995b91f4ef9e3aece933450bf3ddc8. Actual Inno installer328,966,839B, SHA256 caf0d150528e199886b33d98f35ed5f04b394e9eb5b8469693421745ab30bf31; compile/install exit0, metadata0.9.2.70/0.9.2. No signing certificate provided.
- Read-only audit verified116 ZIP entries/115 inventory hashes and all116 installed payload files; only unins000.exe/dat additional. Five helpers, guardedAVX2+baseline/probe, OCR/LaTeX/Whisper provenance, no retired Clipboard helper; Start Menu and HKCU uninstall match. Evidence artifacts/platform-build/final-windows-artifact-audit-ec4ed30.json.
- Actual installed binary passed tests/native_smoke.py, upstream_migration_native.py(5cases), windows_latex_smoke.py, whiteboard_reopen_native.py, windows_video_smoke.py, video_editor_e2e.py, archive_native.py, recent_cleanup_native.py. Python venv .toolchains/windows-qa/Scripts/python.exe; explicit POLYMATH_QA_BINARY under LocalAppData/Programs/Polymath; FFmpeg8.1 PATH local to QA; private profiles, one GUI process at a time. Logs artifacts/platform-build/installed-*.log. Home/Voice/LaTeX screenshots inspected. Video repeated-close RSS173.9MiB stable.
- Installed speech four real paths passed: directbaseline40.359s, supervisedautomaticAVX2 4.328s, directAVX2 4.141s, supervisedforcedbaseline39.515s. Exact installed child paths observed; identical public JFK transcript, original unchanged, owned cleanup;8selector checks passed. No microphone. Evidence windows-whisper-installed-7aa0bbea167a4969b1077d1f87c15542.
- tests/windows_ocr_smoke.py FAILED exact words: GARDEN LANTERN K. Offline investigation proved actual extraK operator over white pixels, byte-identical source/saved RGB; test parser is correct and assertion retained. Searchable PDF generation exercised but accuracy regression remains open. No upstream pin edits or masking fixture changes.
- Updated README.md, docs/WINDOWS_PARITY.md, PLATFORM_BUILDS.md, RELEASES.md and VALIDATION.md to distinguish delivered core, tested functionality, unresolved OCR, blocked AI/neural and manual OS-input gaps. In-progress normal-launch/no-server test and final public receipt/commit/push remain next. No Mac/Android rebuild, Windows history, security-setting changes or user microphone/clipboard capture.

## Windows delivery verification — 5 December 2026, 05:54 IST
- Added and ran tests/windows_launch_smoke.py against installed SHA70fadb8b530a8dc0c29577b5fe790bdafecd39267a2073906d51b4e1dad30ef0. Normal spaced-file launch responsive; three process/TCP snapshots found no listener, control file, recorder or dictation children. Explicit-control positive listener at loopback, exact source, default global dictation off; app.window.close returned background:false/exit0, endpoint removed, Actions and invisible conhost reaped. Source unchanged and private profiles removed. Initial fixture allowed only one child and was corrected to allow the observed invisible OS console host. No production code changed.
- Public docs/validation/windows-0.9.2.json now records source commit, complete exact changed-file list, output sizes/hashes, build/test commands, nine passed installed-app suites plus retained OCR failure, focused runtime checks, unavailable inputs and manual acceptance gaps. Local evidence windows-launch-smoke-kfmuw78v/receipt.json and windows-ocr-known-failure.json; original OCR fixture exactly matches deterministic regeneration, source/output raster hashes match.
- Final seven Windows cache/model unit tests passed again; whitespace check passed. Final documentation/test-only commit is separate from packaged production source ec4ed30; no rebuild/repackage needed for these files. Latest origin/main fetch has no incoming changes. Next: commit validation, push authorized main and verify remote SHA; then manual native picker/microphone/hotkey acceptance and the recorded OCR/AI/neural follow-ups. No claim of complete Mac parity.

## Source published — 5 December 2026
- Pushed implementation ec4ed30 and installed-acceptance/documentation commit33b743d to origin/main. git ls-remote confirmed exact main SHA33b743dd8afb7aa4f0ef348ba0064f6c20e5caa2; working tree was clean. This final progress-only commit records that verified publication and does not change the packaged source or artifacts.
- Deliverables remain dist/windows/Polymath-Setup-0.9.2-x64.exe and Polymath-Windows-x64.zip; installed per-user app is available from Start Menu. Core delivery is complete; full Mac parity is explicitly incomplete. Next actions: manual native dialog/microphone/physical-shortcut acceptance, shared OCR false-positive investigation, and resolving verified AI/neural distribution inputs. No repeated failed downloads or security configuration changes were made.
