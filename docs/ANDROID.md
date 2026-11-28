# Polymath for Android

**Last verified development APK:** version `0.8.8-android-dev`, code `66`, egui 0.37,
Android API 26 minimum and API 35 target. The ARM64 APK is built, package-verified
and copied to `~/Desktop/Polymath.apk`, replacing 0.8.7/code 65. It retains the same
development signing certificate. Physical-device and emulator acceptance remain
unverified. The November 18 validation record belongs to an earlier
build; its emulator results do not validate this candidate.

The Android app uses egui and the same local document engines as the desktop app.
It has its own phone navigation and Android document picker. It is separate from
the desktop **Android files** USB workspace and from the GPUI app. The APK excludes
the desktop USB/MTP transfer worker at compile time; a restored desktop transfer
workspace redirects to Home. Use Android’s native picker to import and export.

## Portrait revision in source — 0.8.9 / code 67

The next Android source revision is **0.8.9-android-dev, code 67**. Compilation,
focused regressions and native portrait review are in progress; no replacement
APK is delivered yet. The Desktop APK and its receipt below remain **0.8.8/code
66**. The Mac DMG remains 0.8.8/build 66 and the installed Mac app remains 0.8.6.

The Android activity is locked to portrait. The source changes target widths
of 320, 360, 390 and 412 points:

- A simpler header keeps navigation separate from the current file's actions.
  **File actions** groups Edit, presentation Slideshow, Copy selection and
  **Read aloud**; Settings includes a local **Raphael voice preview**.
- Reader exposes **Select text** separately from scrolling. EPUB uses book-like
  page proportions and bundled, licensed Literata text; document fonts in the
  editors remain separate from phone chrome.
- Writer and Sheets distinguish **Scroll** from **Select**; Slides retains
  **Edit**. Writer adds held-finger word selection and word-range dragging;
  Slides uses long-press word selection. Sheets keeps cell/range selection and
  its long-press Copy menu. Selection narration uses read-only bounded queries,
  preserving document contents and the clipboard.
- Images keeps Polymath's window identity, uses a compact Settings category
  selector, and reserves visible dialog actions outside scrolling forms.
  Crop, masks, photo information and face naming receive touch-sized controls.
  Upstream About and license attribution remain intact.
- Android Video gains a native local player and MP4 exporter for up to **64
  clips**: trim, reorder, cuts and mute/original audio. It does not bundle
  desktop FFmpeg. Titles, non-cut transitions, added audio tracks, changed audio
  gain and audio-only export are unsupported and rejected rather than silently
  omitted. Original audio must stay aligned with its clip. Codec/device support
  and exported playback still need Android testing.

An actual emulator run is planned but **has not run for 0.8.9**. Before replacing
the verified APK, check portrait layouts and selection on Android, private-file
import/export, Video playback/export/cancellation, Raphael playback/Stop, Back,
keyboard insets and background/resume. Desktop preview checks alone do not
establish those Android behaviors. No new package hash or delivery is claimed.

## Phone layout in the verified 0.8.8 APK

- **Home** puts **Open a file** first, then real recent documents and a compact
  two-column workspace grid. Empty states explain how to start without invented
  documents or activity.
- **Files** browses Polymath's working library. Open a file to read it; use its
  Export action to save a copy to another Android document provider.
- **Workspaces** switches editors without discarding other open documents.
- **Settings** provides light/dark appearance previews and reduced motion.
- **Files**, **Workspaces** and **Settings** fill the available content area,
  keeping their heading and **Done** visible while the contents scroll. Opening
  these destinations preserves the current editor and its undo history.
- The header's **More** menu opens files, enters the appropriate editor from
  Reader, and exports the current document.
- Editor files use a readable current filename with fixed Open/Close actions and
  a separate open-file sheet. Common commands use a compact, labeled
  icon rail below the canvas. **Tools** opens a workspace-specific sheet with
  search, group captions and command rows. Its title and **Done** stay visible;
  search remains fixed above the independently scrolling commands on short screens;
  a modal backdrop prevents
  touches from reaching the document underneath.
- **Scroll** lets a finger move Writer's page or the Sheets grid. **Edit** enables
  selection, the text keyboard, drawing and object drags. Writer reflows its
  web-layout page to the phone width. Slides starts in Edit mode. Pinch controls
  canvas zoom where the editor supports it.
- Inspectors move below the canvas instead of using desktop-width sidebars.
  Android Back first dismisses navigation/editor overlays and exits presentation
  or fullscreen, then returns Home. From Home it
  backgrounds the task after the save/unsaved-work guard, so it can reopen normally.
- In **PDF Tools**, Export and Create fill the workspace; **Back** returns to the
  catalog. For page-editing tools, choose an action and use **Done** to return to
  the PDF. The current phone layout does not reliably show the page while that
  inspector is open.

