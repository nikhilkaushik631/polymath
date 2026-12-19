# Polymath

One local desktop application for PDFs, source files, documents, spreadsheets, presentations, images, audio and video, with macOS and Windows builds and a separate Android edition. Reader, PDF Tools, Writer, Sheets, Slides, Images, Video, Compress and Whiteboard share one Home screen and window. Each workspace keeps its work when you switch. Motion remains a separate browser application.

**December upstream integration:** the complete frozen engine/framework sources are integrated in the Mac egui release, with explicit exclusions and representative runtime/UI verification. See the [integration ledger](docs/upstream-december/README.md), [feature guide](docs/upstream-december/FULL_TARGET_FEATURES.md) and [source build workflow](packaging/active-upstream.md). The requested full security audit remains incomplete after an automatic safeguard rejection.

The installed Mac app and DMG are **1.2.0 (build 100)**, updated on **20 December 2026**, using the optimized release profile. Raphael reads elongated dialogue and repeated single-letter syllables with natural spellings while preserving the original words and highlight positions. Raphael handles short interjections, including paired “ah-ah, ah-hah” sounds, without changing the displayed text. Raphael groups nearby words into natural phrases, trims excess silence between passages and softens the transition at sentence endings. Use the headphones on an open .txt or .text file to start Raphael. Long Markdown documents and plain text stream in short passages. In side-by-side PDF view, select text in either pane and choose **Read selection aloud**. Raphael continues past the first sentence even when the Reader window stayed open during an in-place update. PDF Reader keeps its page and zoom controls centered in the footer; the unused toolbar relocation button has been removed. On the PDF or EPUB page you are viewing, click the headphones to hear Raphael. Pause and resume from the floating panel, or drag the panel to another spot. Polymath prepares the next passage during playback. Archive tabs now show filenames directly below a single-row search toolbar, with the remaining space available for scrolling. Empty archives show a message. The Mac voice picker lists **Raphael** once. It plays louder at the same Pocket Fast pace of 0.79× and hides three older Raphael comparison profiles. Other custom voices remain available. Opening Polymath from Finder while its menu bar helper is running opens the desktop window. The red close button checks for unsaved edits, then quits the desktop app and leaves one small helper in the menu bar. **Open Polymath** launches the app again. **Command+Q** or **Quit Polymath** exits both. Closing the auxiliary presenter window returns to the editor. In **Settings → Voice → Read aloud → Create a custom voice → Clone from audio**, confirm permission and choose **Record and clone my voice**. After recording, Polymath transcribes the sample on this Mac and creates the voice. Manual recording and file import are also available. Fullscreen keeps **Read aloud / Stop** in the upper right and offers a separate highlighter for PDFs that allow annotations. The floating waveform follows Raphael’s playback level. An amber highlight follows each spoken phrase and scrolls into view across page breaks. Stop clears the highlight. EPUB narration starts at the first visible paragraph. The PDF footer aligns the page and zoom fields, including in split view. Active tabs use a neutral border. Raphael (Pocket Fast) uses Texture-tuned A at 0.79× for app UI playback. Fullscreen/F11 hides PDF and EPUB chrome; Escape restores it. Settings scrolling stays within its dialog. The existing compact header, centered media controls, autoplay, background Office previews and selected Utilities remain. Slideshow Escape and End Show restore the editor; closing/reopening retains one Dock identity. Clipboard History retains **Command+D**. [Delivery and validation receipt](docs/validation/macos-1.2.0.json).

**Upgrading from Mac build 92 or earlier:** Save open work and press **⌘Q** before replacing Polymath in Applications. If only the menu bar icon is visible, choose **Quit Polymath** there. The red close button leaves the old menu helper running.

## Selected tool scope

