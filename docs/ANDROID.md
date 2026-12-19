# Polymath for Android

**Delivered development APK** `0.9.2-android-dev`, code `70`, ARM64, Android API 26 minimum and API 35 target. The copy at `~/Desktop/Polymath.apk` matches the verified APK and retains the signing certificate of version 0.9.1. [Package and validation receipt](validation/android-0.9.2.json).

Open a PDF page with text or an EPUB chapter and start Read aloud. Drag the grip to move the floating player, choose **Pause** to hold playback, and **Resume** to continue at the same position. **Stop** ends narration. The local Texture-tuned A Raphael voice uses a soft limiter, one post-sentence model frame and a five-millisecond release. The next passage is prepared ahead of playback. For large audio and video, the picker streams a working copy to private storage while checking available space.

The delivered APK passed offline playback on an ARM64 Android 15 emulator. Its Reader played six cues, held a pause for over 23 seconds, resumed at the next cue, and stopped from the movable player. A cached 0.9.1 voice model upgraded on first use even though the new checkpoint is the same size. Physical-phone sound and speed still need a device check. [Emulator results](validation/android-emulator-0.9.2.json).

The Android app uses egui and the same local document engines as the desktop app.
It has its own phone navigation and Android document picker. It is separate from
the desktop **Android files** USB workspace and from the GPUI app. The APK excludes
the desktop USB/MTP transfer worker at compile time; a restored desktop transfer
workspace redirects to Home. Use Android’s native picker to import and export.

## Earlier Reader release (0.9.1, code 69)

- Open Reader files use compact file controls and bottom navigation; the extra
  app header and duplicate PDF quick-action row no longer consume page space.
  PDF **Edit** and narration stay in **File actions**. Selection, search and fit
  remain available, with touch-sized controls.
- **File actions** shows read-aloud controls only when the active page, chapter,
  document or selection contains readable text. PDF text loads asynchronously;
  scanned/blank pages, empty text, images, video and archives have no narration
  action. A selection retained in a hidden PDF cannot be narrated from another
  file's menu.
- **Settings → Read aloud → Preview Raphael** is the voice-sample location.
  Stop stays available during playback even after switching to a non-text file.
- PDF files open directly in the phone Reader without the desktop automatic
  fullscreen-preference prompt, including PDFs requesting fullscreen.

APK assembly, signature, ZIP/ELF 16 KiB alignment and voice-asset checks passed
with the existing development signing certificate. The 0.9.1 APK was **482,439,417
bytes**, SHA-256 `543a4c6efa922e2072f3099cd7c281b5306525d1ca4cc0ca3b29cf23c094d38c`.
All 27 focused host tests passed. Final emulator QA covered eight fixture files,
direct PDF opening from Files/the Android picker, and controls/scrolling at
320/412 dp. At 360 dp, PDF canvas height increased from 285 to 406 dp (+42.5%).
Raphael started and completed playback; cancellation and likeness were not
validated in this pass. See the [package receipt](validation/android-0.9.1.json)
and [emulator receipt](validation/android-emulator-0.9.1.json).

## Previous portrait release — 0.8.9 / code 67

The 0.8.9 APK included the emulator-driven layout, slideshow and export
fixes below. The Mac DMG at that delivery was 0.8.8/build66; it has since been
replaced by 0.9.0/build68. The installed Mac app remains 0.8.6. Package identity and runtime observations have separate
[package](validation/android-0.8.9.json) and
[emulator](validation/android-emulator-0.8.9.json) receipts.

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
  on physical phones still need testing.

Actual API 35 ARM64 checks covered selected workflows at 320/360/390/412-point
widths in light/dark themes. PDF, EPUB, plain text, Writer, Sheets and Slides
selection reached Read selection. Raphael produced Android audio frames; its
visible Stop control stopped a long passage. EPUB chapter changes clear selection.
Final-package checks confirmed compact Writer scrollbars, readable Images
notifications, slideshow Next/End/Back and upright portrait video export/reopen.
Two-clip trim/order/audio checks and a muted second export are recorded against
their exact tested APKs. This is focused coverage, not every page/option tested at
every width. Physical-phone performance, TalkBack, provider and lifecycle coverage
remain incomplete. The separate security audit is incomplete and grants no
security clearance.

