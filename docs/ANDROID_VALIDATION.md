# Android validation

## Portrait delivery — 0.8.9/code67, 2026-11-29

**0.8.9-android-dev, code 67** is built and delivered to
`~/Desktop/Polymath.apk`, matching `dist/android/Polymath-arm64-debug.apk`.

- Size: **482,228,421 bytes**.
- SHA-256: `7ecf83be06842ee4b3f33027dea220026f9f2d554294dbd99005e96f793dd732`.
- Passed: package identity, certificate continuity, APK signature, ZIP CRC,
  ARM64-only contents, 16 KiB ZIP/ELF alignment, native dependency availability,
  approved Raphael pack hashes/parameters, and independent Desktop copy checks.
- Desktop transfer helpers and the Voicebox runtime are absent.
- Public [package receipt](validation/android-0.8.9.json); local delivery receipt:
  `artifacts/android-design/portrait-089-desktop-delivery.json`.

Focused host filters passed: `mobile_` **17**, `phone_` **22**, EPUB paper
**4**, and Android video **2**. These filters overlap; they are not a combined
test total or Android runtime acceptance. Logs are
`artifacts/android-design/portrait-089-final-{mobile,phone,epub,android-video}-tests.log`.
These runs predate four final changes: Images toast contrast, the Slides Reading
counter, Writer's compact phone scrollbar, and Media3 portrait pixel encoding.
The final Android build includes those changes; the scoped runtime retests
below cover the delivered APK without implying a complete host-suite rerun.

### Actual emulator observations

Intermediate 0.8.9 APKs ran on the local **AOSP API 35 ARM64 emulator**, at
320, 360, 390 and 412 dp portrait widths, using original synthetic documents. This is
real Android execution, separate from earlier desktop phone-preview checks.
The emulator uses 4 KiB pages; package alignment does not establish 16 KiB-device
runtime compatibility. Evidence is under `artifacts/android-emulator/`; the
[emulator receipt](validation/android-emulator-0.8.9.json) identifies the tested
intermediate and delivered APKs and separates observed, failed and inconclusive cases.

| Flow | Observed result and boundary |
| --- | --- |
| Files | A long filename and Export stayed bounded; a list swipe advanced without opening a file. |
| PDF and narration | Touch selection exposed Read selection and Copy; page-two scrolling and selection also worked at 390 dp in dark theme. Selected-text narration and Preview Raphael reached ready and Finished reading; AudioFlinger recorded 24 kHz output frames. Listening quality, likeness and physical-phone speed are untested. |
| EPUB | Book proportions, Literata text, page/chapter footer and selection actions rendered; Text size and Zoom were visible at 320 dp. A later direct chapter change to chapter 2/2 cleared the prior selection, superseding the initial inconclusive restart sequence. |
| Insets and IME | The corrected intermediate APK removed the extra top gap; the Files keyboard layout was captured at 320 dp. This is not a complete IME/lifecycle matrix. |
| Settings | Dark-theme Settings was inspected at 320 and 412 dp; this does not cover every setting or popup. |
| Writer and Sheets | Writer touch text selection enabled Read selection at 412 dp in dark theme. Selecting Sheets B2 containing `42` also enabled Read selection. Writer's oversized scrollbar prompted the final compact-mode change. |
| Images | Reader fitted all four corners of a portrait image. The revised editor preview measured 399×532 pixels versus the previous 224×300 in the 320 dp capture. A light-theme toast contrast defect prompted the final explicit white-text change. |
| Slides | Present showed one 16:9 slide without a timer. Later Next, Previous and End show checks passed with the deck retained, superseding the initial inconclusive tiny-toolbar tap. Android Back also returned to the editor; the font notice was bounded. Text selection enabled Read selection; selecting only a shape did not. |
| Video | Full-width controls and decoded playback were observed. After the no-overwrite rename fix, two-clip trim/reorder export succeeded; a muted second export omitted audio and left the first output unchanged. Probe/frame checks confirmed clip order. The exported portrait stream used rotation metadata and reopened wide in Reader, prompting the final encoder change. |

### Delivered APK retests

The delivered APK was installed and exercised separately. Images' toast now
has legible white text, and Writer's compact scrollbar measured 6 device pixels
(3 logical points). A 4:3 slideshow passed Next, End show and Android Back,
retaining the editor/deck. The phone Slides Reading counter is included in the
build; these slideshow checks do not independently establish that counter's
Reading-mode rendering.

The reused two-clip trim/reorder workflow exported H.264 at **360×640**, with
**zero display rotation**, AAC audio and **5.12 seconds** container duration.
Frame samples confirmed blue then red in the requested order. Evidence:
`artifacts/android-design/portrait-089-delivery-video-verification.json`.
The earlier mute/unchanged-output checks are recorded separately in
`artifacts/android-design/portrait-089-video-export-verification.json`.
Existing imported rotation-tagged videos remain a **known Reader limitation**:
Reader does not apply display-rotation metadata, so their orientation/proportions
can be wrong. The export correction covers newly encoded output only.

### Remaining validation

No physical phone has been tested. Full application acceptance, TalkBack,
background/Stop behavior, document-provider variants, complex IMEs and device
performance remain open. Development signing is not Play Store release signing.
The requested separate security audit is **incomplete**: its agent stopped after
a service cybersecurity flag, and the required execution sandbox was not fully
established. Source review and ordinary emulator QA are not security clearance.

## Historical Raphael delivery — 0.8.8/code66, 2026-11-28

**Polymath 0.8.8-android-dev, code 66** was built and copied to
`~/Desktop/Polymath.apk`. The repository output at delivery was
`dist/android/Polymath-arm64-debug.apk`; both copies matched at that time.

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
