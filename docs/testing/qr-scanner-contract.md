# QR scanner capability and verification contract

Observed 11 December 2026. Inventory ID: `qr-scanner` (reference category
Utilities; proposed Polymath location Utilities → Design beside generators).
This is a Mac-first implementation contract, not acceptance evidence. The
202/548 accepted baseline does not change. UI, wording and implementation must
be original Polymath work; the reference supplies a capability checklist only.
Provenance and observation limits are in [the source manifest](qr-scanner-sources.json).

## Observed reference workflow

The hydrated [reference scanner](https://jellykit.site/tools/qr-scanner/) was
inspected in an isolated **background** browser context. No foreground change,
real camera capture, system clipboard access, downloaded result, or external
decoded-link navigation was performed. Synthetic file/clipboard events exercise
the page handlers, not native OS pickers or keyboard shortcuts.

| Area | Observed controls and behavior |
| --- | --- |
| Import | Choose files, image drop area, and advertised Command-V paste. File input is `accept="image/*"`, `multiple=true`. Synthetic multi-file selection and image paste work. Screenshots are ordinary selected/pasted images; no desktop screen-capture control was observed. |
| Formats | Successful synthetic QR inputs: PNG, JPEG, WebP, BMP, static GIF and AVIF. SVG with embedded PNG and compressed TIFF fixtures produced an unreadable-image error. HEIC, animated inputs and other formats were not verified; `image/*` alone does not prove decoder support. |
| Results | Latest result expands with classification, source filename, exact payload and Copy. Earlier payloads remain in a scan history with individual Copy buttons. A count tracks scans. The immediately preceding identical payload is suppressed; nonconsecutive repeats can appear. No clear-history control or maximum history size was established. |
| Classification | Observed Link, Text, Wi-Fi network (SSID displayed), Contact card, Email, Phone number and Location. RFC `sms:` was displayed as Text. |
| Open | HTTP(S), `mailto:` and `tel:` results offer Open. Observed `geo:` and `sms:` results do not. The displayed destination is the decoded URI, with a new-tab anchor and `noopener noreferrer`. Nothing opens automatically. |
| Copy/export | Latest vCard Copy supplied exact CRLF text to an intercepted clipboard writer. No Download or Save result control appeared in observed file/camera states; generic FAQ download prose is not evidence of one. |
| Camera | Use camera explicitly requests video with environment-facing preference and `audio:false`. Active mode replaces import with a muted inline video preview and Stop camera; no device selector, torch, zoom or manual shutter was observed. Stop ends the stream track and restores import. |
| Errors | Blank PNG: no code found with sharper/larger-image guidance. Malformed PNG: unreadable-image error. Injected camera-denial: blocked/unavailable message with file fallback. Existing result/history survives these errors. |

Camera controls were exercised using an injected canvas MediaStream; denial was
an injected `NotAllowedError`. These observations establish the page's state
handling, **not** real permission, device enumeration or live-frame decoding.
A synthetic image containing two QR codes yielded only one reference result;
returning all detected codes is a deliberate Polymath improvement.

## Proposed native behavior

### Inputs and bounded work

- Open images through the native picker, accept dragged image files and accept
  pasted bitmap images only on explicit Paste/Command-V. Do not poll clipboard
  contents or request screen-recording access to read saved screenshots.
- Support PNG/JPEG/WebP/BMP/static GIF/AVIF as demonstrated reference formats.
  List precisely supported formats in the picker/error text. Animation behavior
  must be explicit (for example first frame only); do not imply whole-animation
  scanning. TIFF support may be an extension. Unsupported HEIC/SVG/RAW must have
  useful errors rather than silent rejection or an external-app redirect.
- Preserve previous results on cancelled import, decode failure and camera
  denial. Batch files retain their names and individual errors; one corrupt
  file must not silently erase other successful results.
- Proposed initial budgets: 16 files per selection, 32 MiB encoded bytes per
  file, 16 million source pixels, scan working image at most 2,048 pixels on its
  longest edge, 32 detected codes per scan and 100 in-memory history entries.
  AVIF needs its separately bounded decoder. These are native resource policies,
  not observed reference limits; final chosen constants must match the guide
  and executable tests. Report any downsampling because it may hide tiny codes.
- Keep image decoding/scanning off the UI thread. Process batches sequentially,
  check cancellation between images/passes, and reject stale results after a
  different input, mode switch or reset. Do not promise interruption inside a
  decoder that has no cancellation callback.

### Decode result contract

The safe core boundary takes explicit `width`, `height`, and grayscale bytes.
Require positive checked dimensions, exact `width × height` byte length and the
pixel budget **before** invoking the decoder. Return successful detections and
per-detection errors separately. Each success should include:

- Raw payload bytes (lossless Base64/hex for structured export), a text value
  only when its encoding is understood, and encoding/ECI status.
- Four corners in a documented coordinate space, QR version, named ECC level,
  mask, source identifier and informational content classification.
- Explicit text/byte Copy actions as applicable. Never silently replace invalid
  bytes with U+FFFD and claim exact text. Preserve UTF-8/CRLF/whitespace/NUL data
  in raw export even if the visual display escapes control characters.

Classify payloads without executing them. Open requires an explicit action and
a parsed, allowlisted HTTP(S), mailto or tel destination; do not shell-evaluate
the text. Unsupported schemes, embedded controls, `javascript:`, `data:`,
`file:` and malformed destinations stay inspectable/copyable with no Open
action. WiFi payloads must not auto-connect; contact cards must not auto-import.
JSON/text Save is an optional original extension, not an observed reference
requirement. Keep payloads, camera frames and credentials out of logs/preferences.

### Camera lifecycle

Explicit Start is the only transition that requests macOS camera access. Use
normal OS permission handling and `NSCameraUsageDescription`; never change TCC
settings. Capture video only, retain a bounded latest-frame buffer, throttle
decoding (proposed ≤5 frames/second), and suppress repeated identical frame
results. The preview must show a clear active state and reachable Stop action.

Stop, leaving the scanner, window/app closure and device loss must release the
capture session and discard pending frames. A late result must not reactivate
capture. Denied/restricted/no-device/start-failure states retain file scanning.
Camera reconnect/retry is explicit. A device selector is a useful native
extension if multiple cameras are supported, not reference parity evidence.
Real Mac camera acceptance remains separate from synthetic provider tests;
Android permissions/URI handling and Windows capture are later platform gates.

## Implemented policy (supersedes initial proposals)

The current source uses 32 source results, 32 MiB per image, 16 megapixels,
8192 pixels per edge and 640-pixel aspect-preserving previews. Only HTTP(S)
has an Open action; mailto/tel remain copyable text. File import supports AVIF
through a native adapter alongside the six core raster formats. Camera delivery
is bounded to 1280×720 and at most five frames/second, with a 15-second delivered-
frame watchdog. The initial proposals and observed reference behavior below are
research context, not the implemented limits. See [user guide](../QR_SCANNER.md).

## Existing implementation foundations

- `quircs 0.10.3` is vendored; pure Rust, MSRV 1.68. Upstream Cargo
  metadata says MIT, while its preserved LICENSE is an ISC-form notice. Its normal
  `num-derive`, `num-traits` and `thiserror` dependencies were already cached.
  `Quirc::identify(width, height, &[u8])` produces multiple candidates;
  `Code::decode()` returns bytes, ECI, version, mask and ECC. `Code::corners`
  reports four coordinates from top-left clockwise. ECI includes UTF-8 and
  Shift-JIS; unsupported byte interpretation needs a lossless fallback.
- Caller bounds remain mandatory: `identify` resizes before its length assertion.
  The original crate had unchecked indexing and weighted-sum overflow risks;
  the vendored fork removes unsafe indexing, widens the Otsu sum and validates
  malformed payload segments. `vendor/quircs/PATCHES.md` records changes and
  provenance. The wrapper checks dimensions, exact pixel length and budgets
  before allocation; allocation failure is not claimed recoverable. ECC numeric
  order is M/L/H/Q, so serialize names.
- Shared `lightcraft_codecs::decode` supports explicit `DecodeOptions.max_pixels`
  and reports EXIF orientation without applying it. Orient before scanning and
  composite transparency onto a stated background. Do not reuse the default
  thumbnail path unchanged: it may select a low-resolution embedded JPEG
  thumbnail, and its default source budget is unsuitable for this tool.
- PNG/JPEG/WebP/BMP/GIF decoding exists; AVIF uses a feature-gated bounded path.
  HEIF/JXL depend on build features. Existing `image_view.rs` demonstrates
  asynchronous decoding, while `utilities_mime_file.rs` demonstrates regular-file
  and nonblocking FIFO checks. Their limits are not automatically scanner limits.
- `arboard` already has image-data support. Current QR generator previews,
  guarded Copy and native save panels provide reusable UI infrastructure. No
  production video-camera scanner/provider or camera permission declaration
  existed during the initial audit; the microphone recorder is not that feature.

## Independent fixture and acceptance plan

Expected payloads must be literal goldens independent of scanner output. Do not
change a golden to accommodate a decoding failure. Build synthetic matrices from
at least two independent encoders when available; generated Polymath codes are
integration cases, not sufficient independent scanner evidence by themselves.
The existing ZXing-C++ verifier is a useful second decoder, not a production
runtime dependency. All fixtures remain local and small.

| Fixture family | Required expectations |
| --- | --- |
| Payloads | Literal ASCII, leading/trailing whitespace, CRLF, non-Latin/emoji UTF-8 ECI 26, binary/NUL/invalid UTF-8, Shift-JIS/unsupported ECI handling, WiFi delimiters, folded vCard, mailto/tel/geo/SMS and unsafe URI schemes. Assert raw bytes and separately the text/classification/Open policy. |
| QR structure | Versions 1 and 40, L/M/Q/H, masks, numeric/alphanumeric/byte data, normal/mirrored/inverted cases with clearly documented support. Unsupported or damaged inputs must fail safely, not fabricate text. |
| Image geometry | 90/180/270-degree rotation, perspective, EXIF rotation, transparent background, border/quiet zones, small modules and multiple distinct codes. Assert payload sets, corner bounds and transformation mapping; do not require unstable detector ordering. |
| Containers | PNG/JPEG/WebP/BMP/GIF/AVIF, declared animation policy, wrong extension with valid magic, truncated bytes, blank image, malformed header and oversized encoded/pixel dimensions. Preserve input bytes and avoid writes beside originals. |
| Batch/history | Mixed valid/invalid files, duplicate suppression, consecutive/nonconsecutive repeats, bounded eviction, same payload at different positions, and cancel preserving prior result/history. |
| Camera provider | Synthetic permitted/denied/restricted/no-device/start-error/device-loss states; video-only request; Start/Stop idempotence; rapid switching; last-frame bounds; no background accumulation; stale callbacks; stop on navigation/close; explicit restart. |
| Native Mac | File choose/cancel, drag, explicit image paste with full clipboard restoration, real Copy and allowlisted Open interception, scrolling/keyboard reachability, light/dark/narrow layouts and live camera Start/Stop/permission/device-release evidence. Do not label mocks as physical-camera verification. |

Record source/fixture/binary hashes, resource measurements, exact passed checks
and unverified states. Source registration, component checks, native input,
physical-camera testing and packaged release are separate gates.
