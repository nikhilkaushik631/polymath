# Polymath

One local desktop application for PDFs, source files, documents, spreadsheets, presentations, images, audio and video, with macOS and Windows builds and a separate Android edition. Reader, PDF Tools, Writer, Sheets, Slides, Images, Video, Compress and Whiteboard share one Home screen and window. Each workspace keeps its work when you switch. Motion remains a separate browser application.

Windows **0.9.2 (build 70)** is packaged as
`dist/windows/Polymath-Setup-0.9.2-x64.exe` using Inno Setup and installed per user.
The installed copy passed core editor save/reopen, LaTeX, Whiteboard, video and
archive checks. Offline Whisper transcription passed with the bundled model.
OCR has a recorded false positive; local AI, neural/custom voices and audiobook
generation remain unavailable. See [Windows parity](docs/WINDOWS_PARITY.md) and
the [delivery receipt](docs/validation/windows-0.9.2.json) for evidence and limits.

The delivered Android development APK is **0.9.1 (code 69)** at `~/Desktop/Polymath.apk`, with focused Android emulator checks and local Raphael narration. The verified Mac DMG is **0.9.0 (build 68)** with bundled offline LaTeX compilation; the installed Mac app remains 0.8.6. Physical-phone acceptance is still pending. See [migration packaging](docs/MIGRATION_PACKAGING.md) for shared-cache and runtime inputs.

The **0.9.1 Android release (code 69)** compacts Reader's header/footer and
offers narration only when the current document or selection has readable text.
The APK build and package verification passed, along with 27 focused host tests.
Focused final-APK emulator checks passed, and the matching APK is on Desktop.

The next Mac tools candidate is **0.9.3 (build 71)**. Mac app and DMG delivery
are the current priority; this candidate is not yet packaged. See the
[release plan](docs/testing/mac-tools-release-plan.md) for checks and storage controls.

## Image tools dashboard

The Mac source candidate adds **27 image tasks** under **Images → Image tools**.
Searchable cards group conversion, resizing/cropping/rotation, effects and inspection.
Tool pages use compact labeled controls, Original/Result previews, a scrolling
body and a fixed Preview/Save action bar. Batch tasks save copies to a folder or
ZIP; the photo editor keeps its separate session.

See [Images](docs/IMAGES.md) for supported formats and limits, and the
[latest validation record](docs/testing/image-effects-validation.json) for 37 focused
image tests, 30 reviewed effect captures and 61 running-app export checks. The
linked image-effects candidate passed signature verification; its historical
build stopped at the storage reserve before creating the normal output copy.
The later shared-UI app build succeeded, as recorded in the
[layout validation](docs/testing/utilities-layout-validation.json); the earlier
image receipt remains unchanged. These are debug candidates, not a newly
delivered DMG or APK. The 548-tool acceptance baseline remains unchanged.

## Native utilities in development

