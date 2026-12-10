# Tool form design audit

Date: 11 December 2026. Current scope: **all 236 registered Utilities IDs**, mapped below to 38 form/result families, including the four integrated everyday helpers. The shared form redesign is implemented; family-specific recommendations below are not all custom renderers or native/release acceptance. The original 232-tool findings are retained as historical evidence.

## Evidence and design direction

The original audit reviewed `src/utilities.rs` (`Session::changed`, `tool_ui`, `design_result_ui`), shared `src/ui_kit.rs`, the registry and its then-18 modules, and 17 catalogue ID sets: **364 fixtures and 232 IDs**, with no mapping omissions or duplicates. The current map adds the integrated everyday helpers and matches **18 catalogues, 403 fixtures and 236 unique IDs**. Coverage checks read files only; they do not execute tools.

The existing [232-tool UI receipt](utilities-232-ui-receipt.json) records 45 passing tests and 464 form cases (desktop light/narrow dark). Those tests establish reachability for one positive fixture per tool/layout, not the visual quality of every mode or native acceptance. They predate this requested redesign. The completed inventory baseline remains 202/548; this audit does not promote tools.

### Completed shared form work and latest evidence

All 236 source tools now use the revised shared hierarchy: bounded task-appropriate
inputs, outlined option groups, wide-only field pairs, wrapped labels, exact
selectable output and a fixed Run footer. Calculator/business summaries retain
full raw JSON below them. Everyday helpers use operation-dependent labels and
preserve hidden option values; Amount in Words emphasizes the full phrase and
provides a separate Copy words action.

The earlier [236 integration receipt](utilities-236-integration-receipt.json)
records 67 focused UI tests and eight GPU cases for the four additions. The newer
`artifacts/tool-window-verification/attempt-02/polymath-tool-window-0.log` records
**69 passing Utilities tests**, including the two Design pane regressions.
`artifacts/utilities-form-design/design-resize-final/manifest.json` adds **16 GPU
cases**: eight Design generators, desktop light/narrow dark at 125%.
The [primary visual review](design-resize-visual-review-primary.json) inspected
16 actual PNGs and the [secondary review](design-resize-visual-review-secondary.json)
28, with image hashes recorded. Empty/stale output no longer takes half the form;
real results have a resizable pane with a visible grip, retained Preview/Code and
Copy/Save, and a separate Run footer. No blocking issue was found in those
captured states; the secondary review notes a minor repeated Pattern label.

The earlier 232-tool GPU pass and four-tool delta cover the registered set across
separate source snapshots; they are not a new 472-case run on one executable or
236 human-reviewed forms. Native HTML/CSS preview rendering, actual pointer
resizing, clipboard/export dialogs and release acceptance remain unverified by
these captures. The separate PDF GPU failure in attempt-02 is outside the scoped
Utilities result. **Accepted inventory remains 202/548.**

Historical images inspected for the original audit:

- `artifacts/utilities-batch-native/run-hdcuu299/electricity-cost-calculator-light-result.png`: narrow form gives the cost as JSON, with lengthy formula/rounding text consuming the result area. The answer needs a labelled summary above details.
- `artifacts/utilities-design-native/run-5m1e7ao7/contrast-follow-up-preserves-draft.png`: historical 212-tool UI has a seven-character color in a large multiline editor, then contrast results as prose with no color sample. Useful evidence for this form, not the current library layout.
- `artifacts/utilities-dashboard-native/run-d26o4cnj/narrow-request-light.png`: despite its filename, this shows the historical **219-tool overview**, not a request form. Do not use it as request-form or 232-tool acceptance.

`PRODUCT.md` and `DESIGN.md` govern the native product: restrained light/dark surfaces, 125% interface scale, 212-point desktop rail, shared controls, predictable in-place work. Apply the six requested skills as follows:

