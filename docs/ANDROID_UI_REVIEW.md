# Android interface review

## Current delivery — 2026-11-29

Android **0.8.9/code 67** is built, package-verified, checked in the emulator and
delivered to `/Users/nikhilkaushik/Desktop/Polymath.apk`. The Mac DMG remains
0.8.8/build 66; the installed Mac app remains 0.8.6.
See [current validation](VALIDATION.md) and [Android validation](ANDROID_VALIDATION.md).
The 0.8.8 source, exact sibling pins and integration overlays are pushed to `main`; the
earlier egui/GPUI source is preserved on `egui-gpui-baseline`.
The dated implementation notes below are historical; pending-build statements
in those notes have been superseded by the current receipts. Physical-phone
acceptance, Windows packaging and full GPUI parity remain unfinished.

## Current source revision — 0.8.9 / code 67

The portrait revision has **scoped emulator validation and Desktop delivery**.
The final APK is 482,228,421 bytes with SHA-256
`7ecf83be06842ee4b3f33027dea220026f9f2d554294dbd99005e96f793dd732`.
The independent copy receipt confirms the Desktop file and installed emulator
package match. This is a development-signed APK, not Play Store release signing.
The required acceptance column below describes the broader scope; not every
item has been checked.

| Surface | New source behavior | Required acceptance |
| --- | --- | --- |
| Header / file actions | Simpler header; file-specific Edit and Slideshow; Read aloud and Copy selection in File actions | 320/360/390/412 portrait, light/dark, bounded labels and Back |
| Raphael | Settings voice preview; existing local Pocket Fast worker and Stop | Actual Android voice preparation, playback, cancellation and lifecycle |
| Text selection | Explicit Scroll/Select; Writer held-word selection; Slides long-press selection; Sheets cell/range selection; bounded read-only narration queries | Finger select/drag without unintended edits or clipboard changes; scrolling remains available |
| EPUB | Book proportions and licensed Literata typography; selectable reading text | Page fit, chapter navigation, text size, selection and scroll on Android |
| Images | Host identity; compact Settings categories; fixed actions and scrolling form bodies; touch-sized Crop/Mask/Info/face controls | All Settings categories and editing/output dialogs remain reachable in portrait |
| Android Video | Native local playback; trim/reorder/cut and mute/original-audio MP4 export, up to 64 clips | Device codecs, export/playback, cancellation, background/resume and unchanged originals |

Android Video rejects titles, non-cut transitions, additional audio tracks,
modified gain and audio-only export; original audio must remain aligned with its
clip. This is not desktop FFmpeg parity.

## Actual Android emulator review — 29 November 2026

The API 35 ARM64 emulator now runs the APK. The checks below use original
synthetic files at **320/360 dp in light mode**, plus **320/390/412 dp dark-mode
flows**, with 4 KiB memory pages and software graphics. This is scoped coverage,
not every module at every width and theme. The [runtime receipt](validation/android-emulator-0.8.9.json)
links local screenshots, OCR and Android audio/codec logs to the exact candidate.
It records observations and gaps, rather than treating every capture as a pass.

The early package-verified 0.8.9/code 67 candidates were initial SHA-256
`9b18c6bbf3de84d32725fc47612e20cebee48432fc1ee228f9b6cebc7dd542fd`,
then inset-corrected
`99a01311230c03dac6b666f471326e73141107cafb23bc05c21d2d3afe06ce1a`.
Both are superseded by the clean package described below. The receipt keeps
each observation attached to its actual APK; these historical candidates were
not delivered.
An intermediate package with SHA-256
`8d710ce8ec6b793f10eabd35b2a3ad92512b03be8af343491df15f4141c70ada`
was rejected for delivery: its 862,626,878-byte ZIP retained obsolete native
payload despite passing the previous signature/content verifier. Packaging now
recreates that generated archive and limits overhead to 8 MiB.

The clean replacement is package-verified: **482,221,061 bytes**, SHA-256
`b4cec5bf65a4fa2850620b285d8e80472430b682dc8e55e4c369b111006ab157`,
with **153,832 bytes** of ZIP overhead. Actual Android checks found and verified
the improvements below, then found a portrait-export orientation problem and
low-contrast Images notice. The delivery build fixes newly encoded portrait
exports and the notice contrast; this candidate is superseded.

The newest package is **482,228,421 bytes**, SHA-256
`7ecf83be06842ee4b3f33027dea220026f9f2d554294dbd99005e96f793dd732`.
Its package verification and scoped final runtime checks passed. The Desktop
copy was independently verified, and the installed emulator base APK matches
this hash. The recorded crash buffer is empty. The receipt distinguishes final
checks from earlier candidate observations.

| Observed on Android | Result and limit |
| --- | --- |
| Files | A swipe scrolls the list without opening a file; the long filename truncates while Export remains visible. |
| PDF, EPUB and plain text | Selection is available to Read selection and Copy selection in File actions. EPUB shows serif text, paper bounds and bottom progress; Reading view keeps Text size and Zoom visible at 320 dp. |
| Raphael | The short selected PDF passage and File actions voice preview complete with Android audio-output activity. Long-document narration stops through the visible Stop reading button. Voice likeness and physical-phone speed are untested. |
| Editor selection | Writer text, Sheets cell B2 and Slides text selections enable Read selection in Workspace actions at 412 dp dark. Shape-only Slides selection does not falsely enable narration. |
| Dark-mode layout | Settings was sampled at 320/412 dp; PDF scrolling to page 2 and selection were checked at 390 dp. This does not establish every dialog or theme combination. |
| System bars / keyboard | The inset correction removes the duplicate top gap; Files search and navigation stay above the keyboard. |
| Presentation | One complete widescreen slide appears without a timer. The clean build keeps controls visible while idle; Next reaches the second slide, Previous returns to the first, and End show returns to the editor. The delivery APK also passes Next after idle, End show and Android Back on a 4:3 fixture, returning to the editor. |
| Images / Video | Reader fits the portrait image and plays the synthetic video. The clean build enlarges the Images editor preview, hides the redundant single-photo filmstrip, and keeps video controls within the narrow viewport. |
| Video export | The no-replace publication fix saves the trimmed, reordered two-clip MP4. Frame samples confirm blue then red; a muted second export has no audio and leaves the first unchanged. The earlier candidate reopened wide because of rotation metadata. The delivery APK instead exports actual 360×640 video with no rotation metadata; the 5.12-second output has audio, blue/red frame order, and reopens playing in portrait. |

