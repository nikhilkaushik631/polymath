# Local HTML and CSS formatting contract

**Independent behavior contract, 12 December 2026.** The four routes are now an
implementation batch. Registration, component tests, native interaction, packaged
runtime and installer acceptance are separate gates. The accepted baseline remains
202/548; this document does not promote any tool to acceptance. Initial research
and uncompiled prototype artifacts remain historical evidence, not output oracles.

## Scope and routes

| ID | Initial language | Initial operation |
|---|---|---|
| css-formatter | CSS | Beautify |
| css-minifier | CSS | Minify |
| html-formatter | HTML | Beautify |
| html-minifier | HTML | Minify |

All four routes expose both **HTML/CSS** and **Beautify/Minify**, preserving the
hydrated reference's complete shared modes. Beautify offers **2 spaces / 4 spaces /
Tab**, default 2. Minify hides indentation but retains the draft preference.
Original Polymath controls should show source, readonly result, exact UTF-8 byte
counts and minification savings, syntax diagnostics, Open, Clear, explicit
Format/Minify, Copy and native Save. Source is never rendered or executed.

Language switches retain independent drafts; operation switches retain source.
Changing input/options invalidates the result and disables Copy/Save until a
successful explicit run. A prior result may remain internally but must not be
presented as current after edits or errors. File replacement/reset requires the existing draft
confirmation. Cancelling Open/Save preserves source, options and result. These
are intentional improvements over live recomputation and reference language
switches that silently replace the user's input with an example.

## Pure engine interface

Input: UTF-8 string; parameters `language=HTML|CSS`, `mode=Beautify|Minify`,
`indent=2|4|Tab`, `comments=Preserve|Remove ordinary`. Defaults follow route,
with **Preserve** comments. Return exact transformed text plus extension `html`
or `css`; derive byte metrics from actual UTF-8 source/result, never string
character counts. Metadata can be separate from exported text. Unknown options
fail explicitly. No property optimization, browser targeting, prefix insertion,
HTML attribute renaming/reordering or JavaScript minification is promised.

Empty input returns an empty file in every mode. CSS Beautify appends LF after
nonempty formatted CSS. HTML preserves all original trailing text bytes and only
adds LF when its final item is structural markup, with no original trailing text.
Never globally trim HTML. Preserve a leading BOM and original CR/CRLF bytes in
protected strings, custom values and HTML text/raw islands; newly inserted layout
uses LF. Minify adds no final LF. Copy and Save bytes are identical;
there is no generator-style extra export newline. Native filenames should be
neutral, user-chosen and language-correct. Reference names (`formatted.css`,
`min.css`, `formatted.html`, `min.html`) are observations, not branding to adopt.

## CSS transformation policy

Use syntax-aware token/block traversal and original source spans. Preserve
numeric/escape/string spelling, declaration order, quoted URLs, selector meaning,
and custom-property raw value slices. Unknown at-rules remain wholly unchanged,
including their prelude and payload: an unknown grammar cannot safely be treated
as a declaration or rule list. This also applies to semicolon statements and
EOF-only unknown preludes; Beautify does not append LF inside an opaque prelude. Custom-property values
include their original leading/interior whitespace and comment tokens; do not
normalize them through numeric/string serializers.

Beautify normal rules into braces/newlines/selected indentation; print declarations
one per line while retaining whether the final declaration had a semicolon.
For a final custom property without a semicolon, closing-brace layout must not
insert bytes into its value: `a{--x:1px}` becomes `a {\n  --x:1px}\n`.
Preserving the value takes priority over putting that brace on its own line.
Separate sibling top-level rules with a blank line. Keep comma-separated selector
lists readable without touching comma-containing strings/functions. Preserve
parentheses and required math operator spaces; never rewrite `calc(1px + 2px)` to
`calc(1px+2px)`. Minify removable syntax whitespace and final declaration semicolons
only where token meaning remains unchanged. Preserve descendant-selector spaces.

Preserve comments by default, including licenses. The explicit Remove ordinary
policy retains `/*! ... */` and inserts/retains a minimal `/**/` separator when
removal would merge tokens. It is acceptable for custom-property comments to
remain despite removal policy: those values are protected token streams. A
stylesheet parser is not a property validator: an unknown/invalid declaration
must not be silently repaired into a newly valid one, e.g. `width:1/**/px` must
not become `width:1px`. Do not claim property-aware optimization.

## HTML transformation policy

A source-preserving tokenizer/printer must retain tag/attribute spelling,
attribute values, entity spelling, doctype public/system IDs, foreign namespaces,
optional-end-tag syntax, template contents and comments according to policy. Do
not DOM-round-trip fragments into inserted html/head/body/tbody elements.

Keep mixed-content runs together (`a <b>b</b> c`), preserve all meaningful text and
attribute whitespace, and preserve the entire content of pre/textarea/script and
other HTML raw-text/RCDATA islands. Beautify may add indentation/newlines between
structural markup boundaries but not inside protected islands or mixed text runs.
When preservation is uncertain, keep the original run compact rather than guessing.

**There is no unconditional rendering or DOM identity promise:** inserting
formatting whitespace can affect `white-space: pre`, CSS adjacency techniques or
JavaScript text-node inspection. State that limitation in help. Our browser
oracle ignores formatting-only text only under each fixture's explicitly named
parents, never globally. Minify default leaves text and attribute content intact;
this can deliberately produce little reduction for already compact HTML.