| Skill | Applicable decision |
| --- | --- |
| frontend-design | Give each task a clear input → action → useful result hierarchy; avoid decorative dashboard cards inside forms. |
| ui-ux-pro-max | Visible labels/units, keyboard focus, reachable actions, inline errors, readable contrast and narrow-window layouts. |
| taste-design | Consistent typography and spacing from the existing native design system; meaningful selected/busy states. |
| design-taste-frontend | Purposeful density and accurate previews; remove empty editor acreage and redundant controls. |
| impeccable, product reference | Familiar, consistent product controls; preserve drafts and explain results without visual noise. |
| shadcn, forms reference | Adapt labelled field groups, descriptions, errors and input addons to `ui_kit`/egui-shadcn. No React, new framework or web-font installation. |

## Original shared corrections and remaining recommendations

1. **Match the control to the input.** The original generic branch gave almost every primary input a 5–7-row monospace editor; the shared compact-input change is now implemented. Use compact single-line controls for scalar amounts, dates, versions, addresses and URLs. Keep bounded multiline editors for prose, code, lists and schemas. Place units beside their values; leave exact decimal entry as text so precision and pasted values are preserved. Keep manual entry when adding convenience controls.
2. **Make the first result understandable.** The original non-design branch used only a 160–340-point text area; calculator/business summaries are now implemented above exact output. For known numeric/structured contracts, show a primary answer plus labelled component rows. Keep an explicit **Source** view and exact full Copy/Save. Never infer a result schema from “looks like JSON,” recompute the calculation, round a second time, or execute output. A missing/unsupported presentation schema falls back to exact text.
3. **Group options by task.** Pair related amount/rate, start/end and numerator/denominator fields on wide windows; stack without reordering on narrow windows. Use two/three-option selection controls only where labels fit; keep longer choices in a bounded searchable menu. Long labels wrap above their input, never beside a squeezed editor. Group optional settings separately while retaining their values.
4. **Keep one primary action reachable.** Place the Run tool row after the compact input group and keep it visible for long forms. Reserve a clear result region; do not duplicate Run at both ends. Design already pins Run and has a fixed preview stage: preserve this, including native-child clipping boundaries and internal preview scrolling.
5. **Reduce secondary-action noise.** Put Back, tool title and Favorite on one wrapping header. Put Reset with secondary actions, preserving inline discard confirmation. Offer Import text file for actual text/list/code inputs; a scalar form does not need it beside every number. Preserve supported large imports in a secondary action when changing an existing tool's surface.
6. **Explain errors where correction happens.** Associate validation errors with known fields and show one concise summary for cross-field errors. Do not parse arbitrary error strings into field mappings. Preserve the current atomic rejection and unsaved-work guards. `Session::changed` already clears output; show “Run tool to update the result” after edits instead of a stale answer or unexplained empty region.
7. **Preserve access and privacy.** Every input, choice and result retains a distinct accessible label and focus indication. Read-only result text should not look editable if edits disappear next frame. Keyboard selection/copy, Copy result and individual-value copy must all retain the sensitive clipboard route. No inputs, outputs or secrets in preference files or screenshots; use synthetic examples only.

No full-width form needs an empty giant editor. No small amount result needs a dashboard of decorative cards. Use the existing type scale, one restrained result emphasis, and compact rows with adequate spacing.

## Complete family mapping

Every ID appears exactly once in this table. “Preview” means a proposed presentation of already computed output unless noted as existing; it does not imply an implemented custom renderer. Families can cross registry categories.

