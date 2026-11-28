# Platform builds

## Source and verified package status — 2026-11-29

The Android source revision is **Polymath 0.8.9 / code 67** (`0.8.9-android-dev`),
using egui 0.37 and pinned framework sources in `../framework/`. Its portrait
UI, selection and native Video changes are in validation. **No 0.8.9 APK or
replacement DMG is delivered yet.** Windows and Android use egui; GPUI remains a
separate macOS app.

The verified **0.8.8/code 66 development APK** and matching Desktop copy remain
current. The Mac **0.8.8/build 66 DMG** passed release checks and is delivered in
`../../installers/Polymath.dmg`; the installed Mac app remains **0.8.6**. Windows
packaging is still pending. Physical-device acceptance remains unverified; an
actual emulator run for 0.8.9 is planned but has not run. Older emulator results
and desktop phone previews do not validate this revision. See
[Android source scope](ANDROID.md),
[interface review](ANDROID_UI_REVIEW.md) and [upstream migration](UPSTREAM_MIGRATION.md).

The migration depends on sibling engine/framework checkouts and integration
changes. Exact pins, patches, overlays and the bootstrap script are published on
`main`; follow [the reconstruction guide](../upstream/README.md). The earlier
egui/GPUI source is preserved on `egui-gpui-baseline`. Private model and runtime
inputs remain separately provisioned.

## Android

The ARM64 host uses GameActivity 4.4.0, Android API 26 minimum and API 35
compile/target levels. It provides a dedicated phone shell over shared editors,
Android document import/export and text/HTML clipboard integration. The desktop
USB/MTP transfer worker is excluded from the APK. See [Android usage](ANDROID.md).

Android content bounds now supply system-bar and keyboard safe insets, with a
redraw on content-bound changes. Background-save requests also flush Reader's
PDF recovery snapshot into private storage. These implementations still need
physical-device checks for IME transitions, rotation, pause/process death and
document-provider lifecycle; desktop tests do not establish those behaviors.

On macOS with JDK 17, run from `upstream-migration/polymath`:

```sh
# Bootstrap only when the local tools are missing; review SDK license prompts.
./packaging/android-tools.sh
./packaging/android-build.sh
```

The bootstrap pins NDK 28.2.13676358, Gradle 8.13, AGP 8.9.3 and Rust 1.95.0.
SDK/tool downloads and Gradle caches are stored in `.toolchains/`. Gradle uses one
worker, a 768 MiB heap and 384 MiB metaspace cap. The build compiles native Rust
with the release profile (`opt-level=2`, LTO disabled), then packages
`assembleDebug`. Its output path is `dist/android/Polymath-arm64-debug.apk`.
This is a **development-signed APK containing optimized native code**. No
production release signing configuration or Play Store package is supplied.

The 0.8.8 APK is **476,000,223 bytes**, SHA-256
`c129c46ec8c5e4a50c239814297c8c5b57b82324b6ab85036fc475900d3f89e2`.
Signature and certificate continuity, ZIP CRC, ARM64-only contents, native dependency
availability, exclusion of desktop USB/Voicebox runtimes, Raphael asset hashes,
and 16 KiB ZIP/ELF LOAD alignment passed. See the public
[package receipt](validation/android-0.8.8.json). The 119-check phone preview matrix and 49-check Reader/PDF Tools
follow-up ran on desktop; they are not Android runtime acceptance.

After a successful build, verify the APK before installation:

```sh
JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home \
  .toolchains/android-sdk/build-tools/35.0.0/apksigner verify --verbose \
  dist/android/Polymath-arm64-debug.apk
.toolchains/android-sdk/build-tools/35.0.0/zipalign -c -P 16 4 \
  dist/android/Polymath-arm64-debug.apk
```

Install with `adb install -r dist/android/Polymath-arm64-debug.apk` on an ARM64
device. Signature/alignment checks and desktop mobile-preview tests do not
replace device testing of touch, IME, rotation, URI permissions and lifecycle.

## Windows

The macOS cross-build requires Homebrew `mingw-w64` and the Rust Windows GNU
target. Once those tools are present:

```sh
./packaging/windows-build.sh
```

The intended output is `dist/windows/Polymath-Windows-x64.zip`, containing
`Polymath.exe`, required MinGW runtime DLLs, licenses and build notes. Extract the
folder before launching. Preferences use `LOCALAPPDATA/Polymath`;
`POLYMATH_DATA_DIR` overrides that location for tests. The executable is not
Authenticode signed. Confirm PE architecture, imported DLLs, ZIP integrity and
hashes for the new artifact; prior-build DLL findings do not carry forward.
A Windows runtime test remains necessary. See [Windows notes](WINDOWS.md).

