# Local validation

## Fullscreen reading and Settings scrolling — 1.0.5/build 85, 2026-12-18

The PDF footer now uses a compact centered row with clear page totals, grouped
zoom controls, and history/rotation under Reading options. The host UI release
compiles in smaller codegen units at optimization level 2; engine optimization
settings are unchanged.

PDF and EPUB now have a shared **Fullscreen** action and **F11** shortcut that
hide the header, tabs, toolbars and sidebars. EPUB also hides its footer and
scrollbar while keeping mouse/trackpad and keyboard scrolling. **Escape** restores
the reader, including the previous EPUB Contents visibility.

Settings now keeps wheel and trackpad scrolling within the dialog, including
scroll boundaries and momentum. Scrolling the covered PDF resumes after closing
Settings. **Raphael (Pocket Fast)** uses the existing Texture-tuned A model at
**0.79× for playback started in the app UI only**. Model files, comparison audio
and the separate global read-aloud helper default remain unchanged.

Focused regressions, the optimized release gate, native reader checks, packaged
voice completion/cancellation, mounted DMG verification and normal installed
launch passed. Android, Windows and GPUI are unchanged; the separate security
audit remains incomplete. [Evidence and limitations](validation/macos-1.0.5.json).

## Reader split and Raphael pace — 1.0.4/build 84, 2026-12-17

PDF split view now keeps both documents inside separate reading panes. Each pane
scrolls independently; the secondary navigation controls act on its own document.
Footer controls retain their height and scroll horizontally in narrow panes.
Active file tabs use a subtle neutral border instead of the blue underline.

**Raphael (Pocket Fast)** now uses the existing approved **Texture-tuned A** model
at **0.85×**, with pitch preserved. Model files and the private reference remain
local in Application Support; they are not embedded in the DMG.

The focused split regression, complete optimized release gate, both-theme native
split/close/reopen checks, packaged voice playback/cancellation checks, mounted
DMG comparison and normal installed launch passed. Original PDF bytes were
unchanged. The voice timings are short playback-state samples, not a subjective
likeness assessment. Android, Windows and GPUI are unchanged. The separate
security audit remains incomplete. [Evidence and limits](validation/macos-1.0.4.json).

## Full December source migration — 1.0.3/build 83, 2026-12-17

The Mac app and DMG now use the optimized release build of the complete frozen
December engine/framework integration. Reader, Writer, Sheets, Slides and Images
retain Polymath's navigation, selected Utilities, local processing and document
state. The [source dispositions](upstream-december/full-target-source-dispositions.json)
account for incoming history and explicit exclusions; a commit count is not a
feature count or a claim that every historical behavior was individually tested.

Validation passed: **815 host tests**, with 38 intentionally ignored; **196 engine
executions covering 194 distinct tests**; the complete release gate; native
save/reopen, read-only Office previews, LaTeX compilation and native Save, close
and reopen, narration Stop, and five slideshow exit cases. The installed app
has one regular application identity, one window and no TCP listener on normal
launch. The DMG's mounted bundle matches the signed application inventory.

The security audit is **incomplete**: an automatic cybersecurity safeguard rejected
the audit manager and archive/compression and Mac MTP review tasks. Fifteen proposed
leads await independent validation; zero confirmed findings is not a clean audit.
See the [delivery receipt](validation/macos-1.0.3.json) for exact evidence and limits,
including one known upstream full-license-text omission. Android, Windows and GPUI
packages are unchanged; separate-monitor presentation remains untested.

## December upstream batch — 1.0.2/build 82, 2026-12-16

Seventeen focused upstream feature groups are integrated: Reader thumbnail/dialog
refresh, Writer nested-document reopen/date fields/paste events, Sheets spill
validation/header Paste Special/page orientation, Slides Find/selection/transition
handling, Images toast layering/filmstrip styling, AAC state handling, PDF text
clipping and shortcut capture. The remaining upstream migration is still pending.

Twenty-three focused cases (51 tests) passed. The signed development candidate
passed four native Slides Find/Sheets Page Setup cases with save/reopen, synthetic
720p audio/video autoplay/seek/fullscreen checks, and four physical Escape/End Show
cases. Both themes were reviewed. Separate presenter-window acceptance needs a
second display; physical media keys and audible output were not assessed.

The locked offline build, changed-file formatting, strict signature and all 13
source snapshot reconstructions passed. The full release gate remains blocked by
pre-existing formatting in unchanged legacy hayro-jbig2 sources. Android, Windows,
GPUI and the 0.9.7 DMG are unchanged. Delivery state and security-review limits are
recorded in the [receipt](validation/macos-1.0.2.json); the [batch ledger](upstream-december/README.md)
lists exact commits, adaptations, tests and the next work.

## Local Mac playback update — 1.0.1/build 81, 2026-12-16

Explicit audio and video opens autoplay; reopening a paused file resumes it.
Restored tabs and editor previews stay silent, and Pause cancels pending autoplay.
The decoder now seeks on clock jumps instead of repeatedly seeking when frames
fall behind. Video decoding/YUV conversion dependencies are optimized in local
builds. H.264 uses two workers and retains its worker pool across seeks; opaque
RGBA frames use a checked bulk copy instead of generic per-pixel alpha conversion.

Six host tests and three frame-feed regressions passed. The signed candidate passed
720p H.264/AAC playback, forward/back seek, pause/reopen, fullscreen return and five
local-video checks. The local clips stayed within 40–63 ms of the playback clock;
CPU on the two larger clips fell from 132% to 67% and 106% to 53% in short native
samples (100% is one logical CPU). Source files were unchanged. Normal launch has
one main process, one Dock entry and no TCP listener.

The installed app is a locally signed development build. Quick/release gates still
stop on existing vendored formatting. Hardware decoding, long-video/4K endurance,
physical media keys, audible listening and full security audit were not verified.
DMG, Android, Windows and GPUI packages are unchanged. Research and implementation
notes: [Media](MEDIA.md). [Delivery receipt](validation/macos-1.0.1.json).

## Version correction — 1.0.0/build 80, 2026-12-15

The owner selected **1.0.0**, replacing the provisional 0.10.1 label. Cargo,
the compiled Settings/version string and the installed macOS bundle agree.
This changes version metadata only; the preceding toolbar layout and behavior
are retained. The locked offline development build, `--version`, plist validation,
deep strict signature and normal launch checks passed. Existing functional/UI
evidence remains in the [preceding receipt](validation/macos-0.10.1.json); those
checks were not repeated for this version-only correction. Temporary executable
and superseded app files were removed. The DMG remains 0.9.7/build75; other
platform packages are unchanged. [Current receipt](validation/macos-1.0.0.json).

## Local Mac toolbar alignment — 0.10.1/build 79, 2026-12-15

The header uses a single Home action on the app icon/wordmark, a separated workspace
label, compact Edit/Present buttons and consistently sized utility icons. Reader
file tools stay aligned at the right end of the tab row. Page navigation and zoom
form one centered footer group, with left/right page arrows and wrapping in narrow
panes. File-tab padding is independent of the embedded editor's widget sizing.

Media playback remains centered. Secondary controls use compact labeled icons;
the timeline and volume use circular handles. Explicit text sizing, bottom padding
and contrasting Play icons keep both themes readable at 125% scale.

Final signed-app media and office-preview native checks passed, with reviewed
light/dark, wide and compact captures. Autoplay, seek, track changes, decoded video
and fullscreen return passed; the 21-slide preview measured 0% foreground idle CPU.
Five focused Rust regressions passed before the final visual padding/contrast pass;
the final binary was covered by the native checks. Installed at
`/Applications/Polymath.app`, with one Dock entry and no TCP listener. Superseded
app and temporary executables were removed; dependency caches were preserved.

Quick/release gates still stop on existing vendored hayro-jbig2 formatting. The
locked offline development build, changed-file formatting, deep strict signature
and 13 upstream snapshot checks passed. Physical media keys, audible output and
the full security audit were not repeated. DMG, Android, Windows and GPUI packages
are unchanged. [Local-app receipt](validation/macos-0.10.1.json).

## Local Mac chrome update — 0.10.0/build 78, 2026-12-15

The shared header is 40 points high with a compact Home action and workspace label.
File tabs use a neutral selected surface and an accent underline; Open sits beside
short tab lists. Audio tabs now use the headphones icon. Desktop playback stays
centered, with volume on the left and secondary actions on the right; narrow
windows use separate rows. The timeline shows elapsed time and duration.

Reader page navigation and zoom now occupy a bottom toolbar instead of the cramped
right rail. Fields retain their full width, the toolbar sizes to its contents, and
the embedded viewer uses a thin scrollbar. The standalone Reader layout is retained.

The installed, locally signed app passed five focused Rust regressions and native
media/21-slide presentation checks. Light/dark and compact captures were inspected.
Audio autoplay, seek, next track, video decoding and fullscreen return passed;
foreground idle CPU measured 0–0.2%. Normal launch has one Dock entry and no TCP
listener. The previous app and temporary build executables were removed.

Whole-workspace quick/release gates remain blocked by pre-existing vendored
hayro-jbig2 formatting. Changed-file formatting, whitespace, the locked offline
build, deep signature verification and all 13 upstream snapshot checks passed.
This is a stripped development build with optimized raster dependencies. Physical
media keys, audible output and a full security audit were not repeated. The DMG
remains 0.9.7/build75; Android, Windows and GPUI packages are unchanged.

[Local-app receipt](validation/macos-0.10.0.json).

## Local Mac preview update — 0.9.9/build 77, 2026-12-15

Office preview conversion now runs off the UI thread, one job at a time. Duplicate
pending paths share one job; completion preserves a workspace selected while loading.
PPT/PPTX previews use 96 dpi instead of the print exporter's 200 dpi, retaining its
selectable text layer. Vello and its SIMD dependencies are optimized in development
builds; normal Slides PDF export quality is unchanged.
The host sends native window-title commands only when the title changes (including
overrides requested by embedded editors), breaking a foreground repaint loop.

The main Mac app keeps its normal Dock identity while closed in the background.
Native app hide/unhide restores windows without cycling accessory/regular policies.
The existing clipboard and dictation helpers declare `LSUIElement` in an embedded
Info.plist before AppKit starts, so their launches do not add extra Recent Apps
Dock records. Their signing identity and shortcut behavior are preserved.

The signed candidate passed the native 21-slide preview and close/Finder-open/
reopen/Quit checks. Exact timings and checks are in the
[delivery receipt](validation/macos-0.9.9.json). A native screenshot was inspected;
the original presentation's hash remained unchanged. Whole-workspace quick/release
checks remain blocked by pre-existing vendored hayro-jbig2 formatting differences;
changed-file formatting, whitespace and the locked offline build passed. This is
a stripped development bundle with optimized raster dependencies, not a full
optimized-release or comprehensive security-audit acceptance. DMG, Android,
Windows and GPUI packages are unchanged.

## Local Mac player update — 0.9.8/build 76, 2026-12-15

Installed and launched at `/Applications/Polymath.app`. Explicit audio opens start
playback; video waits for Play, and restored tabs stay silent. A pinned desktop
transport adds Stop, mute, volume, speed, playlist and fullscreen. Narrow layouts
wrap controls onto separate rows. Fractional seek positions no longer round on
render. Clipboard Command+D remains intact.

Four focused source regressions, native 513 MiB WAV/5 GiB MP4 open/play/pause/seek
checks, playlist advancement, visible video decoding, fullscreen actions and
window close/reopen/Quit checks passed. Light/dark native captures were inspected.
This uses the locked, offline development profile, stripped and locally signed;
whole-workspace formatting is blocked by existing vendored hayro-jbig2 differences.
Physical player shortcuts and audible listening were not assessed. The previous
installed bundle and loose build executables were retired; dependency caches remain.
The DMG stays 0.9.7/build75; Android, Windows and GPUI packages are unchanged.

[Local-app receipt](validation/macos-0.9.8.json).

## Mac Utilities delivery — 0.9.6/build 74, 2026-12-14

The installed `/Applications/Polymath.app` and shared `../../installers/Polymath.dmg`
now contain the original Polymath Utilities redesign. Individual tool cards,
favorites, real draft shortcuts and a stable Input/Result work area replace the
old category wall. The compact sidebar scrolls categories independently, keeps
workspace destinations reachable, and uses a bounded menu in short windows.

Four exact duplicate entries are consolidated into Case Converter and CSV
Delimiter Converter, leaving **67 Utilities**. Manual choices remain unchanged;
original document modules retain their workflows. Final checks pass **273 cases
across all 67 tools, 477 blocked-route checks, 9 focused Rust regressions and 9
Python harness tests**. Native checks cover light/dark layouts, workspace menus
and Escape, category/search/Run/return, retained drafts, visible errors and
editor save/reopen. Eighteen owned-window captures were recorded; eleven were
independently reviewed. All **1,353 mounted payload files** match the installed
signed app. Normal launch has no owned TCP listener.

[Delivery receipt](validation/macos-0.9.6.json) ·
[Visual evidence](validation/macos-0.9.6/README.md) ·
[Scope review](tool-scope/utility-text-data-duplicates-review.md)

This is an offline, unoptimized development build with its executable stripped
and re-signed before final checks. Optimized-release, complete application UI and
full security-audit acceptance remain open. The existing `simd_helpers` missing
license-text notice remains; packaging completeness is not claimed. Superseded
apps, installer and temporary executables were retired while preserving the
current dependency cache, documents and voice models. Android, Windows and GPUI
packages are unchanged.

## Mac delivery — 0.9.5/build 73, 2026-12-13

The signed development-profile app is installed at `/Applications/Polymath.app`;
the verified DMG is `../../installers/Polymath.dmg`. The offline build completed.
All 1,353 mounted payload files match the signed candidate. Runtime checks pass
273 retained cases and 469 rejected routes; document save/reopen, offline LaTeX,
window lifecycle and narration HUD checks pass. [Receipt](validation/macos-0.9.5.json).

This is an unoptimized, stripped build using the existing cache. Full optimized
release/UI/security acceptance remains pending. The package retains the explicit
upstream `simd_helpers` missing-license-text notice; packaging completeness is not
claimed. Obsolete cached libraries recovered 3.28 GiB; superseded app, DMG and
candidate executables were retired. Android/Windows deliveries are unchanged.
The separate GPUI app was already absent from Applications and was not rebuilt.

## Windows native delivery — 0.9.2/build 70, 2026-12-05

The actual Inno installer compiled and installed with exit 0. All 116 installed
payload entries matched the ZIP; only Inno's two uninstall files were additional.
Start Menu and HKCU uninstall metadata matched the installed version and path.

Installed app acceptance passed the general editor suite, five migrated-engine
cases, offline LaTeX compile/preview/recompile/diagnostics/cancel, Whiteboard
restart, basic/full Video, ZIP/7z and Recent/preference-migration suites. The
general suite verified light/dark rendering, dirty-work close protection,
workspace retention, PDF/DOCX/XLSX/PPTX save/reopen and source preservation.
Representative screenshots were visually inspected. Five production compression
tests and focused Rust/C#/PowerShell/bootstrap checks passed separately.

The installed launch suite also passed: a spaced file argument opened Reader,
ordinary launch had no owned TCP listener/discovery file/recording process over
three observations, and an explicit-control launch exposed only its authenticated
loopback listener. Default global dictation stayed off. app.window.close returned
background:false and exit 0, removed its endpoint and reaped Actions/console-host
children. Synthetic source integrity and private-profile cleanup passed.

Installed baseline and AVX2 Whisper each transcribed a public 11-second English
WAV directly and under the actual Speech supervisor. All four transcripts
matched, automatic AVX2 and explicit baseline selection were observed, and source
integrity/owned cleanup passed. This does not exercise microphone input.

OCR acceptance **failed** its exact-word assertion: the correct GARDEN LANTERN
was accompanied by K over a blank region in the saved invisible text layer.
Decoded source/saved rasters match; the parser and unchanged assertion are
correct. Searchable-layer generation works, but this recognition defect remains.

Local AI and neural/custom voices/audiobook remain blocked by verified runtime,
licensing or private asset inputs. Native Windows picker/save dialogs, real
global keys, cross-app selection and microphone insertion remain untested; no
desktop-input driver is exposed in this session. The outputs are unsigned.
See the [full receipt](validation/windows-0.9.2.json) and
[parity matrix](WINDOWS_PARITY.md) for exact commands, hashes and limitations.

## Android Reader delivery — 0.9.1/code 69, 2026-12-04

The incremental offline check passed. The optimized host suite passed **25 phone
regressions** and **2 mobile Reader regressions**, including actual-text narration
eligibility, exclusion of stale PDF selections from image menus, blank PDF text
layers, PDF touch selection, compact controls at 320/412 points, scroll behavior,
and file-menu switching/closing. The compact fixture is a valid two-page PDF
requesting fullscreen; it opens with no presentation prompt or repair warning.

The initial compact-layout test used a malformed PDF without a cross-reference
table. Its repair banner consumed page space; the fixture was corrected and the
original viewport threshold retained. Production repair warnings were preserved.

The final APK passed package verification and focused API 35 ARM64 emulator
checks, then replaced `~/Desktop/Polymath.apk`. The eight-file narration matrix
passed; ordinary PDFs opened without a dialog through Files and Android's picker,
and a fullscreen-requesting PDF opened without its former automatic prompt.
The PDF canvas increased from 285 to 406 dp (+42.5%) at 360 dp width. Controls fit
at 320/412 dp and finger swipes moved between numbered PDF pages. Raphael started
and completed a short passage. Cancellation, audible likeness and phone speed
were not revalidated. The user's exact “document” popup was not identified;
password/security and genuine repair messages remain intact.