| Form/result family | Intended form and result | Exact registered IDs |
| --- | --- | --- |
| Text transformation (24) | Bounded prose editor → selectable proportional text; exact source available | `lowercase`, `uppercase`, `title-case`, `sentence-case`, `camel-case`, `pascal-case`, `snake-case`, `kebab-case`, `constant-case`, `dot-case`, `path-case`, `slug-generator`, `case-converter`, `remove-duplicate-lines`, `remove-empty-lines`, `remove-extra-spaces`, `reverse-lines`, `sort-lines`, `trim-whitespace`, `line-numbers`, `smart-quotes`, `text-cleaner`, `find-replace`, `shuffle-lines` |
| Text measurement (7) | Prose editor → labelled counts/duration rows, definitions below | `word-counter`, `character-counter`, `line-counter`, `paragraph-counter`, `sentence-counter`, `reading-time`, `text-analyzer` |
| Text matches (11) | Source plus pattern/options → count and bounded match list with locations when returned | `duplicate-word-finder`, `repeated-phrase-finder`, `extract-emails`, `extract-urls`, `extract-phone-numbers`, `extract-numbers`, `extract-mentions`, `extract-hashtags`, `regex-tester`, `regex-match-extractor`, `regex-splitter` |
| Text/code comparison (2) | Two equally sized labelled sources → readable differences plus exact generated output | `text-diff`, `json-diff` |
| Unicode display (10) | Prose editor → actual glyph sample, selectable source and scalar-inspector follow-up | `bold-text-generator`, `italic-text-generator`, `bubble-text`, `strikethrough-text`, `cursive-text-generator`, `fancy-text-generator`, `fancy-to-plain-text`, `small-caps-text`, `upside-down-text`, `whitespace-visualizer` |
| Text codecs (18) | Source plus explicit encode/decode options → bounded monospace output | `regex-escape`, `base64`, `base64-decode`, `hex-encoder`, `hex-decoder`, `url-encoder`, `url-decoder`, `html-entities`, `html-decode`, `base32-encoder`, `json-escape`, `json-unescape`, `ascii-converter`, `binary-converter`, `octal-converter`, `unicode-converter`, `morse-code`, `rot13` |
| Text generators (2) | Small options or one-per-line source → generated prose/list with count | `lorem-ipsum`, `random-picker` |
| Structured transforms (13) | Code editor plus compact options → code, preserving whitespace and exact export | `json-formatter`, `json-minifier`, `json-sort-keys`, `json-flatten`, `json-unflatten`, `json-path`, `json-schema`, `json-to-typescript`, `json-to-sql`, `csv-to-sql`, `sql-insert-generator`, `sql-in-clause`, `xml-formatter` |
| Structured validation (3) | Code/table source → explicit valid/invalid status and available diagnostics | `json-validator`, `csv-validator`, `xml-validator` |
| Table processing (11) | Delimited/JSON editor and column options → bounded table preview plus exact source | `json-to-csv`, `csv-formatter`, `csv-cleaner`, `csv-delimiter-converter`, `csv-to-json`, `csv-to-tsv`, `tsv-to-csv`, `csv-duplicates`, `csv-sort-filter`, `csv-split-column`, `csv-merge-columns` |
| Table analysis (2) | Delimited source → row/column summary and bounded per-column statistics | `csv-analyzer`, `csv-missing` |
| Mock data (2) | Schema editor and generation settings → bounded records/table; exact JSON/CSV | `mock-json`, `mock-csv` |
| URL/query helpers (7) | Compact URL/query or pair editor → normalized link/components with duplicates retained | `query-string-parser`, `query-string-builder`, `url-parser`, `utm-builder`, `utm-cleaner`, `github-url-parser`, `url-cleaner` |
| Request generation (4) | URL/method row, labelled headers/body editors → code only; never execute preview | `curl-generator`, `fetch-generator`, `axios-generator`, `httpie-generator` |
| Version/name helpers (4) | Compact version/name fields → normalized value or labelled version parts | `semver-parser`, `semver-calculator`, `conventional-commit`, `git-branch-name` |
| Permission inspection (1) | Compact octal/symbolic input → owner/group/other permissions and exact result | `chmod-calculator` |
| Unicode inspection (2) | Source/code-point editor → bounded scalar table; keep UTF-8 bytes/scalars distinct | `code-point-converter`, `unicode-inspector` |
| IP/network arithmetic (5) | Compact addresses/prefix and options → network summary plus bounded subnet list | `ip-converter`, `subnet-calculator`, `ip-range-to-cidr`, `cidr-splitter`, `ipv6-calculator` |
| Unit conversion (8) | Value with From/To units → large value/unit, original amount and precision | `length-converter`, `weight-converter`, `area-converter`, `volume-converter`, `speed-converter`, `bytes-converter`, `temperature-converter`, `unit-converter` |
| Scalar and paired arithmetic (18) | Labelled scalar/pair fields → answer with units, exact expression/details | `number-base-converter`, `percentage-calculator`, `percentage-change`, `ratio-calculator`, `aspect-ratio`, `resolution-calculator`, `dpi-calculator`, `gcd-lcm`, `fraction-calculator`, `modulo-calculator`, `factorial-calculator`, `prime-checker`, `exponent-calculator`, `logarithm-calculator`, `quadratic-solver`, `proportion-calculator`, `roman-numerals`, `number-to-words` |
| Statistics (5) | Number series/weighted pairs → named metrics and supplied sample/population mode | `average-calculator`, `weighted-average`, `percentile-calculator`, `standard-deviation`, `statistics-calculator` |
| Date/time arithmetic (7) | Compact explicit dates/times plus options → dated result and interval conventions | `date-difference`, `add-days`, `working-days`, `week-number`, `unix-timestamp`, `iso-8601-formatter`, `duration-calculator` |
| Everyday supplied-input helpers (4) | Explicit dates, amounts, durations and supplied tax rates → age, full words, interval or tax breakdown | `age-calculator`, `amount-in-words`, `time-calculator`, `vat-calculator` |
| Everyday estimates (3) | Grouped quantity/rate inputs → cost, consumption or pace breakdown | `electricity-cost-calculator`, `fuel-cost-calculator`, `pace-calculator` |
| Financial scenarios (7) | Amount/rate/term groups → final value and component rows with assumptions | `simple-interest`, `compound-interest`, `cagr-calculator`, `inflation-calculator`, `rule-of-72`, `savings-goal`, `sip-calculator` |
| Random arithmetic (2) | Bounds/count settings → generated numbers/dice and totals; no fake entropy claims | `random-number`, `dice-roller` |
| Business purchase/pricing (8) | Amount and percentage/quantity groups → amount breakdown or exact allocation | `discount-calculator`, `tip-calculator`, `split-bill`, `unit-price`, `commission-calculator`, `markup-calculator`, `profit-margin`, `break-even-calculator` |
| Business advertising/returns (6) | Clearly labelled numerator/denominator → percentage, ratio or cost plus context | `cpc-calculator`, `cpm-calculator`, `conversion-rate`, `ctr-calculator`, `roas-calculator`, `roi-calculator` |
| Business income (3) | Income/expenses and schedule groups → labelled period totals, formula/details | `freelance-rate-calculator`, `salary-calculator`, `revenue-calculator` |
| Design measurement (8) | Compact dimension/scale inputs → measurements and honest bounded visual samples | `px-to-rem`, `viewport-calculator`, `grid-calculator`, `spacing-calculator`, `type-scale`, `golden-ratio`, `clamp-generator`, `responsive-font-calculator` |
| Design color/contrast (3) | HEX fields with swatches → color formats or text sample plus labelled pass/fail rows | `color-tools`, `contrast-checker`, `palette-generator` |
| CSS appearance (11) | Grouped dimensions/colors/effects → actual generated CSS preview and exact Code view | `border-radius`, `css-shadow`, `text-shadow-generator`, `gradient-generator`, `css-blob-generator`, `css-pattern-generator`, `mesh-gradient-generator`, `css-button-generator`, `glassmorphism-generator`, `neumorphism-generator`, `neo-brutalism-generator` |
| Security hash (1) | Text and algorithm → labelled digest, character count and exact selectable value | `hash-generator` |
| Security JWT (3) | Token/claims plus explicit verification/signing fields → sections with truthful trust status | `jwt-decoder`, `jwt-generator`, `jwt-inspect` |
| Security TOTP (1) | Secret/time/digits/period controls → code with supplied timestamp and validity context | `totp-generator` |
| Security generators (7) | Count/length/encoding options → bounded selectable result list | `uuid-generator`, `password-generator`, `pin-generator`, `random-base64`, `random-hex`, `random-string`, `secret-generator` |
| Security redaction (1) | Source/pattern/replacement → redacted preview and exact output; source stays private | `text-redactor` |
| Security encryption (2) | Payload/envelope and masked key group → selectable envelope/plaintext with explicit copy | `encrypt-text`, `decrypt-text` |

