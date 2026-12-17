# Version and build numbers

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

## Clipboard interaction fix — 0.9.7/build 75, 2026-12-15

Clipboard History defaults to Command+D and migrates the previous Mac Command+W
setting; other custom shortcuts remain unchanged. A single click selects a clip;
double-clicking pastes that row exactly once. Automatic paste verifies the previous
app has focus and targets its process. If focus changes or Accessibility is
unavailable, the clip remains copied for manual Command+V.

The installed app and DMG use the existing development profile and unchanged
engine/runtime pins. The native production-row test, separate native-editor paste,
clipboard persistence/pinning and hotkey registration, three focused Rust tests,
and app close/reopen/Quit checks passed. The original system clipboard was
restored after the synthetic external-paste check. Whole-workspace formatting is
blocked by pre-existing formatting differences in vendored hayro-jbig2; changed
Rust files and whitespace pass. No optimized-release or full security-audit claim.

[Delivery receipt](validation/macos-0.9.7.json).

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

## Windows delivery — 0.9.2/build 70, 2026-12-05

The native MSVC candidate is packaged with Inno Setup at
`dist/windows/Polymath-Setup-0.9.2-x64.exe` and as
`dist/windows/Polymath-Windows-x64.zip`. The actual per-user installation passed
complete payload integrity and core app/runtime checks. Installer FileVersion is
0.9.2.70; ProductVersion is 0.9.2. The installer is unsigned.

See [Windows acceptance](WINDOWS_PARITY.md) and the
[delivery receipt](validation/windows-0.9.2.json) for hashes, source and tests.
OCR has an open false-positive regression. Local AI, neural/custom voices and
audiobook generation are unavailable; physical keys, microphone and native
picker/save dialogs require manual acceptance. Custom Windows Clipboard History
is excluded by request; Android USB transfer remains Mac-only. Mac and Android
artifacts were not rebuilt or installed by this delivery.

## Installed apps and installer storage

As of 2026-12-14, the installed egui app and shared DMG are 0.9.6/build 74.
Keep one installed app per framework. Retire superseded generated copies only
after verifying the replacement; preserve source, current dependency caches and
user documents. This update used a signed development build to limit disk usage.

## Versioning

The owner selected **1.0.0** as the current version, replacing the provisional 0.10.1 label. Keep Cargo, the compiled Settings/version string, the app plist and current delivery documentation aligned. The earlier `0.minor.patch` rollover examples are historical; continue within the 1.x series unless the owner specifies another version. Keep the macOS build number increasing independently.

Build numbers increase by one for each packaged release, independent of the display version. Keep the version in `Cargo.toml`, `Cargo.lock`, `packaging/plist.py`, and `README.md` aligned; keep `CFBundleVersion` in `packaging/plist.py` increasing. Record the installed version, build number, signed-app checks, and DMG hash in [Validation](VALIDATION.md).

For ordinary edits, use `./packaging/verify.sh quick`. It checks formatting and compiles incrementally with the shared Cargo cache. Use `./packaging/verify.sh test tests::full_test_name` for one exact app test; this avoids compiling unrelated integration suites. Use `./packaging/verify.sh visual` for a debug build and native UI smoke checks. Run `./packaging/verify.sh release` only for a release candidate; it builds the optimized app, signs a separate candidate, runs native and background checks, and verifies a candidate DMG. It never installs over `/Applications/Polymath.app`. Keep the Cargo cache between routine edits; `cargo clean` makes the next build start from scratch and is reserved for disk-pressure cleanup.

Version `0.6.10` build 48 was already installed before this rule was corrected. Its historical validation entry keeps that actual label. Versions `0.7.1` through `0.7.9` use builds 49 through 57, respectively.

Version `0.8.0` uses build 58 and adds isolated trained-voice model packs.

Version `0.8.1` uses build 59 and registers trained packs as standard Qwen profiles, preserving compatibility with the bundled engine API. Its native speech supervisor also prevents orphaned runtimes when the app quits during engine startup.

Version `0.8.2` uses build 60 and synchronizes Dock/Finder reopening with the renderer, wakes speech playback on completion, ignores duplicate active passage requests, and adds a floating read-aloud panel with measured waveform, preparation state and Stop.

Version `0.8.3` uses build 61 and adds an optional native Pocket voice for Reader and global read-aloud. Audio streams into a bounded native playback queue at 0.85× pace; Stop and owner exit terminate and reap its on-demand model process. The private voice embedding and gated weights remain outside the app bundle.

Version `0.8.4` uses build 62 and renames the optional Pocket voice to Raphael (Pocket Fast). Existing saved Pocket selections migrate automatically; built-in macOS Samantha is unchanged.

Version `0.8.5` uses build 63 and makes EPUB prose fill the reading pane with
small margins. Zoom reflows text within the pane; covers retain their fitted
layout. Mouse-wheel, trackpad and keyboard scrolling share the reading area.

Version `0.8.6` uses build 64 and fits one centered slide in Reader's presentation
fullscreen. It hides annotation tools and restores the reading layout and zoom
on exit. The separate Slides editor's Present action remains available. Settings gains a compact responsive modal, theme previews, keyboard-safe dismissal and reading controls ahead of the expandable custom-voice form. The shared header and opened-file tabs now use consistent spacing and controls across all desktop workspaces; Reader groups presentation/editing actions and puts file utilities beside its tabs. File tabs use a tinted active state, fixed Open action, overflow arrows and an all-files menu shared with the document editors.

## Verified migration packages — 0.8.8 / build 66

