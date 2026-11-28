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
