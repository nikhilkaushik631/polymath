# Text and Data: next-batch source audit

Reviewed 9 December 2026 while native acceptance of the **198-tool source** runs.
This is a read-only implementation proposal, not a new capability or validation
receipt. No dependency, registry, source or lockfile change is part of this audit.
The [inventory](../research/jellykit/catalogue.json) establishes IDs; current
shared fixture IDs establish the registered baseline. Historical inventory gaps
can be stale and must be checked against current code.

## Remaining IDs and appropriate workspaces

Ten Text IDs and four Data IDs remain outside that baseline:

| IDs | Actual remaining contract | Home |
| --- | --- | --- |
| `strip-html-tags` | Extract readable text with explicit boundaries, entity and excluded-element rules; no HTML execution. | Utilities |
| `markdown-link-extractor` | Parse inline/reference/autolinks and image destinations, retaining occurrence order and source locations. | Utilities |
| `markdown-toc` | Parse real headings, generate escaped Markdown links with a documented anchor convention and duplicate handling. | Utilities |
| `markdown-formatter` | Change layout while preserving Markdown meaning, unsupported source and intentional whitespace. | Utilities, after syntax-preserving parser support |
| `markdown-to-html`, `html-to-markdown` | Explicit conversion with supported constructs, warnings and bounded output; retain original input. | Utilities or Writer conversion workflow |
| `markdown-editor`, `markdown-preview` | Editable raw source with synchronized preview, diagnostics, source-preserving save and keyboard navigation. | Reader/Writer integration |
| `markdown-diff` | Compare two Markdown sources with line/word hunks and optional semantic display; retain both originals. | Reader or Utilities comparison UI |
| `latex-editor` | Editable source and clear compile/preview workflow; expose platform/compiler limitations. | Existing LaTeX workspace |
| `json-viewer`, `json-studio` | Interactive tree/selection first; studio additionally coordinates editing, validation, queries and conversions. | Reader/Utilities integration |
| `csv-chart`, `csv-studio` | Table/profile workflow and chart configuration with explicit dimensions, types, missing values and export. | Sheets integration |

Reader already renders Markdown and offers source/outline controls in
[`source_view.rs`](../../src/source_view.rs). Writer has document-model
[Markdown import/export](../../../writer/crates/formats/src/markdown.rs), not a
syntax-preserving Markdown editor. Existing Utilities JSON/CSV operations supply
useful foundations; naming a formatter “Viewer” or collecting buttons into a
“Studio” does not complete these contracts.

## Parser evidence and limits

The local Cargo registry/lockfile contains no `pulldown-cmark`, `comrak`,
`html5ever`, `markup5ever`, `scraper`, `ammonia`, `lol_html` or `jsonschema` parser
package. The already checked-out shared engines provide these available options:

| Source | Useful capability | Important limitation |
| --- | --- | --- |
| [`craft-html`](../../../framework/craft-libs/crates/html/README.md), [lexer](../../../framework/craft-libs/crates/html/src/lex.rs) | Borrowed text/tag tokens, raw-text handling, configurable excluded elements, HTML entity decoding | Tolerant tokenizer, not an HTML5 tree builder/validator/sanitizer. Unterminated markup consumes the remainder. Default limits keep only 64 attributes and 64-byte tag names. Named entities cover HTML4 plus additions, not the complete HTML5 table. |
| [`craft-markdown`](../../../framework/craft-libs/crates/markdown/README.md), [blocks](../../../framework/craft-libs/crates/markdown/src/blocks.rs), [inlines](../../../framework/craft-libs/crates/markdown/src/inlines.rs) | CommonMark subset, tables/strikethrough, ATX/setext headings, code, lists, links and references | Returns a document flow, not lossless syntax/events. External image destinations become alt text; reference definitions and link titles/source spans are not retained. Nesting is limited to 32. Quote conversion overwrites paragraph heading kinds. |
| [`craft-flow`](../../../framework/craft-libs/crates/flow/src/types.rs) | Shared headings, runs, links and import-drop reports | Links above 8 KiB are dropped; table limits can omit cells. Import warnings must be reset/captured on the worker and turned into explicit errors or visible loss reports, never ignored. |
| [`craft-html::doc`](../../../framework/craft-libs/crates/html/src/doc/import.rs), [export](../../../framework/craft-libs/crates/html/src/doc/export.rs) | Existing HTML/document-model conversion; exporter checks link targets | Word-processing HTML/CSS subset. Image handling, MathML, embedded data and conversion losses require their own bounds. This is not arbitrary HTML source formatting. |
| [`local-tools/data.rs`](../../crates/local-tools/src/data.rs) | Strict JSON duplicate/reserved-key rejection, exact numbers, bounded JSONPath/CSV processing | Current internal parser needs an intentional shared API for a tree viewer. Do not switch to bare `serde_json::Value` parsing and reintroduce duplicate-key or reserved-number-property data loss. |

