# Polymath for Android

The Android app uses egui and the same local document engines as the desktop app.
It has its own phone navigation and Android document picker. It is separate from
the desktop **Android files** USB workspace and from the GPUI app.

## Phone layout

- **Home** lists real workspaces and recently opened files.
- **Files** browses Polymath's working library. Open a file to read it; use its
  menu to export a copy to another Android document provider.
- **Workspaces** switches editors without discarding other open documents.
- **Settings** controls light/dark appearance and reduced motion.
- The header's **More** menu opens files, enters the appropriate editor from
  Reader, and exports the current document.
- Editor file tabs scroll horizontally. Common commands live below the canvas;
  **Tools** opens a searchable, vertically scrolling command drawer.
- **Scroll** lets a finger move Writer's page or the Sheets grid. **Edit** enables
  selection, the text keyboard, drawing and object drags. Writer reflows its
  web-layout page to the phone width. Slides starts in Edit mode. Pinch controls
  canvas zoom where the editor supports it.
- Inspectors move below the canvas instead of using desktop-width sidebars.
  Android Back closes the navigation sheet, then returns Home. From Home it
  backgrounds the task after the save/unsaved-work guard, so it can reopen normally.

The phone shell uses the Android display density with a 100% egui zoom and
48-point minimum primary touch targets. Desktop keeps its existing 125% zoom.
The native status/navigation bars and keyboard insets remain outside the canvas.

## Files and saving

Android's system picker imports a working copy into the app's private Documents
folder. The source stays unchanged. Imports are limited to 64 files per selection
and 512 MB per file. No broad storage permission or network permission is used.

Writer, Sheets, Slides and Whiteboard save dirty working copies periodically;
the activity also requests a save when backgrounded. PDF uses its existing
recovery mechanism. Use Save before leaving important work. Force-stopping or
uninstalling the app can lose changes or private files. **Export a copy** writes
through Android's system picker so the chosen file survives uninstalling.

Native Save As creates files inside the working library. Folder pickers browse app-owned folders and can create a new output folder.
Find generated images, archives and other outputs under Files and export them
from there. Clipboard integration supports text and HTML; image/file clipboard
formats are not implemented in this Android host.

## Build and development

See [platform builds](PLATFORM_BUILDS.md) for tool versions and artifact status.
On macOS with JDK 17:

```sh
./packaging/android-tools.sh
./packaging/android-build.sh
```

The build produces `dist/android/Polymath-arm64-debug.apk`. This is an ARM64
development APK, signed with a debug key, for Android 8/API 26 or later. It is
not a Play Store release. Keep the source and all five sibling engine checkouts
together; their relative Cargo dependencies are required.

The desktop entry supports `--mobile-preview` for quick layout iteration.
It does not substitute for Android picker, lifecycle, keyboard or touch testing.

## Platform boundaries

The phone layout covers Reader/PDF Tools, Writer, Sheets, Slides, Images,
Whiteboard, Video and Compress. The existing engines remain responsible for
document features; not every desktop helper is an Android implementation.
Video decoding/export and video compression still require the desktop FFmpeg
pipeline, which is not bundled for Android. macOS speech, global dictation,
clipboard history, Apple AI and USB browsing are not Android features. ZIP
browsing/extraction is native Rust; RAR/7z extraction is unavailable on Android.
OCR models and private voice models are not bundled. Consult the validation
record before relying on a workflow that has not been exercised on a phone.
