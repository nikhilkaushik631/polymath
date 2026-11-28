# Polymath for Windows — egui development build

## Launch

Extract the entire `Polymath` folder from `Polymath-Windows-x64.zip`, then open
`Polymath.exe`. Keep the supplied DLLs beside the executable. The package is
64-bit and unsigned; it has been cross-compiled on macOS, not launched on Windows.
It uses egui. The GPUI app is separate.

Reader opens supported documents for preview. Choose Edit to use Writer, Sheets,
Slides or Images. Whiteboard, PDF Tools and Compress are also included. Save
important edits explicitly.

## Local data and optional features

Preferences use `LOCALAPPDATA/Polymath`. `POLYMATH_DATA_DIR` overrides that location
for isolated testing. Normal launches start no control server.

Video workflows require separately installed `ffmpeg` and `ffprobe` on PATH.
macOS speech, global dictation, clipboard-history helpers, Apple AI and the macOS
USB-phone helper are not Windows implementations. OCR and private voice models
are not bundled. Images' optional Chinese/Japanese craft-fonts assets are absent.
Font and upstream notices are included in `licenses/`; imported DLLs are listed
in `DLL-IMPORTS.txt`.

## Source and verification

This package was built from local, uncommitted app and sibling-engine changes.
Nothing was pushed or published. Reproduction requires the sibling Reader,
Writer, Sheets, Slides and Lightcraft checkouts with those changes, Rust 1.95.0,
and the repository's `packaging/windows-build.sh` cross-build script.

A Windows graphics, file-picker, clipboard and document-editing smoke test is
still required before treating this as a validated Windows release.