See the [package receipt](validation/android-0.9.1.json) and
[emulator receipt](validation/android-emulator-0.9.1.json). Generated Gradle/JNI
staging cleanup removed 2,689,880,064 allocated bytes; the verified APK and shared
Cargo cache remain. The emulator was stopped. Physical-phone acceptance remains
pending; the separate security audit is incomplete.


## macOS LaTeX delivery — 0.9.0/build 68, 2026-12-04

The verified installer is delivered at `../../installers/Polymath.dmg`,
**912,484,544 bytes**. Its SHA-256 is
`77035bc112ee70dae4841cd31a58c9aee8b86e4ed6cc7a7145218235fd38b0aa`.
The signed executable SHA-256 is
`fce34cb12f5f8a95a8336dfcffa8aa7f51a9ccd8f192cebfd74240645a5b3aee`.
Source anchor: `cf26eb29e764dee5a0cbcd3978df8d421e0a7ba6`.
See the [package receipt](validation/macos-0.9.0.json).

Five focused host/runtime regressions passed, including source/output bounds,
cleanup, clean-preview replacement, native save-flow semantics, real offline
compilation and refusal of out-of-project reads. The final native run
`artifacts/latex/native-20261203T183315-571058/receipt.json` passed six workflows:
PDF generation and native saving with mathematics/table/image/relative input/
resolved reference; saved-source recompilation and clean-preview replacement;
syntax diagnostics; cancellation; navigation-preserving completion and explicit
preview; and unchanged project files apart from the test's deliberate edit. Light/dark split
captures show a fitted PDF and bounded source controls. Saved PDFs were parsed
with PyMuPDF; the main document has one page and an embedded image. See the
[LaTeX receipt](validation/latex-0.9.0.json).

General native routing/editor save/reopen/close-guard checks, voice-supervisor
cleanup, owned background close/reopen and the read-aloud HUD/Stop checks passed.
Strict deep signatures, DMG filesystem checksum and read-only mounted app
version/executable/runtime/resource identity passed. The delivered installer
matches the verified image and shares its inode, avoiding a second payload.
Tectonic 0.17.0 adds a 53,703,168-byte signed executable and a 13,488,237-byte
resource ZIP containing 985 files. The manifest declares 131 extensions;
129 are eligible for macOS default handling.

The release reused the shared cache with one compiler, incremental compilation
disabled, release LTO disabled, 16 codegen units, optimization level 2 and debug
information disabled. It was checked with the matching candidate, not a later
Android source build. Earlier scripted saves exposed an upstream `ui.pick`
reply mismatch; validation therefore exercised the actual native Save sheet
through PID-targeted macOS Accessibility. One final-binary screenshot run hit
a foreground timeout; reactivating the test process before each capture retry
passed on the same binary. These are documented automation limitations.

The installed Mac app remains **0.8.6/build 64**; the Android delivery remains
**0.8.9/code 67**. The package is locally signed, not Apple-notarized. Full TeX
package compatibility, Android/Windows compiler execution, physical two-display
presentation, global Control-R, duplicate-bundle Finder routing and neural
voice quality/speed are not established here. Polling limits are not hard disk
or process-memory quotas, and these checks do not complete the separate
requested security audit.

## Android portrait delivery — 0.8.9/code67, 2026-11-29

The delivered **0.8.9-android-dev, code 67** APK is at `~/Desktop/Polymath.apk`
and `dist/android/Polymath-arm64-debug.apk`; independent copy checks passed.
Size: **482,228,421 bytes**. SHA-256:
`7ecf83be06842ee4b3f33027dea220026f9f2d554294dbd99005e96f793dd732`.
Package identity, signature/certificate, ZIP CRC, ARM64/native alignment and
dependency availability, and approved Raphael assets passed verification.
See [the package receipt](validation/android-0.8.9.json).

Focused host filters passed: `mobile_` **17**, `phone_` **22**, EPUB paper
**4**, and Android video **2**, with zero failures in each run. These filters
overlap and must not be summed. Evidence:
`artifacts/android-design/portrait-089-final-{mobile,phone,epub,android-video}-tests.log`.
These runs predate the final Images toast, Slides Reading counter, Writer
compact scrollbar and Media3 portrait-encoding changes. The delivered Android
build includes them; scoped runtime checks below are not a host-suite rerun.

Intermediate APKs were exercised on an actual AOSP API 35 ARM64 emulator at
320, 360, 390 and 412 dp portrait widths. Files touch scrolling, PDF selection
and page-two scrolling, EPUB selection clearing on chapter change, corrected
system insets, image fitting and dark Settings were observed. Writer text,
Sheets cell and Slides text selection enabled Read selection. Phone slideshow
Next, Previous, End show and Back retained the editor/deck without a timer.
AudioFlinger recorded Raphael output frames; this does not establish voice
likeness or physical-device speed. Video playback and two-clip trim/reorder
export passed after the no-overwrite rename fix; a muted second export omitted
audio and left the first output unchanged. Portrait export reopened wide due
to rotation metadata, prompting the final Media3 portrait-pixel encoding fix.

Delivered-APK retests confirmed white Images toast text, Writer's 6-device-pixel
scrollbar, and 4:3 slideshow Next/End show/Android Back. The two-clip workflow
exported 360×640 pixels with zero display rotation, AAC audio and 5.12 seconds
container duration; frame samples confirmed the requested blue/red order.
Existing imported rotation-tagged videos remain a known Reader limitation;
the encoder correction covers new exports only. The included Reading counter
was not independently checked in Reading mode. See
[Android validation](ANDROID_VALIDATION.md) for evidence and exact boundaries.

No physical phone acceptance is claimed. The requested separate security audit
is incomplete because of a service flag and unavailable required sandbox
controls; functional emulator checks are not a security-audit pass.

## Historical verified packages — 0.8.8/build66, 2026-11-29

The Android development APK and locally signed Mac candidate DMG were delivered.
See [Android validation](ANDROID_VALIDATION.md) and the public
[Mac receipt](validation/macos-0.8.8.json) for exact checksums and limitations.

Mac checks passed: read-only document previews/source preservation, workspace
routing, light/dark rendering, editor save/reopen, unsaved close guard, Voicebox
supervisor cleanup, background close/reopen, native reopen events, read-aloud
Stop/cancellation, deep code signatures, DMG integrity and mounted-app identity.

Release QA found and fixed two regressions: asynchronous PDF loading reset
explicit Edit mode, and AppKit startup overwrote the Mac reopen handler. The
focused PDF regression and original native assertions pass after the fixes.
Final packaged-app slideshow checks passed for Escape and visible End Show in
normal mode and single-display presenter fallback, retaining the deck/editor.

The Android APK includes the phone redesign and local Raphael pack. Files (27)
and Slides/Images dialog (25) native desktop checks passed, with focused host
regressions recorded in the Android guide. Phone audio/likeness/performance,
touch/IME/TalkBack/lifecycle, physical two-display presentation, Windows runtime,
Finder routing between duplicate bundle IDs and global Control-R dispatch remain
unverified. Installed Mac apps were not replaced.

The records below document earlier source snapshots and do not replace the
version-specific receipts above.

## Migration candidate phone design, input and layout — 0.8.7, 2026-11-28

The latest full host test run executed **120 tests: 119 passed and one failed**.
The failing `tests::mobile_images_tools_stay_operable_above_a_short_photo_canvas`
exposed a negative filmstrip child height in the short Images layout. After the
focused layout fix, that exact regression passed with 119 tests filtered out.
All 120 cases therefore have passing results across these runs, but **the full
120-test suite has not been rerun after the fix**. Evidence:
`artifacts/android-design/host-tests-final.log`, `images-short-backtrace.log`
and `images-short-fixed.log`.

The full run's passing cases include all five `mobile::tests` (named navigation
in both themes, Escape ownership, document/undo preservation, font fallback
preservation and opening a recent filename), the live display-count presenter
regression, and Windows voice-availability gating. Separately, all **five shared
mobile-ui tests pass**, covering narrow/short layouts, Back dismissal, explicit
mobile mode and compact controls with keyboard activation:
`artifacts/android-design/mobile-ui-tests.log`.

Lint checks passed (`artifacts/android-design/lint.log`). The debug candidate
built successfully in **38.22 seconds** using the existing cache; see
`artifacts/android-design/preview-build.log`. The subsequent native phone matrix
passed **119 checks** in light/dark themes at 412×850 and 360×520, including
navigation, editor Tools, Reader file switching, PDF Tools placement and document
preservation. Evidence: `artifacts/android-design/native-final/report.json` and
adjacent screenshots. This used desktop `--mobile-preview`, not an Android device.

The Reader/PDF Tools nested-scroll panic found in the earlier targeted run is
fixed. Tool details now use the full phone workspace when appropriate, with
48-point rows and Back navigation; Edit retains Done. The updated focused
Export/Edit/Create/Comments regression passed **1/1** with and without a PDF
(`artifacts/android-design/reader-detail-fullheight-regression.log`). The debug
build completed in **42.10 seconds** (`reader-detail-fullheight-build.log`).

The final targeted native Reader/PDF Tools run passed **49 checks** across
light/dark themes at widths 360 and 412: full-height Export, scrolling, Back,
Edit/Done, filename menus and unchanged source PDF. There were no refused-input
retries. Evidence: `artifacts/android-design/reader-tools-fullheight-verified/report.json`;
binary SHA-256 `c16def856344f6a63a527810c207968bfa49487564af35068c46d1de382695f7`.
The intermediate `reader-tools-final-verified` failure was an input safely refused
because Finder owned the hit target, not another renderer panic; the latest run
supersedes it. After capture, only tool copy changed: internal milestone codes
became “Planned” and command IDs were removed from tooltips. That copy change is
not in the captured binary and will compile with APK/release packaging.

The ARM64 development APK built successfully (379,083,865 bytes), with signature,
ZIP CRC, architecture, desktop-helper exclusion and 16 KiB ZIP/ELF alignment
checks passing. Evidence: `artifacts/android-design/apk-final-package.json`;
SHA-256 `98f84ad268d66b8c771064871f4b4366ff4294452a6903d9ee2720b7b61fa110`.
No Android device or emulator acceptance is claimed. This package predates the
later default-presenter and child-window-close changes described below.
The superseded Voicebox 0.6.1
binary was removed after its hash was checked, reclaiming 618,027,232 bytes; its
receipt remains. Installed 0.8.6, the 0.5.0 rollback runtime and validated 0.7.0
runtime were retained (`artifacts/upstream-migration/superseded-voicebox-cleanup.json`).

Repeated fullscreen Escape failures were traced to a lost native key-up event:
the adapter retained Escape as held and treated the next fresh press as a repeat.
The adapter now recovers on a fresh native press. All **16 `held_keys::tests`**
pass against the actual egui-winit source and current dependencies, compiled into
separate test output; these are not mock-adapter tests. The cases cover lost
key-up recovery, focus loss, IME retirement, physical aliases, clipboard shortcuts
and repeat identity. Evidence and source hashes:
`artifacts/upstream-migration/native-key-tests/result.json` and `result.log`.

Native **Reader presentation fullscreen passed all three cases**: wide 16:9,
standard 4:3 and portrait. Each completed raster rendering before capture, then
one real native Escape restored both the window and Reader layout/zoom. The
screenshots were inspected. Evidence:
`artifacts/upstream-migration/presentation-fullscreen-final/results.json` and
adjacent `wide.png`, `standard.png`, `portrait.png`. This result covers Reader's
presentation preview. Separately, both native Slides cases passed: normal
`audience-window` and `single-display-presenter-fallback`. Real HID Escape ended
the show and native fullscreen without minimizing the app or losing the deck.
Evidence: `artifacts/upstream-migration/slideshow-display-hook-verified/results.json`.
This tests one connected display; a physical multi-monitor presenter setup remains
unverified.

A later user screenshot still showed the presenter/Escape issue in installed
**0.8.6**, which has not been replaced by the tested candidate. A further
process-local macOS automatic-window-tabbing guard is now compiled and included.
The updated debug build passed in **37.11 seconds**
(`artifacts/upstream-migration/slideshow-window-policy-build.log`). Both native
Slides cases passed again with real HID Escape, without hidden/minimized windows
or deck loss (`artifacts/upstream-migration/slideshow-window-policy-native/results.json`).
Tested binary SHA-256:
`e104bf26d62bf683b22f5c1be5aa375e04e29e042282730458b01b790d46a5cb`.
Physical two-display presentation remains unverified. No system-wide tabbing
preference was changed; installed 0.8.6 remains unchanged.

The next user report also identified **End Show** hiding or closing the app. The
host input hook had treated every viewport's Close event as a main-window close.
The candidate now handles only ROOT Close events there, leaving child windows to
their owners. Present also defaults to slide-only view without a timer; Presenter
View remains an explicit option. A regression covers child close events with an
unsaved Writer document, and the native runner now checks both Escape and End
button exits. Formatting and syntax checks pass; the optimized build and these
new acceptance checks remain pending.

These are migration-candidate checks. No successful Windows package,
optimized macOS release or installation is claimed. The installed 0.8.6 history
below remains unchanged; final packaging and the requested security audit remain
pending.

## Migration candidate Settings — 0.8.7, 2026-11-28

The migrated **0.8.7 debug candidate** passed all **16 native Settings checks**
using the explicit shared-cache executable `../../reader/target/debug/polymath`
(relative to this checkout). This is candidate acceptance, not an installed
release or Windows build result. The installed 0.8.6 record below is historical
and remains unchanged.

`tests/settings_native.py` verified light/dark theme selection, keyboard focus
and dismissal, shortcut capture, scrolling, custom-voice disclosure and the
minimum desktop window. The first injected Escape cancelled shortcut recording
while retaining Settings; a second real native HID Escape closed Settings.
Settings now renders independently of the header, including over fullscreen
Reader. The corresponding host regression also passed in the earlier 114-test host suite
and the later 120-case run described above.

Light, dark and narrow screenshots were visually inspected for contrast, legible
labels and intact layout. Each native launch used a fresh test-owned
`POLYMATH_DATA_DIR` and disabled saved preferences. Both test applications exited,
and their control endpoint was removed. No personal voice database or models
were used; physical trackpad hardware and speech inference were not tested.

Evidence: `artifacts/upstream-migration/settings-native-final.log` and
`artifacts/settings-native/report.json`. Screenshots in `artifacts/settings-native/`:
`appearance-light.png`, `appearance-dark.png`, `narrow-appearance.png`,
`shortcut-recording-ended.png` and `shortcut-settings-closed.png`.

## Shared header, file tabs and Settings — 0.8.6 build 64, 2026-11-25

Installed the signed egui app at `/Applications/Polymath.app`. Every desktop
workspace uses the compact shared header. Reader, Writer, Sheets, Slides and
Images share tinted active file tabs, distinct close buttons, overflow arrows,
a fixed Open action and a counted menu of open files. The menu aligns filenames
consistently and preserves full paths on hover. Settings is a bounded modal with
scrolling content, theme previews and reading controls before custom-voice setup.
Reader presentation fullscreen fits one centered slide and restores the previous
layout and zoom on exit. The GPUI application was preserved.

Applied the six repository design skills to the native egui controls and updated
`DESIGN.md`. Validation completed in stages with one Cargo job:

- Formatting/whitespace and the optimized offline build passed. The shared cache
  was reused with release LTO disabled and 16 codegen units on this 8 GB Mac.
- Focused tab regressions passed in both themes: title/close separation, visible
  overflow controls, hidden-file menu selection and fixed Open access. Settings
  layout and presentation-state regressions passed.
- Native app checks passed: document routes, light/dark rendering, workspace
  switches, unsaved-work guards, saving and reopening. Inspected Reader, Writer,
  Sheets, Slides and Images headers/tabs, plus the open-files menu.
- Settings interaction checks passed: theme selection, Tab/Escape, shortcut
  cancellation, scrolling, custom-voice disclosure and minimum desktop window.
  These combine injected app keys with native pointer/scroll events; physical
  trackpad hardware was not tested.
- Native fullscreen checks passed for 16:9, 4:3 and portrait slides, including
  navigation and restoration. Voice supervision, background helpers, corrected
  AX close/reopen checks, and the read-aloud HUD passed. Test activation now
  explicitly brings its owned process forward before screenshots.
- Strict deep code-signature verification passed before and after installation;
  the installed executable matches the candidate. The installer image verified
  successfully, then was removed along with the superseded app to save storage.

Executable SHA-256: `2ab75301378de411d58435dae69afd7f3c4ac454e4146315129fd2db0079dd86`

Verified then removed DMG SHA-256: `37810687c2bdb818583c3335994965aac8a4da7ae354064c51ffccb08f4a8742`
(784,342,762 bytes). Receipt: `artifacts/installed-0.8.6.json`.

The measured native test run used a peak **1.27 GiB temporary voice runtime**,
which returned to zero on exit. Its retained native screenshots/fixtures were
46.8 MiB; test artifacts were 29.7 MiB. Shared compiler storage was 3.13 GiB and
did not grow during the native run. System swap is reported separately and was
not deleted. Storage samples: `artifacts/test-storage-20261124.json` (final run
on November 25). After removing duplicate release files, about **27.5 GiB** was
free. Windows/Android distributions, voice recordings/models and source work
were preserved. No commit or push was performed.

