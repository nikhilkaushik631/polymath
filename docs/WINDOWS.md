# Polymath for Windows — egui development candidate

The migrated **0.8.7 Windows cross-build is pending**. No Windows ZIP has been
produced from this candidate, and it has not been launched on Windows. The
instructions below describe the intended package after a successful build.

## Launch

Extract the entire `Polymath` folder from `Polymath-Windows-x64.zip`, then open
`Polymath.exe`. Keep the supplied DLLs beside the executable. The package is
intended to be 64-bit and unsigned, cross-compiled on macOS. It uses egui.
The GPUI app is separate.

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
The packaging script includes font and upstream notices in `licenses/` and
records imported DLLs in `DLL-IMPORTS.txt`.

## Source and verification

The candidate source contains local, uncommitted app and sibling-engine changes.
Nothing was pushed or published. Building requires the sibling Reader,
Writer, Sheets, Slides, Lightcraft and framework checkouts with those changes,
Rust 1.95.0, and the repository's `packaging/windows-build.sh` cross-build script.
The macOS builder requires Homebrew `mingw-w64`, CMake, Python 3.11 or later
and Rust's `x86_64-pc-windows-gnu` target. When NASM is absent, the script uses aws-lc's
included Windows x64 assembly objects via `AWS_LC_SYS_PREBUILT_NASM=1`;
assembly remains enabled. Packaging uses a fresh temporary directory and only
replaces the previous ZIP after archive validation succeeds.

A Windows graphics, file-picker, clipboard and document-editing smoke test is
still required before treating this as a validated Windows release.
