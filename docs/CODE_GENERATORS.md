# QR codes and barcodes

Open **Utilities → Design** and choose **QR Code Generator**, **WiFi QR Code**,
**Contact QR Code**, **Barcode Generator**, **EAN-13 Barcode** or **UPC-A Barcode**.
These are original native Polymath tools. Encoding and image export run locally.
The dedicated WiFi/contact/retail tiles select a starting mode; their selectors
still expose the other supported formats.

## Create a code

1. Choose **Content type** or **Barcode format** and enter its content.
2. Adjust the appearance and size, then select **Generate code** or press
   Command-Enter. Editing content or options clears the old result so it cannot
   be exported accidentally.
3. Inspect the preview. **Save PNG** writes an image at the displayed pixel size;
   **Save SVG** writes a scalable image with self-contained, outlined barcode labels.
4. Expand **Encoded content** to inspect or copy the exact payload. Switching
   tools keeps drafts; changing the QR mode hides irrelevant fields without
   erasing their values.

Wide windows place the preview beside the controls. Narrow windows stack the
panes, with scrolling for content and an explicit Generate action.

## QR content and appearance

Eight modes cover links, plain text, WiFi, email, phone, SMS, contact cards and
coordinates. Text preserves Unicode. WiFi escapes network-name/password
delimiters and supports WPA, WEP, open and hidden networks. Open networks omit
the password; protected modes require one. This is payload generation, not
credential validation. Anyone receiving a WiFi code can read its credentials.

Email and SMS messages use percent-encoded URI payloads. Contacts use vCard 3.0,
escaped fields, CRLF line endings and UTF-8-safe folding. Latitude and longitude
must be finite values in −90…90 and −180…180.

Choose L/M/Q/H error correction, square or rounded modules, editable foreground
and background colors, a 0–10-module margin and 4–40 pixels per module. The
requested correction level is retained. Small margins, inverted colors and low
contrast produce scanability guidance. Rounded modules retain square finder
patterns. Test the intended scanner before distributing styled codes.

## Linear barcodes

Code 128 encodes ASCII, including control bytes; use QR for other text. Code 39
normalizes ASCII lowercase to uppercase and accepts its standard punctuation.
EAN-13, UPC-A and EAN-8 preserve leading zeroes, calculate a missing check digit,
and reject an incorrect supplied digit. Valid structure does not assign a GS1
identifier or certify printed retail labels.

Module width is 1–6 pixels and bar height 40–240 pixels. Labels can be hidden;
visible labels shrink to fit without cropping the encoded bars or their margins.
Exports are bounded to 8,192 pixels per edge and 64 million pixels. QR payloads
must fit version 40 at the selected correction level.

## Verification scope

The [contract](testing/code-generators-contract.md) records the reference features
and intentional native differences. The [independent fixtures](testing/utilities-code-generators.json)
cover payloads and rejections. `tests/code_generators_decode.py` renders the actual
host PNG/SVG export paths and checks both using a separately installed ZXing-C++
decoder. Native interaction, visual review, package delivery and physical-device
scans are separate acceptance gates; source registration alone does not complete
the 548-tool inventory. QR scanning is a separate outstanding tool.

See the [current validation record](testing/code-generators-validation.json) for
exact tested snapshots, native interaction results and remaining release gates.

## Reproduce verification

Run the focused core suite with `cargo test --locked --offline -p polymath-local-tools`.
`tests/code_generators_decode.py` checks shared PNG/SVG exports against the pinned,
test-only ZXing decoder. `tests/utilities_files_native.py --binary <candidate>
--tool qr-generator` checks Generate, Copy, Save cancellation and both image
formats using actual macOS controls; repeat with each of the six IDs above.
`tests/code_generators_native_decode.py` accepts those six reports, a test decoder
directory and a fresh output directory; it scans the saved PNGs and independently
renders the saved SVGs with `rsvg-convert` before scanning them. The validation
receipt records exact commands, source hashes, results and remaining limits.