Evidence: `artifacts/shared-header-native.log`, `artifacts/tabs-overflow-test.log`,
`artifacts/settings-native/report.json`, `artifacts/presentation-fullscreen/results.json`,
`artifacts/final-tabs-visual.log`, `artifacts/final-menu-alignment.log`,
`artifacts/reopen-corrected.log`, and `artifacts/final-dmg-verification.log`.

## Storage cleanup — 2026-11-24

Removed the obsolete shared DMG, superseded test bundle, disposable uv/pip/Homebrew/npm
package caches, and Rust debug incremental data. Preserved the shared release
cache, source trees, installed egui/GPUI apps and Android/Windows distributions.

Verified every exported Mac/Windows voice file against its retained ZIP with
SHA-256 before removing the unpacked duplicates. Removed only dependency
environments from archived voice experiments; original recordings, comparison
samples, trained weights, ZIP exports and installed voice profiles remain.
No active installed voice symlinks or configuration referenced the removed
export folders. Free disk space rose from about 18 GiB to 28 GiB before final
packaging; logical deletion sizes differ because APFS shares storage.
Receipts: `artifacts/release-cleanup-20261124.json`,
`artifacts/cache-cleanup-20261124.json`, and
`artifacts/voice-duplicate-cleanup-20261124.json`.

## EPUB full-width page and scrolling — 0.8.5 build 63, 2026-11-17

Installed `/Applications/Polymath.app` with prose filling the reading pane and
small, fixed margins. Zoom changes text size within that width. Short sections
fill the viewport height; fitted covers, fullscreen, contents and footer remain.
The separate GPUI executable is unchanged.

`./packaging/verify.sh release` passed: optimized build, signed bundle, voice
supervision, native document/editor smoke, close/reopen/background helpers,
read-aloud HUD and DMG verification. The focused `tests/android_epub_native.py`
passed all 19 checks. OCR confirms prose spans most of the fullscreen viewport
before and after zoom. Native pixel events scroll over prose and its outer
margin; native line events exercise a mouse wheel. Physical trackpad gestures
were not automated. Zoom reflow changed the fixture from 25 pages to 37 at 130%,
then restored 25 at 100%; End reached page 25. Keyboard navigation, independent
contents scrolling, narrow panes and fitted covers passed.

Inspected fullscreen and real-book prose captures. The supplied Volume 13 EPUB
remained byte-for-byte unchanged. Evidence: `artifacts/epub-full-width-native/report.json`
and retained full-width/dark/light captures; release log:
`artifacts/epub-full-width-release.log`. The installed executable matches the
tested signed candidate:
`3f628926e11b9ddbf2c117a6bcb3e96216b017287201001965df0754a92df6ae`.
Temporary candidates and test outputs are removed after installation; the shared
installer is still the older release. No separate preview app is retained.

## Two installed applications — 2026-11-17

Moved the existing egui EPUB build into `/Applications/Polymath.app` and the
GPUI build into `/Applications/Polymath GPUI.app`. Display names are Polymath
and Polymath GPUI. Removed the replaced older egui bundle and the previous
development bundle paths; no Cargo rebuild or duplicate app copy was created.
The egui bundle uses its canonical `local.polymath.app` identity and local
signing certificate. GPUI retains its separate bundle identity and ad-hoc
signature. Existing preferences and document defaults were not changed.

Both relocated bundles passed deep strict signature verification and launched
from their installed paths. Packaging shell syntax, bridge Python syntax and
Git whitespace checks passed. Accessibility-based window inspection was denied
by macOS; no new visual acceptance is claimed. This is an installation/name
change to previously tested binaries, not a new application release. The shared
DMG remains the older release. Receipt: `../artifacts/app-consolidation-20261117.json`
relative to the app checkout.

## EPUB zoom, fullscreen and page numbers — 2026-11-14

The egui preview now offers 50–300% content zoom, Fit to page, fullscreen reading
and screen-based page numbers within each section. Narrow panes group viewing
controls under View and keep contents and pagination inside their own bounds.
Fullscreen restores the previous contents visibility and native window mode.

The offline preview build, `./packaging/verify.sh quick` and deep strict signature
verification passed. All 16 checks in `tests/android_epub_native.py` passed on the
final signed binary, including keyboard zoom/reset, page-count reflow, first/last
page detection, fullscreen/Escape/workspace restoration and real-book toolbar
activation. The fixture changed from 27 pages at 100% to 42 at 130%, then returned
to 27; End reached page 27. Inspected the fitted/fullscreen cover, prose, and
compact split panes. The supplied Volume 13 EPUB remained byte-for-byte unchanged.

Evidence: `artifacts/epub-layout-native/report.json` and adjacent screenshots.
The native harness activates and normalizes only its owned window after macOS
fullscreen transitions. Pinch uses the existing egui zoom gesture input; no
physical trackpad gesture was automated. This remains a focused egui preview,
not full release acceptance or GPUI migration completion.

Preview executable SHA-256: `e9af48eab46fea1e39cdcb71cd366e623ebdd6764690d2aff92d28df1477647d`

## EPUB reading layout and keyboard access — 2026-11-14

Updated the separately signed `dist/Polymath-Egui-Preview.app` with a centered
reading column, viewport-fitted cover, independently scrolling wrapped contents,
compact navigation, section progress and keyboard help. UI UX Pro Max and Taste
Design guidance was applied within the existing native theme and controls.

`./packaging/verify.sh quick`, the offline release-profile preview build and deep
strict code-signature verification passed. `tests/android_epub_native.py` passed
all 13 focused native checks against this signed executable. Actual key events
verified arrows, Page Up/Down, Space/Shift+Space, Home/End, C, F6, Enter and leaving
the reading area with Tab. Wheel scrolling, independent contents scrolling,
Settings shortcut isolation and narrow split-pane behavior passed. Existing EPUB
and Android disconnected-state regressions also passed.

Inspected the supplied Volume 13 cover and prose in dark/light appearances, plus
the narrow split view. The supplied EPUB's hash remained unchanged. Evidence and
the executable hash are in `artifacts/epub-layout-native/report.json`; screenshots
are beside it. The harness normalizes only its own window geometry using existing
Accessibility permission. No physical phone transfer or full release acceptance
is claimed; the separate GPUI migration is outside this change.

Preview executable SHA-256: `706f9db6e0916ba923f6308affc9cc9df93be5a0147f30290d03962188669d48`

## Android files and EPUB egui preview — 2026-11-14

The development preview is `dist/Polymath-Egui-Preview.app`, with bundle identifier
`local.polymath.egui-preview`. It adds an embedded Android USB browser and read-only
EPUB tabs to egui. Applications, the canonical source bundle and shared installer
were not replaced. This is a separately signed preview, not a new release version.

`./packaging/verify.sh quick` passed. Six focused Rust regressions passed: Android
worker failure/cancellation, safe filenames, refusing destination overwrites, EPUB
resource paths, spine/contents parsing and original-file preservation, plus
workspace switching with document/undo preservation. Receipts are in
`artifacts/android-epub-tests.log`. Later UI-only changes were checked in the final
native preview rather than rebuilding the full test executable again.

The preview build passed with `CARGO_BUILD_JOBS=1 cargo rustc --locked --offline
--release --bin polymath -- -C opt-level=1 -C codegen-units=8`, retaining thin LTO.
The C helper built with warnings treated as errors. Bundled libmtp/libusb loading,
EPUB Viewer metadata, license notices and deep strict code-signature verification
passed. The app is ad-hoc signed, not notarized.

`tests/android_epub_native.py` passed all seven focused checks against the signed
preview: Android disconnected discovery, EPUB chapter/contents navigation,
tab identity/theme/original preservation, EPUB 2 NCX navigation, encrypted chapter
rejection, restoration of an open EPUB tab, and Settings opening the embedded
Android workspace. Light and dark screenshots were inspected; the initial
unpainted light backgrounds were fixed and rechecked. The report, executable hash,
synthetic books and screenshots are in `artifacts/android-epub-native/`.

Physical USB transfers were **not tested**, at the user's request. Android copies
individual files; it does not yet copy folder trees. EPUB is a simplified reflowed
reader, without publisher CSS, fixed-layout SVG chapters or DRM support; see
[Reader](READER.md) for the complete scope. This focused validation does not imply
full application release acceptance or completion of the separate GPUI migration.

Preview executable SHA-256: `612f2bd401798283495ff9e590bd039f767995e7efa1ba18eab03106c00ab214`

## Installed Polymath 0.8.4 — 2026-11-08

Version 0.8.4 build 62 is installed in Applications and the shared DMG. The optional
Pocket voice is now **Raphael (Pocket Fast)**. This is a name change only: audio,
engine settings, model weights and private embedding paths are unchanged.

Quick checks and the full signed release pipeline passed. Separate native launches
with isolated preferences verified that `Samantha (Pocket Fast)` migrates to
`Raphael (Pocket Fast)`, while `Samantha (English (US))` stays unchanged. No speech
was generated for this rename check. Receipts: `target/voice-rename-qa/`.

The previous installed app and helpers exited normally before replacement. The
new app launched with a visible window and the saved Raphael selection. Installed
and canonical app hashes match; both current DMG copies match. Deep signature and
DMG verification passed. Superseded app and temporary installer copies were removed;
preferences were backed up and private voice files were preserved.

Installed executable SHA-256: `4516726e76a03ca5263f00e258eb9de802452667ee51b1f58db5eb9bc027a46a`

DMG SHA-256: `b37e57bcc37c00013476b287df543b7cb98cbf2af3b1868a2e83640ef8d7ee97`

## Previous Polymath 0.8.3 validation, 2026-11-08

Version 0.8.3 build 61 is installed in Applications, and the saved reading voice is **Samantha (Pocket Fast)**. Reader and global read-aloud share this choice. The existing LuxTTS and trained Qwen profiles remain available. Pocket is currently a reference-conditioned clone, not a fine-tuned replacement of equivalent voice quality.

The on-demand native runtime streams into AVAudioEngine with a two-second source-PCM queue and pitch-preserving 0.85× playback. The signed helper passed normal completion, Stop, owner exit and cancellation-during-startup checks, reaping its runtime each time. Signed helper timings were 0.7421 seconds on the first launch and 0.2481/0.2261 seconds on subsequent launches under concurrent QA load. No universal sub-0.7-second promise is made.

Actual installed-app Control+Option+R selection checks reached playback state in 0.8237 and 0.1950 seconds. These include shortcut/selection/app overhead but are not microphone measurements of audible onset. The staged files and helper disappeared after completion. The second check initially used an immediate broad file assertion between sequential unlinks; checking the exact request files after cleanup confirmed removal. Receipts are in `target/pocket-speech-qa/`.

The full signed release pipeline passed document/editor, Reader routing, normal Finder reopening, background services, speech supervisor and speech-panel checks. Rust incremental checks, formatting, signature verification and DMG verification passed. The installed bundle, canonical dist bundle and shared DMG were updated; the superseded app and temporary candidate were removed. Private voice embeddings and gated weights stay outside the installer.

Installed executable SHA-256: `288e3e3fba7841208d8c315421705ab9f5fed4982796602cfe146af5a972e2b2`

DMG SHA-256: `ac8445b27870d54d6c7b5824c0f2ed5aeb2a1ff82cab7552a5a15dc77ac2aba1`

## Previous Polymath 0.8.2 validation, 2026-11-08

Version 0.8.2 build 60 is installed in Applications. Read-aloud now uses a nonactivating bottom-right panel with preparation feedback, voice name, elapsed time and Stop. Cloned speech displays a waveform calculated from the generated audio, without system audio recording or another permission. Reduce Motion uses a static waveform. Focused native captures cover preparing, speaking, reduced-motion and error states; Stop hides the panel and cancels playback. System voices show activity rather than a measured audio waveform.

Normal-launch testing reproduced the invisible-window failure in 0.8.1 and verified repeated Finder reopening in 0.8.2 without agent control. The installed-app acceptance test also clicked the actual Dock icon and verified a visible main window. With that window closed, Control+Option+R showed the panel and started an observed afplay process using the trained voice. Repeating the shortcut produced only one generation; Stop removed both the player and panel. Normal UI Quit stopped the speech runtime. The receipt and playing-panel capture are in `~/Desktop/Samantha Voice Clips/Training/`.

Speech generation now selects the trained cache before engine startup, wakes the UI when its worker completes, ignores identical active requests and removes staged text on early cancellation. Local model generation still takes time; preparation feedback does not imply instant playback. The engine supervisor checks its own loopback listener during shutdown and terminates only its owned runtime process group within the app's shutdown grace period. Owner exit, termination and a deliberately slow listener shutdown passed integration tests while unrelated processes remained alive.

Quick checks and the signed release pipeline passed, including document/editor, background, normal-reopen, speech-supervisor and read-aloud panel checks. Optional broad screenshots were disabled; focused panel captures were inspected. Deep signatures and DMG verification passed. Applications, canonical dist and the shared installer contain the verified release; temporary candidates and the replaced app were removed. Existing preferences, documents, voice profiles and model caches were preserved.

Installed executable SHA-256: `b068c37ccce352a23141cc80034bd3b7075fe21e25211b365ab4c3287d1a7edf`

DMG SHA-256: `74f06215770ac5e353018375a114b50252a6241142432cb207a430ba434770c2`

## Previous Polymath 0.8.1 validation, 2026-11-08

Version 0.8.1 build 59 is installed in Applications. Imported fine-tuned Qwen 0.6B profiles use a private, offline cache selected by their local manifest, while keeping a standard Qwen profile in the bundled engine API. The importer validates all model-file SHA-256 values. The original downloaded model and the reference-only Qwen and Lux profiles remain intact. The aligned read-aloud card from 0.7.9 is retained.

A native speech supervisor now owns a dedicated runtime process group from launch. It handles app exit even before Python finishes importing, fixing the observed cold-start orphan race. The bundled supervisor integration check passed for owner exit and direct termination, including removal of a grandchild while an unrelated process remained alive. This check is now part of the release pipeline. The final native suite also left no speech runtime behind after its early Voice-settings close.

Quick checks, formatting, signed native document/editor tests, close/Finder/Control-R/background-helper checks, deep signatures and DMG checksum verification passed. The final release reused the compiled Rust binary after the packaging-only supervisor correction. Optional broad screenshots were disabled; the unchanged voice-card layout has the focused light/dark captures documented in 0.7.9. Canonical dist and shared installers match, and the temporary candidate and superseded installed app were removed.

The owner-authorized voice dataset contains 360 segments / 20m14.51s from 312 source passages, split by scene into 329 training, 22 validation and 9 test examples. Ten LoRA epochs completed on server 230's available Ada GPU capacity. Final held-out loss was 9.2285; a 0.15 adapter mix was selected after novel-sentence comparisons, and the unstable 0.5 mix was excluded. The three-sentence speaker-similarity difference against the reference-only baseline was small (0.6969 versus 0.6947), so no broad subjective improvement is claimed.

The final fused Mac sample produced 8.96 seconds of audio and transcribed exactly with local Whisper; its mean speaker similarity was 0.7424 to six references. A repeated cold request took 82.53 seconds during compilation, with sampled process RSS 724.4 MiB, excluding Metal allocations. Model plus codec remains about 2.4 GB; training does not shrink it. The model was loaded from the isolated cache with Hugging Face networking disabled and unloaded on shutdown. The Windows-format model matches the independently fused server file byte for byte and generated speech with the included runner on Linux/CUDA. The Windows .bat setup pins a different Torch version and has not been executed on Windows; this export is a voice/model pack, not an EXE of Polymath.

Training peak PyTorch allocation was 2741.2 MiB; fused playback peak was 2720.4 MiB. Own bounded jobs finished, and server 230's prior GPU usage returned to 12751 / 9430 MiB with 32 GiB free disk. No existing services were stopped or GPU memory cleared; server 225 was unchanged. Training provenance, receipts, source passages, comparisons, Mac/Windows packs, adapter archive and checksums are in `~/Desktop/Samantha Voice Clips/`.

The initial global `Control+Option+R` check generated the expected paragraph through the trained Qwen cache with the main window closed, then checked engine shutdown. That test observed generation completion rather than asserting the audio-player process; the 0.8.2 follow-up strengthens this acceptance check. The saved narration preference selects `Samantha (Trained)`. The original receipt is retained as `~/Desktop/Samantha Voice Clips/Training/native-readaloud-receipt-0.8.1.json`.

Installed executable SHA-256: `6d15a78d97d388435409fa905fb58d2f173c3888a42bc6ed0302041c9f4a03a3`

DMG SHA-256: `be3e5a2094b3093e0b14a6da6dfd3e73f517322ee50bb84558852914257a2e73`

## Previous Polymath 0.7.9 validation — 2026-11-08

The read-aloud card now aligns visible labels above its voice selector and text field. The selector fills the card width, truncates long names with the full value on hover, and exposes its label to accessibility. Native-voice pace uses the same left edge. PDF and typed-text playback actions use consistent compact buttons, with PDF availability beside its action. The selected cloned voice and speech behavior are unchanged.

Quick checks and the signed release pipeline passed. The first broad screenshot pass timed out capturing an unrelated presentation full-screen view; the functional native suite was rerun with optional screenshots disabled and passed, along with background-helper and Finder/Control-R checks. Focused signed-app screenshots of the scrolled read-aloud card were inspected in light and dark mode at `target/readaloud-qa/readaloud-light.png` and `readaloud-dark.png`. Both show aligned, unclipped fields and actions. Deep signatures and the DMG checksum passed. Version 0.7.9 build 57 is installed in Applications; the current dist and shared installers were replaced and temporary candidates removed.