These are local source/API observations, not a claim that a cached third-party
release is currently maintained or free of advisories. **Cached-only is not a
requirement.** A small, maintained standards parser is preferable to rebuilding
CommonMark or HTML semantics merely to avoid adding a dependency. Evaluate its
current version, advisories, license, supported dialect, resource bounds and
Android/build footprint before selection. No package is fetched in this audit.

Reuse the shared project parsers when their existing semantics meet the chosen
contract. Extend them only when the change is narrow and demonstrably easier to
maintain than a suitable standards parser. Missing source events, HTML5 tree
construction or CommonMark fidelity should trigger parser selection, not an
assumption that the bespoke parser must be expanded. Regex is not a parser
fallback.

## Recommended bounded next batch

### 1. Strip HTML Tags — token-based text extraction

Select a tokenizer/tree parser that meets the extraction contract. `craft-html`
without document/image features is a bounded subset candidate; prefer a small
maintained HTML standards parser if complete entity/recovery/nesting semantics
would otherwise require rebuilding them. Inputs are UTF-8 HTML fragments;
return `.txt`. Options:

- Layout: **Readable breaks** (default) or **Preserve text spacing**.
- References: **Decode supported references** (default) or **Keep references**.
- Image alternatives: **Include alt text** or **Omit**, default Omit.

Readable breaks emit one newline at block boundaries and `<br>`, with table-cell
separators; preserve `<pre>`/raw-text whitespace. Skip comments and script/style
contents. Handle nested excluded containers with an explicit bounded stack;
`Options::drop` alone is not a nested-template tree implementation. State how
malformed markup is recovered and unknown named entities are retained. This
extracts source text, not browser-visible/CSS/accessibility text, and is not an
HTML sanitizer. Export text only; never render its result as trusted HTML.

Positive fixture: `<p>Hello <b>world</b>&amp; all</p><script>bad()</script><p>Next<br>line</p>`
→ `Hello world& all\nNext\nline` under Readable breaks. Test quoted `>` in
attributes, literal `2 < 3`, mixed case, raw textarea text, nested templates,
comments, Unicode and supported/unknown entities. **Gate:** expose limit/truncation
signals or reject affected inputs instead of silently losing text/alt attributes.

### 2–3. Markdown Link Extractor and TOC — standards parser with source events

Prefer a small maintained CommonMark parser exposing bounded source events for
these tools; review current versions, advisories and licenses before adding it.
A narrow extension to the existing parser is an alternative only if it meets the
same fidelity and maintenance criteria. Events need byte ranges, heading
level/text, link occurrence boundaries, raw/resolved destinations, image versus
link kind and reference resolution. Traversing `Fmt.link` alone cannot distinguish one formatted link
from adjacent links to the same destination, and loses image destinations.
Traversing flow headings alone misses headings in block quotes.

For **Link Extractor**, return JSON occurrences in source order, with raw source
range, destination, display text, kind and optional title. Options: include images
(default Yes), retain duplicates (default Yes). Reference definitions resolve
uses but are not themselves link occurrences. Code spans/fences must not produce
links. Preserve relative URLs, fragments and even unsafe schemes as inert text;
never fetch/open them. Report unresolved references and unsupported constructs.
Fixture: `[A](x) [B][r] ![C](img.png)\n\n[r]: /docs` produces three occurrences
with destinations `x`, `/docs`, `img.png`, including the image kind.