## Calculator exceptions: 54 tools

The conversion, arithmetic, statistics, date/time, everyday, financial and random families above cover all 54 calculator tools. Use the following exceptions to prevent a visually polished but misleading result:

| Tools | Required treatment |
| --- | --- |
| Unit converters | Show source/destination units; bytes distinguish decimal/binary and bits/bytes; volume distinguishes US/imperial. Generic unit-converter groups compatible dimensions before choosing a unit. Do not silently coerce mismatched dimensions. |
| number-base-converter, roman-numerals, number-to-words | Compact source with visible base/direction/convention. Result uses exact integer/text; no floating-point formatting or currency symbol. |
| percentage-calculator, percentage-change, proportion-calculator | Label each operand's role. A change from zero needs the engine error/undefined semantics, not a misleading 0% badge. |
| ratio-calculator, aspect-ratio, resolution-calculator, dpi-calculator | Pair width/height or ratio operands. A small proportional rectangle is useful only when derived from valid returned dimensions; preserve values/units beside it. DPI must distinguish physical dimensions from pixels. |
| gcd-lcm, fraction-calculator, modulo-calculator, factorial-calculator, prime-checker, exponent-calculator, logarithm-calculator, quadratic-solver | Label operations explicitly. Keep huge integers selectable without scientific-notation conversion; show each root and degeneracy status separately when returned. Prime/composite is text plus status, not color alone. |
| average-calculator, weighted-average, percentile-calculator, standard-deviation, statistics-calculator | Bounded number-series input; weighted values get aligned value/weight rows or clearly documented pair syntax. Show sample size and selected population/sample/percentile convention. Do not invent a histogram from summary-only output. |
| date-difference, add-days, working-days, week-number | Explicit YYYY-MM-DD input; show end inclusion, weekday/holiday policy and ISO week-year as appropriate. Date controls supplement manual keyboard entry. No implicit “today” that changes deterministic examples. |
| unix-timestamp, iso-8601-formatter, duration-calculator | Explicit units/timezone policy and direction. Negative epochs remain visible; durations must not be formatted as clock-of-day values. |
| age-calculator, amount-in-words, time-calculator, vat-calculator | Use explicit supplied dates/rates and operation-dependent time labels; retain hidden values. Emphasize Years, the complete Words phrase, Duration or Tax as appropriate. Copy words leaves full JSON unchanged; tax is a supplied-rate calculation, not jurisdiction advice. |
| electricity-cost-calculator | Lead with total cost; follow with energy kWh and supplied tariff. Show formula/rounding in Details. No assumed currency. |
| fuel-cost-calculator | Lead with total cost and fuel quantity; keep distance/efficiency units next to inputs, including the selected consumption convention. |
| pace-calculator | Name pace unit and elapsed-time format; duration entry must remain keyboard accessible. No implied speed/pace interchange. |
| simple-interest, compound-interest | Lead with final balance; principal and interest below. Annual rate, term and compounding frequency stay visible. |
| cagr-calculator, inflation-calculator, rule-of-72 | Show the supplied period and mathematical scenario assumptions. Approximate doubling time must be labelled approximate; zero/negative rate behavior follows the core. |
| savings-goal | Lead with required periodic contribution; separately show target and reached-without-contributions status. Never derive that status from a displayed amount rounded to cents. |
| sip-calculator | Group monthly contribution, rate, months and beginning/end timing. Separate contributed capital and interest; expose timing and rounding assumptions. |
| random-number, dice-roller | Preserve count/range semantics and individual outcomes; sum is secondary. No replay seed or distribution/cryptographic guarantee unless the engine supplies it. |