The phone shell uses the existing bundled Inter font with the engine's installed
script fallbacks, without replacing document fonts. Standalone controls fall back
to proportional text when that named family is unavailable. Existing Lucide icons,
neutral light/dark surfaces and restrained workspace accents keep navigation and
editor tools consistent. Small labels use normal text contrast; selected icons
and surfaces carry the accent. Controls retain keyboard activation and visible
focus outlines.

The phone shell uses the Android display density with a 100% egui zoom and
48-point minimum primary touch targets inside 56-point navigation/action rails.
Desktop keeps its existing 125% zoom.
The host maps Android's reported content bounds to safe insets and redraws when
those bounds change, reserving space for system bars and the keyboard. Actual
device validation of keyboard transitions, rotation and system-bar layouts is
still pending.

## Files and saving

Android's system picker imports a working copy into the app's private Documents
folder. The source stays unchanged. Imports are limited to 64 files per selection
and 512 MB per file. No broad storage permission or network permission is used.

Writer, Sheets, Slides and Whiteboard save dirty working copies periodically;
the activity also requests a save when backgrounded. That request flushes Reader's
PDF recovery snapshot into private app storage without overwriting the imported
source. Use Save before leaving important work. Force-stopping or
uninstalling the app can lose changes or private files. **Export a copy** writes
through Android's system picker so the chosen file survives uninstalling.

Native Save As creates files inside the working library. Folder pickers browse app-owned folders and can create a new output folder.
Find generated images, archives and other outputs under Files and export them
from there. Clipboard integration supports text and HTML; image/file clipboard
formats are not implemented in this Android host.

## Raphael read aloud: implementation and phone check

The **0.8.8/code 66 APK includes Raphael and passed package verification**.
Phone audio, speed, likeness and lifecycle acceptance still require the owner’s test.

The new source uses **Raphael (Pocket Fast)** locally: the existing English 18M
Pocket checkpoint, tokenizer and Raphael reference, not the Qwen or Lux cloned
voices. The bundled files total 116,999,659 bytes. First use verifies their
SHA-256 checksums and extracts approximately **112 MiB** into private app storage;
preparation needs additional temporary free space. Later sessions reuse the
verified files. No model download, voice server, microphone permission or network
permission is required. Document text and generated speech stay on the device.

Narration supports the **current PDF page**, the **current EPUB chapter**, or the
opened text passage, with a maximum of **50,000 Unicode characters per request**.
PDF narration requires extractable text; scanned pages need OCR, whose models are
not bundled. Audio streams through a bounded private PCM queue, automatically
cleaned up, rather than saving a growing recording. Android AudioTrack applies
**0.85× speed with pitch preserved**. Stop, leaving the foreground and audio-focus
loss cancel playback. Device speed, voice likeness and these lifecycle behaviors
remain unverified until the phone check below.

After the replacement APK passes package verification:

1. Install it **over the existing Polymath app**, keeping its data. With ADB, use
   `adb install -r dist/android/Polymath-arm64-debug.apk`. Do not uninstall to
   resolve a signing mismatch; first export any important working files.
2. In Reader, open a PDF with selectable text, an EPUB chapter or a text file.
   Open **More** and choose **Read page**, **Read chapter** or **Read aloud**.
   Allow the first offline preparation to finish. Try a short passage first.
3. Listen to the same passage used in the approved Raphael samples. Compare
   likeness, pitch, time until speech starts and pauses between phrases; repeat
   once to distinguish first-use preparation from warmed-up playback.
4. Choose **Stop reading** mid-passage. Start again, then background Polymath;
   playback should stop. Completion or error text stays visible until **Dismiss**
   or the next reading request; long messages can be scrolled. Return and
   explicitly start again. Test another app
   taking audio focus; speech should stop rather than continue over it.
5. Confirm the original document and reading position remain intact. Report the
   phone model, Android version, passage length, startup delay and any error or
   unexpected playback. The desktop preview cannot validate Android audio.

## Build and development

See [platform builds](PLATFORM_BUILDS.md) for tool versions and artifact status.
On macOS with JDK 17:

```sh
./packaging/android-tools.sh
./packaging/android-build.sh
```

The output path is `dist/android/Polymath-arm64-debug.apk`, also copied to
`~/Desktop/Polymath.apk`: **0.8.8/code 66**, **476,000,223 bytes**, SHA-256
`c129c46ec8c5e4a50c239814297c8c5b57b82324b6ab85036fc475900d3f89e2`.
See the [package receipt](validation/android-0.8.8.json).
Native Rust uses
an optimized release profile, while Gradle creates a debug package signed with a
development key. It supports ARM64 Android 8/API 26 or later and targets API 35.
It is not a production-signed or Play Store release. Keep the host, sibling
engines and `../framework` checkouts together; relative dependencies are required.
Only run the tools bootstrap if the local toolchain is missing. Cargo shares
`../../reader/target`; Gradle caches are stored in `.toolchains`. Use one build at a
time. See the platform guide for signature and 16 KB alignment checks.