## Phone layout (current source)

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
- Other workspaces keep an icon-only **Workspace actions** control. An open
  Reader file omits the duplicate app header and keeps **File actions** beside
  the filename. Edit and Slideshow depend on the file type; narration depends
  on actual readable text. The voice sample is in Settings, not file menus.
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
48-point minimum primary touch targets. The 0.9.1 Reader uses reduced rail padding
while other workspaces retain their existing navigation spacing.
Desktop keeps its existing 125% zoom.
Android fits the drawing surface around system bars and the keyboard; the host
normalizes the reported content origin to surface coordinates to avoid a duplicate
top inset. Keyboard transitions and portrait system-bar layout were checked in
the API 35 emulator. Physical-device acceptance remains pending.

## Files and saving

Android's system picker imports a working copy into the app's private Documents
folder. The source stays unchanged. Imports are limited to 64 files per selection
and 512 MiB per non-media file. Audio and video use available storage instead of a fixed import size cap. No broad storage permission or network permission is used.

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

Raphael is bundled with the signed **0.9.2/code70 APK**.
Phone audio, speed, likeness and lifecycle acceptance still require the owner’s test.

Raphael runs locally using the English 18M Texture-tuned A Pocket checkpoint,
tokenizer and existing Raphael voice reference. The bundled files total 116,999,659 bytes. First use verifies their
SHA-256 checksums and extracts approximately **112 MiB** into private app storage;
preparation needs additional temporary free space. Later sessions reuse the
verified files. No model download, voice server, microphone permission or network
permission is required. Document text and generated speech stay on the device.

Narration supports the **current PDF page**, the **current EPUB chapter**, or the
opened text passage, with a maximum of **50,000 Unicode characters per request**.
PDF narration requires extractable text; scanned pages need OCR, whose models are
not bundled. Audio streams through a bounded private PCM queue, automatically
cleaned up, rather than saving a growing recording. Android AudioTrack applies
**0.79× speed with pitch preserved**. Stop, leaving the foreground and audio-focus
loss cancel playback. Device speed, voice likeness and these lifecycle behaviors
remain unverified until the phone check below.

For physical-phone acceptance after the verified APK is delivered:

1. Install it **over the existing Polymath app**, keeping its data. With ADB, use
   `adb install -r dist/android/Polymath-arm64-debug.apk`. Do not uninstall to
   resolve a signing mismatch; first export any important working files.
2. In Reader, open a PDF with selectable text, an EPUB chapter or a text file.
   Open **File actions** and choose **Read page aloud**, **Read chapter aloud** or
   **Read document aloud**. These actions appear only when
   readable text is available; wait for PDF text loading, or use a text-bearing
   page if the current page is scanned or blank.
   Allow the first offline preparation to finish. Try a short passage first.
   **Settings → Read aloud → Preview Raphael** provides
   a short sample without needing to select document text first.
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

The output path `dist/android/Polymath-arm64-debug.apk` now contains the verified
**0.9.1/code69 APK**, **482,439,417 bytes**, SHA-256
`543a4c6efa922e2072f3099cd7c281b5306525d1ca4cc0ca3b29cf23c094d38c`.
The matching `~/Desktop/Polymath.apk` is delivered. Identity, signing and copy
verification are recorded in the [package receipt](validation/android-0.9.1.json).
Packaging recreates the APK archive and rejects excessive unused ZIP space.
The shared Cargo cache is retained.

Native Rust uses
an optimized release profile, while Gradle creates a debug package signed with a
development key. It supports ARM64 Android 8/API 26 or later and targets API 35.
It is not a production-signed or Play Store release. Keep the host, sibling
engines and `../framework` checkouts together; relative dependencies are required.
Only run the tools bootstrap if the local toolchain is missing. Cargo shares
`../../reader/target`; Gradle caches are stored in `.toolchains`. Use one build at a
time. See the platform guide for signature and 16 KB alignment checks.