The current egui source registers **238 local Rust utilities** for text, structured
data, calculations, design, business and security tasks. The
[Utilities catalogue](docs/UTILITIES.md) lists operations, options and limits.
All 238 IDs match the 548-item reference inventory; **310 remain outside this
Utilities registry**, including separately tracked PDF/editor workflows. The
acceptance baseline remains **198 Utilities plus four PDF tools (202/548)**.
The 40 additional source candidates comprise eight Design generators, six text
codecs, seven Business calculators, seven supplied-rate calculators, six request/URL tools, four calendar, amount-in-words, clock and supplied-rate tax helpers, and two markup extractors; they are not added to that completed count. The previous [232-tool core suite](docs/testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; the [232-tool headless UI suite](docs/testing/utilities-232-ui-receipt.json) passed 45 tests, including 464 form cases across desktop light and narrow dark layouts. The [Mac debug build and quick verification](docs/testing/utilities-232-host-build-receipt.json) passed, and the [candidate catalogue](docs/testing/utilities-232-host-catalogue-receipt.json) passed all 364 cases across 232 tools. Native acceptance of those 13 additions and package delivery remain pending.

The preceding four-helper batch is registered in **Utilities → Calculators**: calendar
age with explicit leap-day policy, currency amounts in English/Indian grouping,
clock/duration arithmetic, and inclusive/exclusive supplied-rate tax. Schema
validation for that snapshot covered **18 catalogues, 403 cases and 236 IDs**. The [236-tool integration checks](docs/testing/utilities-236-integration-receipt.json) passed 167 core unit tests, nine integration tests, 67 focused UI tests, all 39 new independent goldens and eight new GPU form cases, plus quick verification and the Mac debug build. The four forms received [scoped visual review](docs/testing/utilities-236-form-visual-review.json). Native export/reopen and packaging remain pending. The 232-tool receipts below describe the preceding snapshot.

The two newest source candidates are **Utilities → Text → Markdown Link Extractor**
and **HTML to plain text** (`strip-html-tags`). They extract CommonMark links,
images and reference definitions, or HTML text with decoded entities and optional
image alt text. They do not load URLs or execute imported markup. Current fixtures
cover **19 catalogues, 443 positive cases and 238 IDs**. The final locked, offline core run
passed 190 unit tests and 11 integration tests, including 40 new goldens and
nine rejection cases after the HTML safety checks. Final focused host checks
passed 78 tests; four GPU form cases produced 12 reviewed images. All 443 runtime
cases passed across 238 tools on the rebuilt Mac debug app. The [markup validation
receipt](docs/testing/utilities-markup-validation.json) distinguishes these checks
from the earlier exhaustive 238-form suites, which passed before the final form
polish. Two real native Run clicks passed with API-populated fixtures; both
captured results were reviewed. Native field editing/import-export remain
unverified; this is not a new DMG or security-audit clearance.
The following 236-tool UI evidence is historical and does not validate the additions.

The current visual refinement uses real Inter Medium/Semibold weights, compact
category-card headers, and a search icon with a visible focus outline. Narrow
overviews use the category cards without repeating category buttons. Forms use
flat option groups, paired numeric fields where space permits, and quieter
header actions. The [polish receipt](docs/testing/utilities-polish-validation.json)
records 74 passing focused tests after fixing a narrow-header overflow, two
passing GPU tests with 16 dashboard and 22 form frames reviewed, four native
dashboard capture-only checks and 16 native Design render checks. Both 236-tool
form suites passed before the header fix and were skipped in the final focused
run. The app build passed with SHA-256
`93a1864291714e5a843e5e94fbb5042158923c5572434fe225a9ee50e4e294cb`.
A prior same-binary blank blob preview remains unresolved; the passing rerun
used a bounded pixel wait without retries. Native input, export and installer
acceptance remain pending. Earlier GPU fixtures used default fonts; the corrected
fixture installs host Inter. Historical receipts retain their original scope.

Shared forms now have compact headers and a category rail that highlights the
active category. Completed results sit beside the input in a resizable pane when
content width is at least 760 points; narrower forms stack their content. A fixed
**Run tool** footer remains visible, and Tab follows reading order. **Use as input**
appears only for compatible modes. All 236 forms passed ordinary desktop/narrow
execution checks before the Tab follow-up; the final ten layout regressions
passed afterward. The preceding layout app build succeeded (SHA-256
`0b67f53681826336a8703c395eaaa0b2a9dd2a0910350a0f70c5264f34947185`). That exact binary passed all
[403 host cases across 236 IDs](docs/testing/utilities-layout-catalogue-receipt.json)
and [16 native Design render checks](docs/testing/utilities-layout-design-native-receipt.json)
on a diagnostic rerun. The [layout receipt](docs/testing/utilities-layout-validation.json)
records scope and retained failures. All 16 light/dark screenshots were
individually reviewed. Native mouse/keyboard, divider dragging and file pickers
remain unaccepted. This is not visual acceptance of every form or a new DMG/APK delivery.
The [previous snapshot’s form checks](docs/testing/utilities-232-form-design-receipt.json) passed
all **464 GPU-rendered cases** (232 tools × desktop light/narrow dark) on that snapshot’s matching
source hashes. Scoped image review covers 22 representative tools, not all 232.
[That snapshot’s quick verification, core tests and Mac debug build](docs/testing/utilities-232-form-build-receipt.json)
also passed. Native interaction and a new DMG remain separate
acceptance gates; the completed count stays **202/548**. The 232-tool native
dashboard attempt stopped on foreground-ownership verification before running
a tool; Design acceptance did not run in that attempt.

The existing **212-tool debug candidate** passed 275 host catalogue cases,
126 core tests, seven integration tests and 32 Utilities UI/preview tests.
The **219-tool source** passed 134 core tests and seven integration tests.
The successful [Utilities UI rerun](docs/testing/utilities-219-ui-receipt.json)
passed 36 tests, including 438 form cases across all 219 tools in desktop light
and portrait dark layouts. The [HTML suite](docs/testing/html-219-focused-receipt.json)
passed 25 focused checks, including an isolated click on the actual End Show
button. The [219-tool Mac debug build](docs/testing/utilities-219-host-build-receipt.json)
and quick verification passed. Native acceptance and package delivery remain
pending; the form and HTML checks use test harnesses. Earlier font-failure
receipts are preserved.

[Core validation](docs/testing/utilities-validation.md) passed 106 unit tests and
seven integration tests across 223 shared cases. The ten newest forms also
passed scoped macOS execution, scrolling and light/dark layout checks. Earlier
receipts cover shared UI, whole-host workflows, clipboard and native file panels.
Remaining forms, Android/Windows interaction and new packages remain pending;
these source changes do not describe a newly delivered APK or installer.

The [implementation and test tracker](docs/TOOLS_PROGRESS.md) maps all 548 tools
to their intended workspaces, with status and reproducible test examples.

## Current delivery status — 5 December 2026

| Area | Available now | Work awaiting validation |
| --- | --- | --- |
| Windows x64 | 0.9.2/build70 Inno installer and portable ZIP; installed app and bundled runtime checks | OCR false positive; native picker, physical hotkeys and microphone acceptance; local AI and neural/custom voice inputs |
| macOS egui | Verified 0.9.0/build68 DMG in `../../installers/Polymath.dmg`; installed app remains 0.8.6 | Owner installation; physical two-display presenter check |
| Android egui | 0.9.1/code69 delivered to Desktop; package verification, 27 host tests and focused final-APK emulator checks passed | Physical-phone voice likeness/speed, provider and lifecycle coverage; existing rotation-tagged video display |
| Slides presentation | Four final packaged-app checks passed: Escape and End Show, including single-display presenter fallback | Physical two-display presenter testing |
| LaTeX | Mac native flow verified; Windows offline compilation, PDF preview, diagnostics and cancellation verified | Additional TeX packages; Windows native Save PDF dialog; Android compiler runtime |
| GPUI | Separate installed Mac app | Editor and feature parity remains incomplete |

The **Present** behavior verified in the 0.8.8 slideshow checks defaults to a fullscreen slide without a
timer or notes. Presenter-window close events no longer close the main app.
Native checks returned to the editor with the deck retained and the app visible.
These fixes are not yet installed in the 0.8.6 app. See [Slides](docs/SLIDES.md).
The [four-case validation receipt](docs/validation/slideshow-0.8.8.json) records
the tested binary and single-display limitation.

The Android source now integrates **Raphael (Pocket Fast)** using a native Rust
CPU engine and the owner's existing voice reference. In 0.9.1,
Reader's **File actions** offers narration only for readable PDF page text,
source text or EPUB chapter text. Video, image, archive and empty-text views
have no narration action; PDF text must finish loading first. **Settings →
Read aloud → Preview Raphael** provides the voice sample. Stop remains available
while preparing or speaking, including after switching files.
Playback targets the existing 0.85× pace without lowering pitch. The private
model, tokenizer and voice assets total 116,999,659 bytes; packaging verifies
their hashes and does not download weights. The 0.8.9 candidate produced Android audio frames and passed a visible Stop
check in the emulator. Physical-phone audible quality, speed and voice likeness
still need owner validation. This does not include
Qwen/Lux cloning, dictation or the Voicebox Python runtime. See
[Android](docs/ANDROID.md) and [Pocket integration](crates/pocket-voice/README.md).

The lean Mac Voicebox runtime validated with 0.8.8 remains the packaging default: **491,204,352 bytes**,
down **128,659,344 bytes (20.8%)** from the full 0.7 runtime. Retained engine
imports, local profile/sample APIs, chaptered exports and synthetic 0.5 profile
migration passed without downloading models. Required Lux imports are included.
Packaging now selects that lean runtime and its matching notices by default.
The signed application and mounted DMG passed verification, along with native
document/editor checks, background/reopen behavior and read-aloud Stop. Neural
inference quality/latency remain unverified; the installed app has not been replaced.
The shared Cargo cache is reused with one compiler. See the
[Mac package receipt](docs/validation/macos-0.8.8.json).

This `main` branch contains the current egui migration and Android source. The
earlier egui and separate GPUI application are preserved on
[`egui-gpui-baseline`](https://github.com/nikhilkaushik631/polymath/tree/egui-gpui-baseline).
Source updates are separate from packaged releases and device acceptance.

Android Studio is not required: the local Android SDK emulator runs the actual
ARM64 APK. The delivered **0.9.1/code69 APK is 482,439,417 bytes**, SHA-256
`543a4c6efa922e2072f3099cd7c281b5306525d1ca4cc0ca3b29cf23c094d38c`.
Signature, ZIP/ELF 16 KiB alignment and bundled voice checks passed with the
existing signing certificate. The Desktop copy matches; see the
[package receipt](docs/validation/android-0.9.1.json) and
[focused emulator record](docs/validation/android-emulator-0.9.1.json).
The security audit remains incomplete and is not a release clearance.

## LaTeX compilation

The delivered 0.9.0/build 68 macOS package adds an explicit **Compile PDF** workflow for `.tex`,
`.latex` and `.ltx` files, using bundled offline Tectonic resources. Source stays
read-only; successful output opens in Reader with a side-by-side source/PDF view
on wide windows. **Save PDF** writes a chosen copy. See [LaTeX usage and limits](docs/LATEX.md).
Five host/runtime regressions and six native workflow checks passed, including
real PDF saving and unchanged source files. See the [Mac package receipt](docs/validation/macos-0.9.0.json)
and [LaTeX validation](docs/validation/latex-0.9.0.json). The installed Mac app
has not been replaced.

## Installed Mac apps

The installed egui release is **Polymath 0.8.6 (build 64)**. The two installed apps are:

| App | Launch | Status |
| --- | --- | --- |
| Polymath (egui) | `open /Applications/Polymath.app` | Shared header/file tabs, redesigned Settings, fitted presentation fullscreen, Android files and EPUB controls |
| Polymath GPUI | `open "/Applications/Polymath GPUI.app"` | Separate [GPUI migration](docs/GPUI_MIGRATION.md); full parity is unfinished |

The former preview bundles were moved into Applications. The new verified candidate is
`dist/Polymath-verify.app`; the current installer is `../../installers/Polymath.dmg`
(912,484,544 bytes). `~/Desktop/Polymath Installers` links to the installer folder.
Save work and quit before replacing either installed app. The candidate is locally
signed, not Apple-notarized.

Release versions use three numeric parts: after `0.5.9`, the next version is `0.6.0`. Increment the macOS build number for each packaged release.

- Opening a supported file starts in a Reader tab. Markdown (`.md`) and plain text (`.txt`) use its read-only text viewer; **Edit in Writer** opens the original in their shared editor, where Save As offers Markdown and plain-text formats. CSV and TSV use a read-only, horizontally scrollable table with resizable columns; **Edit in Sheets** opens the original spreadsheet.
- Home → Open file opens a Reader tab. Its workspace cards enter Reader, PDF Tools, Writer, Sheets, Slides, Images, Video, Compress or Whiteboard; the Music card opens a local song in the Reader player, and the Archives card opens an archive in a Reader tab; the compact top bar returns to Home without discarding open work. ⌘0–⌘9 switch workspaces, and ⌘O opens a file or adds files when Compress is active.
- Whiteboard combines a drawing canvas with movable and rotatable ink, 16 shapes, sticky notes and imported images. It saves boards locally and exports PNG or SVG. See [Whiteboard](docs/WHITEBOARD.md).
- Reader previews PDFs, Word documents, spreadsheets and presentations without changing the originals. It remembers each PDF or office preview's page and resumes there when the file opens again, including after restarting the app. Star a file in Reader to add it to the local Favorites list on Reader's landing page; favorites do not change the document. Office files render locally into an in-memory PDF; **Edit in Writer/Sheets/Slides** opens the original. For a presentation, **Present** or F5 starts a full-screen slide show; Shift+F5 starts at the previewed slide. It also views source text such as `.py`, `.js`, `.tsx`, `.html`, `.json`, and `.rs`. Source view is read-only, with line numbers, find, and copy; UTF-8 and BOM-marked UTF-16 files up to 16 MB are accepted. Unknown extensions also open if their contents are valid text. Finder Open With, Dock drops and window drops also work.
- Source and Markdown previews can show a resizable outline beside the document when headings or code declarations are found; it starts collapsed. Click an outline entry to jump to its line. SVG files show source code on the left and a locally rendered preview on the right. The outline uses native egui docking and a virtualized table; it never edits or executes the file. Reader tabs have switch and Close controls; unsaved PDFs ask before closing. The split icon at the end of the tab strip opens a second, resizable Reader pane. Choose a file in that pane's tab strip to compare it side by side; choosing the same file in the main strip swaps panes.
- ZIP, RAR and 7z files open in Reader tabs with a searchable file list. Home also has an Archives card. Extract all or selected files into a new destination folder; the original archive and existing files are never overwritten. See [Archives](docs/ARCHIVES.md).
- A dot marks a workspace with unsaved changes or unfinished image tasks. Quit checks every workspace; Review returns you to the editor to save.
- Web links clicked in a document show their destination before opening in your default browser. Email links use the default mail app. Polymath rejects file and script links from documents; it never becomes the system browser.
- Home keeps recent files and chosen folders together in its main library section, with no library sidebar. Search by filename and use the rounded file-type filters for Reader files, documents, sheets, slides or images. Long filenames and paths expose their full values on hover.
- Home → Add folder uses the normal macOS picker. Only selected folders are listed; the Folder menu or sidebar context menu removes a folder without deleting its files. No recursive scans or symlink traversal.
- Home uses locally embedded Inter typography, illustrated Reader and PDF Tools surfaces, five editor cards with original work previews, and a first-run library panel. At smaller widths the featured surfaces stack. Hover and keyboard focus highlight the cards; Settings → Appearance → Reduce motion turns off transitions.
- Settings → Appearance switches the interface between Light and Dark. Both themes use neutral surfaces with distinct, restrained workspace colors. Interface scale is 125%; editor sidebars retain their narrow defaults.
- PDF Tools is separate from the focused Reader view. Its catalog starts fully expanded for combine, split/organize, compress, conversion, OCR, security, editing and review. See [PDF tools](docs/PDF_TOOLS.md) for current capabilities and gaps.
- Current PDF source batch: odd/even extraction, per-page dimensions, fixed date stamps and lossless WebP export have UI and headless routes. Candidate builds, 123 focused tests and the scoped Mac native sequence passed, including reviewed light/dark dialogs, scrolling, date confirmation/Undo, native WebP export and source-preserving extraction. Source snapshots are verified. Broader platform acceptance, full CI and security audit remain; these changes are not in a new APK/DMG. See the [validation record](docs/testing/pdf-tools-batch-validation.md).
- Home → Compress collects PDFs, Word, Excel, PowerPoint, images, audio and video in one queue; Reader’s **Compress** action adds the open file. Choose High quality, Balanced or Small file and optionally an output folder. New files get a `-compressed` name, and files that do not become smaller are left alone. PDF uses the existing PdfCraft optimizer; Office files are repacked and embedded PNG/JPEG images optimized; local FFmpeg encodes other media. See [Compress](docs/COMPRESSION.md).
- Opening an image shows a read-only viewer first, with icon controls for fit, zoom, and full screen, plus **Edit image** in the viewer and **Edit in Images** in the top bar. Full screen gives the entire canvas to the image; hover near the top to reveal controls or press Esc to leave. The viewer does not import or alter the original. Images uses Lightcraft's non-destructive editor and a local library under `~/Library/Application Support/Polymath/Images Library`; choosing Edit adds the original in place to that library. Export writes to the path you choose.
- Reader plays local MP3, M4A/AAC, WAV/AIFF/CAF, FLAC, Ogg/Opus, MP4/M4V/MOV, WebM and MKV files inside the Polymath window. The queue starts closed, finds other files of the same media type in the opened file’s folder and plays them in order; Previous and Next work in the player. Music can be sorted by name, artist or album using tags when present. Both players offer 0.5×, 0.75×, 1×, 1.25×, 1.5× and 2× playback, with a full-screen action beside the bottom controls. Speed changes audio pitch. Video and music have immersive full-screen views. Trackpad pinch zooms an image or video; dragging pans zoomed content. Opening reads and checks the file on a worker thread; decoding begins when you press Play. Supported video streams are H.264, HEVC, VP9 and AV1, subject to the codec/container combination. Files over 512 MB are outside this player’s limit. Unsupported codecs show an error. Playback uses the existing DeckCraft Rust media engine and local audio output, with no network request.
- Video opens read-only in Reader. **Edit video** adds the current clip to the separate Video timeline; **Add videos** can append more in a chosen order. Trim and reorder clips, split or remove video and audio segments, add basic transitions at clip boundaries, and place timed text over the video. **Play** below the preview, or Space, plays the cut with its audio; **Pause** stops it. Left/Right arrows seek 10 seconds. Playback prepares disposable local preview sections; **Export video** writes a separate MP4 to the chosen location and shows progress with Cancel. Audio-only cuts play in Video Studio and export as M4A. Source files are never overwritten. See [Video editor](docs/VIDEO_EDITOR.md).
- The toolbar microphone appears in Writer, Sheets, Slides and PDF Tools, where it dictates into the selected editor field using a bundled local Whisper model. Settings → Voice also offers an opt-in systemwide shortcut: hold Command + Option by default in another app, speak, then release to insert the local transcript. Settings → Shortcuts saves the clipboard, read-aloud and dictation keys. Select text in Polymath or another app and press Control + Option + R by default to hear it with the chosen voice, including while the main window is closed. Markdown Reader also offers a document Read aloud button and a paragraph context action. The gear or ⌘, opens one Settings window for appearance, chosen folders, dictation language (including Indian languages), and PDF narration voices. In Reader, Settings → Voice reads the open PDF aloud from the current page with an installed macOS voice or a voice cloned inside Polymath; selected PDF text offers **Read selection aloud**. Voice settings create profiles from permitted audio samples and speak pasted text through a bundled local engine. The engine starts when its voice tools are opened, and first playback downloads the selected model. See [Voice](docs/VOICE.md).
- The sparkle action in Reader, PDF Tools and Writer opens **Ask Polymath**. It uses selected PDF or Writer text, or the beginning of a source file; you can edit the text and choose Summarize, Explain, Rewrite or your own instruction. Generation uses Apple's on-device Foundation Model through a bundled Swift helper. Review, copy or explicitly insert the result into Writer. Private Cloud Compute is shown as unavailable because this locally signed build has no Apple PCC entitlement. See [Apple models](docs/APPLE_MODELS.md).
- Clipboard History opens over any app with Command+W by default; change the shortcut in Settings → Shortcuts or pause capture in Settings → Clipboard. Closing the main window keeps Polymath in the menu bar, where it can be reopened or quit. Search text, image and file clips, pin important ones above recents, preview, copy or paste back to the previous app. Clips stay in a private local app-support folder. See [Clipboard History](docs/CLIPBOARD_HISTORY.md).

Preferences and recovery data live under `~/Library/Application Support/Polymath/`. No account, telemetry, cloud sync, update check or control server is started by normal launches. The installed egui app uses the local signing certificate; GPUI is ad-hoc signed. Neither is Apple-notarized; the packaging scripts do not change macOS security settings.

## Build

Keep this directory beside the five editor checkouts (`reader`, `writer`, `sheets`, `slides`, `lightcraft`) and `speech-engine`, the local whisper.cpp checkout. Rust 1.95 is pinned. Use one Cargo job on this Mac; the cache is shared with Reader.

The migration bundle selects Voicebox 0.7.0 built locally from pinned upstream source, with verified runtime hashes and dependency notices under `../../installers/voicebox/`. This is not a published upstream release. Isolated offline profile, audio-preprocessing and chaptered export checks passed; the candidate app and DMG have also passed their documented release checks. See [migration packaging](docs/MIGRATION_PACKAGING.md) for provenance and path overrides. Speech models remain local and are not downloaded during packaging.

The repository includes the combined app plus exact sibling revision pins,
integration patches and source overlays in [upstream/](upstream/README.md).
Use `python3 packaging/bootstrap-upstreams.py` in a fresh sibling layout to
reconstruct those sources; it refuses to overwrite existing checkouts.
The recorded patches were verified offline against their pinned Git objects.
Private Raphael assets, speech models, locally built Voicebox executables and
platform toolchains require separate provisioning described in that guide.

The Reader playback speed control needs the local Slides media-engine change recorded in [deckcraft-media-playback-speed.patch](patches/deckcraft-media-playback-speed.patch). Apply it to a Slides checkout that does not yet provide `Player::set_speed`; the current workspace already has it.

For routine changes, run `./packaging/verify.sh quick`. Use `./packaging/verify.sh test tests::full_test_name` for one app test, `./packaging/verify.sh visual` for native UI checks, and `./packaging/verify.sh release` for a signed candidate app and DMG. The release pipeline leaves the installed app alone. Keep the shared Cargo cache between edits; clearing it causes a full rebuild.

```sh
./packaging/speech-build.sh # reuses the existing small-q5_1 model during bundling
CARGO_BUILD_JOBS=1 cargo build --locked --release
./packaging/bundle.sh
./packaging/build-dmg.sh
open "dist/Polymath.app"
```

`packaging/icons.sh` reproducibly builds the PNG and macOS icon from `assets/icons/polymath.svg`. It needs librsvg and macOS iconutil. Packaging scripts require Python 3.11 or newer.

See the [guide index](docs/README.md) for every workspace and [CODEX.md](CODEX.md) or [Using Polymath with coding agents](docs/USING_WITH_AGENTS.md) for the opt-in authenticated control channel and project-local Claude/Codex connection. See [architecture](docs/ARCHITECTURE.md) for integration details and limitations. See [local validation](docs/VALIDATION.md) for the checks and tested platform. Upstream licenses and attribution are retained; see NOTICE and ATTRIBUTION.md.

Settings → Info & defaults lists every Reader format and its editing destination. **Set as default** requests macOS to make the installed Polymath the default for its declared eligible file extensions, with system consent where required. The 0.9.0 [bundle manifest](packaging/plist.py) declares **131 extensions**, of which **129** are eligible for default handling; the installed version’s count may differ. The utility backs up previous handlers under `~/Library/Application Support/Polymath/`. It can also be run explicitly with `swift packaging/default-documents.swift --set /Applications/Polymath.app`; `--check` verifies Finder's handlers. HTML (`.html`, `.htm`) stays with your browser so website links keep opening there; Polymath can still open an HTML file through **Open With** or its own file picker. The app and DMG never change defaults automatically. Legacy Excel `.xls` is not included because its import workflow is not implemented.

### Android files and EPUB (egui source)

Home → **Android files** browses USB phone storage inside Polymath. **Open** accepts DRM-free `.epub` books in read-only Reader tabs with chapter navigation and adjustable text. See [Android files](docs/ANDROID_FILES.md) and [Reader](docs/READER.md). These additions are implemented in the egui application; GPUI migration follows separately.

The installed egui app is `/Applications/Polymath.app`; launch it with `open /Applications/Polymath.app`. The GPUI migration is a separate app at `/Applications/Polymath GPUI.app`. There is one installed app per framework. The verified Mac installer is 0.9.0/build 68; the installed egui app remains 0.8.6. USB transfers still need acceptance on a physical phone.

## Windows and Android (egui)

The platform work uses egui for both Windows and Android. Android has a dedicated phone layout over the shared engines; GPUI remains a separate desktop application. See [Android usage](docs/ANDROID.md) and [build status, requirements and limitations](docs/PLATFORM_BUILDS.md).

### Previous Android portrait release (0.8.9 / code 67)

The 0.8.9 APK added a simpler phone header, bounded file rows, file-specific Edit
and Slideshow actions, and Read aloud in File actions. Settings includes a
Raphael voice preview. Reader has explicit PDF text selection and EPUB book
pages with bundled Literata typography. Images uses compact phone sheets;
Android Video adds local playback and cut/trim/reorder MP4 export. This source
revision was verified and delivered to `~/Desktop/Polymath.apk`. Focused API 35
emulator checks cover selection, Raphael playback, slideshow controls and video
export. Physical-phone voice quality and performance still need acceptance.
Existing rotation-tagged videos may display incorrectly; new portrait exports
encode upright pixels. See the [validation record](docs/ANDROID_VALIDATION.md).

### Android Reader follow-up (0.9.1 / code 69, delivered)

An open Reader file uses compact file controls and bottom navigation to leave
more space for the page. PDF Edit and narration are in **File actions**;
text selection, search and fit controls remain accessible. PDFs open directly
without the desktop fullscreen-preference prompt, including files that request
fullscreen. Narration requires actual readable text, and hidden PDF selections
cannot leak into image or video actions. Raphael's sample is in Settings.
The final APK passed an eight-file narration matrix, direct PDF opening from
Files/the Android picker, and narrow-screen controls/scrolling checks. At 360 dp
width, the PDF canvas grew from 285 to 406 dp high (+42.5%). Raphael started and
completed playback; cancellation and voice likeness were not validated in this
pass. See the [emulator receipt](docs/validation/android-emulator-0.9.1.json).