The Slides font notice now wraps within the phone width. A new uninterrupted
EPUB selection → Afternoon chapter → File actions sequence confirms that the
previous selection clears. Earlier inconclusive attempts remain in the receipt.
The delivery APK shows a legible white Images notice and a compact 6-pixel
Writer indicator in dark mode. The Writer fixture is short, so this does not
prove long-document scrolling. The Slides reading counter has no direct runtime
check. Complete
settings/dialog coverage, provider import/export, video cancellation, lifecycle
and accessibility remain incomplete. Some fixture openings used the app-private import
request path; they do not establish external-provider behavior. Package alignment
checks do not establish a 16 KiB runtime pass.

The independent security review is **incomplete** after its coordinator stopped
on a service content flag. These functional emulator checks are separate and do
not constitute security clearance.

The updated host regressions pass: `mobile_` **17/17**, `phone_` **22/22**,
`epub_view::paper_tests` **4/4**, and `video_pipeline::tests::android_` **2/2**.
The filter sets overlap and must not be summed as distinct cases. Formatting
and whitespace checks also pass. These test runs predate the four final changes
listed above; their logs are linked in the runtime receipt. The final Android
build and scoped delivery captures provide later evidence, without claiming a
repeat of those host filters. **Known limitation:** Reader does not apply
video display-rotation metadata, so existing rotation-tagged videos can display
in the wrong orientation. The portrait-encoding fix addresses new exports only;
it is not full Video acceptance.

## Historical 0.8.8 implementation review

The following inventory and intermediate build notes belong to the previous
revision. Its final delivery receipt supersedes the old pending-build notes.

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

## Historical 0.8.8 verification

Focused checks cover action-sheet geometry/dismissal, file selection versus close/export, touch scrolling over clickable/selectable content, cancellation, pinch separation, and mobile document fitting. Native phone-preview screenshots cover light/dark pages and menus. Build/package verification includes signatures, archive integrity and 16 KiB native-library alignment.

All **12 shared mobile-control regressions passed**, including touch arbitration and Tools behavior (`artifacts/android-design/mobile-controls-final-tests.log`). Across focused runs, **29 distinct host checks passed**:

- Navigation/files, Reader/editors and action sheets: 20 checks, in `artifacts/android-design/redesign-final-host-group-0.log` through `-2.log`.
- Phone form metrics and responsive Paragraph/footer actions: 5 checks; regular/fullscreen media controls: 2 checks, recorded in `artifacts/android-design/redesign-delivery-host-checks.json` and its referenced logs.
- Image fullscreen Escape and per-document source switching: 1 check each, in `artifacts/android-design/redesign-final-host-group-4.log` and `-6.log`.

The delivery receipt also records a passing rerun of the short Images Tools case already counted among the 20 Reader/editor checks; it is not counted twice. These are focused runs across successive source snapshots, not a new complete host-suite run. Earlier metric-schema, Paragraph footer and fullscreen-Escape failures are superseded by the passing focused regressions.

The optimized native preview built successfully in 1 minute 34 seconds (`artifacts/android-design/redesign-delivery-preview-build.log`). Final native dialog/phone acceptance is still running against that binary. Earlier screenshots prompted fixes for small framework controls and the narrow Paragraph footer; they do not validate the later edits. The replacement **0.8.8/code 66 APK build and package validation remain pending**. Current scheduling/status is recorded in `artifacts/android-design/redesign-progress.json`.

A desktop phone preview does not establish physical Android touch, TalkBack, keyboard, rotation or provider-permission correctness; no Android device is connected for this candidate. Individual editor command correctness is not implied by a shared visual-control redesign.

## Replacement package receipt checklist

Record actual values only after building and verifying the replacement:

- Candidate/version code, application ID, minimum/target SDK, ABI and signing type.
- Build time, source inventory/patch receipt, Rust/NDK/Gradle/AGP/JDK versions, native profile and build-log paths.
- Final APK path, byte size and SHA-256; native library names, sizes and hashes.
- Signature verification and certificate digest, ZIP CRC, ARM64-only contents, desktop USB-helper exclusion, 16 KiB ZIP alignment and every ELF LOAD segment check.
- Test/native-preview receipt paths and the source/binary versions they cover; explicit device, accessibility and lifecycle limitations.
- Delivered Desktop path and matching size/SHA-256; any later staging cleanup recorded separately.

Historical pre-0.8.8 verification found both `dist/android/Polymath-arm64-debug.apk` and `/Users/nikhilkaushik/Desktop/Polymath.apk` still match the prior **0.8.7/code 65** receipt: 379,083,865 bytes, SHA-256 `98f84ad268d66b8c771064871f4b4366ff4294452a6903d9ee2720b7b61fa110`. There is no mismatch between those copies; neither contains the pending redesign.