Installed executable SHA-256: `1e96f6399cb604ba7286afe1354a50c71974f546ebe5d63d9a27b5f5d9b04c23`

DMG SHA-256: `3771887cabafaeb85a80d1d1ba9af59cc03812fe54562f3ecf8f3b404994954f`

## Previous Polymath 0.7.8 validation — 2026-11-08

The Samantha film-audio collection now has 312 screenplay-and-subtitle-matched passages, totaling 20m36s of caption-timed speech, with individual WAV files, timestamps and transcripts in `~/Desktop/Samantha Voice Clips/Samantha passages`. The complete listening archive is 21m38s with short gaps. This is a dataset archive; the active voice profile uses one clean 12.3-second reference and has not been trained on the full archive. Automated labeling can miss or misassign passages, so review clips before reuse.

The saved `Samantha (Her 2013)` profile uses local Qwen3-TTS 0.6B with the tested 12-second reference; the older LuxTTS profile remains as a backup. A second 21-second reference was tested. With the same output sentence, Qwen 12-second and 21-second references had mean speaker-embedding similarities of 0.714 and 0.677 to the existing six film samples, versus 0.567 for LuxTTS. Whisper transcribed the Qwen output exactly. The Qwen 12-second preview is in the Desktop collection. Generation took about 46.5 seconds for 9.1 seconds of audio in this local test, so longer passages can take time. The 2.4 GB Qwen model stays in Application Support, outside the DMG.

`./packaging/verify.sh quick` passed. The signed release candidate passed native document/editor checks, window close and Finder reopen, global `⌃R`, background-helper shutdown, deep code-signature verification and DMG checksum verification. `/Applications/Polymath.app` is 0.7.8 build 56 and launched with both global helpers. The installed executable matches the signed candidate. The canonical `dist/Polymath.dmg` and shared installer match. Temporary candidate app and DMG were removed after installation.

Installed executable SHA-256: `6b08a71c059e764a5c888be05a6335ab3102d4682e3716fac492e6577995cc13`

DMG SHA-256: `ee5a0f174896dc48f6213da82fca16cf42f37ab9d95502318dffa9a2858950fa`

## Previous Polymath 0.7.7 validation — 2026-11-07

Finder document-open events now restore the main window when Polymath remains active in the menu bar. The Reader shortcut defaults to global `⌃R` and can still be changed in Settings → Shortcuts. The macOS clipboard helper registers that shortcut, activates Polymath, opens Reader, and focuses its window.

`./packaging/verify.sh quick` passed. The release build and signed native smoke test passed. The background smoke test sent a Finder-style open event to the exact hidden app process, then exercised global `⌃R`; both restored the window. Swift type checking passed with existing deprecation warnings. The signed 0.7.7 build 55 is installed at `/Applications/Polymath.app`, running with its dictation and clipboard helpers. A live `⌃R` press from another app focused the Reader window. The installed and dist executable hashes match, strict deep code signatures pass, and `hdiutil verify` passes for the canonical DMG. Both installer copies have the same hash.

The local Samantha voice profile was rebuilt from six shorter samples with matching transcripts after a speaker scan found mixed-speaker boundaries in two earlier samples. The exported Desktop collection contains 129 speaker-screened passages from the provided movie, including short and long turns. A second pass found no strong speaker mismatch within those exports. The voice preview generated successfully with the corrected profile. Automated speaker matching cannot certify every audible moment; individual clips should be listened to before reuse.

Installed executable SHA-256: `107a3583047835873ff02738d421bb372d56c5abdfe1aa5c1cea7e7852cdacb9`

DMG SHA-256: `522fe373b8319f59722105037231d876346d47c4d17cf77801cd9dd42f4384d4`

## Previous Polymath 0.7.6 validation — 2026-11-06

Settings → Shortcuts now has a saved **Open Reader** key, defaulting to `⌘R` while Polymath is focused. `⌘1` remains an alternate Reader key. The change control records a new modifier-and-letter shortcut, keeps common editing keys reserved, and rejects conflicts with Clipboard History and Read Aloud. Escape cancels recording without closing Settings. Changing pages or closing Settings ends recording.

The locked offline one-job release build, signed-app `tests/native_smoke.py` and `tests/background_smoke.py` passed. The focused `tests::reader_shortcut_uses_saved_key_and_releases_previous_key` and `settings::format_tests::reader_shortcut_keeps_common_edit_keys_available` regressions passed in the app test binary. The light Settings capture was inspected: Open Reader shows `⌘R` and its Change control, with the other shortcut cards aligned below it. A live `⌘R` keypress moved the installed app from Home to Reader. Strict deep signatures passed for the installed and dist bundles; `hdiutil verify` passed for the DMG. `/Applications/Polymath.app` is version 0.7.6 build 54 and is running with both menu bar helpers. The superseded 0.7.5 app was removed after the new app launched successfully.

`packaging/verify.sh` now provides lint, quick incremental check, one exact app test, debug visual QA, and signed release-candidate tiers. Its lint and focused test modes passed; the release-tier commands passed individually during packaging. This run took longer because the prior `cargo clean` had removed the shared cache and the first `cargo test` command unnecessarily compiled integration targets. The cache is retained for future edits; its size after the release and focused test is about 2.3 GiB, with 51 GiB free on the data volume.

Installed executable SHA-256: `4efaf35b6cfa9d87dada3988abd0b07879cc74c1fcc5c789901308d82020ca95`

DMG SHA-256: `e6f3692b73258a65b7783e2b5c8312be2cf79043e56abfa62f1b6953f49ef2d1`

## Previous Polymath 0.7.5 validation — 2026-11-06

Markdown Reader now offers a visible **Read aloud** control, a **Read paragraph aloud** context action, and a floating Stop control while speaking. The Reader speaks rendered Markdown text. Settings → Shortcuts also includes a configurable global **Read selection aloud** key, defaulting to `⌃⌥R`. The menu bar helper reads selected text from the focused Mac app while Polymath's main window is closed; its clipboard fallback restores the previous clipboard contents. The helper stays available even when clipboard capture is disabled, and Settings rejects a shortcut that conflicts with Clipboard History.

The focused Markdown rendering test, Swift helper self-tests, and live shortcut registration passed. The locked offline one-job release build, `tests/native_smoke.py`, and `tests/background_smoke.py` passed against the final signed bundle. Native screenshots were inspected for the full-width Markdown toolbar and Settings shortcut card. Strict deep signatures passed for the installed and dist bundles, and `hdiutil verify` passed for the DMG. `/Applications/Polymath.app` is version 0.7.5 build 53, running with its dictation helper and the clipboard/read-aloud helper; both DMG copies match. The superseded 0.7.4 app was removed after the new app launched successfully. `cargo clean` removed 55,032 disposable files (16.7 GiB logical), increasing free space from 39 GiB to 54 GiB. The installed app, source and current installers remain available.

Installed executable SHA-256: `a4da996bd012c353d341931a2f6a4204859f5069a953dab25309745467155387`

DMG SHA-256: `53b58ffac9caa7e6c023e486387bcde7c944c79aee47a2cf9b17988113824e21`

## Previous Polymath 0.7.4 validation — 2026-11-06

Video Studio now has a visible Play/Pause button and a full-width seek bar below the enlarged frame. Playback renders disposable 30-second local preview sections with the cut's video, source/added audio, timed titles and basic transitions; paused playback holds its position. Reader video fills the screen in full-screen mode. Its bottom controls appear on entry and during pointer activity, then hide after two seconds of inactivity. Finder/Dock reopening restores the main window after the red close button leaves clipboard and dictation running in the background.

The locked offline one-job release build, Rust formatting/check, Python syntax and whitespace checks passed. The final signed app passed `tests/video_editor_e2e.py`: preview progression and pause, muted source and added soundtrack in preview, transition/title output, split/delete, MP4 and M4A export, unchanged source hashes and temporary preview cleanup. Its native capture confirms the Play button and full-width seek bar. The Reader full-screen captures confirmed controls visible on entry and hidden while idle. `tests/background_smoke.py` passed native hide, Finder reopen, and clean shutdown of both shortcut helpers. Strict deep code-signature checks passed for the staged, dist and installed bundles; `hdiutil verify` passed for the DMG.

In the final synthetic video run, main-process RSS was 172.2 MiB at startup, 291.8 MiB before closing the cut and 289.4 MiB afterward; two further open/close cycles ended at 289.4 MiB. This shows no accumulation over those cycles, though it is not a peak-memory bound for large media. `/Applications/Polymath.app` is version 0.7.4 build 52 and is running with its clipboard and dictation helpers and an on-screen Reader window. The installed executable matches the tested signed bundle; the dist and shared installer DMGs match. The old 0.7.3 app bundles were removed. `cargo clean` removed 13,268 disposable build files (4.4 GiB); free space after cleanup is 54 GiB.

Installed executable SHA-256: `7af3fe7d953bc3f21a602e2edf2954d378e2f217319836552a5406176ad65667`

DMG SHA-256: `3ad96560a652c5060b7f73d822d6ff5066619c7bdcbe90a034d195ec74024c90`

## Previous Polymath 0.7.3 validation — 2026-11-06

Video Studio now has Rust-native panels for seven basic clip-boundary transitions and timed text overlays. Its existing local FFmpeg export path renders these into MP4; it does not bundle OpenShot or add a Qt/Python runtime. The timeline includes a title lane, clickable transition boundaries, a clearer draggable seek bar, 10-second Left/Right seeking, a larger preview, and aligned split/delete/zoom controls. **Close video** clears the cut, its output path, audio, effects and preview textures; **Delete segment** still leaves source audio available for M4A export.

The locked offline one-job optimized build and signed bundle passed. The signed-app `tests/video_editor_e2e.py` passed twice with synthetic video and audio: trim, reorder, dissolve output duration and blended frame, rendered title pixels, split/delete, MP4 and audio-only M4A exports, source hashes, Recent registration and close/reset. The first native capture exposed a horizontal-layout error in the Text inspector; it was fixed, rebuilt and the second capture confirmed the frame, title and inspector align inside the window. `tests/background_smoke.py` passed window hide/restore and shutdown of both helpers. Rust formatting, Python syntax and `git diff --check` passed; `codesign --verify --strict --deep` passed for staged and installed apps, and `hdiutil verify` passed for the DMG.

Measured main-process RSS in the final signed-app run was 167.5 MiB immediately before closing a video and 165.0 MiB afterward, a 2.4 MiB decrease. After two more open/close cycles, post-close RSS was 106.9 and 84.3 MiB. macOS can retain or reclaim allocator and graphics caches independently of the editor; the repeated cycles showed no accumulating RSS. The editor drops clip thumbnails, preview textures, audio, transition and title state on close. These measurements are from a synthetic 960 × 540 two-clip cut, not a peak-memory bound for large media.

`/Applications/Polymath.app` is version 0.7.3 build 51 and is running with its dictation and clipboard helpers. The installed executable matches the tested signed bundle. The shared and dist installer copies have the same SHA-256. The temporary OpenShot reference checkout and superseded 0.7.2 app bundle were removed; `cargo clean` removed 6,335 disposable build files (2.3 GiB logical). Filesystem free space after cleanup is 55 GiB. The installed app, source and current DMGs remain available.

Installed executable SHA-256: `439d5ed3fb2afe851b1e999eb04d1dd9a4c520ed3988e4115c31b85bd0ad8127`

DMG SHA-256: `4460f19b44bd635ab2142bcec3f7d12429873be2f807b5b6e1554918360af7c8`

## Previous Polymath 0.7.2 validation — 2026-11-06

Video Studio now shows sound from imported videos in a selectable Source audio lane and added sound in a separate Added audio lane. The playhead time includes hundredths of a second. **Split at playhead** partitions a selected video or audio segment; splitting video also partitions its linked source sound. **Delete segment** removes the selected part without touching the source file. Removing every video segment retains audio, and audio-only cuts export as M4A. The video export path normalizes audio timestamps after mixing.

The four focused pipeline tests passed. `tests/video_editor_e2e.py` passed against the debug executable and signed release bundle with synthetic video and audio: trim, reorder, split, delete, source-audio alignment, MP4 and M4A export, usable mixed sound, unchanged source hashes and Recent registration. Its native timeline capture was inspected. `tests/native_smoke.py` passed Reader and editor routing, document previews and save/reopen. `tests/background_smoke.py` passed window hide/restore and helper shutdown. The locked offline single-job release build, formatting, Python and shell syntax, `git diff --check`, strict deep signing for the installed app, and DMG verification passed.

`/Applications/Polymath.app` is version 0.7.2 build 50, running with one main process and its dictation and clipboard helpers. The installed executable matches the tested signed bundle. `dist/Polymath.dmg` and `../installers/Polymath.dmg` have the same SHA-256. The previous Applications bundle was moved to Trash. `cargo clean` removed 68,483 disposable build files (31.2 GiB logical); filesystem free space increased from 24 GiB to 51 GiB. The installed app, source and installers remain available. A future source build will recreate the Cargo cache.

Installed executable SHA-256: `aea1bdc937c2be650f7e5ae62bb0993bd92d67dac0ea9231c713791243fb2a26`

DMG SHA-256: `152c8e0b45b2779d6649ee67789efc4b0d2aaf6dd95dfcb6202d4dce0ec19d2f`

## Previous Polymath 0.7.1 validation — 2026-11-06

Video Studio now maps a horizontal two-finger swipe over the timeline to the playhead and updates its current/total time; the ruler remains clickable and draggable. Its header has **Close video/clip**. Writer, Sheets and Slides file tabs now offer a discard confirmation for unsaved work, including a spreadsheet cell still being edited; PDF Tools has **Close PDF**. Files & privacy has a Mac-only button to open the separately installed Android File Transfer app. The installed Google agent was running, but no Android device was connected, so automatic device-window opening and drag and drop were not exercised. A read-only `sfltool` check unexpectedly requested macOS authorization; it was canceled, and no system permission or login setting was changed.

All 72 application tests passed before a small extra spreadsheet close guard; the focused editor safety test passed again afterward. The locked, offline, one-job release build passed. The signed 0.7.1 bundle passed `tests/native_smoke.py` for Reader previews and editors, `tests/background_smoke.py` for window hide/restore/Quit and helper shutdown, and `tests/video_editor_e2e.py` for trim, reorder, audio handling, export, Recent and untouched source files. The timeline capture was inspected. Strict deep signatures passed for the staged, `dist` and installed bundles. `hdiutil verify` passed for the DMG; both installer copies have the same SHA-256. `/Applications/Polymath.app` is 0.7.1 build 49, launched with one main process and two background helpers; its executable matches `dist`. The real trackpad gesture still needs a hand test on the Mac. The version rollover rule is in [Releases](RELEASES.md); the already installed 0.6.10 build 48 remains labeled as it was actually shipped.

Installed executable SHA-256: `4917c5dd1d9b00d52fe4f19e345cfc2a6459466dcce6c7268b9efbbb5bb98c8c`

DMG SHA-256: `55f7e72153a2ded5fb07716cc7f433ea339c6381cdc8ac82a016650d96a2b457`

## Previous Polymath 0.6.10 validation

The Whiteboard toolbar labels now share the icon row's height, and its 1,000-point-width layout keeps the size value on that row. Select-drag on empty canvas draws a visible box and selects fully enclosed objects. The selected group can move, nudge, duplicate, come to the front, delete and undo. Reader opens Markdown as a formatted, read-only page with a source toggle. Search switches to line-numbered source. The clipboard helper uses a Polymath-specific menu bar mark derived from the app emblem. Its menu offers Read Selection Aloud and Stop Reading for selected text in other Mac apps, using the voice chosen in Polymath, including cloned voices. The project's six registered design references were consulted for the alignment, preview and icon changes. All 69 application tests passed, including new Whiteboard group selection, Markdown preview and menu-action checks; the light-theme Whiteboard group and Markdown preview screenshots were inspected. The Swift helper passed typechecking.

The locked, offline, one-job release build passed. The signed 0.6.10 app passed `tests/native_smoke.py` for reader previews, editors, media, save/reopen and Markdown rendering, and `tests/background_smoke.py` for window hide, restore and helper shutdown. The final light-theme Home and Markdown captures were inspected; the Home library welcome card now uses the light palette. Strict deep signatures passed for the staged, `dist` and installed bundles. `hdiutil verify` passed for the DMG. `/Applications/Polymath.app` is 0.6.10 build 48 and launched with one main process and two background helpers. The installed and `dist` executables match, as do both installer DMGs. Live cross-app selection reading in Codex and real cloned-voice generation were not exercised by these automated checks; the native helper compiles and the event/narration path has focused tests.

Installed executable SHA-256: `4d161bfe5b5dac4d081983f2ae2473da6c83f71a9485949452fef6074d17aa7b`

DMG SHA-256: `206c5ed18b5dbd4d262fbdb8209cfce3e36aa9f40937d50301adfd8b84268eee`

## Previous Polymath 0.6.9 validation

The shared top bar now labels the file action **Open** and leaves Light/Dark selection in Settings → Appearance. The sun/moon shortcut was removed from the top bar. All 65 application tests passed, including an accessibility-tree check that the old theme button is absent and Settings can select Dark and Light. Rust formatting, Python syntax and `git diff --check` passed. The separate `tests/home_ui.rs` suite currently has six failures in Home layout/control tests; its renderer was not changed in this pass, and the removed obsolete theme-icon test was replaced by the application-level Settings check.

