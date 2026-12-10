# Polymath

## Register
product

## Users and purpose
A single local macOS application for previewing PDFs, office documents and source files, writing documents and Markdown/plain text, working with spreadsheets, creating presentations, editing images, drawing and arranging whiteboards, playing local audio/video, assembling video clips, compressing local files, extracting archives, recalling clipboard clips across apps, and asking Apple's on-device model about selected text. The owner switches between these tasks throughout a day and uses coding agents to author files.

## Direction
One application, one window, one installer. Home is the workspace switcher; a compact global bar returns to it. Reader is a focused read-only PDF, office, image and source viewer; an Edit action opens the original in the right workspace. Video has a local timeline for trim, order, audio, basic clip transitions, timed text and MP4 export. Compress gathers PDF, Office, image, audio and video files in a batch queue and publishes smaller copies. Whiteboard offers local ink, shapes, notes, image placement and object transforms on a pannable canvas. A Music launch card opens local audio in the Reader player and its folder queue. Writer is also the common editor for Markdown and plain text, with a native Save As format choice. PDF Tools is a separate workspace backed by the same PDF session. Workspace switches keep unsaved documents and undo histories. Native folder permissions, no account, no cloud integration, no update checks. Preserve the five engines, original licenses, document colors, and photo colors.

## Appearance
Neutral surfaces in light and dark modes, with restrained workspace accents: blue for Reader and PDF Tools, teal for Writer, green for Sheets, terracotta for Slides, amber for Images, and coral for Video. A distinct original Polymath application icon and matching workspace and utility symbols. Text and controls default to 125% scale; sidebars remain narrow.

## Android development edition

The egui Android host exposes the shared editor suite through phone navigation, touch tool drawers, file tabs and app-owned document storage. Android imports and exports use its system document picker. The phone interface covers every workspace; platform helper parity is tracked separately, especially FFmpeg media, speech, OCR models and clipboard formats. This is a development APK, not a store release. See [Android](docs/ANDROID.md) and [platform builds](docs/PLATFORM_BUILDS.md).


## Utilities in the current egui source

Utilities brings **236 registered native Rust operations** into the shared app.
They cover text, structured data, code and web helpers, math and conversions,
design, security and privacy, and business arithmetic. Its tool-library overview
has readable category cards, brief summaries and registry-derived counts. A
212-point desktop rail opens the overview, categories, favorites and recent tools.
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

The acceptance baseline remains **198 Utilities plus four PDF operations
(202/548)**. Thirty-eight additional Utilities are registered source candidates.
The newest four provide calendar age, English currency wording with Indian
grouping, clock/duration arithmetic and supplied-rate tax. Their [core/UI/GPU checks and Mac debug build](docs/testing/utilities-236-integration-receipt.json) passed; native/export/package validation remains pending. Currency wording has a prominent wrapped phrase and a **Copy words** action alongside complete JSON export.
Earlier core, scoped native and file-panel results do not establish native
acceptance of the new dashboard or every tool option. This source description
is not a newly delivered installer/APK or a feature-parity claim. The
[Utilities catalogue](docs/UTILITIES.md) records options, processing limits and
current test evidence; platform and physical-device validation remain separate
release gates.