Minify HTML-namespace `<style>` contents with absent, empty or ASCII-case-insensitive
`text/css` type through the CSS Minify adapter, retaining selector/math/comment
protection. Non-CSS style blocks and foreign SVG/MathML style/CDATA remain opaque. This nested CSS feature is part of observed reference scope.
Leave `<script>` unchanged and do not evaluate it. Preserve noscript/listing
contents as opaque runs; plaintext consumes the entire remaining source, without
appending a formatting newline. Do not minify inline `style`
attributes in this batch; observed reference did not do so. Explicit Remove
ordinary removes plain HTML comments but retains conditional comments; preserve
all comments by default so framework/build annotations are not silently removed.
Removing comments is an explicit semantic tradeoff for DOM consumers.

## Malformed input and bounds

- Reject unterminated strings, comments, attributes and raw-text elements, and
  unbalanced CSS nested delimiters; report language and useful source position.
- Valid optional HTML end tags remain accepted/preserved. Ordinary HTML recovery
  cases need a documented diagnostic policy; do not call every absent closing
  tag an error, and do not invent closing tags. Unresolved cases stay explicit.
- SCSS `#{...}` and Less `@{...}` interpolation in CSS selector preludes,
  including nested selector functions, rejects as unsupported syntax. This is
  not a Sass/Less compiler. Similar text inside strings, comments, protected
  custom-property values and opaque unknown at-rules remains source content.
  This narrow guard is not a complete preprocessor-language validator.
- Bounds: 256 KiB UTF-8 input, 1 MiB output, 128 nested blocks/elements,
  200,000 tokens and 128 attributes per tag. HTML depth bounds source nesting,
  including protected islands, rather than repaired DOM ancestry; output is never
  DOM-serialized. Check byte limits before allocation
  growth. Reject atomically; no partial current output or enabled Copy/Save.
- UTF-8 decode failures, unreadable files and parser-budget failures must be
  visible; imported files cannot partially overwrite drafts. Exact BOM/newline
  preservation is covered by literal byte expectations, not DOM equivalence alone.
- These caps are native design choices, not claims about the reference's limits.
  No large-input benchmark or memory-bound acceptance has run yet.

## Independent fixtures and browser evidence

[markup-formatters-goldens.py](markup-formatters-goldens.py) creates
[utilities-markup-formatters.json](utilities-markup-formatters.json) without
production imports, calls or output. The catalogue currently has **113 positive
and 28 rejection cases**, plus four native file-action plans. Cases cover all 16
route/language/operation combinations, 2/4/Tab, nested style CSS, script escaped
and double-escaped states, raw/RCDATA/plaintext elements, optional tags,
template/foreign content, BOM/CRLF/trailing text, custom properties without a final
semicolon, and input/depth/token/attribute/output limits. Error-class labels are
conceptual fixture metadata; public engine diagnostics are human-readable strings.

[markup-formatters-browser-oracle.json](markup-formatters-browser-oracle.json)
records independent Chromium 158 checks on **112 applicable authored pairs**:
111 match directly under their specified CSSOM/DOM projection; one `@supports`
case retains different condition whitespace in CSSOM. For that case a separately
declared projection confirms equal parsed declaration, `CSS.supports` result and
exact nested rules. No expected output changed. The standalone
[oracle script](markup-formatters-browser-oracle.js) includes its synthetic inputs.
The 256 KiB boundary case is an exact byte fixture, not a browser workload.

No HTML was attached for rendering, script content executed, or CSS network fetch
initiated. Owned isolated pages 21, 22, 23 and 24 were closed; existing page 11 was preserved. This
checks authored pairs, **not Polymath output**. CSSOM can discard unsupported or
invalid syntax and normalize numbers; DOM parsing normalizes CRLF and repairs
structure. Exact token/raw-byte checks remain mandatory. No arbitrary visual
identity claim follows from these projections. Per-fixture whitespace/comment
exclusions are explicit, never global.

The [source manifest](markup-formatters-sources.json) separates hydrated reference
controls, standards sources, original native choices and browser receipts. The
[HTML parsing states](https://html.spec.whatwg.org/multipage/parsing.html#tokenization)
and [CSS serialization rules](https://www.w3.org/TR/css-syntax-3/#serialization)
explain why raw-text states and token separation need syntax-aware handling.

## Implementation work versus acceptance

Implementation and integration gates (separate from this contract):

- [x] Shared option schema and conservative protected-content policies recorded.
- [ ] CSS source-span printer and nested HTML style adapter.
- [ ] HTML source-preserving printer and isolated language drafts.
- [ ] Original native controls, imports, exact Copy/Save and visible diagnostics.
- [ ] Parser/dependency license review and packaged notices.

Acceptance not performed:

- [ ] Run exact and rejection fixtures against the implementation.
- [ ] Adversarial depth/token/attribute/output/decode tests and bounded benchmark.
- [ ] Idempotence and browser token/DOM/rendering checks on actual output.
- [ ] Additional HTML raw-text elements, CSS nesting/at-rules and templates.
- [ ] Native four-route actions, picker cancellation and byte-identical reopen.
- [ ] Keyboard/scroll, light/dark/narrow UI, signed candidate runtime and installer.

Research hydration, independent contract fixtures and the scoped browser oracle
are complete. Implementation work is underway separately. No native or packaged
acceptance follows from those research results alone.