## Runtime boundaries

The verified **0.8.8 APK** disables the Video workspace with a visible explanation. A restored or
requested Video workspace returns Home, and edit-video imports are rejected
before probing. Compress rejects audio/video files before queueing them; PDF,
supported Office and image compression remain available. FFmpeg media importing,
decoding and export are not bundled; a native Android editing pipeline is pending.
Desktop mobile-preview retains desktop capabilities.

The **0.8.9 source** adds Android-native local Video playback and MP4 export
through Media3/platform codecs: up to 64 trimmed/reordered clips, cuts and
mute/original audio. It rejects titles, non-cut transitions, extra audio tracks,
modified gain and audio-only output; original audio must stay aligned with its
clip. Native compilation, package checks and actual Android runtime acceptance
must complete before this is described as delivered. Compress's audio/video
restriction remains unchanged.

Android includes native Pocket Raphael narration with the verified private voice
pack. It excludes the desktop Voicebox runtime, Qwen/Lux cloning, audiobook
generation/export, macOS global dictation, clipboard history, Apple AI and USB
phone browsing. Clipboard support is text/HTML, not image/file lists. ZIP
extraction uses native Rust; RAR/7z extraction and OCR models are absent. Full CJK font coverage in
Images and Android screen-reader behavior remain unverified for this migration.

Windows media tools require a separately available FFmpeg installation. The
macOS Voicebox/Pocket executables and Swift helpers are not Windows services;
this package does not provide their speech workflows. macOS packaging must use
the rebuilt source-pinned Voicebox runtime with MCP disabled by Polymath, verified
hashes and matching notices. See [migration packaging](MIGRATION_PACKAGING.md).

## Serial build order and storage

Complete mobile/settings acceptance and patched Voicebox runtime validation first.
Build one platform at a time. The 0.8.8 Android and macOS artifacts are verified;
the 0.8.9 Android source requires new checks and a replacement package. Windows
remains a separate pending deliverable. The optimized
macOS candidate command is `./packaging/verify.sh release`; it writes
`dist/Polymath-verify.app` and `dist/verify/Polymath.dmg` without installing them.
Run the final security audit after artifacts and their checksums are finalized.

All Cargo builds use one job and share the configured `../../reader/target` cache.
`CARGO_TARGET_DIR` overrides it; `POLYMATH_ANDROID_TARGET` overrides Android alone.
Check free space between platforms: cold release compilation needs additional
cache space, and DMG creation temporarily copies the complete app before
compression. Preserve the shared debug cache, installed apps, source and user
files. Retain final artifacts, dependency notices and receipts before considering
cleanup of this run's verified temporary outputs. Do not rerun tool bootstrap or
clear caches simply because a previous build used a different platform.
After verifying this APK, its Gradle staging and JNI duplicate outputs were
removed. Later user-requested cleanup removed the completed
`../../reader/target/aarch64-linux-android` cache, `.toolchains/gradle-cache`,
superseded `dist/native-preview`, a failed Voicebox binary and the original
checkout's old APK. It reclaimed about 6 GiB of actual disk space, leaving about
13.7 GiB free at the time of cleanup. The current APK, SDK/Gradle distribution,
active macOS release cache, sources and user documents were preserved. See
`artifacts/upstream-migration/user-build-artifact-cleanup.json` for exact paths
and measured space. That cleanup predates the final 0.8.8 rebuild. Current
APK/DMG receipts above supersede the older artifact status; completed APK
staging and Voicebox build environments were again removed after verification.

### Final delivery cleanup — 2026-11-29

After verifying the final Desktop/repository APK copies and delivered DMG,
completed Gradle staging/JNI copies, Voicebox build environments and the
superseded full 0.7 runtime were removed. The final Android-only compile cache
(`../../reader/target/aarch64-linux-android`) was also removed under the owner's
storage-cleanup request. This last step recovered **7,095,721,984 bytes** of
available space, leaving **14,712,582,144 bytes (13.70 GiB)** free at measurement.
The shared macOS `target/release` and `target/debug` caches, SDK/Gradle tooling,
Raphael assets, installed apps and final packages were preserved. A future native
Android rebuild will recreate its cache. See the [cleanup receipt](validation/storage-2026-11-29.json).
