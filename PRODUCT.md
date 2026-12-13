# Polymath

## Register
product

## Users and purpose
A single local macOS application for previewing PDFs, office documents and source files, writing documents and Markdown/plain text, working with spreadsheets, creating presentations, editing images, drawing and arranging whiteboards, playing local audio/video, assembling video clips, compressing local files, extracting archives, recalling clipboard clips across apps, and asking Apple's on-device model about selected text. The owner switches between these tasks throughout a day and uses coding agents to author files.

## Direction
One application, one window, one installer. Home is the workspace switcher; a compact global bar returns to it. Reader is a focused read-only PDF, office, image and source viewer; an Edit action opens the original in the right workspace. Video has a local timeline for trim, order, audio, basic clip transitions, timed text and MP4 export. Compress gathers PDF, Office, image, audio and video files in a batch queue and publishes smaller copies. Whiteboard offers local ink, shapes, notes, image placement and object transforms on a pannable canvas. A Music launch card opens local audio in the Reader player and its folder queue. Writer is also the common editor for Markdown and plain text, with a native Save As format choice. PDF Tools is a separate workspace backed by the same PDF session. Workspace switches keep unsaved documents and undo histories. Native folder permissions, no account, no cloud integration, no update checks. Preserve the five engines, original licenses, document colors, and photo colors.

## Selected tool scope

The [saved user decisions](docs/tool-scope/user-choices.json) replace the all-548
rollout: **341 rejected, 10 kept, 197 pending**. The web selector hides rejected
entries by default. App menus/search and direct tool entry points exclude
rejected IDs; pending tools receive no new implementation. Kept tools reuse
existing capabilities where possible.

Current source exposes **67 Utilities, 27 Image tools, 21 Media tools,
15 PDF directory entries (13 runnable), and one business generator**. Removing
these dedicated entries does not delete shared engines, supported file formats,
existing document editing or undo. Four exact duplicate shortcuts are consolidated
into Case Converter and CSV Delimiter Converter; saved selections remain unchanged.
The original-module audit found no further complete equivalents among the retained
Utilities. The signed 0.9.6/build74 app passed 273 retained runtime cases, 477
rejected-route checks and focused native UI/document checks. The app and verified
DMG were delivered on 14 December 2026; all 1,353 mounted files match. See the
[delivery receipt](docs/validation/macos-0.9.6.json). Optimized release and full
security audit remain pending. Earlier 291/41/36-tool receipts and the 202/548 baseline are
historical, not the current target. See [tool scope](docs/tool-scope/README.md).

## Appearance
Neutral surfaces in light and dark modes, with restrained workspace accents: blue for Reader and PDF Tools, teal for Writer, green for Sheets, terracotta for Slides, amber for Images, and coral for Video. A distinct original Polymath application icon and matching workspace and utility symbols. Text and controls default to 125% scale; sidebars remain narrow.

## Android development edition

The egui Android host exposes the shared editor suite through phone navigation, touch tool drawers, file tabs and app-owned document storage. Android imports and exports use its system document picker. The phone interface covers every workspace; platform helper parity is tracked separately, especially FFmpeg media, speech, OCR models and clipboard formats. This is a development APK, not a store release. See [Android](docs/ANDROID.md) and [platform builds](docs/PLATFORM_BUILDS.md).


## Utilities in the current egui source

Utilities exposes **67 enabled native Rust operations** in the shared app.
They cover text, structured data, code and web helpers, math and conversions,
design, security and privacy, and business arithmetic. Its redesigned tool-library overview starts with the five retained Utilities
selected by the owner, then real draft sessions and grouped individual tool cards.
Original Polymath cards and an aligned Input/Result workbench share compact native
navigation. A compact desktop rail opens the overview, categories, favorites and
recent tools. Categories scroll independently, workspace links remain fixed,
and short-window menus stay within the available area.
Search matches every entered token across names, IDs, descriptions and categories.
Continue working shows actual in-memory drafts and results; favorites and recent
entries use the user's recorded tool IDs.

Users open a tool, enter or import UTF-8 text, adjust explicit options and run
locally, then review, copy or save the result. Existing documents are not changed
by running a tool. Narrow windows and phones show one scrollable library or form
at a time. Links to PDF Tools, Images, Video and Compress reuse those existing
workspaces. Eight in-memory sessions preserve work while browsing categories or
switching tools, with confirmation before reset or replacement. Only favorites
and recent tool IDs enter preferences; inputs, outputs and secrets do not.

The historical baseline was **198 Utilities plus four PDF operations
(202/548)**; it is no longer the rollout target. The pre-selection fixture corpus
contained **33 catalogues, 1,308 positive cases and 291 IDs**. The following
batch descriptions retain implementation and validation history; they do not
claim those dedicated entries remain enabled or verify the reduced selection.

The [HTML/CSS formatting workbench](docs/MARKUP_FORMATTERS.md) adds four source
candidates with separate language drafts and exact source-only output. Verification
is underway; the preserved signed development app contains the preceding 259 tools.

The [identifier, regex and timestamp workspaces](docs/DEVELOPER_IDS_TIME.md)
add three source candidates. Their independent catalogue has 125 positive cases;
source and platform verification remain separate.

