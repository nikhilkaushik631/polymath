# Android validation

## Raphael development APK — 2026-11-28

**Polymath 0.8.8-android-dev, code 66** is built and copied to
`~/Desktop/Polymath.apk`. The repository output is
`dist/android/Polymath-arm64-debug.apk`; both copies match.

- Size: **476,000,223 bytes**.
- SHA-256: `c129c46ec8c5e4a50c239814297c8c5b57b82324b6ab85036fc475900d3f89e2`.
- Passed: native release compilation, Gradle assembly, certificate continuity,
  APK signature, ZIP CRC, ARM64-only contents, 16 KiB ZIP/ELF alignment and
  resolution of every native dependency to a packaged or API-26 system library.
- Approved Raphael model/tokenizer/private voice hashes and playback parameters
  match the embedded pack. No desktop transfer helper or Voicebox runtime is included.
- Public [package receipt](validation/android-0.8.8.json); local detailed delivery
  receipt: `artifacts/android-design/raphael-apk-pdf-edit-delivery.json`.

Focused host regressions passed for mobile forms (6), shell (9), Images Settings
Escape (1), narration (8), source speech (1), and asynchronous PDF edit routing (1). Native desktop checks passed for
Files (27), Slides/Images dialogs (25), and slideshow exits (4). Their public
receipts are in `docs/validation/`. These are desktop layout/behavior checks.

**No phone or emulator acceptance is claimed for this APK.** The owner will test
Raphael audio, startup speed, likeness, Stop/background behavior, document pickers,
touch scrolling, IME and rotation. The portable CPU probe on Mac does not establish
Android performance. Development signing is not Play Store release signing.

## Historical migration APK 0.8.7 — 2026-11-28

**Polymath 0.8.7-android-dev, code 65** is built for ARM64 with optimized native
code and development signing. This candidate has **not** been installed or
accepted on a physical Android device or emulator.

- Artifact: `dist/android/Polymath-arm64-debug.apk`.
- Size: **379,083,865 bytes**.
- SHA-256: `98f84ad268d66b8c771064871f4b4366ff4294452a6903d9ee2720b7b61fa110`.
- Passed: release native build, Gradle debug assembly, APK signature verification,
  ZIP CRC, ARM64-only native contents, absence of the desktop USB helper,
  16 KiB ZIP alignment and 16 KiB ELF LOAD segment alignment.
- Package receipt: `artifacts/android-design/apk-final-package.json`.
- Build log: `artifacts/android-design/apk-final-build.log`.

The desktop phone preview passed **119 checks** across light/dark, portrait/short
layouts and document preservation. Final Reader/PDF Tools acceptance passed
**49 checks**, including menu Escape, catalog scrolling, full-height Export,
Back navigation and Edit/Done, without refused-input retries. Evidence is in
`artifacts/android-design/native-final/report.json` and
`artifacts/android-design/reader-tools-fullheight-verified/report.json`.
These checks do not establish Android touch, IME, TalkBack, document-provider,
rotation or lifecycle behavior. Production signing and Play Store delivery are
not included.

Verified Gradle staging and JNI duplicate outputs were removed after packaging.
Subsequent user-requested cleanup also removed the completed Android native target
cache, Gradle cache and old APK. The current APK, SDK/Gradle distribution and
active macOS compilation cache remain. The cleanup receipt is
`artifacts/upstream-migration/user-build-artifact-cleanup.json`. This APK predates
the later desktop-only presenter-default and root-window close fixes; it was not
rebuilt for those changes.

The older record below is historical evidence only. Its artifact checksum,
emulator outcomes and package size do not describe the current APK.

## Historical development validation — 2026-11-18

The test environment is an isolated ARM64 Android API 35 emulator on this Mac.
Initial checks used 1080×1920 at 420 dpi; subsequent checks used 720×1280 at
280 dpi (both about 411 logical points wide). Documents are synthetic. No
physical phone has been tested.

### Build and focused checks

- Android native/Java/resource builds and APK installation passed during development.
- Four Android IME regressions passed: composition, deletion/correction, UTF-16
  Unicode offsets, and focus changes. Run `rustc --edition 2021 --test
  tests/android_ime.rs -o /tmp/polymath-ime-tests && /tmp/polymath-ime-tests`.
- Android bridge and mobile toolbar unit tests passed (three tests).
- Root formatting and whitespace checks passed during implementation.
- Final ARM64 APK builds, installs and launches after Android boot completes.
- APK v2 signature verification and 16 KB ZIP alignment passed. Native ELF LOAD
  segments use 16 KB alignment. The final emulator crash buffer was empty.
- Manifest inspection found no network or broad-storage permission.
- Final SHA-256: `4615ea31eb3f784bbf3f8e73330a8af18cddade1de82d600a088d23dbf923127`.
- Artifact: `dist/android/Polymath-arm64-debug.apk` (about 175 MiB, debug signed).
- Windows release cross-build, PE x64 inspection and ZIP integrity passed; Windows runtime testing remains outstanding.

### Exercised workflows

| Workflow | Observed result |
| --- | --- |
| Phone shell | Home, Files, workspace drawer and light/dark Settings render within system bars; hidden editor controls no longer overlap navigation sheets. |
| EPUB | System-picker import, chapter reading and finger scrolling worked. |
| PDF | Synthetic PDF rendered; system export produced identical bytes. |
| Writer | New DOCX opens reflowed to phone width; touch scrolling, Scroll/Edit keyboard control, Gboard composition and saved DOCX text passed. |
| Sheets | Entered `42` in A1 and verified the saved XLSX. |
| Slides | Created a presentation; edited with key events and Gboard composition, then verified saved PPTX text. |
| Images | Imported a PNG, reopened the saved editor and confirmed the Android library-lock warning was resolved. |
| Whiteboard | Drew a stroke, saved and reopened it after restarting the app. |
| Archives | Extracted `notes/Hello.txt`; skipped `../outside.txt`. |
| Compression | PNG reduced from 1,229,603 to 7,721 bytes with identical 640×640 RGB pixels; already-optimized input remained unchanged. |
| Rotation | PDF portrait/landscape layouts rendered without the desktop strip overlapping navigation. |
| Lifecycle | Back returned Home, then backgrounded the task; reopening retained the same process. Keyboard Back dismissed the IME first. |

Evidence and logs are local under `artifacts/android-redesign/` and
`artifacts/android-*.log`. The PDF export SHA-256 was
`75330a0676ddbf5687075a82971ef5c58df0052015a723e18e8d1244e7d0f6b8`.

### Known boundaries

This development APK does not establish full desktop feature parity. Android
FFmpeg media services, speech/global shortcuts and macOS-only integrations are
not present. Chinese/Japanese text in the Images engine needs its optional
craft-fonts assets, which are not included. TalkBack semantics are not exposed
by this tested egui surface; touch targets and contrast do not establish screen-reader
accessibility. Physical-device performance, complex IMEs and every editor command
remain unverified. Launching during the emulator’s first boot-time resource update
required a force-stop/relaunch after boot completed; normal cold launch and
Back/resume subsequently passed. Activity recreation during system resource
updates needs further validation. Windows runtime validation is unavailable on this Mac.
See [platform builds](PLATFORM_BUILDS.md) for signing and source prerequisites.
