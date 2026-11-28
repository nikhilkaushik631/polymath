# Android interface review

## Current delivery — 2026-11-29

Android 0.8.8/code66 and the Mac 0.8.8/build66 DMG are built and verified.
See [current validation](VALIDATION.md) and [Android validation](ANDROID_VALIDATION.md).
Source, exact sibling pins and integration overlays are pushed to `main`; the
earlier egui/GPUI source is preserved on `egui-gpui-baseline`.
The dated implementation notes below are historical; pending-build statements
in those notes have been superseded by the current receipts. Physical-phone
acceptance, Windows packaging and full GPUI parity remain unfinished.

Candidate: 0.8.8, Android version code 66. The APK previously shared on the Desktop is 0.8.7/code 65 until the replacement package is built and verified.

## Direction

A document-first phone interface with the existing neutral light/dark palettes, bundled Inter/Lucide assets, readable filenames and 48-point controls. Native interaction guidance from UI UX Pro Max and Impeccable takes priority over marketing-page recommendations from the other repository design skills. Desktop layouts remain separate.

## Surface and option coverage

| Surface | Changes / checks |
| --- | --- |
| Home | Compact Open action, recent file rows, creation actions and workspace entry points; preserve existing drafts and undo. |
| Files | Fixed import, location and search controls; independently scrolling list; file type and real size; direct Export action; folder Up, unavailable, empty and no-match states. |
| Workspaces | Current workspace indicated; one-column layout on narrow screens; preserve sessions when switching. |
| Settings | Appearance previews, Reduce motion, Manage files and privacy information; fixed Done action. |
| Global More | Bounded action sheet with aligned Open, Edit and Android Export rows; explicit Done, outside-tap and Back dismissal. |
| Reader files | Readable current filename; open-file picker and file actions in separate sheets; Favorites, Compress, comparison and Close with aligned rows. |
| Editor files | Current filename and fixed Open/Close actions; file picker sheet; keep unsaved-work confirmation. |
| PDF / office reading | Fit to usable phone width, compact page margins/scroll indicators, gesture arbitration for scrolling versus taps. |
| EPUB | Review navigation, contents, zoom, text size and fullscreen at phone widths. |
| Source / CSV / archives | Per-document source scroll IDs keep reading positions separate; CSV and source surfaces register finger-scroll regions; compact scroll indicators and bounded controls preserve file contents. |
| Image / media preview | Fullscreen Escape respects an open options sheet first; media Options uses a 48-point action and a phone sheet. Desktop media preview does not imply Android codec support. |
| PDF Tools | Review catalog, tool categories and page-editing panels; preserve Export/Create workflows. |
| Writer / Sheets / Slides / Images | Shared Tools sheet with fixed title/search and scrolling grouped commands; stacked phone forms and 48-point framework controls; preserve command dispatch and disabled states. |
| Writer Paragraph | Narrow layouts place labels above fields and keep footer actions responsive instead of crowding fixed-width buttons. |
| Framework form metrics | Phone RootEnv overrides provide 48-point controls/close/footer targets, 15-point body text and consistent icon/text-row sizes. Existing engine settings, command routing, custom themes and desktop metrics remain intact. |
| Whiteboard | Replace desktop overflow/tool popups with phone action sheets; retain drawing, board and export actions. |
| Compress | Stack settings and file queue controls within phone width. |
| Shared notices / confirmations | Stack action buttons on phones; retain cancellation and unsaved-work guards. |

## Verification

Focused checks cover action-sheet geometry/dismissal, file selection versus close/export, touch scrolling over clickable/selectable content, cancellation, pinch separation, and mobile document fitting. Native phone-preview screenshots cover light/dark pages and menus. Build/package verification includes signatures, archive integrity and 16 KiB native-library alignment.

All **12 shared mobile-control regressions passed**, including touch arbitration and Tools behavior (`artifacts/android-design/mobile-controls-final-tests.log`). Across focused runs, **29 distinct host checks passed**:

- Navigation/files, Reader/editors and action sheets: 20 checks, in `artifacts/android-design/redesign-final-host-group-0.log` through `-2.log`.
- Phone form metrics and responsive Paragraph/footer actions: 5 checks; regular/fullscreen media controls: 2 checks, recorded in `artifacts/android-design/redesign-delivery-host-checks.json` and its referenced logs.
- Image fullscreen Escape and per-document source switching: 1 check each, in `artifacts/android-design/redesign-final-host-group-4.log` and `-6.log`.

The delivery receipt also records a passing rerun of the short Images Tools case already counted among the 20 Reader/editor checks; it is not counted twice. These are focused runs across successive source snapshots, not a new complete host-suite run. Earlier metric-schema, Paragraph footer and fullscreen-Escape failures are superseded by the passing focused regressions.

The optimized native preview built successfully in 1 minute 34 seconds (`artifacts/android-design/redesign-delivery-preview-build.log`). Final native dialog/phone acceptance is still running against that binary. Earlier screenshots prompted fixes for small framework controls and the narrow Paragraph footer; they do not validate the later edits. The replacement **0.8.8/code 66 APK build and package validation remain pending**. Current scheduling/status is recorded in `artifacts/android-design/redesign-progress.json`.

A desktop phone preview does not establish physical Android touch, TalkBack, keyboard, rotation or provider-permission correctness; no Android device is connected for this candidate. Individual editor command correctness is not implied by a shared visual-control redesign.

## Final package receipt checklist

Record actual values only after building and verifying the replacement:

- Candidate/version code, application ID, minimum/target SDK, ABI and signing type.
- Build time, source inventory/patch receipt, Rust/NDK/Gradle/AGP/JDK versions, native profile and build-log paths.
- Final APK path, byte size and SHA-256; native library names, sizes and hashes.
- Signature verification and certificate digest, ZIP CRC, ARM64-only contents, desktop USB-helper exclusion, 16 KiB ZIP alignment and every ELF LOAD segment check.
- Test/native-preview receipt paths and the source/binary versions they cover; explicit device, accessibility and lifecycle limitations.
- Delivered Desktop path and matching size/SHA-256; any later staging cleanup recorded separately.

Read-only verification found both `dist/android/Polymath-arm64-debug.apk` and `/Users/nikhilkaushik/Desktop/Polymath.apk` still match the prior **0.8.7/code 65** receipt: 379,083,865 bytes, SHA-256 `98f84ad268d66b8c771064871f4b4366ff4294452a6903d9ee2720b7b61fa110`. There is no mismatch between those copies; neither contains the pending redesign.