The earlier user-requested cache cleanup required a full native rebuild for
0.8.8. The build completed successfully; a transient dependency DNS failure was
resolved by retrying packaging without recompiling native code. Both delivered
APK copies have matching hashes. After final delivery, the completed Android-only
compile cache and packaging duplicates were removed to recover storage; the Mac
cache and Android toolchain were preserved. A new native Android build will
recreate that cache.

The desktop entry supports `--mobile-preview` for quick layout iteration.
For the 0.8.8 redesign, **12 shared mobile-control tests passed**, including
touch arbitration, narrow/short Tools layouts and keyboard activation
(`artifacts/android-design/mobile-controls-final-tests.log`). **20 focused host
checks passed on an earlier source snapshot** (`host-redesign-tests.json` in the
same directory). Subsequent framework-control sizing and Reader-hook changes
were subsequently covered by focused Files, Slides and Images checks recorded
in [Android validation](ANDROID_VALIDATION.md). Desktop checks do not establish
phone acceptance.

For the **previous 0.8.7 candidate**, the native desktop phone
matrix passed **119 checks**, covering light/dark layouts at 412×850 and 360×520
and preserving open documents (`artifacts/android-design/native-final/report.json`).
The later Export detail nested-scroll issue is fixed. The focused multi-group
regression passed, and final targeted native Reader/PDF Tools acceptance passed
**49 checks**, including full-height Export, Back, Edit/Done, light/dark layouts
at widths 360/412 and unchanged source PDF, without refused-input retries
(`artifacts/android-design/reader-tools-fullheight-verified/report.json`). The
matching debug build took 42.10 seconds. A subsequent copy-only cleanup replaces
internal milestone codes with “Planned” and removes command IDs from tooltips;
it is included in the built APK. Release native compilation, Gradle debug assembly,
signature verification, ZIP CRC, ARM64-only contents, absence of the desktop USB
helper, and 16 KiB ZIP/ELF LOAD alignment all passed. The package receipt is
`artifacts/android-design/apk-final-package.json`; its build log is
`artifacts/android-design/apk-final-build.log`. Device acceptance remains pending.
Desktop preview does not substitute for Android picker, lifecycle,
keyboard, TalkBack or touch testing.

## Platform boundaries

The following Video restriction describes the verified **0.8.8/code 66 APK**;
the native Video implementation above is 0.8.9 source awaiting validation.

The Android phone layout covers Reader/PDF Tools, Writer, Sheets, Slides, Images,
Whiteboard and Compress. The existing engines remain responsible for document
features; not every desktop helper is an Android implementation. **Video** stays
visible as a disabled workspace with an explanation. Restoring or requesting
that workspace returns Home; edit-video imports are rejected before probing the
file. Compress rejects audio/video files before adding them to its queue; PDFs,
supported Office documents and images remain available.

Video importing, decoding and export require the desktop FFmpeg pipeline. The
0.8.9 source adds the limited native editing pipeline described above. The desktop `--mobile-preview`
retains desktop media capabilities and does not demonstrate Android support.
macOS speech, global dictation, clipboard history, Apple AI and USB browsing are
not Android features. ZIP
browsing/extraction is native Rust; RAR/7z extraction is unavailable on Android.
Local Raphael narration is bundled in 0.8.8; see the
[implementation and phone check](#raphael-read-aloud-implementation-and-phone-check)
above for scope and pending validation. Voicebox/Qwen/Lux cloning, dictation and desktop audiobook workflows
remain unavailable. OCR models are not bundled. TalkBack behavior
and current-candidate physical-device performance remain unverified. Desktop preview can check layout but cannot
establish Android accessibility, IME, file-provider or lifecycle correctness.
Consult version-specific validation before relying on a workflow on a phone.

## Fonts and script coverage

The current build omits Lightcraft's optional `craft-fonts` input. **Images
watermarks and slideshow text overlays lack Chinese/Japanese glyph coverage**:
their shared raster renderer uses bundled Inter plus that optional font set,
without consulting Android system fonts. Unsupported characters appear as
missing-glyph boxes in the rendered overlay, including exported images. Existing
photo pixels are unaffected. This is a known build-input limitation, not just a
pending performance check.

Images' interface and filename labels also lack bundled CJK faces. The Android
host enables Craft's system-font fallback, but actual UI coverage depends on the
active font provider and fonts available on the device; it has not been verified
on a phone. Preserving font-family aliases and script fallback chains does not
supply missing glyphs.

This warning does not establish that all document text is unsupported. Writer
and Slides have Android system-font catalogs, Sheets scans `/system/fonts`, and
Reader can render PDF-embedded fonts; Reader's separate CJK substitution also
checks older Droid fallback faces. These are distinct font paths, with coverage
and export fidelity still requiring representative device tests. No additional
font pack or proprietary system font was downloaded or bundled for this build.

## Phone redesign follow-up

See [Android interface review](ANDROID_UI_REVIEW.md) for the 0.8.9 source
revision and historical 0.8.8 evidence. The shared APK remains 0.8.8/code 66;
its package verification does not validate the newer source.
