# Next local batch: text codecs

**Source integrated and host checks passed, 10 December 2026; native acceptance pending.** Six independent
Rust tools are registered under Utilities → Developer. Registration does not
promote the completed-tool count or establish platform/package acceptance.
The preceding eight Design generators have separate integration and acceptance
gates. Do not count modes, shared byte helpers or aliases as additional tools.

## Evidence and scope

The original [548-row inventory](../research/jellykit/tools.csv) and
[catalogue](../research/jellykit/catalogue.json), observed 9 December, contain
these exact six Developer IDs. None occurs in the preceding 198-tool fixture
catalogue or the eight Design fixtures. The inventory establishes names and gaps,
not exact encoding conventions or full upstream option parity. No upstream source
license was established or source copied; the contracts below are Polymath's
explicit, independently implemented behavior.

Existing `code-point-converter` in `developer.rs` produces Unicode scalar `U+`
tokens; existing hexadecimal/Base64 tools produce other encodings. These six
tools have distinct results, not aliases for those tools. They require only the
standard library and existing shared types, with no new dependency, process,
network, filesystem or clipboard access from the core.

## Contracts and exact positive examples

All tools return selectable text (`txt`). Five use a **Direction: Encode / Decode**
choice; ROT13 applies the same reversible transform in either direction.

