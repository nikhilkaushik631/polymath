# QR and barcode generator contract

Observed 11 December 2026 in the reference site's live forms, including selecting
all QR payload modes and testing retail check digits. This is a capability
checklist for original native Rust tools, not permission to copy site code or UI.
The six IDs remain part of the existing 548-tool inventory; QR scanning is a
separate outstanding tool. [Sources and observations](code-generators-sources.json)
record the evidence and distinguish observation from implementation requirements.

## Observed controls

| Routes | Required capabilities |
| --- | --- |
| `qr-generator`, `wifi-qr`, `vcard-qr` | All three expose the same eight payload modes, initially selecting Link, Wi-Fi or Contact respectively. Preview, payload copy, SVG and PNG downloads. |
| `barcode-generator`, `ean-barcode`, `upc-barcode` | All three expose Code 128, EAN-13, UPC-A, EAN-8 and Code 39, with the named format initially selected. Preview, SVG and PNG downloads. |

QR payload fields are:

- Link: URL; Text: multiline content.
- Wi-Fi: network name, password, WPA/WEP/Open selection and hidden-network flag.
- Email: recipient, subject and message; Phone: telephone number; SMS: number and message.
- Contact: first name, last name, organization, job title, telephone, email and website.
- Location: latitude and longitude.

Every QR mode has L/M/Q/H error correction (default M), foreground/background
colors with editable hex values, quiet zone 0–10 modules (default 4), square/round
dots and PNG scale 4–40 pixels per module (default 16). The reference labels the
computed PNG dimension, not the scale. It displays version, module dimensions and
payload bytes, and advertises a low-contrast warning. Preview updates on editing.

Barcode controls are content, module width 1–6 px (default 3), bar height 40–240 px
(default 110), human-readable text (initially on) and foreground/background colors.
No margin control was observed. EAN-13 accepts 12 data digits and adds the check
digit; UPC-A accepts 11. A valid supplied final digit is accepted; a wrong one is
rejected. Code 39 normalizes ASCII lowercase to uppercase in its encoded output.

## Native behavior and output requirements

Keep all six routes discoverable in the existing categorized dashboard. Use
Polymath's typography, focus rings, bounded color controls, scrolling content and
explicit Generate/Save actions. An explicit Generate action is an intentional
native workflow difference from the reference's live updates. Changing input
must invalidate the prior preview/export so it cannot silently save stale data.
Show only fields relevant to the selected payload. Save SVG/PNG from the same
validated symbol; preview fitting must not alter exported dimensions or crop the
quiet zone. Long payloads wrap or scroll within their panel.

Encode the actual payload locally with no redirect, network request or execution
of embedded links. Copy content means the exact encoded payload, not SVG markup.
Wi-Fi output inherently contains the password; keep it in the session and expose
sharing through explicit copy/export. Errors must preserve input and explain
invalid fields, unsupported characters, payload capacity or export bounds.

### Encoding contracts

- QR uses Model 2, all four requested correction levels, valid UTF-8 encoding and
  automatic version/mask selection. A user-selected ECC must not be silently
  changed. Surface unsafe margin/contrast choices as scanability feedback; the
  supported 0–3 module choices are below the four-module recommendation from
  [DENSO WAVE](https://www.qrcode.com/en/howto/code.html).
- Wi-Fi follows the [ZXing payload convention](https://github.com/zxing/zxing/wiki/Barcode-Contents):
  backslash-escape delimiters, preserve SSID text, omit the password for Open,
  and encode the hidden flag. It is not a WPA credential verifier.
- Contact output is vCard 3.0 with structured `N`, formatted `FN`, escaped text,
  CRLF delimiters and UTF-8-aware line folding; vCard 3.0 is chosen for scanner
  compatibility, not claimed to be the latest vCard standard.
- Email/SMS/location payloads use their documented URI schemes with proper
  percent-encoding; validate finite latitude/longitude ranges. No automatic call,
  message, contact import or navigation occurs.
- Retail numbers preserve leading zeroes. Missing EAN-13/UPC-A/EAN-8 check digits
  use the [GS1 modulo-10 procedure](https://www.gs1uk.org/knowledge-hub/standards/what-is-a-check-digit);
  supplied digits are verified, never silently repaired. Format-specific quiet
  zones follow [GS1 guidance](https://gs1.se/en/guides/how-to-guides/size-guide/):
  EAN-13 11/7 modules, UPC-A 9/9 and EAN-8 7/7 on left/right. Code 128 and Code 39
  must retain start/stop/check symbols and suitable blank margins.

## Verification gates

Use independent payload fixtures for every QR mode and every barcode format,
including Unicode, delimiters, leading zeroes, bad check digits and capacity
boundaries. Decode generated image exports independently; matching the generating
library to itself is insufficient. Check PNG/SVG dimensions, quiet zones, colors,
square/round geometry and readable labels. Verify native mode switching, preview
invalidation, payload copy and explicit save/cancel with light/dark and narrow
layouts. Physical-device scans and print/retail compliance require separate
evidence; a rendered code or correct checksum alone does not prove those claims.

This document specifies work. It does not declare implementation, platform,
release-package or full inventory acceptance complete.
