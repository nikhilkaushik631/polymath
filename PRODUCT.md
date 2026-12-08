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

Utilities brings 198 native Rust text, data, calculator, design, business and security
operations into the shared app, including URL/developer, IP/random and statistical
helpers, exact-decimal business arithmetic and synthetic JSON/CSV generation.
All 198 have passed core tests, and the ten newest forms passed scoped macOS
native checks on the 198-tool candidate. The shared UI passed 14 tests at the 171-tool
milestone; representative 188-tool macOS native checks and whole-host save/reopen
checks also passed, including native Utilities import/cancel/export/reopen.
This does not certify every tool form, Android or Windows. Users search a catalogue, enter or import UTF-8
text, adjust explicit options and run locally, then review, copy or save the
result. Existing documents are not changed by running a tool. Desktop uses a
268-point catalogue sidebar; phones use one scrollable form with 48-point touch
targets. Eight in-memory sessions preserve work while switching tools, with
confirmation before reset or replacement. Only favorites and recent tool IDs
enter preferences; inputs, outputs and secrets do not.

This is source progress, not a new delivered package or a parity claim. The
[Utilities catalogue](docs/UTILITIES.md) lists every implemented ID, option,
processing limit and remaining inventory count. Installer/APK delivery and
physical-device validation remain separate release gates.
