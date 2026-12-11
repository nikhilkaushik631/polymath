# QR scanner

Open **Utilities → Design → QR scanner** in the signed Mac development candidate
at `dist/Polymath.app` (0.9.3, build 71). Installed-app and DMG delivery remain
pending; the accepted inventory baseline stays 202/548.

## Images and results

- **Open images** selects one or more files. Drag images onto the scanner, or
  use **Paste image** / **⌘V** to scan a deliberately supplied clipboard image.
- PNG, JPEG, WebP, GIF, BMP and TIFF are decoded locally. Native file import also
  accepts AVIF through the existing bounded image decoder. Animated/multipage
  inputs scan their first frame/page, not an entire sequence.
- Each source keeps its result or error. Multiple codes in one image retain
  separate payloads. **Copy content** copies exact decoded text; unsupported or
  invalid text encodings retain the original bytes through **Copy Base64**.
- **Open link** is explicit and accepts HTTP(S) only. Scanning never visits a
  decoded address, joins Wi-Fi, imports a contact or runs a command.
- Cancellation and failed scans preserve earlier results. Reset clears this
  tool's in-memory history; other tool drafts remain intact.

## Camera

**Use camera** starts the bundled Mac helper and the normal macOS camera
permission flow. Capture is video-only, local and transient. **Stop camera**,
leaving the scanner or changing workspaces ends capture. Decoded results remain;
camera frames are not saved. Permission denial, interruption and unavailable
devices offer image import as a fallback. Real-camera acceptance is pending;
synthetic protocol and shutdown tests do not establish device compatibility.

## Bounds and validation

Imports allow up to 32 source results, 32 MiB per encoded image, 16 megapixels and
8192 pixels per edge. Previews preserve aspect ratio within 640 pixels. These
QR image budgets are separate from Reader's removed audio/video opening cap.
The decoder reports candidate saturation rather than implying every code was
found. Numeric, alphanumeric, byte, Kanji and ECI segments are supported;
structured append, FNC1 and Hanzi modes remain unsupported.

Automation accepts Base64 or an image data URI within the existing 1 MiB input
budget and six core raster formats; AVIF is currently a native file adapter.

The signed candidate passed all 620 runtime cases across 253 Utilities IDs and
23 catalogues. Native PNG file selection, exact Copy with clipboard restoration,
picker cancellation preserving history, and blank-image handling passed. Host
tests cover the bounded AVIF adapter; 20 final component captures were reviewed.
The bundled camera helper passed synthetic packet and parent-exit checks without
activating a physical camera. Native drag, image paste, external-link opening,
physical-camera behavior and Android/Windows scanner acceptance remain unverified.
The final source check passed; installed-app and DMG delivery remain pending.

See the [contract](testing/qr-scanner-contract.md),
[independent fixtures](../tests/fixtures/qr-scanner-independent/manifest.json)
and [validation record](testing/qr-scanner-validation.json).