The [user's saved choices](docs/tool-scope/user-choices.json) now control the tool
rollout: **341 rejected, 10 kept, 197 pending**. This replaces the all-548 plan.
The [web selector](web/tool-review/README.md) hides rejected tools by default;
its filters retain access to decisions. Rejected dedicated app entries and direct
tool execution are removed. Pending tools receive no new implementation; reuse
existing workflows for the ten kept tools and build only verified gaps.

Current source exposes **67 Utilities, 27 Image tools, 21 Media tools,
15 PDF directory entries (13 runnable), and 1 business generator**. Shared
engines, file formats, existing documents and undo remain intact. The reduced
scope passed **273 runtime cases across 67 Utilities and 477 rejected-route checks**
on the final signed 0.9.6 app. Native UI and document checks passed; the installed
app verified with no TCP listener. Sidebar categories scroll independently,
workspace links stay fixed and short-window menus remain bounded.
Earlier 291/41/36-tool receipts below are historical, and
202/548 is no longer the implementation target. See [scope and kept tools](docs/tool-scope/README.md).

## Utilities library

Utilities has an original Polymath layout: compact category navigation, searchable
individual tool cards, independent favorites and real draft shortcuts. The five
explicitly kept tools appear first. Forms use a stable Input/Result split on wide
windows and a scrolling stack on smaller windows, with a fixed Run action and
visible validation errors. Light/dark themes and the existing 125% scale remain.

Four duplicate shortcuts are consolidated: Camel Case is in Case Converter;
CSV formatting and CSV↔TSV are in CSV Delimiter Converter. Their old names remain
searchable and saved favorites migrate. Your manual selections and original
Reader, Writer, Sheets, PDF Tools, Images and Video workflows are preserved.
The original-module audit found no complete equivalent for any further retained
Utility; partial overlap alone does not justify removal.
See [Utilities](docs/UTILITIES.md) and the [consolidation mappings](docs/tool-scope/utility-consolidation.json).

## Delivered packages and earlier development builds

Windows **0.9.2 (build 70)** is packaged as
`dist/windows/Polymath-Setup-0.9.2-x64.exe` using Inno Setup and installed per user.
The installed copy passed core editor save/reopen, LaTeX, Whiteboard, video and
archive checks. Offline Whisper transcription passed with the bundled model.
OCR has a recorded false positive; local AI, neural/custom voices and audiobook
generation remain unavailable. See [Windows parity](docs/WINDOWS_PARITY.md) and
the [delivery receipt](docs/validation/windows-0.9.2.json) for evidence and limits.

The delivered Android development APK is **0.9.1 (code 69)** at `~/Desktop/Polymath.apk`, with focused Android emulator checks and local Raphael narration. The installed Mac app and delivered DMG are **1.2.0 (build 100)**, optimized and bundled with offline LaTeX compilation. Functional release acceptance passed; the full security audit remains incomplete. Physical-phone acceptance is still pending. See [migration packaging](docs/MIGRATION_PACKAGING.md) for shared-cache and runtime inputs.

The **0.9.1 Android release (code 69)** compacts Reader's header/footer and
offers narration only when the current document or selection has readable text.
The APK build and package verification passed, along with 27 focused host tests.
Focused final-APK emulator checks passed, and the matching APK is on Desktop.

Mac app and DMG delivery are the current priority. The preceding signed
development candidate was **0.9.4 (build 72)** with 280 Utilities; its bundle was
retired for storage during verification. The pre-selection **291-tool development executable**
built successfully and passed all **1,308 catalogue cases**, including the four new
icon workflows. Its signature verifies. A private-worker JSON compatibility defect
found by the first full-app run is fixed and regression-tested. The subsequent 0.9.5 development app and DMG passed focused native
workflow checks; that receipt is historical evidence for its own snapshot. Optimized-release and comprehensive UI acceptance remain pending. See the
[release plan](docs/testing/mac-tools-release-plan.md) for checks and storage controls.

## Image tools dashboard

The scoped Mac source exposes **27 image tasks** under **Images → Image tools**.
The earlier 41-task implementation and verification are retained below as history.
Searchable cards group conversion, resizing/cropping/rotation, effects and inspection.
Tool pages use compact labeled controls, Original/Result previews, a scrolling
body and a fixed Preview/Save action bar. Batch tasks save copies to a folder or
ZIP; the photo editor keeps its separate session.

The earlier 19-effect set covered color adjustment, tonal filters, blur, sharpening, grain,
vignette, sketch and halftone. Color fields accept typed hex values; a bounded
picker has a visible Done action. Gamma displays a decimal value. All effects
share Strength, keyboard-editable controls and explicit preview before export.
The layout and algorithms are original Polymath work; the external inventory
supplies only the capability checklist.

See [Images](docs/IMAGES.md) for formats and limits, and the
[historical 41-task validation](docs/testing/image-tonal-validation.json) for component,
pixel and visual evidence: 54 focused tests, 58 reviewed captures and 181
running-app cases passed on that signature-verified linked candidate. Cargo stopped
at the storage reserve after linking; this is not a successful full release
build. Earlier [spatial](docs/testing/image-spatial-validation.json)
and [27-task runtime](docs/testing/image-effects-validation.json) receipts retain
their separate snapshots. These receipts do not validate the reduced selection
or establish a new signed DMG.

## Native utilities in development

The **Video → Media tools** source library exposes **21 desktop tasks** after
selection. The following historical 36-task implementation covered video trim,
audio removal/extraction, audio trim/join/volume/fades/channel conversion,
inspection, waveform PNGs, WAV precision/resampling, speed, tempo and pitch;
eight new video candidates add resizing, cropping, rotation, speed changes,
MP4/WebM conversion, compression, frame extraction and thumbnail sheets.
Seven Audio lab candidates add normalization, spectrograms, tones, binaural
channels, keypad tones, frequency sweeps and a metronome. Generators need no
source file and use explicit preview/save actions. Three further candidates add
whole-stream reversal, configurable silence removal and seeded white/pink/brown
noise. Their [signal contract](docs/testing/audio-finish-contract.md) and
[capability inventory](docs/testing/audio-finish-reference-options.json) separate
original behavior from unverified reference controls. The final component pass has
79 tests and 426 reviewed visual states; 340 independent output cases pass,
including 55 new cases. See [current validation](docs/testing/audio-finish-validation.json)
for the successful signed Mac debug build and all 33 authenticated host workflows.
Full native visual review, physical input/listening and installer acceptance remain pending.
Three new Animation source candidates add composited GIF frame extraction,
ordered still-image animation, and short video-to-GIF conversion. Their controls
and layouts are original to Polymath. The full pass has 90 component tests, 417 independent output cases and
486 reviewed visual states. See [GIF validation](docs/testing/gif-tools-validation.json)
and the [original contract](docs/testing/gif-tools-contract-draft.md). That historical Mac
debug build and all 36 authenticated Media workflows passed. This receipt does
not verify the reduced selection; foreground input/listening and release DMG
acceptance remain separate. Installed packages are unchanged.
Original Polymath cards group the tasks; dedicated forms provide waveform ranges,
frame previews, Original/Result playback and safe new-copy exports. The existing
Video timeline retains its own session.

The preceding layout pass compacts source rows and footers, groups preview controls
with the frame comparison, and improves checkbox visibility. It passed 53
component tests, 308 rendered states and quick verification. The unchanged
processing engine inherits 178 independent output checks by exact hashes.
Three bounded Mac link attempts stopped at disk-space reserves; their partial
executables were removed. Running-app layout verification, physical input/listening
and packaged release acceptance remain pending. See [Media tools](docs/MEDIA_TOOLS.md),
[density evidence](docs/testing/media-density-validation.json) and the
[video contract](docs/testing/video-tools-contract.md). The accepted-tool count
and installed packages are unchanged.

The preceding 30-tool Audio lab source passed 66 component tests and 107 independent new output
cases, with all 178 earlier Media output cases rerun successfully. A real
300-second square-wave WAV rendered in about 1.29 seconds on this Mac.
See [Audio lab validation](docs/testing/audio-lab-validation.json) for visual
review and remaining running-app/package gates. These are source candidates.

The Mac **Business documents** chooser retains **one generator, Invoice**.
Nine rejected creation entries are removed. Existing saved files for all ten
document types retain editable item rows, preserved drafts, exact decimal totals,
Writer handoff, actual PDF page preview and strict PDF export. The original
grouped chooser and workbench support light/dark themes and narrow windows.
It is a separate workflow candidate, not
ten newly accepted tools or a delivered installer. See the [guide](docs/BUSINESS_DOCUMENTS.md)
and [validation status](docs/testing/business-documents-validation.md).

Three [Developer workflows](docs/DEVELOPER_WORKFLOWS.md) add 38 searchable Git
commands, 20 composable Gitignore templates and a Cron expression helper with
bundled timezone data. Dedicated native controls preserve drafts and expose
exact Copy actions; Gitignore supports explicit file saving. Cron previews
five- or six-field expressions, calendar macros and daylight-saving transitions.
The signed development candidate passed all 695 runtime cases and focused native
search, edit, copy, save and reopen checks; see the [verification record](docs/testing/developer-workflows-validation.json).
The installed app and DMG remain unchanged.

The [QR scanner](docs/QR_SCANNER.md) source candidate adds image import, explicit
image paste, multiple-code results and an opt-in Mac camera view under Utilities
→ Design. Results preserve original bytes and offer explicit Copy/Open actions.
The signed Mac development candidate passed all **620 runtime cases across 253
tools and 23 catalogues**. Native image import, exact Copy with clipboard
restoration, picker cancellation and blank-image handling passed, alongside
component UI checks, bundled synthetic camera tests and the final source check.
The same candidate passed four native large-media checks using synthetic
513 MiB WAV and 5 GiB MP4 sparse fixtures. Physical-camera acceptance and DMG
delivery remain separate pending gates;
that snapshot retained the historical **202/548** acceptance baseline. See the
[scanner validation record](docs/testing/qr-scanner-validation.json).

Six [QR and barcode generators](docs/CODE_GENERATORS.md) add eight QR content modes,
five linear barcode formats, dedicated image previews and SVG/PNG exports in
Utilities → Design. The signed Mac development candidate passed all 605
runtime cases, six native Generate/Copy/Save workflows and independent scans of
all 12 saved PNG/SVG files. See [verification](docs/testing/code-generators-validation.json)
for UI review and remaining installer/platform checks.

Four preceding [Developer references](docs/DEVELOPER_REFERENCES.md) add searchable ASCII,
HTTP status, HTTP header and MIME tables with original native entry/detail views.
MIME file inspection reads at most 64 KiB and separates content evidence from
filename hints. Bundled reference data covers 128 ASCII values, 64 status codes,
264 headers and 2,757 media types. These are source candidates, with verification
tracked separately from installed-app and DMG delivery.

Six [file workspaces](docs/FILE_WORKSPACES.md) bring the source registry to **278 tools**, with **1,206 bounded positive cases in 29 catalogues**. Production core tests passed (29 file-core and 351 shared-tool tests), app integration compiled, and 67 focused app tests passed. Five full-app workspace tests, 48 reviewed captures and all 1,206 signed-runtime cases now pass. Native OS interactions and release delivery remain pending.

Five preceding [time workspaces](docs/TIME_WORKSPACES.md) brought the source registry to
**272 Utilities**: Time Zone Converter, World Clock, Relative Time, Countdown,
and Stopwatch with Timer/Pomodoro modes. Independent core fixtures cover civil
time gaps/folds, exact elapsed time and lifecycle transitions. That signed
development snapshot contained **272 tools**. Focused host tests and
48 final visual states passed; all 1,185 signed-app runtime cases passed. All 26 scoped native calculation, Copy/Save/cancel, navigation and timing checks passed. Release delivery remains pending.
See the [validation record](docs/testing/time-workspaces-validation.json).

Four [YAML/JSON and SQL source tools](docs/STRUCTURED_FORMATTERS.md) are now
registered in the preceding **267-Utility** snapshot. YAML supports data
formatting and conversion; SQL exposes 13 dialect policies with formatting and
minification. Core verification passed 319 unit tests and all 124 positive/27
rejection fixtures. The app passed 46 UI tests and review of 80 visual states.
The signed development candidate passed **1,057 runtime cases across 267 Utilities**.
All **24 focused native Open/Copy/Save/cancel/reopen checks** now pass across
scoped runs; earlier locator failures remain recorded. Release gates are tracked
in the [validation record](docs/testing/structured-formatters-validation.json).

Four [HTML/CSS formatters and minifiers](docs/MARKUP_FORMATTERS.md) are now
registered in source, with independent language drafts, explicit actions and exact
Copy/Save output. That preceding signed development snapshot contained 263 Utilities. Core, component and
52 visual-state checks passed, as did all 933 signed-app runtime cases and 24 native Open/Copy/Save/cancel/reopen checks.
Release installer acceptance remains pending.
Installed apps and the delivered DMG are unchanged.

Three preceding [identifier, regex and timestamp workspaces](docs/DEVELOPER_IDS_TIME.md)
add Nano IDs/UUIDs, 16 regex presets with a JavaScript tester, and exact
nanosecond/timezone conversion. The signed Mac development candidate passed all
820 runtime fixtures, 266 core unit tests and nine focused UI tests. The real
regex worker timeout and recovery also passed. Five native Nano ID generation,
copy, save/cancel and reopen checks passed; remaining native checks and
release delivery remain pending; see the [verification record](docs/testing/developer-ids-time-validation.json).

The new [HTTP Client and cURL Converter](docs/REQUEST_WORKSPACES.md) are included in the signed **0.9.4, build 72** development candidate. Offline import and eight code targets share a draft; only an explicit native Send action uses the network. Production core, transport and focused app checks pass, together with **all 1,260 data-only runtime cases across 280 tools and 30 catalogues**. The executable SHA-256 is `802fab0d1dc79a6036eb1aef88bef8075c444ff75be5477fae715be930df5a4d`; see the [signed-runtime receipt](docs/testing/request-workspaces-receipts/signed-runtime.json). Native request workflow checks remain pending. The delivered DMG was unchanged; **202/548** records that historical acceptance baseline.

Three [generated image workspaces](docs/GENERATED_ASSETS.md) are being integrated in the Mac source: CSS grain, backgrounds/textures and placeholder images. Combined-app compilation and the 20 promoted rendering tests pass; native workflow and new package acceptance remain pending.

Four [SVG workspaces](docs/SVG_WORKSPACES.md) add source preview, inspection, configurable cleanup and transparent PNG export through an isolated local worker. Production source/component checks pass; native and release gates remain separate.

Four [icon workspaces](docs/ICON_TOOLS.md) add website favicons, ICO frames, letter/emoji icons and app PNG packages. The corrected app builds successfully and all 1,308 actual-app catalogue cases pass; native workflow and release verification remain pending.

The current egui source exposes **67 Utilities** from the earlier 291-tool
registry. Underlying implementations and historical fixtures are preserved;
rejected IDs are excluded from lookup/execution and navigation. The former
**198 Utilities plus four PDF operations (202/548)** baseline describes an older
acceptance snapshot, not the current target.

The local [tool review page](web/tool-review/README.md) explains all **548 tools**,
shows the saved decisions and hides rejected tools by default. The [scope record](docs/tool-scope/README.md)
defines which entries remain available and what work is authorized.

The dashboard groups tools into nine categories with distinct, keyboard-accessible
tiles. Wide layouts place search beside the title and keep Favorites, Recently
used and file/media destinations in one navigation rail. Narrow layouts retain
inline navigation. Search keeps its focus and text when the layout changes.
Tool pages use labeled inputs, flat option groups and explicit actions such as
**Run tool**, **Search references** or **Generate code**, as appropriate. Shared forms keep an action footer; dedicated workspaces place actions beside their inputs or results. Completed results sit beside inputs when space permits, with independent
scrolling; narrow layouts stack them. Copy and Save stay with the result, and
**Use as input** appears only for compatible modes. Drafts survive navigation.

The preceding Text batch adds **Caption Formatter, Line Break Formatter, Hashtag Formatter
and Thread Splitter**, under Utilities → Text. Caption and line-break routes
share one cleanup engine. Hashtags support case, uniqueness, sorting and limits.
Thread previews show individual posts, counts and per-post Copy; complete results
remain available through Copy/Save. X uses weighted counts, Mastodon recognizes
URLs and remote mentions, and SMS uses GSM-7 or UTF-16 counts. Threads and Bluesky
use composer grapheme budgets, not full publishing validation. Processing stays
local, with bounded input, output and parser work. See the [contracts](docs/testing/social-tools-contract.md).

The preceding Developer batch adds searchable **ASCII, HTTP status, HTTP header and MIME references**, with individual entry copy actions and complete JSON exports. MIME inspection reads at most 64 KiB from a selected file and distinguishes detected content from extension suggestions. All reference data is bundled for offline use. See [Developer references](docs/DEVELOPER_REFERENCES.md).

The historical pre-selection corpus contains **33 catalogues, 1,308 positive
cases and 291 IDs**. It is not acceptance evidence for the reduced selection.
The preceding signed Mac development candidate included these references
and the removal of the 512 MiB audio/video opening restriction. It passed all 553
runtime cases; the reference core passed 231 unit and 20 integration tests, and
16 focused app tests passed. [Candidate verification](docs/testing/developer-references-validation.json)
keeps native workflows, visual review and remaining release gates separate.

The preceding Social core run passed **209 unit tests and 15 integration tests**, including
70 social-tool positives, 14 rejection cases and configuration compatibility
checks. The Mac debug candidate passed all **513 runtime fixtures** and six native
Run actions including dashboard search/open/return. Separate harness runs passed
86 shared UI tests and three focused final thread checks. Light/dark GPU and native
captures were reviewed within their recorded scope. See the [validation receipt](docs/testing/utilities-social-validation.json)
and [dashboard review](docs/testing/utilities-242-dashboard-review.json).
Joined emoji currently render as separate monochrome components in the checked
Mac fixture. A new DMG, APK, Windows package and final security audit remain
separate gates; the installed application has not been replaced.

The preceding markup tools extract CommonMark links or HTML plain text without
fetching URLs or executing markup. Their [runtime/UI receipt](docs/testing/utilities-markup-validation.json)
and [native file-panel follow-up](docs/testing/utilities-markup-files-validation.json)
record separate source/binary snapshots and limits. Earlier core, form, Design
preview and package evidence remains linked from the [implementation tracker](docs/TOOLS_PROGRESS.md),
which maps every inventory item to its workspace, status and test procedure.
The [Utilities guide](docs/UTILITIES.md) lists all operations and option limits.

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

The former preview bundles were moved into Applications. The signed development candidate is
`dist/Polymath.app`; the older release-verification bundle was retired. The current installer is `../../installers/Polymath.dmg`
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
- Reader plays local MP3, M4A/AAC, WAV/AIFF/CAF, FLAC, Ogg/Opus, MP4/M4V/MOV, WebM and MKV files inside the Polymath window. The queue starts closed, finds other files of the same media type in the opened file’s folder and plays them in order; Previous and Next work in the player. Music can be sorted by name, artist or album using tags when present. Both players offer 0.5×, 0.75×, 1×, 1.25×, 1.5× and 2× playback, with a full-screen action beside the bottom controls. Speed changes audio pitch. Video and music have immersive full-screen views. Trackpad pinch zooms an image or video; dragging pans zoomed content. Opening reads and checks the file on a worker thread; explicit audio and video opens start playback. Restored sessions and Video editor previews stay silent. Desktop playback controls remain pinned below the stage. Supported video streams are H.264, HEVC, VP9 and AV1, subject to the codec/container combination. The current Mac source reads media from retained file handles and streams decoded audio, removing the former 512 MiB opening and queue limit. Decoder safeguards remain; the installed 0.9.8 Mac app includes this change. The APK and older DMG are unchanged. Unsupported codecs show an error. Playback uses the existing DeckCraft Rust media engine and local audio output, with no network request.
- Video opens read-only in Reader. **Edit video** adds the current clip to the separate Video timeline; **Add videos** can append more in a chosen order. Trim and reorder clips, split or remove video and audio segments, add basic transitions at clip boundaries, and place timed text over the video. **Play** below the preview, or Space, plays the cut with its audio; **Pause** stops it. Left/Right arrows seek 10 seconds. Playback prepares disposable local preview sections; **Export video** writes a separate MP4 to the chosen location and shows progress with Cancel. Audio-only cuts play in Video Studio and export as M4A. Source files are never overwritten. See [Video editor](docs/VIDEO_EDITOR.md).
- The toolbar microphone appears in Writer, Sheets, Slides and PDF Tools, where it dictates into the selected editor field using a bundled local Whisper model. Settings → Voice also offers an opt-in systemwide shortcut: hold Command + Option by default in another app, speak, then release to insert the local transcript. Settings → Shortcuts saves the clipboard, read-aloud and dictation keys. Select text in Polymath or another app and press Control + Option + R by default to hear it with the chosen voice while Polymath is running. Markdown Reader also offers a document Read aloud button and a paragraph context action. The gear or ⌘, opens one Settings window for appearance, chosen folders, dictation language (including Indian languages), and PDF narration voices. In Reader, Settings → Voice reads the open PDF aloud from the current page with an installed macOS voice or a voice cloned inside Polymath; selected PDF text offers **Read selection aloud**. Voice settings create profiles from permitted audio samples and speak pasted text through a bundled local engine. The engine starts when its voice tools are opened, and first playback downloads the selected model. See [Voice](docs/VOICE.md).
- The sparkle action in Reader, PDF Tools and Writer opens **Ask Polymath**. It uses selected PDF or Writer text, or the beginning of a source file; you can edit the text and choose Summarize, Explain, Rewrite or your own instruction. Generation uses Apple's on-device Foundation Model through a bundled Swift helper. Review, copy or explicitly insert the result into Writer. Private Cloud Compute is shown as unavailable because this locally signed build has no Apple PCC entitlement. See [Apple models](docs/APPLE_MODELS.md).
- Clipboard History opens over any app with Command+D by default; change the shortcut in Settings → Shortcuts or pause capture in Settings → Clipboard. After the main window closes, **Open Polymath** in the menu bar starts the desktop app again. Search text, image and file clips, pin important ones above recents, preview, copy or paste back to the previous app. Clips stay in a private local app-support folder. See [Clipboard History](docs/CLIPBOARD_HISTORY.md).

Preferences and recovery data live under `~/Library/Application Support/Polymath/`. No account, telemetry, cloud sync, update check or control server is started by normal launches. The installed egui app uses the local signing certificate; GPUI is ad-hoc signed. Neither is Apple-notarized; the packaging scripts do not change macOS security settings.

## Build

Keep this directory beside the five editor checkouts (`reader`, `writer`, `sheets`, `slides`, `lightcraft`) and `speech-engine`, the local whisper.cpp checkout. Rust 1.95 is pinned. Use one Cargo job on this Mac; the cache is shared with Reader.

The migration bundle selects Voicebox 0.7.0 built locally from pinned upstream source, with verified runtime hashes and dependency notices under `../../installers/voicebox/`. This is not a published upstream release. Isolated offline profile, audio-preprocessing and chaptered export checks passed; the candidate app and DMG have also passed their documented release checks. See [migration packaging](docs/MIGRATION_PACKAGING.md) for provenance and path overrides. Speech models remain local and are not downloaded during packaging.

The repository includes the combined app plus exact sibling revision pins,
integration patches and source overlays in [upstream/](upstream/README.md).
For accepted full-source delivery, see [the active-source workflow](packaging/active-upstream.md).
Use `python3 packaging/bootstrap-upstreams.py --legacy` in a fresh sibling layout to
reconstruct those sources; it refuses to overwrite existing checkouts.
The recorded patches were verified offline against their pinned Git objects.
Private Raphael assets, speech models, locally built Voicebox executables and
platform toolchains require separate provisioning described in that guide.

The Reader playback speed control needs the local Slides media-engine change recorded in [deckcraft-media-playback-speed.patch](patches/deckcraft-media-playback-speed.patch). Apply it to a Slides checkout that does not yet provide `Player::set_speed`; the current workspace already has it.

For routine changes, run `./packaging/verify.sh quick`. Use `./packaging/verify.sh test tests::full_test_name` for one app test, `./packaging/verify.sh visual` for native UI checks, and `./packaging/verify.sh release` for a signed candidate app and DMG. The release pipeline leaves the installed app alone. Keep the shared Cargo cache between edits; clearing it causes a full rebuild.

Mac releases reuse optimized engine objects and unchanged Swift helpers. On the 8 GiB Mac, the first link populated the LLVM cache in 24m 20s of active build time. A forced relink took 22.69s, and a two-file Reader change rebuilt in 2m 50s. Signing, native tests and DMG verification are timed separately. Use `POLYMATH_LINK_JOBS=2` to allow two LLVM workers or `POLYMATH_FAST_MAC_RELEASE=0` to use the standard Rust release linker. [Measured build results](docs/validation/macos-1.0.7.json).


```sh
./packaging/speech-build.sh # reuses the existing small-q5_1 model during bundling
CARGO_BUILD_JOBS=1 cargo build --locked --release
./packaging/bundle.sh
./packaging/build-dmg.sh
open "dist/Polymath.app"
```

`packaging/icons.sh` reproducibly builds the PNG and macOS icon from `assets/icons/polymath.svg`. It needs librsvg and macOS iconutil. Packaging scripts require Python 3.11 or newer.

See the [guide index](docs/README.md) for every workspace and [CODEX.md](CODEX.md) or [Using Polymath with coding agents](docs/USING_WITH_AGENTS.md) for the opt-in authenticated control channel and project-local Claude/Codex connection. See [architecture](docs/ARCHITECTURE.md) for integration details and limitations. See [local validation](docs/VALIDATION.md) for the checks and tested platform. Upstream licenses and attribution are retained; see NOTICE and ATTRIBUTION.md.

Settings → Info & defaults lists every Reader format and its editing destination. **Set as default** requests macOS to make the installed Polymath the default for its declared eligible file extensions, with system consent where required. The historical 0.9.0 bundle declared **131 extensions**, with **129** eligible for default handling. The December candidate manifest declares **134 extensions**, with **132** eligible, adding `.ogv`, `.avi` and `.bik` for the [documented media subset](docs/MEDIA.md#december-source-candidate-additional-formats). These candidate registrations still require packaging/release acceptance; the installed version’s count may differ. The utility backs up previous handlers under `~/Library/Application Support/Polymath/`. It can also be run explicitly with `swift packaging/default-documents.swift --set /Applications/Polymath.app`; `--check` verifies Finder's handlers. HTML (`.html`, `.htm`) stays with your browser so website links keep opening there; Polymath can still open an HTML file through **Open With** or its own file picker. The app and DMG never change defaults automatically. Legacy Excel `.xls` is not included because its import workflow is not implemented.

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