## Business exceptions: all 17 tools

Use currency-neutral decimal entry, readable amount/percentage/ratio suffixes and explicit period labels. Keep rounding/formula assumptions available under Details; exact source remains exportable. Two-column forms collapse to one column without changing tab order.

| ID | Primary result and necessary secondary context |
| --- | --- |
| discount-calculator | Final price; original price, savings and discount percent. |
| tip-calculator | Total; bill, tip amount and rate. |
| split-bill | Exact share allocation table, including counts paying lower/higher shares. Never show a single rounded per-person amount that loses the remainder. |
| unit-price | Unit price with quantity unit/convention; total and supplied quantity. |
| commission-calculator | Commission amount with base and rate. |
| markup-calculator | Selling price; cost, markup and profit. Keep markup distinct from margin. |
| profit-margin | Profit and margin; revenue/cost. Undefined margin must remain explicit. |
| break-even-calculator | Whole units required and contribution per unit; fixed cost and unit inputs. Preserve the engine's ceiling policy. |
| cpc-calculator | Cost per click; spend and clicks, with zero denominator shown at the relevant field. |
| cpm-calculator | Cost per 1,000 impressions; spend and total impressions. |
| conversion-rate | Conversion percent; unique converted visitors / total unique visitors. Keep converted ≤ total validation. |
| ctr-calculator | CTR percent; clicks / impressions. Do not impose uniqueness semantics from conversion-rate on this tool. |
| freelance-rate-calculator | Required hourly rate; income/expenses and billable hours/weeks grouped separately. Show supplied schedule; no tax assumption. |
| salary-calculator | Clearly labelled hourly/weekly/monthly/annual equivalent rows, with input period and hours/weeks visible. No invented take-home figure. |
| revenue-calculator | Gross revenue; whole units sold and unit price grouped together. No net revenue, discounts, returns or profit are supplied by this contract. |
| roas-calculator | Revenue-to-ad-spend ratio with an explicit “×” label; percent only if returned and separately labelled. |
| roi-calculator | Net return and ROI percent; retain negative results and zero-cost errors. Do not style a negative result as a validation failure. |