The locked offline one-job release build passed. The signed 0.6.9 bundle passed `tests/whiteboard_reopen_native.py` with an isolated profile; its native screenshot shows **Open**, the clipboard icon and Settings gear without a theme icon. `tests/background_smoke.py` passed for window close, restore, background clipboard and dictation helpers, and Quit. Strict deep signatures passed on the staged, `dist` and installed app bundles. The DMG passed `hdiutil verify`, and both installer copies have the same SHA-256. `/Applications/Polymath.app` is 0.6.9 build 47 and runs with one main process and two helpers. The installed and `dist` executables match. The previous 0.6.8 process stayed resident after normal Quit with no visible window, so it was stopped with SIGTERM before replacement. Superseded bundles, installers and the temporary build stage were moved to Trash; macOS retains their disk space until Trash is emptied.

Installed executable SHA-256: `3401121f4cb22f560adbf4dfe0fd5c6d05671fda2f4790f5b5fdbdd10ebe0401`

DMG SHA-256: `46435682d6957ee07b1d1560d59a0f6414ef2f72d297f041438c4bd2b3c7d5b8`

## Previous Polymath 0.6.8 validation

Whiteboard opens to a local board library at app start. New board uses the fresh canvas on first launch; existing boards show their names and item counts with Open and Rename actions. The editor exposes Save board (⌘S), Rename and All boards, while keeping automatic saves. The library and editor were rendered and inspected in light and dark themes at `target/native-qa/whiteboard-068/`. A two-board render caught and resolved a nested-scroll clipping error before installation. A saved-board round trip test confirms names and objects survive reopening; a separate regression confirms that malformed saved data is never overwritten. All 65 app tests passed. Rust formatting, Python syntax and `git diff --check` passed.

The one-job locked offline release build passed. The final signed bundle passed `tests/whiteboard_reopen_native.py` with two synthetic saved boards across two launches; its reopened screenshot was inspected. `tests/background_smoke.py` passed for window close, restore, background clipboard and dictation helpers, and Quit. Strict deep signatures passed on the staged, `dist` and Applications app bundles. The DMG passed `hdiutil verify`; both installer copies match. `/Applications/Polymath.app` is 0.6.8 build 46 and runs with one main process and two helpers. The installed and `dist` executables match. User board storage was not used by the native tests. Superseded app bundles, installers and temporary stages were moved to Trash for reversible cleanup; macOS retains their disk space until Trash is emptied.

Installed executable SHA-256: `ce1e9a44e59b7058c41bff32d4600e59330b5a73b541fa36e15ac83b073e40d1`

DMG SHA-256: `1277fa7214d5c4486eff06398965a0f7955305eb2bf500a94d37b6ed0a38c87a`

## Previous Polymath 0.6.7 validation

Whiteboard now lets Hand select and move the topmost object under the pointer while dragging empty canvas still pans. A selected object shows four resize corners and a rotation handle on a short stem; Shift snaps rotation to 15° steps. The ink picker offers Pencil, Pen, Marker, Brush and Highlighter, and older saved strokes reopen as Pen. The on-canvas selection controls were rendered and inspected in both themes, and the ink picker was inspected in light theme, in `target/native-qa/whiteboard-066/`. The project’s six registered design references were reviewed for this native UI change; the menu uses the app’s existing neutral surfaces and warm Whiteboard accent.

The built-in read-aloud voice default missed the installed `Samantha (English (US))` name and fell through to the first English (US) entry, `Albert`. For the same local test passage, `say -v Albert` produced 22.34 seconds of audio and Samantha produced 15.29 seconds. New installs now choose Samantha when available; the voice picker places common voices first and Settings → Voice has a saved 140–260 words/minute pace control for macOS voices. All 60 app tests passed, including the default-voice and pace bound regression checks.

The locked offline one-job release build, Rust formatting, Python syntax and `git diff --check` passed. The signed app passed `tests/background_smoke.py`, including window close, restore, clipboard and voice helper survival, and explicit Quit. The signed Voice settings screen opened in both themes and its captures were inspected in `target/native-qa/voice-067/`. Strict deep code-signature checks passed for the staged, `dist` and Applications app bundles; `hdiutil verify` passed for the DMG. `/Applications/Polymath.app` is 0.6.7 build 45 and runs with one main process and its two background helpers. The installed and `dist` executables match, as do both installer DMGs. The prior app and installer copies and temporary 0.6.6/0.6.7 staging folders were removed. This Mac's saved narration voice was changed from Albert to Samantha after the old app exited; all other preferences were preserved.

Installed executable SHA-256: `deb64fa393ea9c71fd94d4ed954654d1ae7be99630c84804e55be14aeb377b77`

DMG SHA-256: `03a99f75c4979d2b5cedb5d428a6ca684c0c0e8f42eea76c5059434b9c6bc45d`

## Previous Polymath 0.6.5 validation

The Whiteboard rail now keeps board actions in an overflow menu with inline rename, removes the repeated board-name field, and groups selected-object controls by position, size, rotation, flip, appearance and arrangement. The compact inspector fits through Arrange in a 1000 × 720 point native render; rotation uses text labels supported by the bundled font. An empty board displays quiet, temporary guidance. The implementation followed the available UI/UX Pro Max, Impeccable and Frontend Design skill guidance while retaining Polymath's existing color and native egui controls. Both light and dark selection renders were inspected in `target/native-qa/whiteboard-065/`. All eight Whiteboard tests passed, including keyboard interaction with board renaming and object duplication.

All 54 app tests, the locked offline one-job release build, Rust formatting, Python syntax and `git diff --check` passed. The signed 0.6.5 app passed `tests/background_smoke.py` with an isolated profile, including window close, restore, clipboard and voice helper survival, and explicit Quit. The signed app also opened Whiteboard in both themes and its captures were inspected. Strict deep code-signature checks passed for staging, `dist` and Applications; the DMG passed `hdiutil verify`. `/Applications/Polymath.app` is 0.6.5 build 43, is running with its clipboard and dictation helpers, and has the same executable as `dist/Polymath.app`. Both installer DMGs have the same SHA-256. Superseded 0.6.4 app/DMG copies, a detached 0.6.1 bundle and the temporary 0.6.5 staging folder were removed.

Installed executable SHA-256: `3960ebc6fa9e393911f847f2b7b9e4d586c60d463122f6ccbb2003376e187fa5`

DMG SHA-256: `262051da83d146f9994f536afef551e72ba089b793938fa63018f6c4c4acbf2a`

## Previous 0.6.4 validation

Whiteboard now offers 16 shapes in a compact four-column picker: basic geometry, arrows, a curve, star and callout. Shift constrains proportions or snaps lines to 45° angles; arrow keys nudge the selected object by one point, or ten with Shift. Saved shapes retain their prior serialization names. The shape geometry, picker, hit testing and SVG/PNG export were checked with six focused Whiteboard tests, including keyboard interaction in both light and dark themes. Native picker captures were inspected at the app's minimum window size.

Closing the window while the clipboard or global dictation service is active now hides Polymath's window and switches it out of the Dock. The menu bar service keeps both shortcuts alive. Reopening the window returns Polymath to the Dock. Explicit Quit still stops the helpers; this separate close path is checked by `tests/background_smoke.py` against native macOS window visibility and activation policy.

The signed release bundle passed `tests/background_smoke.py` twice, confirming that close removes the native window and Dock presence, restore shows the window again, and Quit stops both helpers. An isolated signed-app run loaded a 16-shape board and captured it in both themes. The one-job locked offline release build, `cargo fmt --all -- --check`, Python syntax check and `git diff --check` passed. The signed bundle and installed app passed strict deep code-signature verification. The DMG passed `hdiutil verify`, and both installer copies have the same SHA-256. `/Applications/Polymath.app` is 0.6.4 build 42; its executable matches `dist/Polymath.app`. No older Polymath process was running at replacement time. The installed copy launched with one main process and its two background helpers.

Installed executable SHA-256: `c71c852a84f8c1aeabe92db3c0f23fa7f21d22ecf7708df2cfb8229438b6a10c`

DMG SHA-256: `0703f5db3c37b85ccb0a6d66dab9c6ed4d7af1416b31474bed0c99531bbfdcfc`

## Previous Polymath 0.6.3 validation — 2026-11-05

Closing the main window now uses native macOS app hide while the clipboard or voice shortcut service is active. Reopening from the menu bar restores the window without leaving Polymath in front of a black desktop. Explicit Quit stops both background helpers. The close/restore/Quit regression in `tests/background_smoke.py` passed twice against the signed 0.6.3 bundle, including native hidden-state checks. With an isolated test profile, hidden CPU stayed at 0.0%; main-process RSS fell from 184,240 KiB after 3 seconds to 157,424 KiB after a further 30 seconds. Quit returned exit code 0. This short sample found no memory growth; it does not measure long sessions with many open documents.

`cargo fmt --all -- --check`, `git diff --check`, Python syntax checks, the locked offline Rust check, the native-close unit test and optimized release build passed. The signed bundle and installed app passed strict deep code-signature verification. The DMG passed `hdiutil verify`, and both installer copies have the same SHA-256. `/Applications/Polymath.app` is 0.6.3 build 41; its executable matches `dist/Polymath.app`. No older Polymath process was running at replacement time, and temporary copies of the prior app and DMG were removed. The installed Applications copy launched with one main process and its two background helpers.

Installed executable SHA-256: `4678b80eaabe12d34e5791d0d7fd5c31a5ef104115785b395a497b146076088e`

DMG SHA-256: `3fbdabeaca29f2f9ac7d8634291cae8015f0b3d04a1ac100d66d8cb3c9b05784`

## Previous Polymath 0.6.2 validation — 2026-11-04

Whiteboard now has a compact board header and grouped drawing tools, a narrower board and selection rail, clear local-save status, accessible color swatches and visible zoom controls. Home recent files and library rows use small, workspace-colored format labels instead of large outlined badges. The signed app's light and dark Whiteboard and Home captures were inspected in `target/native-qa/whiteboard-062/`.

The three Whiteboard unit tests passed. `cargo fmt --all -- --check`, `git diff --check`, the locked debug check and optimized release build passed. The staged app passed strict deep code-signature verification and the signed app launched for native screenshots. The DMG passed `hdiutil verify`, and its copy in `../installers/` has the same SHA-256. `/Applications/Polymath.app` is 0.6.2 build 40, passed strict signature verification, and its executable matches the signed staged bundle. An earlier build-folder Polymath session was left running to preserve its open work; reopen the Applications copy to use this build.

Installed executable SHA-256: `6dd5ddd24c7c0ae6725eb81d64ca1cd7a64f4e885e2f97d257b1c05a43e60251`

DMG SHA-256: `6ae40c48d438b7c6741f8d073b10f7e36ef89e62168333953531b1f182192862`

## Previous Polymath 0.6.1 validation — 2026-10-31

Reader image controls are centered beneath the canvas and no longer display a large hover hint over the buttons. The source toolbar groups its read-only details beside the tabs and aligns Find and Copy to the right. The video player reserves less vertical space for controls, allowing a larger aspect-ratio-correct stage. Synthetic image, SVG and video captures in `target/native-qa/ui-layout-final-*.png` were inspected.

`cargo fmt --all -- --check`, `git diff --check`, the one-job debug and optimized release builds passed. The signed bundle passed strict deep code-signature verification; its executable reports 0.6.1 build 39 in the generated Info.plist. The DMG passed `hdiutil verify`, and its copy in `../installers/` has the same SHA-256. After the owner quit the 0.6.0 session, `/Applications/Polymath.app` was atomically replaced with 0.6.1 build 39. The installed executable matches the signed release bundle, strict signature verification passed, and the new Applications process and its background helpers started.

Release executable SHA-256: `d6abeb78033daa0172094f82b8e0c702e7a8dd9180c42c0d06c112c84f4c81bc`

DMG SHA-256: `9ed147d46d444e99b18db137b0d5821c6301b6b593c5fe0ec0ff11c33b72f0d0`

## Previous Polymath 0.6.0 validation — 2026-10-31

The six-skill interface review now extends beyond Home and Reader video. Settings uses shorter windows for Appearance and Shortcuts; Compress has one Add files action in its empty state and explains how originals are handled; Ask Polymath shows a plain on-device status; app-owned notices, external-link prompts, and unsaved-work confirmation share a modal frame and clearer action hierarchy. The native captures in `target/native-qa/` and `target/apple-ai-qa/` were inspected after the changes.

`cargo check --locked -j 1`, the one-job optimized release build, Rust formatting, and `git diff --check` passed. The signed 0.6.0 bundle passed `tests/native_smoke.py`, including Reader and all editor routes, theme switching, save/reopen, and the unsaved-work prompt. `tests/apple_ai_native.py` passed against the signed bundle, including an on-device response and Writer insertion. Strict deep signature verification passed for the bundle and installed app. The DMG passed `hdiutil verify`; its copy in `../installers/` has the same SHA-256. `/Applications/Polymath.app` is installed and running 0.6.0 build 38; its executable matches the tested bundle. The retired 0.5.8 Applications copy was moved to Trash after replacement.

Installed executable SHA-256: `3d6a25e7a9f9b262a52b1b372cbb4d87a8a81fde1d3b9676fa984ae7e091b952`

DMG SHA-256: `7ee0783f5b74093a2b0a6ce035206082f4ad2b046cd8690f032da71c581fa0a8`

## Previous Polymath 0.5.8 validation — 2026-10-31

Settings now has a dimmed backdrop, a clearer navigation rail, bounded content and separate Read aloud and Dictation sections. Opening Voice or switching sections starts at the top, with the Create a voice form visible. The Voicebox 0.5.0 local server is bundled as `PolymathVoicebox`; Polymath starts it on demand, owns its lifecycle, and stores profiles and model weights in `~/Library/Application Support/Polymath/Voicebox`. Voice cloning, saved voice selection and text to speech are available inside Polymath without launching a separate Voicebox app. English cloning uses LuxTTS; the first playback downloads about 1.4 GB of weights, then generation runs locally. A real synthetic 10-second sample was uploaded to the pinned server, and LuxTTS generated a WAV file. Multilingual Chatterbox cloning has not had a live generation check.

All 46 app unit tests passed, including the local Voicebox API mock. `cargo check --locked`, the one-job optimized release build, Rust formatting, Python syntax and `git diff --check` passed. The signed 0.5.8 app passed `tests/native_smoke.py`; light and dark Settings captures were inspected. A separate fresh-app check confirmed that the bundled engine reached Ready and the Voice page remained at the top. Strict deep code-signature verification passed for the bundle and installed app. `hdiutil verify` passed for `dist/Polymath.dmg`, and the shared `../installers/Polymath.dmg` has the same SHA-256. The older `tests/home_ui.rs` integration selectors still fail after the earlier Home redesign; the native Home regression passed.

`/Applications/Polymath.app` contains 0.5.8 build 36 and matches the tested bundle. The prior 0.5.7 process did not exit on a normal quit request, so it was left running to preserve any open work. Quit that process and reopen Polymath to use 0.5.8. Its retired bundle in Library Caches is removed automatically when the old process exits.

Installed executable SHA-256: `981a408b57f1e5b09377c7ec37d5e349130ab1ff0e8b32f67092ec097350a830`

Bundled Voicebox server SHA-256: `c8e7fd28b0177ad2c0bd9feb8de5f5415f73fbf3588afedd0f03a0621263967a`

DMG SHA-256: `c9cf0ba60ad90f7f40ee74fde21d05a012b3e951d547724d8c171aafa28a538d`

## Previous Polymath 0.5.7 validation — 2026-10-31

Reader presentation previews now expose **Present** and support F5 from the first slide or Shift+F5 from the previewed slide. The Slides show fills the screen without Polymath's top bar or file tabs; Escape returns to the editor. Voice settings now connects to a separately running local Voicebox app, creates a cloned profile from an audio sample and its transcript, lists Voicebox profiles alongside macOS voices, and speaks selected PDF text, a PDF from the current page, or pasted text with the chosen voice. Stop removes Polymath's temporary narration text and playback audio. Voicebox is not bundled; no Voicebox app or model is installed on this Mac, so live clone quality and microphone sample capture were not verified.

All 46 Rust app tests passed, including a local mock of Voicebox profile creation, sample upload, generation polling and WAV export. `cargo check --locked --offline`, the one-job optimized release build, Rust formatting, Python syntax, and `git diff --check` passed. The signed 0.5.7 bundle passed `tests/native_smoke.py`, including Reader-to-full-screen PPT presentation and a screenshot of the show, and `tests/background_smoke.py`, including the voice shortcut while the main window is closed. The new Reader PPT control and full-screen screenshot were inspected. Strict deep code-signature verification and `hdiutil verify` passed. `/Applications/Polymath.app` and `../installers/Polymath.dmg` are 0.5.7 build 35; Spotlight finds only the Applications copy. The previous 0.5.5 process was left running to preserve open work. Quit it and reopen Polymath to use 0.5.7; its retired bundle in Library Caches is removed when that process exits.

Installed executable SHA-256: `cdad639cc8e00a9af91573655672aa16a5ebdc53fdadd454cde4e660c85f3f66`

DMG SHA-256: `71c079c7a516480215053a7c0cd434dadcf9559b6c0f183944b29bc88e242d6`

## Previous Polymath 0.5.5 validation — 2026-10-31