For **TOC**, options are minimum/maximum heading level (1–6), ordered/unordered
list, and **Polymath anchors** versus **No links**. Define anchors exactly: Unicode
lowercase, retain alphanumeric characters and existing hyphens, whitespace runs
to hyphens, drop other characters, fallback `section`; assign collision-free
numeric suffixes in document order. Escape labels for Markdown and percent-encode
fragment bytes where needed. Do not promise GitHub compatibility without matching
its actual algorithm/tests. HTML conversion/preview must use the same generated
IDs for clickable TOCs. Fixture `# Intro\n## Setup\n## Setup` produces `intro`,
`setup`, `setup-1`; test pre-existing `Setup-1` collisions, code, setext headings,
formatted labels, quotes/lists and Unicode. **Gate:** preserve heading events
before rich-document normalization; reject depth/budget overrun rather than omit
headings.

### 4. JSON Viewer — interactive integration, not another text formatter

Reuse the strict JSON parser and existing input/import/session protection. Keep
original numeric lexemes and key order available for display; object traversal
may use a parsed index while retaining original source spans. Provide collapsible
objects/arrays, type/value labels, breadcrumb/JSON Pointer path, keyboard expansion,
search, and Copy value/Copy path. Copying a value must serialize its exact content,
not rounded display text. Start with a 20,000-node/64-depth tree and virtualize
visible rows; refuse excessive trees before building UI entities. Import never
modifies a source file. Fixture `{"id":9007199254740993,"a":[true,null]}` must show
an exact integer and copy `/a/1` → `null`. Test duplicate/escaped/reserved keys,
large flat arrays, long strings, keyboard focus and narrow-screen scrolling.

This fourth tool needs UI acceptance and an entry point in Reader/Utilities;
core parser tests alone cannot mark `json-viewer` complete. Leave `json-studio`
separate until editing/query/transform operations share a source-preserving workflow.

## Formatting, validation, schemas and conversion are different work

- **Formatting:** Markdown `import → export` normalizes delimiters, drops comments,
  image URLs or unsupported constructs, and can alter hard breaks. It is a
  conversion, not a source-preserving formatter. Require source spans/concrete
  syntax and parse-equivalence tests before shipping `markdown-formatter`.
  HTML formatting/minification likewise needs HTML parsing rules, raw-text and
  whitespace handling; the XML formatter must not be reused for HTML tag soup.
- **Validation:** Markdown is permissive text; call unsupported-feature checks
  diagnostics, not a universal “valid Markdown” result. HTML tokenization does
  not establish HTML conformance. JSON syntax validity does not establish schema
  conformance or application correctness.
- **Schema work:** Existing JSON Schema generation infers examples; it does not
  validate a schema or prove required/optional fields. No general JSON Schema
  validator is cached. A future validator must name its draft/vocabulary, reject
  unsupported keywords, bound recursion/evaluation, and disable remote `$ref`
  retrieval unless separately designed and authorized.
- **Conversion:** `markdown-to-html`/`html-to-markdown` should offer declared subsets
  and explicit loss reports. Keep raw HTML inert by default, escape text/attributes,
  and allow only deliberate link schemes in generated interactive HTML. No script,
  event-handler, CSS URL, remote image or `file:` access. Do not silently fetch
  images through a document importer callback. Rich-document round-tripping is
  useful only when those fidelity limits are shown and tested.
- **YAML/SQL adjacency:** The earlier [structured-data audit](structured-data-next-batch.md)
  still applies: YAML tags/aliases/numbers/comments and SQL dialect tokens require
  dedicated contracts. Neither should be implemented by text replacement.

## Bounds and acceptance gates

Retain 1 MiB combined input/options, 4 MiB output and UI field limits. Add 20,000
syntax events, 10,000 extracted items, 128 HTML nesting levels and the selected Markdown
parser's tested depth ceiling. Reject oversize URLs/attributes before expansion.
Bound decoded references, indentation, generated anchors, tables and escaped HTML
while writing; a post-allocation length check is insufficient. Disable image
creation/decoding for metadata-only Markdown operations, including `data:` images.
Reset thread-local import reports per operation and surface every dropped item.

Each proposed ID needs shared public-API fixtures, malformed-input/limit tests,
parser fidelity examples and independent expected values. After core validation,
exercise 320×640 and 412×850 layouts, keyboard operation, selection, Copy/Save,
unsaved-work guards and import cancellation. Native and Android acceptance stays
separate from source/core progress. No counts change until an ID's distinct
workflow is implemented and its receipt recorded.