## Security exceptions: all 15 tools

Use compact labelled controls, with algorithm/encoding separate from payload. Actual secrets remain masked where supported; any new reveal control must be explicit and never persist its state. Results remain selectable; badges must say what was checked.

| ID | Form/result exception |
| --- | --- |
| hash-generator | Algorithm beside input; digest with algorithm and exact length. Hashing is not encryption. |
| jwt-decoder | Token input and decoded header/claims sections. Clearly “Decoded; signature not verified,” never a green trusted badge. |
| jwt-generator | Claims editor plus signing algorithm, key encoding and masked key group. Output token selectable; no automatic URL opening. |
| jwt-inspect | Verification key/algorithm plus optional time/issuer/audience group. Separate signature, time and claim-check results; unchecked claims are not passed claims. |
| uuid-generator | Version/type and count explicit; bounded one-value-per-row results. No unnecessary masked input when there is no secret. |
| totp-generator | Secret, digits, algorithm, period and supplied time visible as separate controls. Show code and time context from output; no invented live countdown or background regeneration. |
| password-generator | Length/count and allowed character groups; generated value(s) with explicit sensitive copy. Do not claim password strength from length alone. |
| pin-generator | Digits/count; preserve leading zeros and textual selection. Never convert results to numbers. |
| random-base64 | Random-byte count distinguished from encoded-character length; exact encoded output. |
| random-hex | Byte count distinguished from hex digits; exact output. |
| random-string | Alphabet and character count explicit; no hidden trimming or deduplication changes to the core contract. |
| secret-generator | Declared generation/encoding controls only; exact secret output and sensitive-copy route. |
| text-redactor | Source and rule/replacement groups; show processed text without displaying unredacted matches in extra cards. |
| encrypt-text | Plaintext plus masked key and any declared options; output envelope stays code/text. No fabricated “secure” certification. |
| decrypt-text | Envelope plus masked key; selectable plaintext. Invalid authentication gets a clear error without partial plaintext output. |