Home now uses a functional opening panel, a compact launcher for all workspaces and utilities, and a file library that appears much sooner in the page. The launcher fills its final row; Continue working adapts to one, two or three recent files. Light and dark empty and populated Home screenshots were inspected using only a synthetic Markdown file. The UI/UX Pro Max accessibility, hierarchy, contrast and reduced-motion guidance was applied to the native egui implementation.

`cargo check --locked`, the one-job optimized release build, Rust formatting, Python syntax and whitespace checks passed. The signed 0.5.5 bundle passed `tests/native_smoke.py`, including light and dark captures of Home, Settings, Reader, source, image, audio, video, PDF Tools, Writer, Sheets and Slides. The bundle passed strict deep code-signature verification. The DMG passed `hdiutil verify`; the shared installer has identical bytes. `/Applications/Polymath.app` is installed and running 0.5.5 build 33; its executable matches the tested bundle. Spotlight lists only the Applications copy.

Installed executable SHA-256: `642d9a2fa6df63df21963b4e5fe664fa28ab8b42c7933c49db4f4876bb415455`

DMG SHA-256: `9a4488cb8c7a423d239e785f3350d1b78b9ab903f6915185eb6add987c822e0f`

## Previous Polymath 0.5.4 validation — 2026-10-30

Applied the local UI/UX Pro Max review to the native app while retaining the existing Polymath design contract. The Reader video stage now reserves enough height for the full transport, playback speed, volume and full-screen row in the first viewport. Compress accent buttons and Settings → Info & defaults use contrasting text in both themes; the dark-theme action contrast changed from 1.79:1 to 11.73:1 for Compress and from 2.05:1 to 10.24:1 for the default-app action. The supported-format search has a taller field and a message when a query has no matches. The cross-page review and remaining follow-up observations are in [UI/UX Pro Max review](UI_UX_REVIEW.md).

The locked optimized build, `cargo check --locked`, Rust formatting, Python syntax, and whitespace checks passed. `tests/native_smoke.py` passed on the signed 0.5.4 bundle, including light and dark native captures of Home, Settings, Reader, source, image, audio, video, PDF Tools, Writer, Sheets and Slides. The fresh video and Compress captures and the Settings Info capture were inspected. The signed app passed strict deep code-signature verification. The DMG passed `hdiutil verify`; the shared installer has the same bytes and its SHA-256 check passes. The installed Applications copy remains 0.5.3 while its window is open; a normal quit request did not close it, so 0.5.4 has not replaced that copy.

Bundle executable SHA-256: `32bbd54a2d2339e46f5dd8646ff7c4d04a5165254f61475d40099b8ee70b98bc`

DMG SHA-256: `3837e14930e20b0438cd63bfd48df5eda561f2f9ccd607c179d3eb5691a29b23`

## Previous Polymath 0.5.3 validation — 2026-10-30

Reader, PDF Tools and Writer now expose **Ask Polymath** for selected or supplied text. It uses Apple's on-device Foundation Models framework through an on-demand signed Swift helper; Summarize, Explain, Rewrite and a custom instruction are available. The result can be copied or explicitly inserted into Writer. Source-file prefill is capped at 6,000 characters. Private Cloud Compute is unavailable in this locally signed build because no Apple PCC app entitlement is assigned; the app rejects a `pcc` request without sending text.

The signed 0.5.3 bundle passed `tests/apple_ai_native.py`: synthetic text produced an on-device response, a cloud request was rejected, Writer insertion and save succeeded, Reader source prefill worked, and switching to PDF Tools did not reuse stale Reader source text. Light and dark screenshots were reviewed. All 45 Rust app tests passed. The signed bundle also passed the full `tests/native_smoke.py` and `tests/background_smoke.py` regressions. The optimized locked build, Rust formatting, Python syntax, whitespace checks and strict code-signature verification passed; the DMG passed `hdiutil verify`. `/Applications/Polymath.app` is installed and running 0.5.3 build 31; its main executable and AI helper match the tested bundle. The shared installer matches the verified DMG, and Spotlight lists only the Applications copy.

Installed executable SHA-256: `77c1a881c62cee0b7790dee15c473c712614d6a9671b694931b11a0f8ec67250`

Installed AI helper SHA-256: `c19e1da1fe766bcc30e60e2f1e13bfdd4199cf4c856a798c552a659e2ad20064`

DMG SHA-256: `0d3e0b2aabd4a6c818099e99f6f0672bd4fada5870fe7ea3fdfe8f6cd1e82d84`

## Previous Polymath 0.5.2 validation — 2026-10-30

Reader now opens two different file tabs side by side from the split icon at the right end of its tab strip. The second pane has a tab selector and close control; its divider can be dragged. Selecting that file in the main strip swaps panes. PDFs, Office previews, source, images, audio, video and archives use their existing viewers in either pane. An automation command, `app.reader.split`, selects the second tab or closes the split.

All 45 Rust app tests passed. The signed 0.5.2 bundle passed `tests/reader_split_native.py` with native captures of PDF/PDF, source/PDF, PDF/image, image/audio, audio/archive and archive/video combinations in light and dark themes. It also passed the full `tests/native_smoke.py` regression and `tests/background_smoke.py`. The optimized locked build, Rust formatting, Python syntax, whitespace checks and strict code-signature verification passed. The DMG passed `hdiutil verify`. `/Applications/Polymath.app` is installed and running 0.5.2 build 30; its executable matches the tested bundle. The shared installer matches the verified DMG, and Spotlight lists only the Applications copy.

Installed executable SHA-256: `4b635a1ccd57edcd3f9c1b20accc3f087606c661d08e2f0ef32faae417fa9412`

DMG SHA-256: `fe0f965ec9013e6d0a4b349734d08e28b1957039cb9e53b09a98d9757269cf9f`

## Previous Polymath 0.5.1 validation — 2026-10-30

Settings now has a centered, compact dialog with a clearer navigation rail, a consistent header, and tighter content panels. Info & defaults places Finder associations and the supported-format search in the first view. The source-format list keeps four readable columns. Light and dark Settings screenshots were reviewed. Clipboard History defaults to Command+W; Settings → Shortcuts saves changes to that shortcut and the global dictation hold keys. Closing the main window leaves the signed menu bar helper running; a PDF text selection offers local read aloud.

All 45 Rust app tests passed. The signed 0.5.1 bundle passed the full native smoke test and the background close-window lifecycle test. Its signed clipboard helper registered Command+W and passed the synthetic persistence check; the global dictation helper passed its lifecycle test and inserted synthetic text into a separate native editor. Rust formatting, Python syntax, whitespace checks and strict code-signature verification passed. The DMG passed `hdiutil verify`. The installed app and shared installer match the tested bundle and DMG; the installed app is running 0.5.1.

Installed executable SHA-256: `1780c0782a287090ae6fead13bbe8af8e926a4a10f88f6f9fbd0b2089a805dbd`

DMG SHA-256: `a3f11211699e833f26228297a25729feb7bbbae5d5d37598277d55400bed3d23`

## Previous Polymath 0.5.0 validation — 2026-10-30

Compress is now a separate native workspace with a batch queue, three quality presets, a destination picker, cancellation, file sizes and reduction results. Reader can send its open PDF, Office, image, audio or video file to the queue. PDF compression calls the existing PdfCraft optimizer; Office Open XML packages are repacked with optional embedded image optimization; local FFmpeg compresses images, audio and video. Original files are never overwritten, and a result is published only when it is smaller. See [Compress](COMPRESSION.md).

The full Rust suite passed: 44 app tests and 15 Home UI tests. Compression tests used synthetic Office, BMP, WAV and MKV files to verify that the source bytes stay unchanged, outputs are smaller, Office entries survive a ZIP round trip, and repeated runs get distinct names. The signed release bundle passed `tests/native_smoke.py`, including new light and dark Compress captures. Screenshot review caught and fixed a dark icon and duplicate Add files action before the final build. The final bundle passed strict code-signature verification; the shared DMG passed `hdiutil verify`.

`/Applications/Polymath.app` contains the final signed executable and matches the tested bundle. The already-running Polymath process was left open to preserve any unsaved work; relaunch is needed to use these changes. Spotlight lists only `/Applications/Polymath.app`. The temporary build bundle was unregistered and moved to Trash, and restarting Dock cleared its duplicate recent-app icons.

Installed executable SHA-256: `d8651413178a9b74632ff5492f30500c7e26eef39d2fc7fab13705e698ca221e`

DMG SHA-256: `531d42ea943562bbe9ad785bfdbd0faabf12a02ec338bd394b4a897ef3c85b54`

## Previous Polymath 0.5.0 validation — 2026-10-29

Polymath adds a native systemwide Clipboard History panel with searchable text, image and file clips, pinned entries above recents, preview, copy/paste, and a configurable shortcut. This installation uses **Command+W** at the owner's request; Settings → Clipboard can change it to Command+D later. The helper stores bounded local history with owner-only file permissions and skips concealed/transient pasteboard types and common password-manager sources. Polymath does not separately encrypt its JSON/PNG history. Existing Raycast pinned clips were not migrated: the installed Raycast v1 database is encrypted and its supported export omits Clipboard History. Raycast was left installed and its pins were not changed.

Home now has a Music entry beside Archives. It opens an audio-filtered file picker and routes a selected song into Reader's existing player and folder queue. A missing icon mapping was caught in native screenshot review and replaced with an original bundled SVG; the final light-mode Home screenshot shows the music note and action text. Settings shows the new Clipboard page and the 0.5.0 version label.

All 39 Rust unit tests and 15 Home UI tests passed. The signed clipboard helper passed synthetic text, image and file persistence checks and registered Command+W. The final signed bundle passed `tests/native_smoke.py` for settings, document routing, media, editor handoff, save/reopen, and the unsaved-work quit guard. Rust formatting, Python and shell syntax checks, whitespace checks, strict bundle code-signature verification and DMG checksum verification passed. No personal clips were used in the tests or written to the repository.

The previous 0.4.20 app and installer were archived under `../installers/previous-versions/`. `/Applications/Polymath.app` is running 0.5.0 with its Clipboard History helper launched as `--clipboard … cmd+w`; the saved preference matches. The installed executable and shared installer match the tested signed bundle and verified DMG. All 122 configured file defaults still resolve to the installed app.

Installed and signed-bundle executable SHA-256: `50530f74a7a752c26862855a2a53f2785503b697997916e0dc3ed69013cf3f95`

DMG SHA-256: `e312d722c2a2735bb4533bfa39d41acddd7c9fab0badda352f91f68bdc1a8d36`

## Previous Polymath 0.4.20 validation — 2026-10-29

ZIP, RAR and 7z files now open as independently closable Reader tabs. The archive view lists and filters contents, extracts all or selected regular files and folders to a new destination folder, reports progress, and supports cancellation. It skips links, traversal paths, wildcard names and duplicate output paths. A Home Archives card opens the archive picker. Extraction uses the macOS system libarchive tool on demand; it does not modify the source archive.

All 38 Rust tests passed, including the focused archive path and nested ZIP extraction tests. The signed bundle passed `tests/archive_native.py` for opening, listing and closing a ZIP Reader tab, plus `tests/native_smoke.py` for file routing, office previews, editor switching, save/reopen and the unsaved-change guard. Native ZIP, RAR and 7z samples were listed in Reader; a RAR capture was inspected in light mode and showed the unsupported symbolic link disabled. The locked optimized build, Rust formatting, Python syntax, whitespace checks, strict bundle signature verification and DMG verification passed.

The 0.4.19 app and installer were archived under `../installers/previous-versions/`. `/Applications/Polymath.app` and `../installers/Polymath.dmg` match the tested signed bundle and verified DMG. A fresh Launch Services check confirms all 122 configured file extensions, including `.zip`, `.rar` and `.7z`, resolve to the installed app; HTTP and HTTPS still use the browser. The default-handler utility now keeps a macOS application event loop active while waiting for the asynchronous association changes and any system consent.

Installed and signed-bundle executable SHA-256: `8dc53d87f453c6e1cfb8ec3a95bb196bbff35a1b40c2d632caa08b9d07ce0d5b`

DMG SHA-256: `ded075b092d718d83961da039a1b1f36175adfa17794134bb358519f82b6fed4`

## Previous Polymath 0.4.19 validation — 2026-10-28

Voice settings now puts the global dictation shortcut, live permission state, and recovery action in the first panel. A blocked Input Monitoring or Accessibility state offers a direct System Settings button and **Check access**, which restarts the companion. The in-app microphone and PDF narration settings are grouped below. Settings navigation uses simpler, consistent selection styling, and the dialog shows more content before scrolling.

All 35 Rust tests passed. An isolated native app used a synthetic helper status reporting Input Monitoring denial; light and dark screenshots confirmed that the blocked state and both actions fit above the fold. The Input Monitoring System Settings deep link was opened and verified separately. macOS still requires the user to grant the permission; this validation does not claim live cross-app dictation on the installed machine.

The locked optimized build passed. The signed 0.4.19 bundle passed the native global-shortcut lifecycle test and the full native smoke test for settings, file routing, previews, editors and the unsaved-change guard. The bundle signature and DMG checksum verified. The previous 0.4.18 app and installer are archived under `../installers/previous-versions/`. `/Applications/Polymath.app` and the shared installer match the tested bundle and DMG. All 119 configured file defaults still resolve to the installed app.

Installed and signed-bundle executable SHA-256: `cd2e4a3d0343bebf81017e1ee4f866d5baf50caa6eb62c92ea124d48546d5805`

DMG SHA-256: `9b123deb98b3d90e47db5a078f151f6ed22a6a20186cc8de0a1ff1b35387c492`

## Previous Polymath 0.4.18 validation — 2026-10-28

The editing toolbar microphone is now limited to Writer, Sheets, Slides and PDF Tools; Home, Reader, Images and Video no longer offer a click-to-dictate action with nowhere to put its result. The systemwide hold shortcut accepts Command + Option from either side of the keyboard, including mixed pairs. A short hold delay and key-down cancellation keep ordinary Command-Option-key shortcuts from starting a recording.

The installed 0.4.17 helper received synthetic left Command and left Option events but never started dictation, confirming the reported failure: it listened only for the right-side keys. The revised helper observed start and stop with the left pair, and a quick Command-Option-key sequence produced no start. All 34 Rust tests passed, including an accessibility check of microphone visibility across every workspace; the debug app passed the global-helper lifecycle test. Live speech capture in an external app still needs a spoken user test after installation.

The signed 0.4.18 bundle passed synthetic left-side shortcut detection, cross-app text insertion, helper lifecycle, and the full native smoke test. Home and Writer screenshots were inspected to confirm that the microphone is absent on Home and present in Writer. The DMG and bundle signature verified. The previous 0.4.17 app and installer are archived under `../installers/previous-versions/`. The installed 0.4.18 helper passed synthetic hold tests for both left and right Command + Option; `/Applications/Polymath.app` is running with the helper enabled. All 119 configured file defaults still resolve to Polymath. The installed executable and shared installer hashes match the tested files.

Installed and signed-bundle executable SHA-256: `52ee07066992118abb8ae031fa1cd4499645b3361a9c2a374cd1d798ebc60155`

DMG SHA-256: `2e9b3898f4c98313e79614dd89bdb4384c6a6975a5f155f1de172bc4cb737783`

## Previous Polymath 0.4.17 validation — 2026-10-28

Polymath now has an opt-in systemwide hold-to-dictate shortcut in Settings → Voice. Holding right Command + right Option starts the bundled native recorder; releasing either key runs the existing local Whisper model and sends the transcript to the app that had focus at recording start. The helper shows a small recording/transcription pill, preserves the clipboard after paste when possible, and falls back to copying the transcript if automatic insertion is unavailable. The helper exits when the setting is turned off or Polymath quits. It uses no network service and loads the speech model only after recording.

The Swift helper compiled and its synthetic modifier-key check observed start and stop. A separate native text editor received a transcript through the helper's paste path, both before and after signing. The authenticated Polymath lifecycle test passed with the signed app: enable, permission/ready status, disable. The focused Rust event-parser test, formatting, Python syntax, whitespace check, optimized locked build and full native smoke test passed. The native screenshot `target/native-qa/global-dictation-settings.png` was inspected; the new Voice card, switch and shortcut instructions fit inside Settings. Live microphone recording and insertion into individual third-party editors still require a real user-granted dictation session.

The signed bundle and DMG verified. The prior 0.4.16 app and DMG are archived under `../installers/previous-versions/`. `/Applications/Polymath.app` was installed and launched; its saved preference enables global dictation, its helper runs and reports “Ready,” and its signed executable hash matches the tested bundle. A new Launch Services process confirmed all 119 configured document extensions resolve to the installed app, while website links remain with the browser. The shared installer copy matches `dist/Polymath.dmg`.

Installed and signed-bundle executable SHA-256: `5b8f2b894fa9e60b5b8de56856fc7e69408eba81261101411198753f43e723ba`

DMG SHA-256: `15fda4bc4178bb933471d99ed3fc613cead74feaaa83db01d2f61c167d351e9d`

## Previous Polymath 0.4.16 validation — 2026-10-28

Recent files are checked on launch and at most once every three seconds when the UI updates. Paths that no longer point to files are removed from Home, Reader, and the Reader/Writer/Sheets/Slides editor histories, then the cleaned lists are saved. Clicking a stale Recent row before the next check removes it without a file-not-found popup. Favorites are kept separately so an unavailable volume can be reconnected without losing pins. Open Reader tabs and document data are not changed.