The historical Android delivery was **0.8.8-android-dev, version code 66**, at
`~/Desktop/Polymath.apk` and `dist/android/Polymath-arm64-debug.apk`. It was
superseded by the 0.8.9 delivery below; the 0.8.8 receipt remains historical.
Its signature, package contents and native-library alignment were verified;
this is not full device acceptance. See [the Android receipt](validation/android-0.8.8.json).

The historical macOS delivery was **0.8.8, build 66**, at
`../../installers/Polymath.dmg`, since replaced by 0.9.0/build68. Candidate app, native checks, signing and mounted
DMG verification passed; see [the macOS receipt](validation/macos-0.8.8.json).
Delivery did not replace the installed **0.8.6, build 64** app.

The Mac package includes the locally built lean Voicebox 0.7.0 runtime from
source pin `a24f8ad99e024c6668bd74a536d5f5a97ed301a0`. Its runtime hash,
dependency freeze, licenses and isolated profile-migration/export checks are
preserved under `../../installers/voicebox/`. No TTS weights were downloaded.

## Android portrait delivery — 0.8.9 / code 67

**0.8.9-android-dev, version code 67** was delivered to `~/Desktop/Polymath.apk`
and `dist/android/Polymath-arm64-debug.apk`. Both copies at that delivery were
**482,228,421 bytes**, SHA-256
`7ecf83be06842ee4b3f33027dea220026f9f2d554294dbd99005e96f793dd732`.
See [the package receipt](validation/android-0.8.9.json). The Mac DMG was
0.8.8/build66 at that delivery; installed Mac apps were not replaced by it.

The revision simplifies the phone header and File actions, adds contextual
read-aloud and a Raphael preview, separates scrolling from text selection,
restores book-like EPUB proportions, and adapts Images forms and dialogs for
portrait phones. Android Video adds local MP4 trim, reorder, cuts and mute;
additional audio, effects and non-cut transitions remain unsupported. See
[Android source status and limits](ANDROID.md).

SDK/NDK tooling and an AOSP API 35 ARM64 emulator are available; full Android
Studio is not installed. Focused host filters passed (17 mobile, 22 phone,
4 EPUB paper and 2 Android video; overlapping, not additive). Actual emulator
checks at 320/360/390/412 dp observed PDF/Writer/Sheets/Slides selection actions,
EPUB chapter-selection clearing, narration output, inset correction, dark
Settings, and slide-only Next/Previous/End show/Back. Video trim/reorder/mute
export passed after the publication fix, but rotation-tagged portrait output
reopened wide. The delivered APK includes portrait pixel encoding, Images toast
contrast, the Slides Reading counter and Writer's compact scrollbar. These four
changes postdate the host filters. Final APK retests confirmed legible Images
toast text, Writer's 3-point scrollbar, 4:3 slideshow Next/End show/Back and a
360×640, rotation-zero two-clip export with AAC audio and verified order/trim.
The Reading counter was not independently checked in Reading mode. Existing
imported rotation-tagged videos remain a known Reader display limitation.
See [Android validation](ANDROID_VALIDATION.md).

This is not full application acceptance. Physical-phone testing and the
requested separate security audit remain incomplete; a service flag and
unavailable required sandbox controls prevented audit completion. See
[migration packaging](MIGRATION_PACKAGING.md).

## Verified LaTeX package — 0.9.0 / build 68

Delivered on 4 December 2026 at `../../installers/Polymath.dmg`
(**912,484,544 bytes**). The Mac package adds offline Tectonic compilation,
fitted source/PDF preview, cancellation, diagnostics and native PDF saving.
Source remains read-only; see [LaTeX](LATEX.md).

Five focused host/runtime regressions and six native LaTeX workflow checks
passed. General document/editor, background/reopen, voice-supervisor and
read-aloud HUD checks passed; the signed app, DMG checksum, mounted contents
and delivered hash were verified. See the [Mac receipt](validation/macos-0.9.0.json)
and [LaTeX receipt](validation/latex-0.9.0.json) for scope, hashes and limitations.
At this Mac delivery, the installed Mac app remained 0.8.6/build64 and the
delivered Android APK was 0.8.9/code67. The separate security audit remains incomplete.

## Android Reader delivery — 0.9.1 / code 69

Delivered on 4 December 2026 to `~/Desktop/Polymath.apk` after package verification
and focused final-APK emulator QA. The Desktop copy matches the built APK. This release
does not replace the verified 0.9.0/build68 Mac DMG or installed Mac apps.

Reader uses compact file controls and bottom navigation, with PDF Edit and
narration in **File actions** instead of a second quick-action row. The automatic
desktop PDF fullscreen prompt is suppressed on phones. Read-aloud actions require
actual text in the current page, chapter, source document or selection; blank or
scanned pages and non-text files do not expose them. Hidden PDF selections no
longer leak into another file's narration menu. **Preview Raphael** stays in
Settings, and playback Stop remains available when files change.

The `0.9.1-android-dev` APK has version code **69**, size **482,439,417 bytes**,
and SHA-256 `543a4c6efa922e2072f3099cd7c281b5306525d1ca4cc0ca3b29cf23c094d38c`.
It retains the existing signing certificate. Signature, ZIP/ELF 16 KiB alignment
and bundled voice checks passed; all 27 focused host tests passed.
Final emulator checks covered an eight-file narration matrix, PDF opening without
a prompt, compact controls/scrolling and Raphael start/completion. The PDF canvas
grew from 285 to 406 dp high at 360 dp width (+42.5%). See the
[package](validation/android-0.9.1.json) and
[emulator](validation/android-emulator-0.9.1.json) receipts for exact scope.
Physical-phone voice quality/speed and broader device acceptance remain separate.