Request generators also carry credentials in headers/body. Their result Source view and every new copy affordance must retain the existing sensitive-copy handling even though their registry category is Developer.

## Custom previews and exact output

Prioritize **native labelled result rows** for arithmetic/business/statistics; status plus diagnostics for validators; bounded tables for returned records/components. Avoid adding a webview for these. Color/contrast need actual swatches and sampled foreground/background; Unicode effects need real glyph rendering and the existing font-fallback checks. Text/JSON differences benefit from a bounded comparison view with exact patch/source still accessible.

Eight Design generators already have specialized presentation plumbing. Preserve Preview/Code switching, input-revision invalidation, exact exported CSS, palette-to-contrast draft preservation and fixed native bounds. Extend the older CSS/color tools deliberately; a lookalike egui approximation must not be called an exact browser preview. Static trusted generated markup only, no remote assets or user script execution. Request snippets, SQL and generated HTML/code remain inert text.

For long JSON/CSV/IP/match results, render only bounded rows with a visible count/truncation statement; Copy/Save always uses full output. Keep keyboard-selectable exact text as a fallback. Per-cell copy is optional, never a substitute for complete export.

## Acceptance gates for the redesign

1. **Mapping:** production registry and all 18 catalogue ID sets must continue to equal the 236-ID map above; no tool or mode disappears when a family gains a renderer. Do not count aliases or unregistered modules.
2. **Data integrity:** rerun the 403 shared positive cases unchanged; add focused presentation assertions against exact returned fields, not duplicate calculator implementations. Copy/Save bytes and output extensions must remain unchanged. Unknown output shapes fall back safely.
3. **Form behavior:** rerun all-tool desktop-light/narrow-dark reachability tests. Exercise every declared choice, required/optional fields, invalid/zero/boundary values, long labels, negative values, keyboard traversal and selected-result copy. Test stale state, busy state, failed run, reset/import confirmation and preservation of eight in-memory sessions.
4. **Focused exceptions:** add checks for split-bill remainder allocation, ROI negative/undefined cases, savings reached status below display precision, PIN zeros, JWT decoded versus verified state, request body limits/method behavior, large integer output, color contrast statuses and Unicode font fallbacks.
5. **Native visual acceptance:** inspect each distinct family and every custom-result exception at 125%, light/dark and narrow/wide windows. Test scrolling with mouse/trackpad/keyboard, menu clipping, accessible labels, visible focus, native Design preview bounds and bottom-state reachability. Reuse bounded synthetic fixtures and existing owned candidate harnesses; no giant screenshot run or private data.
6. **Release:** record source/candidate hashes and which cases/screenshots were reviewed. A 472-case form coverage union across snapshots is not 236 manual visual passes or a single-candidate acceptance run. No new DMG/APK or completed-count claim until its separate build, native acceptance and release/audit gates finish. Root runs builds serially; this audit created no build artifacts.

## Coverage verification

The original registry extraction covered 232 declarations. After adding the four registered everyday helpers, the family table was rechecked against `cases[*].id` from all catalogues listed in `tests/utilities_catalogue_smoke.py`: **236 unique mapped IDs = 236 fixture IDs; 403 cases across 18 catalogues**, with each ID appearing once in the family table. This is a file-level mapping check, not execution of tools; current registration/dispatch evidence is recorded separately in the [236 integration receipt](utilities-236-integration-receipt.json).