The [Developer workflows](docs/DEVELOPER_WORKFLOWS.md) add a categorized Git
command reference, a 20-template Gitignore generator and a Cron calendar preview.
Copy acts on the displayed command, example, ignore file or expression. Saved
ignore files use a chosen destination; no repository or scheduler is changed.
Cron uses bundled timezone data and preserves explicit reference instants.
Native and package verification are tracked separately from source registration.

Six [QR and barcode generators](docs/CODE_GENERATORS.md) live under Utilities →
Design. Eight QR modes encode links, text, WiFi, email, phone, SMS, contacts and
coordinates. Five linear formats cover Code 128, Code 39, EAN-13, UPC-A and EAN-8.
Users choose size, colors and applicable correction, margin or label options,
then explicitly generate a preview, copy the encoded content, or save PNG/SVG.
Editing clears stale results; standalone SVGs outline barcode labels. All
processing stays local. Check digits validate number structure, not GS1 assignment
or retail print certification. QR scanning now has a separate [source workflow](docs/QR_SCANNER.md); its native and package acceptance is in progress.
The [generator validation record](docs/testing/code-generators-validation.json)
separates core fixtures, independent image decoding, UI checks and release gates.

The preceding four [Developer references](docs/DEVELOPER_REFERENCES.md) provide
searchable ASCII, HTTP status, HTTP header and MIME tables, individual entry Copy
and complete JSON export. Selected-file MIME inspection reads at most 64 KiB and
distinguishes content evidence from filename hints. Their
[246-tool verification record](docs/testing/developer-references-validation.json)
belongs to that earlier development candidate.

Three [generated asset workspaces](docs/GENERATED_ASSETS.md) provide CSS grain,
backgrounds/textures and placeholder images in the current Mac source. Native
preview controls, per-tool drafts and explicit image export use an original Rust
renderer. Production integration and release acceptance remain in progress.

### Earlier Utilities verification snapshots

The following counts and checks describe their recorded batches, not the current
259-tool registry or a newly delivered installer. Later source changes require
their own validation.

The preceding four-helper batch provides calendar age, English currency wording with Indian
grouping, clock/duration arithmetic and supplied-rate tax. Their [core/UI/GPU checks and Mac debug build](docs/testing/utilities-236-integration-receipt.json) passed; native/export/package validation remains pending. Currency wording has a prominent wrapped phrase and a **Copy words** action alongside complete JSON export.
The preceding two Text candidates extract CommonMark links/images/reference definitions
or HTML plain text with entity decoding and optional image alt text. Both are
local, bounded text transformations; they never open extracted destinations or
execute markup. Their final locked, offline core run passed 190 unit and 11 integration
tests, including 40 new goldens and nine rejection cases after the HTML safety
checks. Final focused host checks passed 78 tests; four GPU cases and 12 reviewed
images cover both new forms. The rebuilt Mac debug app passed all 443 runtime
cases across 238 tools. Two native Run clicks passed with API-populated inputs
and both captures reviewed. A later [native file follow-up](docs/testing/utilities-markup-files-validation.json)
passed eight scoped import/cancel/export/reopen checks on that 238-tool binary.
File integrity passed, but the harness disabled system fonts and showed a missing
emoji glyph; this is not complete Unicode visual acceptance. Broader native
editing, packaging and audit remain separate gates.
The preceding four Text candidates format captions, protect line breaks, clean
hashtags and split numbered threads. Caption Formatter and Line Break Formatter
share the same formatting engine. Hashtags expose case, sorting and maximum
count; thread results expose complete per-post text and actual budget counts.
Threads/Bluesky composer limits are not a guarantee of publishing-API validity.
The [social contracts](docs/testing/social-tools-contract.md) and
[70 positive/14 negative fixtures](docs/testing/utilities-social-tools.json) passed
in that batch's core run: **209 unit and 15 integration tests**, including 19 Social
unit tests. The host suite passed **86 tests, two ignored**, including every
242-tool desktop/narrow form. Three final focused workflow/visibility checks passed
using the recovered linked test executable after a Cargo storage-guard interruption;
this was not a successful Cargo run. They cover short/long post visibility at
960/360-point widths and exact Copy. The [final GPU review](docs/testing/utilities-242-final-render-review.json)
covers 12 cases across six tools in light/narrow-dark: 38 retained images, 36
byte-identical to prior reviewed frames and two corrected thread images reviewed
individually. Post text is visible and the singular count is corrected. That corpus had
**20 catalogues, 513 positive cases and 242 IDs**. Quick verification and the Mac
development build passed (SHA-256 `d89b925595e7b70dad7b43c08cb0631636be8954dcb506795a2ecf2203461f38`),
as did all 513 runtime fixtures. Scoped native checks passed six Run clicks:
four Social tools, one Unicode thread and one dashboard-launched Uppercase run.
Category/search/open/return navigation passed. Four Social, six dashboard and
one Unicode screenshot were reviewed. The joined woman-technologist emoji renders
as separate monochrome components despite correct bytes/counts; full Unicode
shaping is not established. Native field editing/file panels, a current DMG,
release validation and audit remain pending; see [batch evidence](docs/testing/utilities-social-validation.json).
Earlier 238-tool tests remain historical evidence.
The 236-tool results above remain evidence for that earlier snapshot only.
The scoped native checks do not establish acceptance of every dashboard path
or tool option. This source description
is not a newly delivered installer/APK or a feature-parity claim. The
[Utilities catalogue](docs/UTILITIES.md) records options, processing limits and
current test evidence; platform and physical-device validation remain separate
release gates.