| Inventory ID | Contract | Positive fixture |
| --- | --- | --- |
| `ascii-converter` | Encode strict 7-bit ASCII as decimal byte tokens, separated by one space. Decode 1–3 ASCII digits per token in 0–127. ASCII whitespace separates tokens; leading zeros are accepted. Reject Unicode input during encoding rather than mislabel UTF-8 or scalar numbers as ASCII. | `Hi!` → `72 105 33`; `065 10` → `A` followed by newline. |
| `binary-converter` | Encode UTF-8 bytes as exactly eight binary digits per byte. Decode whitespace-separated eight-digit tokens; reject partial bytes, prefixes and byte sequences that are not valid UTF-8. | `é` → `11000011 10101001`; ASCII `A` → `01000001`. |
| `octal-converter` | Encode UTF-8 bytes as exactly three octal digits. Decode whitespace-separated three-digit octal tokens in 000–377 and validate the resulting UTF-8. | `é` → `303 251`; ASCII `A` → `101`. |
| `unicode-converter` | Encode every UTF-16 code unit as lowercase four-digit `\uXXXX`, without enclosing quotes. Non-BMP scalars become surrogate pairs. Decode these escapes within literal text, requiring adjacent valid surrogate pairs. Also accept the standard `\\`, `\"`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` escapes. Unknown, truncated, braced and eight-digit `\U` escapes fail explicitly. No evaluation, normalization or character-name database. | `A🌍` → `\u0041\ud83c\udf0d`; `hello \u0041\n` → `hello A` followed by newline. |
| `morse-code` | Translate ASCII letters A–Z and digits 0–9; encoding accepts lowercase and emits standard dots/dashes. ASCII whitespace collapses to word boundaries. One space separates letters; ` / ` separates words. Decode uppercase text; reject punctuation, non-ASCII, unknown symbols, leading/trailing or consecutive word separators. This first contract has no audio/timing generation or punctuation alphabet. | `sos 123` → `... --- ... / .---- ..--- ...--`; reverse → `SOS 123`. |
| `rot13` | Rotate only ASCII A–Z/a–z by 13; preserve every other Unicode scalar, punctuation and whitespace exactly. This is an encoding toy, not encryption. | `Hello, 世界!` → `Uryyb, 世界!`; applying twice restores the original. |

Empty input produces empty output in either direction. Whitespace-only encoded
byte/Morse input decodes to empty; encoding text preserves whitespace for byte
and Unicode tools, while Morse collapses it as described. Numeric decoders accept
ASCII whitespace only; Unicode lookalike digits and separators fail.

## Bounds and failure behavior

- Cap primary input at 64 KiB, each option at 64 bytes and output at 1 MiB, within
  the shared 1 MiB input/options and 4 MiB output ceilings. Check before growth;
  do not allocate a giant result and reject it afterward.
- Decode byte tokens directly into a bounded byte vector, then perform strict
  UTF-8 validation. Reject overlong sequences, isolated continuation bytes,
  encoded surrogates, truncated sequences and values beyond Unicode's maximum.
- Unicode decoding handles surrogate arithmetic explicitly; reject isolated low
  surrogates, missing low surrogates and reversed pairs. Literal text is retained;
  escaped input is never executed or interpreted as source code.
- Reject unknown IDs/options/directions even through the module's direct API.
  Report bounded, actionable errors without echoing the entire input. Preserve
  the user's form and prior valid result through the existing Utilities flow.

## Tests and integration gates

Add isolated `text_codecs.rs` core tests and
`utilities-text-codecs.json` exact fixtures before registration. Cover both
directions for all five codecs, ROT13 involution, all 128 ASCII values, every
non-surrogate Unicode boundary, combining characters and emoji. Include byte
malformations above, tokens of wrong width/radix/range, malformed escapes,
unsupported Morse punctuation/Unicode, empty input, input maximum and one byte
over, invalid options, and deterministic repeated runs. Compare exact bytes,
including whitespace and NUL, rather than screenshots of invisible characters.

Expose all six under **Utilities → Developer**, searchable by ASCII, binary,
octal, Unicode escape, Morse and ROT13. Use concise input hints with units: binary
and octal encode UTF-8 **bytes**; Unicode escapes encode UTF-16 **code units**.
Keep the existing input/options/result layout, Run, Reset, Copy and Save; no new
workspace or misleading security category. Show Morse's lossy case/whitespace
normalization before execution. Use the existing scalar inspector as a related
tool without altering its result or adding an inventory count.

After root integration, extend the shared catalogue loader and coverage tests
with exact six-ID ownership. Run focused core/golden tests once, then native form
scroll/Run and result checks using the owned Mac candidate. Verify actual field
editing and error recovery separately; an API-filled native Run test does not
prove those interactions. Check narrow/mobile layouts independently and keep
APK/Windows acceptance separate. Update counts and delivery receipts only after
those gates; this source-only plan adds zero completed tools.

## Focused core validation

The six cores passed eight Rust tests, including 25 shared positive fixtures, on
10 December 2026. See [the core receipt](text-codecs-core-receipt.json). Source now
registers them and exposes compact multiline input, Encode/Decode choices (ROT13
has no direction option), and existing Run/Reset/Copy/Save actions. Empty initial
input is valid. The Unicode escape tool links to the existing Unicode inspector
without replacing either tool's work.

Host API, import and result reuse reject primary input beyond 64 KiB; options are
limited to 64 bytes. Oversized replacements retain the previous input, options
and result. The ordinary editor remains limited to 16 KiB; imports can carry the
full 64 KiB. The shared smoke catalogue now covers 275 cases across 212 registered
IDs, including these 25 fixtures; this is expected source coverage, not a passed
candidate receipt.

Three new host regressions cover defaults/fields, transactional bounds and Unicode
inspector navigation. They await the coordinator's serial build. Native field
editing, direction changes, error recovery, output scrolling and the final Mac
package remain unverified for this batch. Completed and delivered counts remain
unchanged.

## Registered-host validation

The 212-tool debug candidate passed all 126 core tests, seven catalogue/public-API
integration tests, 32 Utilities UI/preview tests, quick verification and build.
All 275 host catalogue cases passed across 212 IDs, including the 25 codec cases.
See [build/tests](utilities-212-host-build-receipt.json),
[integration coverage](utilities-212-integration-receipt.json) and
[host catalogue](utilities-212-host-catalogue-receipt.json). The initial UI run
found an unsupported arrow glyph in three converter names; plain names fixed it.
Native field editing, Run-button workflows and packaging remain pending.
