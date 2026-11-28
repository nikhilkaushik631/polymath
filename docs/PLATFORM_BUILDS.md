# Windows and Android builds

## Current source and Git status — 2026-11-18

Both platform builds use **egui**. Android has a dedicated phone layout over the
shared editors; Windows retains the desktop layout. GPUI remains separate.
See [Android usage](ANDROID.md) for touch navigation and document storage.

The latest app and sibling-engine changes are uncommitted locally. App HEAD and
cached `origin/main` point to `0d1be18` (2026-10-30). A live read of
`git@github.com:nikhilkaushik631/polymath.git` returned “Repository not found”,
which can indicate missing access or a moved repository. Nothing was committed,
pushed or uploaded. A clean clone of the app alone cannot reproduce these builds:
Reader, Writer, Sheets, Slides and Lightcraft have required local changes too.

## Android

The host uses GameActivity 4.4.0, egui/eframe 0.36, Android API 26 minimum and API
35 target. The development package is ARM64 only. Native file picking imports
working copies into private app storage; export uses Android's system picker.
Text/HTML clipboard and system confirmation dialogs use the private Activity
bridge. The manifest requests no network or broad storage permissions.

On macOS, install JDK 17 (for example `brew install openjdk@17`), then:

```sh
./packaging/android-tools.sh
./packaging/android-build.sh
```

The bootstrap pins command-line tools 12.0, NDK 28.2.13676358, Gradle 8.13 and
Rust 1.95.0. AGP is 8.9.3. Downloads and Gradle caches stay in `.toolchains/`;
Cargo outputs stay in `artifacts/platform-build/`. SDK license review is part of
the bootstrap. Output: `dist/android/Polymath-arm64-debug.apk`.

Install on an ARM64 Android device with `adb install -r <apk>`. This is a debug
signed development package, not a Play Store release. Validate touch, keyboard,
rotation, background/restore, file picking and export on the intended device.

## Windows

The macOS cross-build needs `mingw-w64` and the Rust Windows GNU target:

```sh
brew install mingw-w64
rustup target add --toolchain 1.95.0 x86_64-pc-windows-gnu
./packaging/windows-build.sh
```

Output: `dist/windows/Polymath-Windows-x64.zip`, containing `Polymath.exe` and
license/build notes. Extract the folder before launching. Preferences use
`LOCALAPPDATA/Polymath`; `POLYMATH_DATA_DIR` overrides that location for tests.
The executable is not Authenticode signed. Cross-compilation is not proof of
Windows graphics, clipboard or audio behavior; a Windows runtime test is required.

The release cross-build completed on 2026-11-18. PE x64 headers, DLL imports and
ZIP integrity passed inspection; this executable needs no separate MinGW runtime
DLLs. The ZIP SHA-256 is
`4f9b005c242ce8c27d9ab778e917cbdd2b11745c30bf9953e2b2faa7a6089f37`. See [Windows launch notes](WINDOWS.md).

## Platform boundaries

The APK exposes all creative workspaces, but macOS helper services are not
portable implementations. FFmpeg video preview/export and video compression
are not bundled on Android. macOS speech, global dictation, clipboard history,
Apple AI and USB phone browsing remain unavailable there. OCR models and private
voice models are not shipped. Android clipboard supports text/HTML, not images
or file lists. ZIP listing/extraction is native Rust; Android does not extract
RAR/7z. Windows media workflows require a separately available FFmpeg installation;
macOS Swift helpers are not included in the Windows package.

## Storage and validation

Run only one Cargo build at a time, with one job. These scripts share an isolated
platform cache and leave the installed macOS apps unchanged. Retain the final
APK/ZIP and checksums; discard emulator images and intermediate platform targets
when storage requires it. Do not delete source, private documents or the shared
Reader cache as part of routine platform builds.

Build and device results are recorded in `docs/ANDROID_VALIDATION.md`. The
temporary Android SDK, emulator, Gradle intermediates, isolated platform Cargo
cache and duplicate unpacked Windows package were removed after validation to
recover storage. Source, APK/ZIP, checksums, logs and screenshots remain. The
shared Reader cache and installed Mac apps were retained. Run the bootstrap again
before rebuilding Android; platform rebuilds will compile from a fresh cache. A successful compile alone does not establish feature
parity or phone accessibility.
