# Markup utilities: source contract and validation evidence

Reviewed 11 December 2026. These two exact inventory IDs are source candidates;
no accepted-tool or installer count changes follow from this document.

## Reference scope

The individual public pages were inspected, rather than inferred from category
names:

- [Markdown Link Extractor](https://jellykit.site/tools/markdown-link-extractor/)
  describes extracting links, images and references from Markdown.
- [Strip HTML Tags](https://jellykit.site/tools/strip-html-tags/) describes
  extracting plain text from HTML markup.

Both pages advertise local pasted/file input, live results, copying and downloading.
Their dynamic controls remained `Loading tool…` in the fetched page, so specific
option names, defaults and parser edge behavior were not independently visible.
Polymath's explicit **Run tool** workflow differs from their advertised live
updates. This batch must not claim complete option or parser parity.

## Markdown Link Extractor

`markdown-link-extractor` accepts Markdown text and exposes:

| Parameter | Values | Default |
| --- | --- | --- |
| `filter` | `All`, `Links`, `Images` | `All` |
| `duplicates` | `Keep`, `Unique destination` | `Keep` |
| `format` | `JSON`, `URL lines` | `JSON` |

JSON contains `count`, `items` and `reference_definitions`. Each item records
`kind`, `syntax`, visible `text`, decoded `destination`, `title`, `reference`, and
`source.start_byte` / `source.end_byte`. Ranges are half-open UTF-8 byte offsets
into the original input. Items retain source-opening order, including images
nested inside links. Filtering precedes exact, case-sensitive destination
uniqueness; the first matching occurrence wins. Definitions remain separate from
occurrences and are not filtered or deduplicated by those options.

CommonMark links, images, reference uses and angle autolinks are parsed. Plain
URLs, raw HTML anchors, unresolved references and syntax inside code are not link
occurrences. Markdown formatting contributes visible label text; HTML tags in a
label do not. Schemes, relative paths and fragments remain inert strings: there
is no URL resolution, request, opening or link-status check. URL lines contain
only matched destinations, separated by LF with no trailing LF; no matches
produce an empty string.

Limits: 1 MiB combined input/options, 10,000 combined occurrence/definition
records, 64 KiB per extracted field, 2 MiB cumulative extracted strings and
nesting depth 64. Parsing, decoding and output serialization must enforce limits
without silently truncating records. Reference labels preserve case and collapse
ASCII whitespace. The first
case-insensitive duplicate definition wins. Definition ranges exclude trailing
ASCII whitespace, including terminal LF/CRLF, but include a continuation-line
title. Email autolink destinations gain `mailto:`; displayed text does not.

The pinned Markdown parser also has a private reference-expansion budget:
`max(input UTF-8 bytes, 100,000)`. Each resolved reference spends its decoded
destination plus title byte lengths. The extractor mirrors this budget and
conservatively returns an error at or beyond exhaustion, even when the final use
might be the last reference. This avoids treating the parser's silent omission
of later references as a complete inventory. The independent 2 MiB extracted-text
budget still bounds nested label/alt-text amplification. This additional guard
passed the final integrated core run; the shared goldens are unchanged.

URL-line output rejects a decoded destination containing CR or LF rather than
splitting one destination into ambiguous rows; JSON retains that string. Empty
destinations remain empty rows and still count as occurrences.


## HTML text extraction

`strip-html-tags` accepts **HTML source** and returns `.txt`:

| Parameter | Values | Default |
| --- | --- | --- |
| `whitespace` | `Readable lines`, `Single line`, `Preserve text` | `Readable lines` |
| `images` | `Include alt text`, `Omit` | `Include alt text` |

Use HTML5 tokenization and entity decoding, including numeric and rare named
entities. Ignore comments and declarations. Always omit `head`, `script`, `style`
and nested `template` contents. No CSS visibility evaluation or resource loading
is performed; `hidden`, external styles and rendered layout are not inferred.

**Readable lines** collapses ASCII whitespace to one space, uses one newline for
block/`br` boundaries and a space between table cells, and trims edges.
**Single line** uses spaces for those structural boundaries and trims edges.
**Preserve text** retains character-data whitespace, normalizing HTML CRLF to LF;
it generates no structural breaks. Non-ASCII spaces remain character data.
Included image alt text is decoded and inserted in place without inventing extra
spaces. Anchor destinations are not appended.

`textarea` uses RCDATA: entities decode but literal tag-looking content remains.
`xmp` and `plaintext` use their raw-text rules. Unclosed script content stays
excluded to EOF. Tokenization errors need deterministic extraction, not a false
claim of HTML validation. This is plain-text extraction, not a sanitizer or a
browser visibility/accessibility-tree extractor. Extracted angle brackets remain
inert text; no input is rendered as executable HTML.

Bounds are the shared 1 MiB combined input/options and 4 MiB output, plus a
200,000-token budget. Required preflight ceilings are **128 attributes per tag**
and **128 bytes per tag name**, including malformed end tags. These checks must
run before HTML5 duplicate-attribute detection; counting emitted tokens or
checking the finished attribute vector is too late to bound that quadratic work.

The source preflight now conservatively scans every `<` followed by an ASCII
letter, or `</` followed by an ASCII letter, without trusting HTML comment/raw-text
classification. It uses HTML attribute delimiters, checks end-tag attributes and
handles quote-adjacent attributes. A shared ceiling of **4,194,304 scanner state
steps** (including reconsumed bytes) bounds overlapping tag-like openers. Exceeding
any ceiling returns an explicit error; no partial extraction is returned.

This deliberately may reject otherwise harmless tag-like strings inside comments,
script/style bodies, textarea or plaintext content. The limit applies to candidate
source syntax, not just tags eventually emitted by the HTML5 tokenizer. It is a
resource guard, not HTML conformance validation or parser-parity evidence.
The earlier start-tag-only/shared-lexer approach missed attributes on end tags
and tags following malformed comments closed by `--!>`; the replacement and
focused regressions address both paths and passed the final integrated core run.
Template-local head/body tokens leave the outer head-suppression state unchanged;
that behavior is covered by a passing regression.


## Independent validation and delivery gates

`utilities-markup-tools.json` contains **40 positive goldens** (20 per tool) and
**nine rejection cases**. These literal expected text/full JSON values derive
from the contracts, not captured Rust outputs. Source ranges are computed from
known fixture literals encoded as UTF-8. Positive examples belong in `cases`;
rejections belong in `invalidCases` so the existing host catalogue runner does not
mistake errors for runnable positive fixtures.

Core checks cover nested image/link ordering, reference resolution, code
exclusion, decoded entities, duplicate behavior, malformed input and budget
rejection. Focused host tests cover drafts, unchanged source, output actions and
form options. These egui checks do not prove native clipboard or file-picker
behavior; native import/export and packaged-app acceptance remain separate gates.

The shared fixtures include Unicode byte ranges, nested image/link order,
reference definitions (including unused and continuation titles), case-sensitive
destination uniqueness, code exclusion, inert unsafe schemes, all HTML whitespace
modes, rare/unknown entities, nested excluded content, quoted `>`, textarea/raw
text, table cells and image alt options. Rejections cover unknown choices/keys,
a 65,537-byte extracted field, and 10,001 Markdown occurrences. Files total about
155 KiB; no external assets or generated binary outputs are needed.

Core regressions also exercise bounded cases including: exactly 64 KiB versus one
byte over; exactly 10,000 records versus one over; accumulated extraction budget
with repeated long reference destinations; nesting at/above 64; HTML token count
at/above 200,000; and the shared 1 MiB input/options boundary. Avoid silently
accepting a partial result at any limit. Positive and invalid catalogue expectations
passed the final integrated core run.


## Recorded results and remaining scope

The [validation receipt](utilities-markup-validation.json) preserves earlier
failures and separates the following results:

- **190 unit and 11 integration tests passed** in the final locked, offline core
  run, including all 40 positive goldens and nine rejection cases.
- Both exhaustive **238-tool desktop/narrow suites passed** in the initial host
  run (476 form instances). A separate markup test failed on an ambiguous
  selector. These passes preceded the final summary/font polish.
- The final focused host run passed **78 tests, zero failed, two ignored**, with
  the two exhaustive suites explicitly skipped. It is not a final 476-form rerun.
- Four GPU form cases passed; all **12 unique PNGs** were reviewed in desktop
  light and narrow dark. This covers representative anchors, not all options.
- The rebuilt Mac debug app passed **443 runtime cases across 238 tools**, using
  synthetic fixture inputs through host dispatch. Its SHA-256 is
  `2e6225c4f68918b5302a4900fec09f12d5d20618d02b3a7a9dec1add986baab8`.
  The successful build requested `-C strip=debuginfo` for the final executable
  after an earlier attempt stopped at the storage reserve. Shared dependency
  caches were retained; no substantial app-size reduction is claimed.

Two native Run clicks passed, one per tool, with inputs and options populated
through the API. Both retained desktop-light screenshots were reviewed. These
checks establish native Run reachability and one fixture result per tool; they
do not establish native field editing, clipboard, import/export, every option,
Android/Windows behavior, installer delivery or security-audit clearance. Lint
checks also passed. No DMG or accepted-tool count promotion is claimed.