The focused Rust regression tests passed for silent removal across every Recent history and for the existing missing-file open path. A native test with isolated preferences passed both launch-time cleanup and removal after a file was moved while Polymath was running; the updated preferences file contained no stale entry.

The locked optimized build, formatting, Python syntax and whitespace checks passed. The signed 0.4.16 bundle passed the native Recent cleanup test and the app-wide smoke test; the DMG passed `hdiutil verify`. The 0.4.15 app and installer are archived under `../installers/previous-versions/`. `/Applications/Polymath.app` is running 0.4.16 with an executable hash matching the signed bundle. Its actual saved preferences now have zero missing paths in Home/Reader, Writer, Sheets and Slides Recent histories. A fresh Launch Services check confirmed all 119 configured document extensions still resolve to the installed app. The installer copy in `../installers/Polymath.dmg` matches `dist/Polymath.dmg`.

Installed and signed-bundle executable SHA-256: `3909bd33593d587378be2f21ed9a54c3d2b9b354a77aabc5199924b1e525f321`

DMG SHA-256: `13577d941bbb55336f3b319b836f1f8104b4827d4a19e17dd4107d0171bd6c63`

## Previous Polymath 0.4.15 validation — 2026-10-28

Polymath 0.4.15 is an app-wide native UI audit. Home now reveals keyboard-focused actions and keeps long folder names compact; Reduce motion also stops animated focus scrolling. Settings has a bounded, scrollable dialog with shared typography, reachable folder removal and accurate file-handling and narration states. Reader's landing page uses the full window width. Its active file tab scrolls into view, SVG source and output remain side by side, CSV search says “Filter rows,” and PDF Tools names its complete sidebar “Tool catalog.” The image viewer starts at the image instead of repeating the tab filename, and compact windows reserve space for wrapped controls.

Video removes the duplicate Now Playing heading and codec footer, uses more of the available height at the source aspect ratio, and keeps its seek, centered transport, time and volume visible. Full-screen and Fit are named icon actions; Fit appears only after zooming. The separate Video timeline also hides its Fit action until zoomed. Embedded Sheets and Slides no longer repeat the host Home button; Slides ribbon groups can scroll when the window is narrow. An empty Images library no longer shows an empty filmstrip or photo-only footer controls. Writer retained its existing editing ribbon and Save As action after visual review.

The locked debug build and native Reader visual QA passed. Light and dark captures show the full-width landing page, overflow tabs, source/SVG previews, and a 1280 × 800 synthetic video in normal and full-screen playback. The `reader-source-last-line.png` capture shows JSX line 75 fully visible at the bottom, addressing the reported blank lower viewport. Native smoke passed routing, previews, workspace switching, save/reopen and the unsaved-change guard with screenshots. The Home UI suite passed 12 tests, and the Settings gear regression passed. A focused new Images empty-library capture confirmed only library navigation remains in its footer. The signed bundle also passed Video Studio's trim, reorder, merge, audio and export end-to-end test. No personal media files were modified by these checks.

`tests/reader_resource_probe.py` opened 15 synthetic 400-line JSX files, 15 copies of a 243 KB PDF and one paused 4 MB video in the signed app. An isolated second run reported a macOS physical footprint of 203 MiB with Reader empty, 197 MiB with 15 source tabs, 203 MiB with 30 document tabs, and 207 MiB with the video tab. After closing the PDF and video tabs and idling for 20 seconds, it was 197 MiB at 0% sampled CPU. A first run shortly after launch and tab changes showed 237–306 MiB and 62–84% sampled CPU. macOS memory compression, rendering state and recent activity make these snapshots variable; they do not establish a fixed cost per tab or foreground playback load.

The final locked optimized build, Rust formatting, Python syntax and whitespace checks passed. Native Reader visual QA and the full native smoke test passed again on the final signed bundle. The final DMG passed `hdiutil verify`; `dist/Polymath.dmg` matches `../installers/Polymath.dmg`. The previous 0.4.14 app and DMG are archived under `../installers/previous-versions/`. `/Applications/Polymath.app` was installed and launched as 0.4.15; its executable hash matches the tested bundle. A fresh Launch Services check confirmed all 119 configured document extensions resolve to the installed app, while HTTP/HTTPS remain with the browser. The app is ad-hoc signed and is not Apple-notarized.

Installed and signed-bundle executable SHA-256: `d5ed2891a73e6830fd8ee70d166f4fa9874757b45d2cc2c9c458cbff6e29fcfc`

DMG SHA-256: `26c087817db8b79aff729488b3a01bff10d183630393ee139cde2b0f811287ae`

## Previous Polymath 0.4.14 validation — 2026-10-28

Polymath 0.4.14 replaces the two stacked Reader source bars with one integrated file strip at normal window widths. The active file uses a flat editor tab with a Reader-blue underline; file type, line count, read-only hint, Find, Copy and Outline sit immediately beside the tabs. A narrow window retains a compact secondary row so the tabs and actions remain reachable. The source and rendered SVG preview now begin directly below the shared strip.

The locked debug and optimized release builds passed. Native Reader visual QA passed on the signed release bundle. Screenshots of one SVG tab and three source tabs were inspected in dark mode; the QA also covered the light theme, Reader landing and video playback. The fixture uses the reported `wiredleap_id_card_vertical (1).svg` filename. `tests/native_smoke.py` passed its routing, preview, editing and quit-guard workflow with screenshot capture disabled; the focused Reader screenshots were captured separately. Rust formatting, Python syntax, and whitespace checks passed. No personal files were modified.

The 0.4.14 app passed strict code-signature verification. `hdiutil verify` passed for the DMG, and `dist/Polymath.dmg` matches `../installers/Polymath.dmg`. The previous 0.4.13 app and installer were archived under `../installers/previous-versions/`. The installed app quit normally before replacement, and `/Applications/Polymath.app` is running 0.4.14 with an executable hash matching the tested bundle. A fresh Launch Services check confirmed all 119 configured document extensions resolve to the installed app; HTTP and HTTPS remain with the browser. The app is ad-hoc signed and is not Apple-notarized.

Signed bundle and installed executable SHA-256: `42e0bfce839297523b32879d05c1ce6f21b0374a61925fbbefc25d2dc5ea28a5`

DMG SHA-256: `c7ad228eb993aaae2113b17bf54f670cd4800275a3380627386f5466c5fd5e63`

## Previous Polymath 0.4.13 validation — 2026-10-28

Polymath 0.4.13 redesigns Reader's source bar. The open tab now carries the filename without a second, oversized title below it. The source toolbar is 43 points tall on a wide window and groups file type, line or table count, read-only state, search, copy and outline controls. Long tab labels allow 36 characters, enough to show `wiredleap_id_card_vertical (1).svg` in full. Narrow windows stack the controls in a 75-point bar. The copy and outline controls have accessible names and hover help.

The locked debug and optimized release builds passed. Native Reader visual QA passed on the signed release bundle. Synthetic SVG with the reported filename was opened beside shell and JSX tabs; light and dark screenshots were inspected for bar alignment, tab labels, and the side-by-side SVG source and preview. `tests/native_smoke.py` passed its routing, preview, editing and quit-guard workflow with screenshot capture disabled; the focused Reader screenshots were captured separately. `cargo fmt --all --check`, Python syntax checks and `git diff --check` passed. No personal files were modified by these checks.

The 0.4.13 bundle passed strict code-signature verification. `hdiutil verify` passed for the DMG, and `dist/Polymath.dmg` matches `../installers/Polymath.dmg`. The previous 0.4.12 app and installer were archived under `../installers/previous-versions/`. The installed app quit normally before replacement, and `/Applications/Polymath.app` is running 0.4.13 with an executable hash matching the tested bundle. A fresh Launch Services check confirmed all 119 configured document extensions resolve to the installed app; HTTP and HTTPS remain with the browser. The app is ad-hoc signed and is not Apple-notarized.

Signed bundle and installed executable SHA-256: `6e0b913a0f6a35b90f509f7865c50810b6e74516dc407e6650a801617ed0b8bf`

DMG SHA-256: `274e3577a51fb8695b08421901f7cd2ff0a60ead9e68658b425af47c089dc24e`

## Previous Polymath 0.4.12 validation — 2026-10-28

Polymath 0.4.12 tightens the native Reader interface. File tabs remain on one line, keep the extension visible when shortened, and have a shared new-tab button. Source preview has a compact file header and one copy action. Reader's landing page replaces the oversized empty Favorites panel with an inline state and shows recent files as full-width rows with type, location and saved page. Video preview now uses the available height at the source aspect ratio, with denser controls. Normal and full-screen playback share centered icon transport, including 30-second jumps. Reader-first opens, saved documents and the Video Studio export workflow remain intact.

The one-job locked release check and optimized build, Rust formatting, Python syntax and whitespace checks passed. `tests/reader_visual_qa.py` passed against the final signed release bundle and captured light/dark Reader landing, multiple source tabs including a long name, a populated recent/favorite list, actual video playback, and full-screen video. The screenshots were inspected. `tests/native_smoke.py` passed its full functional workflow on the final signed bundle with screenshot capture disabled; its earlier screenshot run stopped at an intermittent macOS image-fullscreen capture timeout before the source and video checks. The focused capture succeeded for the changed surfaces. No personal files were modified by these tests.

The 0.4.12 bundle passed strict code-signature verification, and `hdiutil verify` passed for the DMG. `dist/Polymath.dmg` and `../installers/Polymath.dmg` have identical SHA-256 hashes; the prior DMG and installed app are archived as `../installers/previous-versions/Polymath-0.4.11.*`. The installed `/Applications/Polymath.app` quit normally before replacement and is running as 0.4.12. Its executable hash matches the tested bundle. A fresh Launch Services check confirmed all 119 configured document extensions resolve to the installed app; HTTP/HTTPS remain with the browser. The app remains ad-hoc signed, without Apple notarization.

Signed bundle and installed executable SHA-256: `ff6381d0cd786408c3f490d302ee54bf5c1b93c4d7e59960bd1355cc18f87097`

DMG SHA-256: `da5497b3412680a0b3331330d5735b4ce58bed5ec41ca689bfb0eca37360c60f`

## Previous Polymath 0.4.11 validation — 2026-10-28

Polymath 0.4.11 adds a separate native Video workspace. Videos still open in Reader first; Edit video deliberately adds a clip to a timeline. The editor supports frame thumbnails, trim handles and precise in/out values, drag or keyboard reorder, a separate soundtrack, original-audio stripping or mixing, quality presets, an explicit MP4 destination, progress and cancellation. The preview is a still frame scrubber; live composite playback, transitions and multiple soundtrack layers are not implemented. FFmpeg and ffprobe are installed locally and invoked on demand, not bundled.

`CARGO_BUILD_JOBS=1 cargo check --release --locked`, the optimized one-job build, Rust formatting, Python syntax and whitespace checks passed. `tests/video_editor_e2e.py` passed on the final signed bundle: two synthetic two-second clips were trimmed to 1.5 seconds each, reordered and joined; decoded output pixels confirmed blue then red. The Small preset produced an 854 × 480 H.264/AAC MP4 of 3.021 seconds. The test verified source-audio stripping, a soundtrack delayed by 0.5 seconds, a second export that mixed the source and soundtrack, the finished file appearing in Home Recent, and unchanged SHA-256 hashes of every input. The light timeline screenshot was inspected after short clips were made to fill the available lane; its audio track and export control are visible.

`tests/native_smoke.py` passed with light/dark screenshots and functional checks for Home, Reader, Writer, Sheets, Slides, Images, Video Studio, PDF and office previews, Markdown, CSV, SVG/source, media, save/reopen, tabs and quit guards. The empty Video Studio screenshot was inspected after its stage and track-lane redesign. `tests/downloads_e2e.py` passed on copies of local PDF, DOCX, MD, XLSX, CSV, PPTX, PNG, JPG and WebP files and PDF Tools operations; originals were not modified.

The 0.4.11 bundle passed strict code-signature verification. `hdiutil verify` passed for its DMG; `dist/Polymath.dmg` and `../installers/Polymath.dmg` have the same SHA-256. The previous shared DMG was archived as `../installers/previous-versions/Polymath-0.4.10.dmg`. The old `/Applications/Polymath.app` process remained running and was left untouched, so this turn did not replace the installed app. A read-only Launch Services check confirmed all 119 configured extension defaults still resolve to that installed app; defaults have not yet been rechecked against an installed 0.4.11 bundle. The new app remains ad-hoc signed, without Apple notarization.

Signed bundle executable SHA-256: `a35d0ebed7ba517d8ff1ef3b904efd8f85b6f453397c6f988209c64d43252d87`

DMG SHA-256: `5de2931dd50cbb50ae9eba1951a5c9d5270a3746eb29e65822ccd6806c70f8c2`

## Previous Polymath 0.4.10 validation — 2026-10-28

Reader gained persistent tabs across PDF, office, code/text, CSV/TSV, image, audio and video previews. Ordinary opens route through Reader; editing requires an explicit handoff. The native CSV table preserves columns and horizontal scrolling. SVG previews render beside source, the long-source scrolling gap was removed, and PDF/office reading positions and Favorites remain local. Images and video gained pinch zoom and full screen; media queue and editor sidebars start closed, and Slides Notes start closed. The signed 0.4.10 bundle passed the native smoke suite, the Downloads copy-based regression suite, strict code-signature verification and DMG verification. The 0.4.10 DMG is now preserved under `../installers/previous-versions/`.

## Previous Polymath 0.4.9 validation — 2026-10-28

Polymath 0.4.9 uses the local egui-shadcn port for Reader's media transport, queue and sorting controls, and an egui_extras table for long folder queues. Reader opens local images as read-only previews with an Edit action, and plays local audio/video in its own view. A folder queue reads music title, artist and album tags, sorts by name/artist/album, advances to the next file automatically, and provides a native full-screen video view. The final light/dark music and full-screen video screenshots were inspected; an overlapping transport time label found in the first candidate was fixed before release.

The optimized one-job release build passed. Native checks passed for PNG/JPG previews, MP3/MP4 playback, seek, pause, workspace changes, a three-song tag/sort/auto-next queue, a two-video queue, full-screen video, unchanged input hashes, and clean quit. The bundled app also passed the synthetic native smoke check for Reader, Writer, Sheets, Slides, Markdown, CSV, source files, read-only office previews, light/dark rendering, save/reopen and unsaved-work guards. All 12 Reader document-link tests passed, including the combined host's browser handoff. The signed 0.4.9 bundle passed strict code-signature verification; its DMG passed `hdiutil verify`. The local egui component port and craft-quit licenses are included in the bundle.

The old installed app quit normally and was archived before `/Applications/Polymath.app` was replaced and launched. The installed executable hash matches the tested signed bundle, and the shared `../installers/Polymath.dmg` hash matches the verified build. The explicit document-default utility backed up prior handlers, then a fresh process verified all 119 supported extensions resolving to the installed app. HTML and HTTP/HTTPS still resolve to Google Chrome. Web links clicked in documents show a destination prompt and use that default browser after confirmation. The app is ad-hoc signed and is not Apple-notarized.

Signed bundle executable SHA-256: `74f480e39cbfb145d12dbde8be10d3ddeba98d93cf2d4ca0f3dfc108c8eb2d2f`

DMG SHA-256: `e9e8e6c7abd676c286cf2f6f3df65166124ba601029458fe6cca6422dee7a78e`

## Previous Polymath 0.4.8 validation — 2026-10-27

Polymath 0.4.8 (build 15) fixes PPTX paragraphs that put font size, weight, family and color in `a:pPr/a:defRPr` while leaving runs unstyled. The fix is a focused port of DeckCraft upstream commit `f9d5a431`; the other fetched upstream branches were reviewed but not merged. The PPTX round-trip suite passed (16/16), and an unmodified 17-slide local deck rendered with restored headings, body hierarchy and dark-slide title. A copy saved and reopened by the updated Slides CLI produced identical pixels on all 17 slides; the original file's SHA-256 did not change. Against an independent LibreOffice PDF export, mean absolute pixel error at half size improved from 8.66 to 6.21 across all slides. This is a targeted compatibility check, not proof of complete PowerPoint parity.

The signed 0.4.8 bundle opened that deck in Slides (17 slides) and Reader (read-only office preview), and its first-slide native screenshot was inspected. Native smoke passed its functional routing/editing checks but terminated with macOS AppKit's `_NSTouchBarFinderObservation` exception during the automated quit; the same intermittent quit issue appeared in earlier short QA sessions. The running 0.4.7 app accepted a normal quit request before replacement. The signed 0.4.8 bundle and verified DMG are installed at `/Applications/Polymath.app` and `../installers/Polymath.dmg`, with the prior 0.4.7 copies under `../installers/previous-versions/`. All 106 declared macOS file handlers still resolve to the installed app. The app remains ad-hoc signed without Apple notarization.

Signed bundle and installed executable SHA-256: `36839afa55da7f9fa1c2591b48dbd72e7f45f6005feda57e4bfde2382760303b`

DMG SHA-256: `f3b3adf919076c21d84020cd8db165064b33ea994afe4d31ad6d6fc1523767b7`

## Previous Polymath 0.4.7 validation — 2026-10-27

Polymath 0.4.7 (build 14) is installed and running at `/Applications/Polymath.app`. The signed installed executable matches `dist/Polymath.app`, and the verified DMG is at `dist/Polymath.dmg` and `../installers/Polymath.dmg`. The prior 0.4.6 app and DMG are archived under `../installers/previous-versions/`. No personal documents or app preferences were removed.

