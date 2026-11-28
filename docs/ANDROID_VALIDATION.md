# Android development validation — 2026-11-18

The test environment is an isolated ARM64 Android API 35 emulator on this Mac.
Initial checks used 1080×1920 at 420 dpi; subsequent checks used 720×1280 at
280 dpi (both about 411 logical points wide). Documents are synthetic. No
physical phone has been tested.

## Build and focused checks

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

## Exercised workflows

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

## Known boundaries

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