Android Studio is optional; the command-line SDK/NDK and Gradle build this app.
The ARM64 API 35 AOSP emulator used for the recorded runtime checks was retired
on 2026-12-11 to make room for Mac development. Only its emulator package, system
image and disposable synthetic test device were removed. SDK/NDK, Gradle, APKs,
test fixtures and validation receipts remain. Device configuration was archived;
the generated virtual disk was **not** backed up. Free space rose from 2.36 to
6.70 GiB during cleanup; this is an observed filesystem change, not a fixed
package-size estimate. See the local receipt at
`artifacts/emulator-retirement/run-m63vkjpj/report.json`.

To recreate the test device when Android testing resumes, run from this checkout
(allow at least 5 GiB for these packages and guest data, beyond build headroom):

```sh
export JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
export ANDROID_HOME="$PWD/.toolchains/android-sdk"
export ANDROID_USER_HOME="$PWD/.toolchains/android-user"
export ANDROID_AVD_HOME="$PWD/.toolchains/android-avd"
mkdir -p "$ANDROID_USER_HOME" "$ANDROID_AVD_HOME"
"$ANDROID_HOME/cmdline-tools/12.0/bin/sdkmanager" --sdk_root="$ANDROID_HOME" \
  emulator 'system-images;android-35;default;arm64-v8a'
"$ANDROID_HOME/cmdline-tools/12.0/bin/avdmanager" create avd \
  --name polymath-api35 --package 'system-images;android-35;default;arm64-v8a' \
  --path "$ANDROID_AVD_HOME/polymath-api35.avd"
"$ANDROID_HOME/emulator/emulator" -avd polymath-api35 -no-snapshot
```

Answer “no” to a custom hardware profile unless needed. Stop Cargo before booting
the emulator on this 8 GB Mac. The previous emulator was 37.3.10 with system-image
revision 2; SDK Manager may install newer versions, so record and revalidate them.
Reinstall the saved APK and reseed fixtures with the helper below; prior guest
state is not restored. Keep all future AVD data under `.toolchains`.

`tests/android_portrait_smoke.py` installs the exact candidate on an explicitly
named ARM64 emulator and seeds original PDF, EPUB, text, office, image and video
fixtures. Pass the Gradle manifest from the source tree used to build the APK. For the local 0.9.2 checkout, run this command with the emulator serial from `adb devices`.

```sh
python3 tests/android_portrait_smoke.py --serial emulator-5554 \
  --version-manifest artifacts/full-upstream/polymath/android/app/build.gradle \
  prepare --apk "$HOME/Desktop/Polymath.apk"
```

The helper captures evidence at 320/360/390/412-point portrait widths; captures
alone are not feature passes. Select the app's Light/Dark theme in Polymath
Settings: the helper's `view --theme` option changes Android system chrome only.
Keep emulator codec/audio checks separate from physical-phone speed and likeness.

The earlier user-requested cache cleanup required a full native rebuild for
0.8.8. The build completed successfully; a transient dependency DNS failure was
resolved by retrying packaging without recompiling native code. Both copies of
that historical delivery had matching hashes. After delivery, the completed Android-only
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

The phone layout covers Reader/PDF Tools, Writer, Sheets, Slides, Images,
Whiteboard, Compress and Video. Native Video supports local clips, trimming,
reordering, cut transitions and mute/original audio; it does not bundle desktop
FFmpeg. Titles, added audio tracks, non-cut transitions and audio-only export
remain unsupported. Existing videos that store orientation only as rotation
metadata can display incorrectly in Reader. New portrait exports encode portrait
pixels and have passed export/reopen checks. Android media compression remains
unavailable; PDF, supported Office and image compression remain available.

macOS speech, global dictation, clipboard history, Apple AI and USB browsing are
not Android features. ZIP browsing/extraction is native Rust; RAR/7z extraction
is unavailable. Local Raphael is bundled; Voicebox/Qwen/Lux cloning, dictation
and desktop audiobook workflows remain unavailable. OCR models are not bundled.
TalkBack, physical-phone performance, complex IMEs, provider variants and full
lifecycle behavior remain unverified. Consult the version-specific validation
record before relying on a workflow on a phone.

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

See [Android interface review](ANDROID_UI_REVIEW.md) for the historical 0.8.9
revision and 0.8.8 evidence. Current 0.9.1/code69 delivery and focused runtime
checks are recorded in the [package](validation/android-0.9.1.json) and
[emulator](validation/android-emulator-0.9.1.json) receipts.