Home no longer has a fixed library sidebar. Its Open action has a document glyph and a separate keyboard shortcut, and the recent/folder controls sit with the file listing. A short-window search scroll issue found during testing was fixed. Reader now remembers the last page of each file and supports Favorites. The full Home UI suite passed (11/11), Reader memory unit tests passed (2/2), and the native Reader restart test passed with an isolated preferences file. The signed bundle passed `tests/native_smoke.py` before the final Home scroll adjustment. Rust formatting and Swift association utility typechecks passed.

The explicit association utility backed up 106 previous file handlers to `~/Library/Application Support/Polymath/default-handlers-before-20261027-185025.json`, set every extension declared by the installed bundle, then independently checked all 106 resolving to `/Applications/Polymath.app`. This includes PDF, office, source, image, Markdown, text and CSV types. `.zip` and legacy `.xls` remain outside the declared list because their workflows are not implemented. No macOS security setting was changed. The app remains ad-hoc signed rather than Apple-notarized.

Signed bundle and installed executable SHA-256: `2327cd826d71bfc2750096f14c65963adad585659eb951e5b70f3a49fb0244bf`

DMG SHA-256: `97988966d3d3dc8e50fa6a98f1d7b70097da55d43f48647242aed2a1a3e9614b`

## Previous Polymath 0.4.6 validation — 2026-10-15

Polymath 0.4.6 (build 13) integrates a local egui 0.36 port of egui-shadcn for selected shared controls, uses egui_dock for a resizable Document/Outline split in Reader's source preview, and uses egui_extras to virtualize the outline list. The Home primary action, Reader toolbar, and Settings controls were visually inspected in the signed app's light and dark screenshots. The Home action's foreground contrast was corrected after an initial render showed dark text on a dark button.

The focused source tests passed (2/2), and the full Home UI tests passed (11/11) before the final button-color correction. The locked optimized release build passed with one Cargo job. `cargo fmt --all --check`, shell packaging syntax checks, and Python syntax checks passed. The signed 0.4.6 bundle passed `tests/native_smoke.py` with screenshots: PDF and office routing, Markdown/CSV/source handling, read-only previews, workspace switching, save/reopen, and unsaved-work protection. The post-build screenshots confirmed the button-color correction and visible source outline. Strict code-signature verification and `hdiutil verify` passed.

The previous 0.4.5 app quit normally before the tested 0.4.6 bundle was installed at `/Applications/Polymath.app` and launched. Its executable hash matches the signed bundle. The new verified DMG is at `dist/Polymath.dmg` and `../installers/Polymath.dmg`; the 0.4.5 installer and app were archived under `../installers/previous-versions/`. Spot checks of current macOS defaults showed DOCX, XLSX, Markdown, plain text, CSV and TSX resolving to `/Applications/Polymath.app`. The app remains ad-hoc signed rather than Apple-notarized.

Signed bundle and installed executable SHA-256: `4520a68e5b3ee7f86d0ae04b4578f881defe5fc3f920cd1eb0915412c4665e9a`

DMG SHA-256: `71cec74816297fd4eda090476cdcfd435742a6cc66e01dda3089c72af885112c`

## Previous Polymath 0.4.5 validation — 2026-10-15

Polymath 0.4.5 (build 12) is packaged as the signed `dist/Polymath.app` and verified `dist/Polymath.dmg`, with a matching copy at `../installers/Polymath.dmg`. The prior 0.4.4 app and installer were archived under `../installers/previous-versions/`. The previous installed process had exited, so `/Applications/Polymath.app` was updated through a signed staged bundle and launched. Its executable hash matches the tested signed bundle, and all 18 existing document defaults still resolve to the installed path.

Five selected upstream ports were integrated without merging the newer branches: Reader form CSV preserves carriage returns; Writer uses macOS line-start/end shortcuts; Sheets can disable value AutoComplete and dismiss a proposal with Backspace/Escape; Slides preserves detail in cropped pictures; and Images zooms to the point clicked in either Before/After pane. The focused Reader, Writer, Slides and Images regressions passed, as did three Sheets interaction tests. `cargo fmt --all --check` passed in all six source trees, and the locked offline release build passed with one Cargo job.

The signed 0.4.5 bundle passed `tests/native_smoke.py` for PDF, office, Markdown, CSV and source routing, office previews, workspace switching, save/reopen and unsaved-work protection. The first run timed out during screenshot capture while the installed 0.4.4 app was in the foreground; rerunning the same functional checks with `POLYMATH_SKIP_SCREENSHOTS=1` passed. Strict bundle code-signature verification and `hdiutil verify` passed. Zip/Archive Manager and Drawboard/Excalidraw remain unimplemented.

Signed bundle executable SHA-256: `502df3153c6f91e408b73e83052696852a9cbb9cc7c74416f2cc79048c2030c0`

DMG SHA-256: `87edd7797bd516946260755bd3d1614436836df9475fe804d9d4e460ae94e15b`

## Previous Polymath 0.4.4 validation — 2026-10-15

Polymath 0.4.4 (build 11) is installed and running at `/Applications/Polymath.app`. The matching signed bundle is `dist/Polymath.app`; the verified installer is `dist/Polymath.dmg`, copied to `../installers/Polymath.dmg`. The 0.4.3 application and DMG are archived under `../installers/previous-versions/`.

Home now uses larger illustrated editor surfaces, stacked Reader/PDF Tools cards in narrow windows, a visible recent-work strip, and rail navigation that scrolls to the selected file list. The shared header marks the active workspace with its icon and accent color. The full Home test suite passed (11 tests), including light/dark and wide/narrow rendered screenshots, keyboard entry, search and filter behavior, and reduced motion; the snapshots were inspected. The focused Reader OCR UI test passed for model-loading feedback, page progress and cancellation. OCR remains the local English `ocrs` engine; [model comparison and limitations](OCR.md) are documented. The compatible `egui_dock` dependency was added, and [UI library compatibility](UI_STACK.md) is recorded without changing the existing editor panel structure.

The locked offline release build and `tests/native_smoke.py` passed on the signed bundle. Native smoke covered PDF, DOCX, XLSX, PPTX, Markdown, CSV and source routing; Reader office previews; light/dark rendering; repeated workspace switches; save/reopen; and inactive unsaved-work protection. Rust formatting, whitespace, packaging syntax and strict bundle code signing passed. `hdiutil verify` passed for the new DMG. The installed executable hash matches the tested bundle, and macOS resolves all 18 supported Word, text and spreadsheet defaults to `/Applications/Polymath.app`. No `.xls` default was changed. The app remains ad-hoc signed rather than Apple-notarized.

Installed executable SHA-256: `65786db78b1a2d1a0bf9ed5c2ae9dc797a142899fd4450cfd11a50ade675cd81`

DMG SHA-256: `3300b843e5de8d224fd1a09c2eba6c1df36d6b07ee95cfb5b6bf83c75707ccd5`

## Previous Polymath 0.4.3 validation — 2026-10-15

Polymath 0.4.3 (build 10) is installed and running at `/Applications/Polymath.app`. The matching signed bundle is `dist/Polymath.app`; the verified installer is `dist/Polymath.dmg` and `../installers/Polymath.dmg`. The previous 0.4.2 app and installer are archived under `../installers/previous-versions/`.

The app now routes Excel templates (`.xltx`, `.xltm`) to Sheets and previews them in Reader. Sheets treats `.xlsm`, `.xltx`, and `.xltm` as imports: Save asks for a new path and Save As refuses to overwrite those original formats, requiring `.xlsx` instead. The focused Sheets engine test passed for all three formats. The signed native app smoke test passed, including both new template routes, office previews, text/source formats, light/dark rendering, save/reopen and quit guards. Formatting, Swift/Python syntax, app code-signature verification, and DMG checksum verification passed.

Using Launch Services, `packaging/default-documents.swift --set` assigned Polymath as the macOS default for 18 supported Word, text, and spreadsheet extensions. `--check` resolved every type to `/Applications/Polymath.app`. A separate Finder test opened synthetic `.docx`, `.xlsx`, and `.xltx` files with plain `open` and verified that the installed app received each file in Writer or Sheets. The utility changes defaults only when explicitly invoked. Legacy `.xls` remains assigned to LibreOffice because Sheets does not import that binary format yet. The app is ad-hoc signed rather than Apple-notarized; no security setting was changed.

Installed executable SHA-256: `f7387652cc725c0ba026ccf0d5a81de6af4343ad8308b92b8d9efe2f8c00b852`

DMG SHA-256: `1c526fda778ff4550ee6392dba448dad59288815408473e819ca95fc2e633179` (260,201,726 bytes)

The [upstream feature check](UPSTREAM_STATUS.md) records the current source-repository heads and representative new features without merging them into Polymath.

## Previous Polymath 0.4.2 validation — 2026-10-15

Polymath 0.4.2 aligns the shared header's brand divider with the fixed Home library rail and aligns the logo with the rail's content inset. The brand region and rail use one width constant so they stay aligned as the Home layout changes. The 0.4.1 changes carried forward make Writer's File tab a compact menu, show recently saved Writer files on Home without scrolling, and merge the editors' existing recent-file histories into Home.

The locked offline release build passed with one Cargo job. Native light and dark Home screenshots were inspected at 2880 × 1800: the header and rail strokes meet at the same pixel column, and the logo starts at the Library text inset. `tests/writer_save_as_native.py` passed for DOCX/PDF output and Home recent-file visibility. `tests/native_smoke.py` passed on the signed bundle for Reader previews, Markdown/CSV/source routing, editing, save/reopen, both themes, and the unsaved-work quit guard. Formatting, bundle code-signature verification, and DMG checksum verification passed.

Polymath 0.4.2 (build 9) is installed and running at `/Applications/Polymath.app`. Its executable hash matches the tested signed bundle. The 0.4.1 app and DMG are archived in `../installers/previous-versions/`; the current DMG is `../installers/Polymath.dmg` with a matching `dist/Polymath.dmg`. The normal macOS default handlers for `.md` and `.csv` still resolve to the installed app. The app remains ad-hoc signed rather than Apple-notarized; no security setting was changed.

Installed executable SHA-256: `32af01c418836de5aa84be472059b76ab334651e20a0434e36ce7f4360d0c3d8`

DMG SHA-256: `49d2a1f268d3d701ba40ba90121ab0fb5088191b2a4f8346e237dfc0f10736bd` (260,205,411 bytes)

## Previous Polymath 0.4.1 validation — 2026-10-15

The 0.4.1 release bundle and DMG were built and ad-hoc signed. The Writer Save As native check passed for DOCX and PDF output, the Home recent list, and light/dark screenshots; the synthetic four-editor native smoke test passed. The executable was installed at `/Applications/Polymath.app` and launched. Strict code signing and DMG verification passed; the installed executable matched the tested release binary. Normal macOS default handlers for `.md` and `.csv` still resolved to that installed app. The earlier 0.4.0 DMG and app were archived in `../installers/previous-versions/`.

## Previous Polymath 0.4.0 validation — 2026-10-14

Polymath 0.4.0 was the combined native macOS application built from this source tree. Its installer was `dist/Polymath.dmg` with a matching copy in `../installers/Polymath.dmg` at the time of validation; that installer collection is linked from `~/Desktop/Polymath Installers`. At the time, the installed `/Applications/Polymath.app` remained the running 0.3.0 build so the new build did not replace a possibly unsaved session.

The update adds the six-workspace Home design, color-coded but neutral document surfaces, and consistent softer card, panel, menu and control corners in both themes. Reader now previews office documents and source files, with PDF Tools in a separate workspace. The workspace guides, `CODEX.md`, and the local agent bridge describe the supported workflows.

The app is ad-hoc signed, not Apple-notarized. No system security setting was changed. Live dictation still requires the owner's normal macOS microphone permission. This build omits optional `craft-fonts`, so Chinese and Japanese text in Images may display as empty boxes.

## Previous Polymath 0.3.0 validation — 2026-10-14

At that time, the signed ARM64 application was installed at `/Applications/Polymath.app` (version 0.3.0, build 6). Its installer was `../installers/Polymath.dmg`, also linked from `~/Desktop/Polymath Installers`; its source app was `dist/Polymath.app`. The installed and source executables had the same SHA-256, as did the project and shared DMGs.

- The optimized offline release build passed with Rust 1.95.0 on macOS 26.6.2, using one Cargo job. Strict release Clippy (`--all-targets --no-deps -- -D warnings`) and formatting passed. All 13 application tests and 11 Home UI tests passed. The Settings gear test opens Appearance, Voice and Files & privacy through the real egui accessibility tree.
- `tests/native_smoke.py` passed on the signed release: Settings screenshots in light and dark, PDF/DOCX/XLSX/PPTX opening, Markdown and CSV content, theme changes, repeated workspace switches, inactive dirty-workspace quit guards, save and reopen. Settings screenshots were inspected. The Home empty-search Clear filters button was moved above the empty state after the UI test exposed it below the visible area.
- `tests/downloads_e2e.py` passed on anonymized copies of real Downloads files for PDF, DOCX, Markdown, XLSX, CSV, PPTX, PNG, JPG and WebP. The PDF tools check passed for local manipulation and conversion workflows, including split and OCR. Original files were unchanged. `tests/images_smoke.py` passed for image import, a non-destructive adjustment and PNG export. `tests/macos_bundle.py` passed six Finder Open With routes and real MCP initialize/list/document requests.
- `tests/voice_smoke.py` passed with the bundled multilingual Whisper CLI and model on synthetic Hindi and Tamil speech; the results used Devanagari and Tamil script. It also checked installed macOS voices, microphone metadata and the model checksum. Reader PDF text extraction has targeted tests. A synthetic Bengali sample previously produced Devanagari even with Bengali selected; the language picker indicates model support, not guaranteed accuracy. Live microphone capture and insertion still require the owner's normal macOS microphone permission prompt and hands-on acceptance.
- `codesign --verify --deep --strict` passed for the source and installed bundles; `hdiutil verify` passed for the generated DMG. The installed bundle includes the recorder, speech CLI, model, licenses and `NSMicrophoneUsageDescription`. The app is ad-hoc signed, not Apple-notarized. No system security setting was changed.
- The normal macOS default-handler API now resolves `.md` and `.csv` to `/Applications/Polymath.app`. Plain Finder `open` on synthetic files reached the installed app and routed Markdown to Writer and CSV to Sheets; the CSV value was checked. The setup script now detects a build-tree bundle with the same identifier and checks the exact resolved path.

Executable SHA-256: `016aba0504266ce67b1181520dd7b355b1b6ddcffc184c55efe9dee0f34f704c`

DMG SHA-256: `1607a03aa6f3b3eb01ad79f1cbba81a072f75e469936435e14af2525b2c453ee` (260,084,563 bytes)

## Previous Polymath 0.1.2 validation — 2026-10-14

At that time, the installed application was `/Applications/Polymath.app` (version 0.1.2, build 3, bundle identifier `local.polymath.app`). Its installer is preserved as `../installers/previous-versions/Polymath-0.1.2.dmg`; the shared installer contained 0.3.0 when the validation above was recorded. Earlier installers and their checksums are preserved in `../installers/previous-versions/`.

- The optimized macOS ARM64 release build passed with Rust 1.95.0, thin LTO and one Cargo job. The executable reports `Polymath 0.1.2`.
- All 10 Home/routing tests passed, including light/dark × wide/narrow × empty/populated layouts, keyboard interaction, short-window scrolling, search and type filters, reduced motion, accessible theme icons, case-insensitive Markdown/CSV routing, and restoration after another editor replaces Home's font families. The latter guards the native crash found during this update. The test harness uses `cargo rustc --locked --offline --release --test home_ui -- -C opt-level=1 -C lto=thin`; the application itself uses the normal release profile.
- `cargo clippy --locked --offline --release --all-targets --no-deps -- -D warnings`, Rust formatting, packaging shell/Python syntax, and whitespace checks passed. Font/icon attribution hashes and reproducible Manrope static font generation passed.
- `python3 tests/native_smoke.py` passed against the final bundle: PDF/DOCX/XLSX/PPTX opening, Markdown heading content, quoted and numeric CSV cells, both themes, repeated editor/Home switching, all four dirty-workspace quit guards, saving and reopening. Authentication rejection and owner-only endpoint permissions passed. Synthetic test documents and native screenshots are in `target/native-qa/`; no personal files were used.
- `python3 tests/macos_bundle.py` passed against the final bundle: all six Finder routes reached one application instance, and MCP initialize, discovery and a real `polymath_document` request succeeded. Home and representative editor screenshots were inspected; the moon icon no longer draws a long stroke outside its target.
- The application was installed in `/Applications`, and `codesign --verify --deep --strict` passed for the source and installed bundles. Their executable hashes match. `hdiutil verify` passed for the generated DMG; the shared installer copy has the same hash.
- The normal macOS `NSWorkspace` API set Polymath as default for Markdown and CSV. A final `--check` resolved both types to `/Applications/Polymath.app`. Opening synthetic `.md` and `.csv` files with plain `open` (without naming an application) reached the installed Polymath process, routed to Writer/Sheets, and returned the expected document/cell content. Both QA files closed cleanly.

Executable SHA-256: `d7c8bf97917c0085fafa94c4f6fc19e609e8ed4ee69c110a32e81c2c5bfafaf9`

DMG SHA-256: `f894da58d759b392e7e972eb4a6ff536857b093967c6af7a534bfbf2adb721ef` (57,516,451 bytes)
