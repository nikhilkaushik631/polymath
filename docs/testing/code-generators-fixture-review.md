# Independent generator fixture review

Reviewed the initial 43 positive and 22 negative cases in
`utilities-code-generators.json` on 11 December 2026, before reading a generator
implementation. This review is not an execution result. The fixture owner must
resolve the findings and record the final tested fixture hash.

## Confirmed expectations

- The Wi-Fi delimiter fixture escapes every backslash, semicolon, comma, quote
  and colon exactly once. Its expected payload matches the ZXing convention.
- Open Wi-Fi excludes the supplied password; hidden-network syntax is explicit.
- Independent weighted-sum calculations confirm `4006381333931`, `036000291452`
  and `96385074`. Leading zeroes remain intact.
- The three short vCard examples correctly distinguish structured separators
  from escaped literal semicolons/commas and use CRLF line endings.

## Findings requiring resolution

1. The initial email body fixture encodes LF as `%0A` alone.
   [RFC 6068 section 5](https://www.rfc-editor.org/rfc/rfc6068#section-5)
   requires body line breaks as `%0D%0A`. Normalize input CRLF/CR/LF before
   percent-encoding, and change this expectation on standards evidence.
2. The initial SMS fixture uses `smsto:` with an unencoded newline. SMSTO is a
   scanner convention, whereas the contract cites the RFC `sms:` URI.
   [RFC 5724 section 2.2](https://www.rfc-editor.org/rfc/rfc5724#section-2.2)
   specifies a percent-encoded UTF-8 `body` query. The standards-based expectation
   is `sms:+12025550123?body=Meet%20at%2010%3A30%0ABring%20tea`.
   If SMSTO is deliberately chosen instead, document that difference and test a
   compatible independent parser; do not label SMSTO as RFC 5724 output.
3. Rejecting an empty WPA password is stricter than the observed reference,
   which generated an empty-password payload by default. Keep stricter validation
   if intended, but record it as an original policy rather than observed parity.

## Coverage to add

- ASCII lowercase Code 39 must normalize to uppercase, as observed live.
- Fold long vCard fields without splitting UTF-8 code points. A useful independent
  case is organization `A` repeated 70 times, then `é`, then `B` repeated 70 times:
  at a conservative 75-octet limit, the `ORG:` line ends after the 70 A characters
  (74 bytes), and the continuation contains one space, `é` and the 70 B characters
  (73 bytes). Unfolding must reproduce the escaped original exactly. Include
  longer multibyte and escaped-delimiter fields across multiple continuations.
- Preserve leading/trailing SSID spaces and literal backslashes, not just interior
  whitespace. Verify URL-sensitive characters in email addresses/subjects and
  optional-empty message fields.
- Exercise the UPC preset's format override as well as EAN's; test a valid supplied
  EAN-8 check digit and its invalid counterpart.
- Payload-only assertions do not establish ECC, rounded geometry, colors,
  dimensions or quiet zones. Add structural/image assertions and independently
  decode SVG/PNG outputs. Test all payload modes and formats through the native
  selector, not only by passing parameters to the core.

No expectations were changed by this reviewer to match implementation output.

## Follow-up review

The owner corrected the Email and SMS payloads on standards evidence and expanded
the fixture set to **48 positive and 22 negative** cases. Reviewed fixture SHA-256:
`03bac3b0ddbf17562f5d041c26d8d53d7765f848012ee5d7394f3c4e903e6d06`. The new Code 39 lowercase, SSID boundary-space,
empty SMS and UPC override expectations are correct. The new 30-character `界`
surname fold is correct: `N:` plus 24 characters is 74 bytes, followed by a
23-byte continuation containing six characters and four structural semicolons;
`FN:` plus 24 characters is 75 bytes, followed by a 19-byte continuation. No UTF-8
code point is split, and unfolding restores all 30 characters. This checks the
golden itself; the generator still needs execution and independent image decoding.

The final fixture set adds mixed Code128 control/DEL bytes, escaped XML labels,
narrow EAN labels and a long wide-letter Code128 label (52 positive cases).
Independent review found a clipped-label bug at one-pixel module width; the
implementation now fits the full label within the canvas. Test execution and
image decoding evidence are recorded separately.
