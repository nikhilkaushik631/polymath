# Developer reference tools: behavior and acceptance

Status: implementation contract, not a completion receipt. Scope is the Mac
Utilities workspace and four existing inventory IDs. Search and file inspection
run locally. Do not count registrations as newly accepted tools or claim a new
DMG/APK from this document.

## Reference observations

On 11 December 2026, the public pages and rendered controls were inspected in an
isolated browser context. Only original synthetic bytes were supplied; no user
files, credentials or device content were sent. No site source or styling was
copied. Generic marketing instructions are not proof that an action exists.

| Inventory ID | Observed behavior |
| --- | --- |
| [ascii-table](https://jellykit.site/tools/ascii-table/) | 128 characters; search by character, number or name; All, Control, Letters, Symbols and Digits filters; count; printable-character Copy. Cards show decimal and hexadecimal. Static page advertises octal/binary too, but those were not visible in the inspected cards. |
| [http-status](https://jellykit.site/tools/http-status/) | 60 status entries with code, name and explanation; search and All/1xx/2xx/3xx/4xx/5xx filters. No per-entry copy action was observed. |
| [http-headers-reference](https://jellykit.site/tools/http-headers-reference/) | 59 common fields; search; category filters for request, caching, general, response, representation, security, CORS and proxy; each entry has purpose and example. Copy returns a complete `Name: value` example. |
| [mime-lookup](https://jellykit.site/tools/mime-lookup/) | 105 extension rows; search by extension, media type or description; Copy returns media type. File drop reports filename, browser MIME hint and a content-detection label. |

ASCII probes found `0x41` and `line feed`; `0o101` and `0b1000001` did not match.
Plain `65` matched multiple numeric representations. Polymath can improve this
ambiguity by recognizing explicit numeric notation while preserving text search.

## Original Polymath workflow

The four routes belong under **Utilities → Developer**. Use the existing neutral
light/dark design system, 125% interface scale, labelled controls, keyboard focus,
real counts and bounded scrolling. Prefer a compact search/filter region and a
readable results pane with clear individual actions over a text-only document or
a copy of the reference layout. Long MIME names and examples must wrap or expose
horizontal scrolling without pushing actions beyond the window.

Each route supports empty-query browsing, case-insensitive search, meaningful
no-match output, and copy/export of useful reference data. The running-app check
must exercise search, a filter, a row action and export/reopen. UI verification
includes desktop and narrow light/dark layouts. All data is bundled, with a
visible snapshot date; online references are optional user-opened links, never
implicit application requests.

### ASCII table

Cover every value 0–127 exactly once. Show character/control label, decimal,
hexadecimal, octal and binary; preserve raw character identity separately from
its display label. Handle Space and DEL explicitly. Group filters must agree
with their displayed labels. Support ordinary text/name search and explicit
`0x`, `0o`, `0b` notation without interpreting arbitrary input as executable code.
Copy should distinguish raw printable character, label and numeric notation;
control characters must never silently execute as terminal actions.

### HTTP status codes

Bundle all 64 singleton registered, reserved-unused, obsolete or temporary IANA
entries, with class, official phrase, concise original meaning/usage and source.
Unassigned ranges and singleton unassigned codes are not fabricated registrations.
Retain official lifecycle: 104 is temporary, 305 deprecated in its semantics,
306 and 418 unused, 510 obsolete. The historical teapot name may be searchable,
but cannot replace 418's current registry status. Do not infer authentication
from 403 or promise resource existence from 404.

### HTTP headers

Bundle 260 IANA field names plus four explicitly labelled common conventions or
proposals. Preserve permanent/provisional/deprecated/obsoleted status and
structured type. The 59 common reference fields have original descriptions,
examples and categories. Other registry fields explicitly direct readers to
their specifications; unspecified request/response direction must stay unknown.
Support name/meaning/category searches and useful category, registration-status
and direction filters. Copying an example preserves `Name: value` exactly.
Examples are illustrative syntax, not universal deployment recommendations.

### MIME lookup and file inspection

Bundle all 2,757 normalized entries from the IANA/mime-db union and the confirmed
Python filename convention. Extension associations come from pinned MIT mime-db,
not the IANA registry. Retain official spelling while comparing media types case-insensitively.
Distinguish current IANA membership from historical source attributions in
mime-db. Keep multiple alternatives when an extension is ambiguous;
do not invent certainty. Support extension, filename and full/partial media-type
lookup, including case differences and common descriptions such as spreadsheet.
Distinguish type parameters from the base type when performing exact matching.

Offer **Inspect file** and file-drop inspection. Read a bounded prefix from a
user-selected regular file on a worker; do not load whole multi-gigabyte inputs
or overwrite the file. Report content evidence separately from filename-derived
hints and expose mismatches. A recognized prefix is a format hint, not a proof
that the entire file is valid. Empty, unknown, truncated, permission-denied and
nonregular inputs need explicit outcomes. ZIP-family signatures alone do not
establish DOCX/EPUB; any deeper inspection needs its own tests and resource bounds.

## Live file-detection probes

These observations used tiny synthetic prefixes, not complete-format validation:

- With no browser MIME hint, JSON, XML, SVG, HTML, JPEG, GIF, WebP, WAV, FLAC, Ogg,
  ID3/MP3, TIFF, BMP, WOFF, WOFF2, MP4/isom and AVIF prefixes were recognized.
  Genuine PDF signature bytes were recognized too.
- Plain UTF-8 returned text/plain; empty data also returned text/plain. Unknown
  binary, a gzip header and a WASM header returned application/octet-stream.
- Minimal valid ZIP containers carrying DOCX or EPUB marker files, renamed to
  `.bin`, both returned application/zip. Internal package refinement was not seen.
- A PNG named `.txt` with a supplied text/plain browser hint displayed text/plain
  alongside the PNG label. Likewise JSON plus octet-stream retained the hint.
  Fake PDF text with a supplied application/pdf hint appeared as PDF. Polymath
  must separate hints from content evidence rather than reproduce this ambiguity.

The reference's maximum file size, exact read budget, complete signature list,
library identity and clipboard/download behavior beyond the tested actions
remain unknown. Do not describe these as verified parity. No large browser
allocation was attempted on this storage-constrained Mac.

## Evidence required before acceptance

Verify all dataset checksums and deterministic offline normalization. Test every
ASCII code and group, official HTTP edge cases, all common header examples,
case-insensitive/ambiguous MIME lookup, parameter handling and no-match outcomes.
File tests need signature/extension conflicts, text/JSON/XML, empty and unknown,
truncated signatures, ZIP-family ambiguity, nonregular rejection, unchanged
sources and large sparse inputs with measured bounded reads. Independent goldens
must check returned values, not duplicate implementation branches.

Then verify actual registered routes, desktop/narrow form geometry, keyboard and
scroll access, row-copy output, export/reopen and owned native workflows. Record
what ran against which source and executable hashes. Full dataset inclusion,
headless checks, foreground interaction and packaged delivery are separate facts.
See [source provenance](developer-reference-sources.json) for licenses, pinned
inputs and checksums. Keep the 202/548 accepted baseline unchanged until the
applicable acceptance gates have actual evidence.
