# Utilities

## Selected scope

The current source exposes **67 Utilities**, after removing 220 manually rejected entries
and consolidating four duplicate shortcuts from the former 291-tool registry. The [saved choices](tool-scope/user-choices.json)
contain **341 reject, 10 keep, 197 pending** across the full inventory. The web
selector hides rejects by default; rejected app tools disappear from navigation
and refuse direct selection/execution. No new pending tools are authorized.

Other scoped surfaces retain **27 Image tools, 21 Media tools, 15 PDF directory
entries (13 runnable), and one business generator**. Shared engines, generic
document operations, file-format support and existing files remain available.
The [scope guide](tool-scope/README.md) distinguishes reuse from needed gaps.

The signed 0.9.6/build74 app passed **273 runtime cases across 67 Utilities** and
**477 rejected-route checks**: 440 manual Utilities rejects, eight consolidated
shortcut attempts and 29 Image/Media rejects. Focused native UI and document checks
passed, including the final sidebar. The app and verified DMG were delivered on
14 December 2026; all 1,353 mounted files match. See the
[delivery receipt](validation/macos-0.9.6.json). Optimized-release and full
security-audit acceptance remain pending. See [validation](tool-scope/VALIDATION.md).
Earlier 291/41/36-tool receipts and the **202/548** acceptance baseline are
historical, not the active target. The catalogues and controls below preserve
implementation history; rejected entries are not current menu options.

## Consolidated duplicates

Four extra entries now use existing Utilities: Camel Case is an option in
Case Converter; CSV Formatter, CSV to TSV and TSV to CSV use CSV Delimiter
Converter. Choose the same input/output delimiter to normalize formatting, or
Comma/Tab to convert. Searching their previous names finds the existing tool;
favorites and recent entries migrate without duplicates. The original algorithms
remain available to shared engines. The [consolidation manifest](tool-scope/utility-consolidation.json)
is separate from your unchanged manual choices.

The original modules were also audited: [Files/visual tools](tool-scope/utility-duplicates-review.md)
and [Text/Data](tool-scope/utility-text-data-duplicates-review.md). Related features
with incomplete workflow coverage remain available; no further complete equivalent
was found among the retained Utilities. Original PDF Tools and Reader actions are
preserved.

## Tool workspace layout

The library starts with the five existing Utilities explicitly kept in the saved
selection, followed by real drafts and grouped tool cards. Nine registry-backed
categories, favorites, recent tools and file workspaces remain in a compact
desktop rail. Categories scroll independently while workspace links remain fixed;
a bounded menu keeps actions reachable in short windows. Each card has its own
icon, description and independent
favorite button. Wide content uses three columns, medium content two and narrow
content one; card heights follow wrapped text. Search and category filters
preserve in-progress tool drafts. Cmd/Ctrl+K focuses search.

Wide desktop forms place one title above aligned input and result panes, with
space beside the resize divider. Navigation sits before trailing favorite/reset
actions; a compact title keeps more room for the task. The Result pane remains visible before and after running a tool, with a neutral
surface and attached Copy/Save actions. Short windows keep the header scrollable.
Import, Copy, Save and reuse controls pair labels with Lucide icons; text-writing
results use a reading font, while code and structured results stay monospaced.
Calculator summaries emphasize the main value before supporting details; complete
output remains available below. Run remains in its fixed footer. Compact layouts
retain 48-point touch targets.

The historical [compact workbench verification](testing/utilities-compact-ui-validation.json)
records 513 passing runtime fixtures across all 242 tools on the final signed
development executable. The initial dashboard navigation check passed; screenshot
review caught and corrected a wrapping header action. Final native input checks
were refused when the window moved between screens. Background captures were
rejected as stale, so final dark-result visual acceptance remains pending.
The executable was recovered after the build storage guard stopped Cargo; this
is not a successful Cargo build or a new installer. The original native design
direction and six-skill application are recorded in [DESIGN.md](../DESIGN.md).

The preceding [UI polish verification](testing/utilities-ui-polish-validation.json) records
87 passing host tests (including all 242 desktop and narrow forms), 28 reviewed
GPU images, six native dashboard captures, and four native form captures across
three tools. Five native Run clicks passed in total, including the dashboard
workflow. The Mac development build passed; no new DMG or APK was delivered.

The four [Developer reference tools](DEVELOPER_REFERENCES.md) use a compact full-width
query/filter/results layout. The signed 0.9.3/build71 development candidate passed
all 553 runtime cases across 246 Utilities. Their [verification record](testing/developer-references-validation.json)
tracks core checks, first-result visibility, scoped native actions and release gates.

## Historical implementation and verification

Three [generated asset tools](GENERATED_ASSETS.md) add native CSS grain, fourteen background styles and placeholder images. The source exposes full image controls and explicit exports; pure API calls render bounded previews and supported CSS/SVG without native output actions. Their production integration and acceptance are tracked separately from the previous signed candidate.

The scoped egui source exposes **67 native Rust utilities**. The detailed
catalogue below retains the historical 198-tool baseline and 93 later candidates,
recorded before the 13 December 2026 selection. It does not describe a newly delivered installer or APK: the
[release status](../README.md) and [platform build guide](PLATFORM_BUILDS.md)
remain the authority for packaged versions and device checks. GPUI integration
is separate. All 198 operations passed 106 core unit tests and seven integration
tests, covering 223 shared positive cases. The shared UI suite passed 14 tests
at the 171-tool milestone. Representative macOS native checks, visual review,
sensitive-copy metadata and whole-host save/reopen checks also passed. Native Utilities import/cancel/export/reopen also passed on the 188-tool candidate.
The ten newest forms also passed [198-tool native checks](testing/utilities-198-native-receipt.json).
Remaining forms, Android/Windows interaction and new packages remain pending; see the [validation receipt](testing/utilities-validation.md).

Before selection, all 291 source tool IDs matched the 548-item reference inventory:
**257 IDs were outside that registry**, with no extra or mismatched IDs. This is not a claim of feature
parity. Existing Reader, PDF Tools, Images, Video and other workspaces can already
cover some of those tasks; a kept task needs verified workflow parity before it counts as accepted.

The following tables describe the **198-tool baseline**, before the 93 source candidates.

| Registry group | Baseline implementations |
| --- | ---: |
| Text | 65 |
| Data | 29 |
| Developer | 15 |
| Calculators | 43 |
| Design | 14 |
| Security | 15 |
| Business | 10 |
| **Total** | **198** |

The inventory IDs outside the **historical 291-tool source registry**, grouped by
their original primary category, are:

| Category | Not in this registry |
| --- | ---: |
| Business | 10 |
| Data | 4 |
| Design | 5 |
| Developer | 9 |
| Files | 7 |
| Images | 81 |
| Media | 40 |
| Pdf | 61 |
| Security | 8 |
| Social | 13 |
| Text | 8 |
| Utilities | 11 |
| **Total** | **257** |

### Additional source candidates (93)

Four [icon workspaces](ICON_TOOLS.md) add favicons, ICO frames, letter/emoji artwork and app icon PNG packages under Images. Isolated checks pass; combined-app integration and release acceptance remain pending.

Four [SVG workspaces](SVG_WORKSPACES.md) add Viewer, Inspector, Optimizer and PNG export. The shared source/options draft uses explicit Update, complete SVG Copy/Save and streamed transparent PNG saving. Processing runs in the owned local worker; native and release acceptance remain pending.

[HTTP Client and cURL Converter](REQUEST_WORKSPACES.md) add shared native request editing, response inspection and eight offline code targets. Twenty production request-core tests, 353 shared-tool tests, 22 transport unit tests and four owned-process/loopback integration tests pass. Production UI integration, signed-child and native Send/Copy/Save checks remain pending.

Six [file workspaces](FILE_WORKSPACES.md) add streaming hash/compare, metadata summaries, hex viewing and ZIP create/extract. All six appear under the app’s Files category; the original inventory places File Hash under Security and the other five under Files. Production core (29 + 351 tests), app compilation and 67 focused app tests passed. Five full-app workspace tests, eight dashboard tests, 48 reviewed captures and all 1,206 signed-runtime cases pass. Native OS workflows and release delivery remain pending; these additions do not change the accepted count.

The five [time workspaces](TIME_WORKSPACES.md) and four [YAML/JSON/SQL tools](STRUCTURED_FORMATTERS.md) brought the preceding signed development snapshot to 272 Utilities. All 1,185 runtime cases passed; scoped native controls and release gates are recorded in their guides.

Four [HTML/CSS formatter and minifier routes](MARKUP_FORMATTERS.md) retain independent drafts, selectable source-only results and exact Copy/Save bytes. Their earlier 263-tool candidate passed its runtime and focused native checks.

Three new [identifier, regex and timestamp workspaces](DEVELOPER_IDS_TIME.md)
cover Nano IDs/UUIDs, a full JavaScript regex tester with 16 patterns, and exact
time conversion with timezone comparison. The signed development app passed
all 820 runtime fixtures and focused core/UI checks; [verification](testing/developer-ids-time-validation.json)
keeps native file actions and release acceptance separate. Installed apps and
deliveries remain unchanged.


These use the existing Utilities workspace; no new installer or completed count
is claimed. Design previews use local generated content and CSS. Text codecs
and Business calculators use bounded Rust operations without a runtime download.

| Group | Tools | Current evidence |
| --- | --- | --- |
| Files (6) | File Hash, File Compare, File Size Analyzer, Folder Inspector, Hex Viewer, ZIP Archive | Streaming native operations and bounded data-only inline API. [Guide](FILE_WORKSPACES.md) and [validation](testing/file-tools-validation.json); native/release acceptance pending; signed runtime passed. |
| Developer (3) | Nano ID & UUID Generator, Regex Pattern Library, Timestamp Converter | Dedicated native workspaces, [guide](DEVELOPER_IDS_TIME.md), [125 positive/46 rejection cases](testing/utilities-developer-ids-time.json). Component and platform verification remain separate. |
| Design (8) | Palette, CSS blob, CSS pattern, mesh gradient, CSS button, glassmorphism, neumorphism, neo-brutalism | Registered in the 212-tool debug candidate. Preview construction tests passed; native visual/interaction acceptance remains incomplete. [Options and limits](testing/next-design-tools-batch.md). |
| Developer (6) | ASCII codes, UTF-8 binary, UTF-8 octal, UTF-16 Unicode escapes, Morse code, ROT13 | Registered in the 212-tool debug candidate; all 25 codec host cases passed. Native/package acceptance remains pending. [Encoding contracts and limits](testing/next-local-tools-batch.md). |
| Business (7) | Conversion rate, CTR, freelance rate, hourly/annual pay, revenue, ROAS, ROI | Registered in source; eight focused core tests cover 25 shared fixtures. The 219-tool host/form suites passed; native/package acceptance remains pending. [Fixtures](testing/utilities-business-metrics.json); contracts below. |
| Calculators (7) | Simple/compound interest, CAGR, inflation scenario, Rule of 72, savings goal, monthly investment | Registered; [232-tool core suite](testing/utilities-232-core-receipt.json) passed. [Headless form checks](testing/utilities-232-ui-receipt.json) passed; native/package acceptance pending. [Fields, formulas and limits](testing/next-financial-math-batch.md). |
| Developer (6) | cURL, fetch, Axios, HTTPie generators; GitHub URL parser; URL cleaner | Registered; [232-tool core suite](testing/utilities-232-core-receipt.json) passed. Generated snippets are text only; [headless form checks](testing/utilities-232-ui-receipt.json) passed; native/package acceptance pending. [Fields, quoting and limits](testing/next-request-tools-batch.md). |
| Calculators (4) | Calendar age, amount in words, clock/duration arithmetic, supplied-rate tax | Registered source candidates; [integrated core/UI/GPU and Mac debug checks](testing/utilities-236-integration-receipt.json) passed. Native export/reopen and package validation remain pending. [Contracts and bounds](testing/next-everyday-helpers-batch.md); [39 fixtures](testing/utilities-everyday-helpers.json). |
| Text (2) | Markdown Link Extractor; HTML to plain text (`strip-html-tags`) | Registered source candidates. Final locked, offline core run: 190 unit and 11 integration tests passed, including [40 positive goldens and nine rejection cases](testing/utilities-markup-tools.json). Final focused host checks passed 78 tests; four GPU cases/12 reviewed images and all 443 runtime cases across 238 IDs passed. Two native Run clicks passed with API-populated fixtures; both captures reviewed. A later [scoped native file follow-up](testing/utilities-markup-files-validation.json) passed eight checks, with a system-font-disabled emoji rendering limitation. Broader native editing, packaging and audit remain pending; [original validation record](testing/utilities-markup-validation.json). |
| Design (1) | QR scanner | Dedicated image/paste/camera workflow; [guide](QR_SCANNER.md). Core checks passed; app/UI/package acceptance in progress. |
| Design (6) | QR Code Generator; WiFi QR Code; Contact QR Code; Barcode Generator; EAN-13 Barcode; UPC-A Barcode | Dedicated native previews and SVG/PNG exports; eight QR payload modes and five linear formats. [Guide](CODE_GENERATORS.md) and [contract](testing/code-generators-contract.md). Core/image checks and native/package gates are tracked separately. |
| Developer (4) | ASCII Table, HTTP Status Codes, HTTP Headers Reference, MIME Type Lookup | Native structured references with independent query/byte-signature checks. MIME inspection reads a bounded prefix and never trusts filename hints as content detection. [User guide](DEVELOPER_REFERENCES.md); [contract and evidence scope](testing/developer-reference-contract.md). |
| Text (4) | Caption Formatter; Line Break Formatter; Hashtag Formatter; Thread Splitter | Registered source candidates; [70 positive/14 negative fixtures](testing/utilities-social-tools.json) and 19 Social unit tests passed within the 209-unit/15-integration core run. Host checks passed 86 tests with two ignored, including all 242 desktop/narrow forms. Three final focused workflow/visibility checks passed using the recovered test executable after a Cargo storage-guard interruption, not a Cargo pass. [Final GPU review](testing/utilities-242-final-render-review.json) covers 12 cases/38 images; the thread preview and singular post count are corrected. Mac development build/quick check, all 513 runtime fixtures and six scoped native Run clicks passed. Release/DMG/audit and broader native editing/file-panel acceptance remain pending. [Contracts](testing/social-tools-contract.md); [batch evidence](testing/utilities-social-validation.json). Caption/line-break share one engine; thread modes have explicit counting limits rather than blanket publishing compatibility. |
| Developer (3) | Git Command Reference, Gitignore Generator, Cron Expression Helper | Dedicated source workflows: 38 commands, 20 templates, five/six-field cron with bundled IANA zones. [Guide](DEVELOPER_WORKFLOWS.md), [contract](testing/developer-workflow-contract.md) and [75 positive/27 rejection fixtures](testing/utilities-developer-workflows.json). [Signed-candidate runtime and scoped native checks](testing/developer-workflows-validation.json) passed; final DMG acceptance pending. |

The historical pre-selection fixtures comprise **33 catalogues, 1,308 positive cases and 291 IDs**.
The four new social-text forms retain local import, explicit Run and complete result
copy/save. Thread results expose per-post copy and counts; Threads/Bluesky modes
follow composer graphemes, while X, Mastodon and SMS use their declared weighted
or encoding rules. See the contract for exact limits and exclusions.

The latest [Social core run](../artifacts/utilities-social-verification/core-4.json)
passed **209 unit and 15 integration tests**, including **19 Social unit tests**
and all **70 positive/14 negative Social fixtures**. The [host run](../artifacts/utilities-social-verification/host-3.json)
passed **86 tests with two ignored**, including both complete **242-tool desktop
and narrow-dark suites**. Three final focused workflow/visibility tests passed
using the recovered linked test executable after a Cargo storage-guard interruption,
not a successful Cargo run. These check short/long posts at 960/360-point widths
and exact Copy. The [final GPU review](testing/utilities-242-final-render-review.json)
covers **12 cases across six tools, light/narrow-dark, with 38 retained images**:
36 are byte-identical to previously reviewed frames; the two changed thread
images were individually reviewed. The short post is visible and “1 post” is
corrected. This is scoped visual evidence, not all-options or native acceptance.
Quick verification and the Mac development build passed; executable SHA-256:
`d89b925595e7b70dad7b43c08cb0631636be8954dcb506795a2ecf2203461f38`. All **513 runtime fixtures across 242 IDs**
passed. Native checks passed **six Run clicks**: four new Social tools, one
Unicode thread with normal fonts, and Uppercase through dashboard category/search/
open/Run/return navigation. Four Social screenshots, six dashboard screenshots
and the Unicode screenshot were reviewed. The joined woman-technologist emoji
appears as separate monochrome components; bytes and counts passed, but full
Unicode shaping is not established. These checks do not cover full native field
editing or file-panel workflows. A current DMG, release validation and audit
remain pending. See the [batch receipt](testing/utilities-social-validation.json).
That historical receipt retained the **202/548** baseline; it is no longer the rollout target.

The preceding markup snapshot covered **19 catalogues, 443 positive cases and 238 IDs**.
The [markup validation receipt](testing/utilities-markup-validation.json) separates
these snapshots and checks:

- Final core run: **190 unit and 11 integration tests passed**, including the
  40 new positive goldens and nine rejection cases.
- Initial host run: both complete **238-tool desktop/narrow suites passed**
  (476 form instances), but an ambiguous test selector caused one separate
  markup test to fail. This preceded the final summary/font polish.
- Final focused host run: **78 passed, zero failed, two ignored**; the two
  exhaustive form suites were explicitly skipped, not rerun on that snapshot.
- Final GPU run: **four cases and 12 unique reviewed PNGs**, covering both new
  forms in desktop light and narrow dark. This is not every-option visual proof.
- The rebuilt Mac debug app passed **443 runtime cases across all 238 IDs**.
  Its SHA-256 is `2e6225c4f68918b5302a4900fec09f12d5d20618d02b3a7a9dec1add986baab8`.
  The successful build requested `-C strip=debuginfo` for the final executable
  after an earlier build stopped at the storage reserve. Dependency caches were
  preserved; this is not a claim of substantial app-size reduction.

Two native Run clicks passed, one per new tool; both retained desktop-light
captures were reviewed. Inputs/options were populated through the API, so these
checks establish Run reachability and fixture output, not native field editing
or every option. Lint checks also passed. The later [native file follow-up](testing/utilities-markup-files-validation.json)
passed **eight scoped import/cancel/export/reopen checks** on this historical
238-tool binary. Complete UTF-8/JSON integrity and unchanged sources were checked;
reopen used Base64 for an exact integrity comparison. The harness disabled system
fonts, and a synthetic emoji had a missing glyph, so complete Unicode visual
rendering did not pass. Broader native editing/options, Android/Windows, current
packaging and the requested security audit remain separate gates.

The earlier 236-tool schema covered 18 catalogues and 403 cases. All 236-tool
receipts and screenshots below remain evidence for that snapshot, not later
markup or social additions.

| Inventory ID → Utilities → Text label | Processing and options | Explicit limits and exclusions |
| --- | --- | --- |
| `markdown-link-extractor` → Markdown Link Extractor | CommonMark links, images, autolinks and resolved references; visible label/alt text, title, destination, syntax and UTF-8 byte spans in JSON, plus effective reference definitions. Filter All/Links/Images; retain duplicates or keep the first exact destination; JSON or URL lines. | 1 MiB input/options; 10,000 combined records; 64 KiB per field; 2 MiB copied strings; 64 nested links/images. Reference URL/title expansion is bounded by `max(input bytes, 100,000)` and exhaustion returns an error, never a partial inventory. Excludes raw HTML links, bare URLs, unresolved references and code outside links. Destinations remain inert; URL-line output rejects embedded CR/LF. |
| `strip-html-tags` → HTML to plain text | HTML5 tokenization and entity decoding. Readable lines, Single line or Preserve text; include image alt text or omit images. | 1 MiB input/options; 4 MiB output; 200,000 tokens; bounded tag/attribute preflight. Omits head, script, style and template contents. Does not render HTML, evaluate CSS visibility, run scripts or serve as a sanitizer. |

The [236-tool integration receipt](testing/utilities-236-integration-receipt.json) records 167 core unit tests, nine integration tests, 67 focused UI checks and eight GPU form cases for the new four tools. All 39 independent full-JSON goldens passed through public dispatch. Quick verification and Mac debug build passed. [Visual review](testing/utilities-236-form-visual-review.json) inspected 16 actual images; native/export/package acceptance remains pending. Amount in Words offers **Copy words** for the phrase while retaining complete JSON under Copy/Save result.

At the preceding snapshot, the shared form redesign applied to all **236 registered tools**: compact
scalar/URL fields, bounded text/code editors, wrapping option groups, a fixed
Run footer, and labelled calculator/business summaries above exact output.
The subsequent scoped Utilities run passed **69 tests** (including empty-result
space and resize/draft regressions), and the eight Design generators passed
**16 newer GPU cases** in desktop light/narrow dark at 125%. See
`artifacts/tool-window-verification/attempt-02/polymath-tool-window-0.log` and
`artifacts/utilities-form-design/design-resize-final/manifest.json`.
The [primary](testing/design-resize-visual-review-primary.json) and
[secondary](testing/design-resize-visual-review-secondary.json) reviews inspected
16 and 28 actual PNGs respectively. Empty/stale Design results now occupy a
compact instruction strip; generated results have a resizable pane with a
visible divider, retained Preview/Code actions and a separate Run footer.
Those historical captures are scoped form/layout checks. A subsequent
[Mac host run](testing/utilities-236-host-catalogue-receipt.json) passed all
403 fixture cases across 236 tools before the latest presentation-only changes.
The historical [Design render run](testing/utilities-design-render-receipt.json)
passed **16 actual Mac render checks**: seven native WebViews and one egui palette
in each of light and dark themes. All eight [light](testing/utilities-design-light-render-review.json)
and eight [dark](testing/utilities-design-dark-render-review.json) images were reviewed:
visible content is readable, preview/footer bounds hold and the complete blob
retains its aspect ratio. Lower states in long demos were not viewed. This evidence
belongs to binary `349998ffc69001c597329e628151cb354e2ab00e1899fc0e19b24784e12ad372`;
it does **not** cover the subsequent shared layout described below.
The raw receipt retains capture paths relative to
`artifacts/utilities-design-render/run-3m_zp0vn/`; subsequent human reviews are
recorded separately. Guarded input attempts remain incomplete. Pointer-driven
resizing, clipboard/export panels and DMG/APK acceptance remain pending. That snapshot retained the historical acceptance baseline
**202/548**; the earlier 67-test receipt remains historical evidence for its own
snapshot. The same attempt also contained a separate failing PDF GPU fixture;
its status is not included in the Utilities pass count.

The preceding workspace refinement gave the directory two-column tool cards on
wide windows, equal-height row pairs, separate category cards and consistent
outlined filters. Every shared tool form now has a category/icon heading, padded
editors, aligned options and readable result actions. **71 Utilities checks**
passed, including execution and result-action reachability for all 236 tools in
both desktop and narrow layouts. The [workspace verification receipt](testing/utilities-workspace-polish-receipt.json)
records the subsequent focused dashboard alignment check, visual review and
build status separately. Representative form captures cover eight tools in two
profiles; this does not claim manual review of every tool/option or native HTML
preview, export, APK or signed-installer acceptance.

The preceding verified shared layout uses a compact header and category rail with an active
category indicator. At **760 points of content width or more**, completed results
sit beside the input in a resizable pane; narrow forms stack their content.
The Run footer stays fixed, and Tab follows reading order. Ordinary desktop and
narrow execution checks passed for all **236 forms before the Tab follow-up**;
the final **ten layout regressions** passed afterward. The app build succeeded
with SHA-256 `0b67f53681826336a8703c395eaaa0b2a9dd2a0910350a0f70c5264f34947185`.
That exact binary passed all [403 host cases across 236 IDs](testing/utilities-layout-catalogue-receipt.json)
and [16 native Design render checks](testing/utilities-layout-design-native-receipt.json)
on a diagnostic rerun: seven WebViews plus an egui palette in each theme. The
[layout receipt](testing/utilities-layout-validation.json) records the final scope.
All eight [light](testing/utilities-layout-design-light-review.json) and eight
[dark](testing/utilities-layout-design-dark-review.json) screenshots were individually
reviewed. A preceding same-binary
[blob-readiness timeout](testing/utilities-layout-design-startup-timeout.json) is
retained; its cause is unproven. Mouse/keyboard, divider dragging, clipboard and
file-picker workflows remain unaccepted. These checks do not establish visual
acceptance of every form, every option, or new DMG/APK delivery. At that snapshot, counts were **202/548** accepted, **236 Utilities registrations**
and **27 separately tracked image candidates**.

The current visual refinement adds actual Inter Medium/Semibold faces for
headings and action labels, compact category-card headers, and a search icon
with a focus outline. Narrow overviews omit duplicate category buttons; the
category cards remain the navigation targets. Shared forms use flat option
groups, aligned numeric pairs when space permits, and quieter header actions.
The fixed footer and independent result scrolling remain. The
[polish receipt](testing/utilities-polish-validation.json) records the final build
and scoped checks:

- Initial run: **74 passed, one phone-header overflow failure, two ignored**;
  both complete 236-tool desktop/narrow execution suites passed.
- After the header fix: **74 passed, zero failed, two ignored**, skipping those
  two already-passed catalogue suites. Quick verification passed before the fix;
  the final Cargo test command compiled and exercised the correction.
- Two GPU tests passed; **16 dashboard and 22 form frames** were reviewed with
  host Inter installed. This is representative visual review, not every form.
- Final native checks passed **four dashboard captures** and **16 Design renders**.
  Dashboard checks were capture-only; neither harness establishes native input.

The final app build passed with SHA-256
`93a1864291714e5a843e5e94fbb5042158923c5572434fe225a9ee50e4e294cb`.
A preceding same-binary blank blob preview remains unresolved. The passing
rerun added a bounded pixel wait and used no retries; it does not establish the
failure’s cause. Native keyboard/mouse, export and installer acceptance remain
pending. Earlier failures are retained in the receipt.

Earlier isolated dashboard/form GPU fixtures used egui’s default fonts rather
than the Inter faces installed by the running host. The corrected fixture now
installs host Inter before its first frame. Historical screenshots still document
their captured layouts, but do not establish production Inter metrics or verify
this refinement. That polish evidence covers **236 Utilities**. At the following snapshot,
counts were **242 Utilities and 27 image candidates**, with the historical
**202/548 acceptance baseline** unchanged; no new package claim was made.

The following 232-tool receipts describe the preceding snapshot, not validation
of subsequent source additions.

The previous [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests. The [232-tool headless UI suite](testing/utilities-232-ui-receipt.json) passed 45 tests, including 464 form cases across desktop light and narrow dark layouts, plus sensitive-copy and request-editor boundary regressions. Shared fixture validation confirms 17 catalogues, 364 cases and 232 unique IDs. The [Mac debug build and quick verification](testing/utilities-232-host-build-receipt.json) passed, followed by all 364 [host catalogue cases](testing/utilities-232-host-catalogue-receipt.json) across 232 IDs. These are dispatch/result checks; native acceptance of those 13 additions and a new DMG remain pending.

The previous 232-tool form snapshot passed [464 GPU-rendered checks](testing/utilities-232-form-design-receipt.json):
every tool registered in that snapshot in desktop light and narrow dark at 125% scale, with actual
Run, fixture-result and action-reachability checks. All three capture manifests
share the same source hashes and test executable. The five scoped visual-review
receipts cover 22 representative tools; the remaining captures are not a claim
of all-tool visual approval. [Quick verification, repeated core tests and the
232-tool Mac debug build](testing/utilities-232-form-build-receipt.json) also passed.
Native input, generated Design previews, file panels and package acceptance remain
separate. The subsequent native dashboard attempt stopped safely on foreground
ownership verification before any Run call; the Design sequence did not run.
These checks do not increase the 202/548 acceptance baseline.

The existing **212-tool debug candidate** passed 275 host catalogue cases,
126 core tests, seven integration tests and 32 Utilities UI/preview tests.
The **219-tool source** passed 134 core tests and seven integration tests.
The successful [UI rerun](testing/utilities-219-ui-receipt.json) passed 36 tests,
including 438 form cases: all 219 tools in desktop light and portrait dark layouts.
Fixtures populate state; egui accessibility actions exercise the actual Run tool
control, scrolling, selectable results and result-action reachability. These
checks do not establish native input, HTML rendering, file export, manual field
editing or every option. The [HTML suite](testing/html-219-focused-receipt.json)
also passed 25 focused checks, including an isolated End Show button click.
Earlier font-failure receipts remain available. The [219-tool Mac debug build](testing/utilities-219-host-build-receipt.json)
and quick verification passed; native acceptance and package delivery remain
pending.

The historical pre-selection group totals were Text 71, Data 31, Developer 52,
Calculators 59, Design 36, Security 15, Business 17, Files 6 and Images 4: **291**.
The old 202/548 baseline and 257 IDs outside Utilities described that snapshot;
they are not the active backlog or a count of missing app capabilities.

Next, verify removal gates and the ten kept tools. Reuse existing workflows and
implement only confirmed gaps. Leave pending tools unchanged. Platform and
package acceptance require separate checks.

For existing file tools, open images and media in **Reader**. Choose **Edit image**
to enter **Images**; audio/video timeline editing lives in **Video**, where
**Add audio → Export audio** produces desktop M4A output. There is no separate
Audio workspace. Android video export has narrower capabilities and does not
export audio-only timelines. See the [Images and Media source audit](testing/existing-images-media-audit.md)
for current entry points and remaining integration work.

The [219-tool host catalogue check](testing/utilities-219-host-catalogue-receipt.json) passed all 300 positive cases on the same dashboard candidate. This checks dispatch and results, not every option or UI action.

The [dashboard validation](testing/utilities-dashboard-receipt.json) passed 40 focused UI tests and a native Mac category/search/open/run/return workflow on 11 December. The dashboard and tile changes are in the rebuilt debug candidate; they have not yet been packaged into a new DMG.

### Four newly registered calculator workflows

- **Age Calculator** takes birth/as-of dates (`YYYY-MM-DD`) and a February 28 or
  March 1 policy for leap-day birthdays; it reports calendar age and elapsed days.
- **Amount in Words** takes a nonnegative two-decimal amount, International or
  Indian grouping and INR/USD/GBP/EUR labels. It does not convert currencies.
- **Time Calculator** compares clock times, shifts a clock by a signed duration,
  or adds/subtracts durations (`H:MM:SS`). Same-day/next-occurrence interpretation
  is explicit; no timezones or daylight-saving adjustments are inferred.
- **VAT / GST / Sales Tax** takes a supplied rate and net/gross basis. It rounds
  tax half up once to cents and preserves `net + tax = gross`; it supplies no
  jurisdictional rates or advice.

All use labelled fields instead of a primary text area. Dates are Gregorian
0001–9999; amounts are 0–999,999,999,999.99; tax rates are 0–1000% with up to four
decimals. Outputs and validation remain local. See the linked batch contracts
for clock bounds, rounding and unsupported cases. Registration is not acceptance.

## Use a utility

1. Open **Utilities** from Home. The dashboard groups tools into nine categories,
   with separate clickable tiles for each tool. Search by task or format, use
   **Favorites only** or **Recent tools**, or select a category. **Cmd+K** returns
   to the library and focuses search while keeping the current category.
2. Choose a tool, enter its values or use **Import text file** where available, and adjust its options.
   Each tool explains its expected input. Importing over unsaved work first asks
   whether to keep the input or **Choose replacement file**; the system picker
   opens only after that choice. Existing options are retained. **All utilities**
   returns to the library on desktop and narrow screens, retaining search,
   category and the tool's work. The compact rail highlights the active category.
   Tab and Shift+Tab follow reading order; Enter or Space
   opens a focused tile. Focused tiles scroll into view.
3. Choose the pinned **Run tool** button. Options scroll above it; short values use
   compact fields, while prose, code and lists keep larger editors. Processing
   happens on a worker thread, one operation at a time. Calculation summaries
   show the main answer first and retain the complete output. Completed results
   use a resizable side-by-side pane at content widths of 760 points or more;
   narrower forms stack the input and result.
4. **Copy result** and **Save result** use the complete output. **Use as input**
   appears only when the tool and selected mode accept their own output with
   unchanged options, and the result fits the input limit. It is omitted for
   unit-bearing reports, generated request code and other incompatible results.

Only favorites and recent tool IDs are persisted. Up to **eight tool sessions**
keep inputs, options and results in memory while the app runs; they are not
restored after restart. Switching workspaces preserves these sessions. Saving or
copying a result does not save its input and options: the unsaved-work guard
remains for them until reset. Every tool exposes **Reset tool**, followed by
**Keep work** or **Clear tool** confirmation. Clearing restores default options
and removes the input and result. Save anything needed before clearing a session
or closing the application. Unsaved sessions are not automatically
replaced to make room for a ninth tool.

## Limits and local operation

| Boundary | Limit and behavior |
| --- | --- |
| Direct text entry | 16 KiB of UTF-8; an oversized insertion is rejected, with the previous input retained |
| Imported or API input | Input plus option values must fit within 1 MiB; larger imported/API text uses a read-only preview |
| Options | Text, number and secret fields: 4 KiB each; multiline fields: 16 KiB each; the combined 1 MiB limit still applies |
| Output | At most 4 MiB of UTF-8; individual tools may impose smaller limits |
| Visible preview | First 16 KiB; processing, Copy result and Save result use the full content |
| Import format | UTF-8 text; malformed UTF-8 and oversized files are rejected; no PDF, Office, image or binary-file decoding |

KiB means 1,024 bytes and MiB means 1,048,576 bytes; Unicode characters can use
multiple bytes. Import removes an initial UTF-8 byte-order mark; tools receive
the resulting text. Unknown option keys and unsupported choice values are rejected.

Operations run locally in Rust without an account, server, cloud request or
runtime model download. Import reads a chosen file without editing its source;
export requires an explicit save destination. Android uses the system document
picker and a bounded temporary import under app-private `utility-inputs`, then
removes that temporary copy. Utility imports do not add permanent copies to the
app's Documents library. Save uses the platform's file destination picker.
Android export staging is removed after use; startup also removes abandoned
generated staging files left by a force-stop, without recursively deleting
unrelated folders or following symlinks.

Inputs and outputs are not written to preferences. Copying a result deliberately
places it on the system clipboard. Security tools route both **Copy result**
and keyboard selection copy/cut through the sensitive clipboard path. On macOS
and Windows this requests exclusion from history; Windows also requests
exclusion from cloud clipboard sync. Polymath honors supported history-exclusion
metadata. Android marks the clip sensitive so supported system versions redact
its clipboard preview. These flags are advisory: third-party clipboard managers
may ignore them. Secret fields are masked visually; generated keys, tokens and
codes remain visible wherever explicitly pasted or saved.

## Format and algorithm boundaries

JSON operations and JWT parsing reject the reserved property name
`$serde_json::private::Number`, including escaped spellings, instead of allowing
the number parser to change an object into a number. JSON Flatten and Unflatten
share a 64-segment path limit.

- **Text:** Unicode-aware operations follow each tool's description. Sentence
  counts and sentence/title casing are mechanical estimates. Slugs do not
  transliterate. Text-category regex tools use Rust regex syntax, without
  lookaround or backreferences. The separate [Regex Pattern Library](DEVELOPER_IDS_TIME.md)
  uses JavaScript semantics in a bounded desktop worker.
- **Unicode presentation:** Styled output changes Unicode characters, not fonts;
  rendering and screen-reader pronunciation vary. Supported-style decoding covers
  mathematical forms, circled letters/digits 0–20 and fullwidth forms. NFKC is
  opt-in and can alter meaning. Small-cap decoding is optional and loses case.
  Upside-down text preserves LF/CRLF line endings and rejects bare CR; reversal
  can create new grapheme boundaries and is not guaranteed to be reversible.
- **Synthetic data:** Mock schemas contain 1–64 ordered field descriptors with
  unique nonblank names up to 256 UTF-8 bytes. `sequence` requires signed i64
  `start` and `step`; `string`/`boolean` require a matching `value`; `null` has
  no extra properties; `random_integer` requires inclusive i64 `minimum` and
  `maximum`. Duplicate, unknown, inapplicable and mistyped properties are errors;
  sequence endpoints must remain in range. String literals are at most 16 KiB;
  rows are 1–1000 and output streams into the shared 4 MiB bound. Random values
  use OS entropy with unbiased rejection sampling. CSV has LF record endings;
  an empty null marker makes null indistinguishable from an empty string.
  Formula prefixing applies to risky string/header/null cells, not numeric
  fields; header collisions after prefixing are rejected. This changes text and
  cannot guarantee behavior in every spreadsheet importer.
- **JSON:** Duplicate object keys are rejected and numbers retain their original
  precision. Flattening uses RFC 6901 pointer keys and leaves arrays intact;
  unflattening rejects conflicting paths. Paths are limited to 64 segments.
  JSONPath supports property, index and wildcard steps, with at most 20,000
  matches; filters, slices and recursive descent are unsupported. JSON Diff
  emits an RFC 6902 patch and replaces changed arrays as a whole. Schema and
  TypeScript generation infer from examples; they do not prove a complete data
  contract. Inferred schemas use Draft 2020-12.
- **CSV/TSV:** Tables must be rectangular, with valid quoting and unique nonempty
  headers; limits are 200,000 cells including headers and 2,048 columns.
  CSV-to-JSON keeps cell values as strings, including leading zeros. JSON-to-CSV
  represents absent/null values as empty cells and nested values as JSON text.
  Review those distinctions before round-tripping. Numeric sorting compares
  decimal values without converting them to floating point. Column splitting
  allows 2–64 parts and keeps the remainder in the last part.
- **SQL:** Generators quote identifiers and escape text; they only produce SQL
  text and never connect to or execute against a database. CSV cells remain
  strings; JSON scalar values retain their types. Nested JSON values are rejected
  for SQL inserts. Review the generated ANSI-style syntax for the target engine.
- **Numbers and dates:** Each calculator has explicit units and domains. Working
  days exclude weekends, not public holidays. Date-time tools use UTC without
  local time zones or leap seconds. Design color tools accept opaque sRGB colors;
  contrast results do not assess an entire interface's accessibility.
- **URL and developer helpers:** HTTP(S) URL input/output is limited to 16 KiB;
  no address is contacted. Query tools preserve duplicate keys and order, reject
  malformed escapes/UTF-8 and accept up to 10,000 segments/pairs. URL inspection
  normalizes host/path; UTM tools preserve unrelated raw query components.
  Semantic versions use strict SemVer, up to 4 KiB; comparison ignores build
  metadata. Permissions cover nine ordinary Unix bits, with no filesystem change.
  Unicode tools and line shuffle accept up to 10,000 scalars/lines respectively.
- **IP and random helpers:** CIDR summaries calculate IPv4/IPv6 ranges without
  enumerating addresses or resolving hosts. First/last include every address,
  not just usable hosts. Random tools use OS randomness, accept up to 1,000
  results and 10,000 picker entries, and preserve duplicate-entry policy.
  Integer bounds are inclusive signed 64-bit values; dice have 2–1,000,000 sides.
- **Additional IP tools:** Addresses are at most 128 bytes and exclude hostnames,
  ports, zones and CIDR suffixes except the splitter's explicit CIDR input.
  Range covers contain at most 256 blocks; counts are decimal strings so the
  full IPv6 range remains exact. The splitter rejects noncanonical host bits
  and more than 4096 children before allocation. IPv6 mapped addresses retain
  their IPv6 family and use hexadecimal compression, with mapped IPv4 reported
  separately. Reverse-DNS output is a name, not a lookup.
- **Everyday arithmetic:** Number-to-words accepts at most 64 bytes of ASCII
  signed-i64 integer input and outputs at most 512 bytes. Electricity accepts
  watts up to 1 billion (3 decimals), daily hours 0–24 (4 decimals), days 1–3660
  and price up to 1 million (4 decimals). Fuel accepts kilometres up to 1 billion
  (3 decimals), positive efficiency up to 1000 (3 decimals) and price per litre
  up to 1 million (4 decimals). Nonnegative values are required. Checked integer
  decimals retain exact fractions: energy/fuel display 6 decimals, cost 2, and
  cost uses the unrounded quantity. Rounding is half away from zero. Pace needs
  positive H:MM:SS up to 9999:59:59 and positive distance up to 1 million with
  3 decimals; minutes and seconds need two digits. Pace rounds to whole seconds,
  speed to 4 decimals. No health recommendations or external prices are inferred.
- **Statistics:** The three statistical tools accept up to 10,000 finite numeric
  observations with explicit reject/skip-blank policy; invalid values are never
  skipped. Values use approximate 64-bit floating point. Linear type-7 quantiles
  interpolate at `(n−1) × p/100`; nearest rank uses exact decimal percentile
  arithmetic for `ceil(n × p/100)`, with endpoints returning min/max. Sample
  deviation requires two values; summary sample statistics are null for one.
  Summary overflow and variance underflow produce errors rather than silent loss.
- **Security:** Hashing covers exact UTF-8 text, not arbitrary binary files.
  SHA-1 is for legacy checksums. JWT decoding does not verify signatures; JWT
  signing/inspection supports pinned HS256/HS384/HS512, not asymmetric algorithms.
  Inspection reports signature and claim checks separately and is not an
  authentication decision. TOTP is a snapshot: rerun for the next time window.
  Random generators use operating-system entropy; allowed character classes
  are not guaranteed to appear in every generated password.
- **Encryption and redaction:** Encrypt Text uses AES-256-GCM, a fresh nonce and
  a separately supplied 32-byte Base64 key, with a 750 KiB plaintext limit.
  Decrypt Text accepts only the versioned Polymath envelope and rejects modified
  data or wrong keys. There is no password recovery. Text Redactor replaces
  matching text; it does not securely redact PDFs/images or guarantee all
  sensitive data has been found.

## Implemented catalogue

IDs identify the actual registered operation. Options below show the UI label,
parameter key, allowed choices or field type, and default. “None” means the tool
has no configurable options; the input described by the tool still applies.

### Text (65)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| Lowercase<br>`lowercase` | Convert letters to Unicode lowercase, preserving punctuation and spacing. | None |
| Uppercase<br>`uppercase` | Convert letters to Unicode uppercase, preserving punctuation and spacing. | None |
| Title Case<br>`title-case` | Capitalize each Unicode word. This is mechanical casing, not an editorial title style. | None |
| Sentence Case<br>`sentence-case` | Capitalize the start and text after . ! ?; lowercase other letters. Abbreviations need review. | None |
| camelCase<br>`camel-case` | Join words with a lowercase first word and capitalized following words. | None |
| PascalCase<br>`pascal-case` | Join words with capitalized initials; recognize existing case boundaries. | None |
| snake_case<br>`snake-case` | Join Unicode words with underscores in lowercase. | None |
| kebab-case<br>`kebab-case` | Join Unicode words with hyphens in lowercase. | None |
| CONSTANT_CASE<br>`constant-case` | Join Unicode words with underscores in uppercase. | None |
| dot.case<br>`dot-case` | Join Unicode words with periods in lowercase. | None |
| path/case<br>`path-case` | Join words with slashes. Produces text only; does not create paths. | None |
| Slug Generator<br>`slug-generator` | Create a lowercase Unicode slug with hyphens; no transliteration. | None |
| Case Converter<br>`case-converter` | Choose a text or identifier casing convention. | Letter case (`case`): `lowercase` / `UPPERCASE` / `Title Case` / `Sentence case` / `camelCase` / `PascalCase` / `snake_case` / `kebab-case` / `CONSTANT_CASE` / `dot.case` / `path/case`; default `lowercase` |
| Word Counter<br>`word-counter` | Count Unicode word segments containing letters or numbers. | None |
| Character Counter<br>`character-counter` | Count visible grapheme clusters, Unicode scalar values and UTF-8 bytes. | None |
| Line Counter<br>`line-counter` | Count logical lines; a final line break does not add an empty line. | None |
| Paragraph Counter<br>`paragraph-counter` | Count nonempty text blocks separated by blank lines. | None |
| Sentence Counter<br>`sentence-counter` | Estimate sentences separated by . ! ?; abbreviations may affect the count. | None |
| Reading Time<br>`reading-time` | Estimate reading duration from Unicode word count and your reading pace. | Words per minute (`wpm`): number; default `200` |
| Text Analyzer<br>`text-analyzer` | Inspect words, graphemes, scalar values, bytes, logical lines and paragraphs. | None |
| Remove Duplicate Lines<br>`remove-duplicate-lines` | Keep the first occurrence of each line in its original order. | Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive` |
| Remove Empty Lines<br>`remove-empty-lines` | Remove lines that are empty or contain only whitespace. | None |
| Remove Extra Spaces<br>`remove-extra-spaces` | Collapse horizontal whitespace within each line; keep line breaks. | None |
| Reverse Lines<br>`reverse-lines` | Reverse line order without reversing the text within each line. | None |
| Sort Lines<br>`sort-lines` | Sort lines by Unicode scalar order; optionally ignore case. | Order (`order`): `Ascending` / `Descending`; default `Ascending`<br>Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive` |
| Trim Whitespace<br>`trim-whitespace` | Trim leading and trailing whitespace from every line. | None |
| Line Numbers<br>`line-numbers` | Prefix each logical line with a number and your chosen separator. | Starting number (`start`): number; default `1`<br>Separator (`separator`): text; default `. ` |
| Whitespace Visualizer<br>`whitespace-visualizer` | Show spaces as ·, tabs as → and line breaks as ↵. | None |
| Straighten Quotes<br>`smart-quotes` | Replace typographic single and double quotes with straight quotes. | None |
| Text Cleaner<br>`text-cleaner` | Straighten quotes, normalize line endings and horizontal spacing, and trim the result. | None |
| Find & Replace<br>`find-replace` | Replace literal, case-sensitive text. The replacement is never interpreted as a pattern. | Find literal text (`find`): text; default empty<br>Replace with (`replacement`): multiline text; default empty<br>Occurrences (`scope`): `All` / `First`; default `All` |
| Duplicate Word Finder<br>`duplicate-word-finder` | List repeated words and their frequencies, ignoring case. | None |
| Repeated Phrase Finder<br>`repeated-phrase-finder` | Find repeated consecutive word groups, ignoring case and punctuation. | Words per phrase (`words`): number; default `2` |
| Extract Email Addresses<br>`extract-emails` | Find common email-shaped tokens. Does not validate deliverability or every RFC address form. | None |
| Extract Web URLs<br>`extract-urls` | Extract http:// and https:// tokens; does not request or validate destinations. | None |
| Extract Phone Numbers<br>`extract-phone-numbers` | Find phone-shaped sequences with 7–15 digits. Review matches for dates or other numbers. | None |
| Extract Numbers<br>`extract-numbers` | Extract signed decimal/scientific numbers using a period as the decimal separator. | None |
| Extract Mentions<br>`extract-mentions` | Find @handles containing Unicode letters, numbers and underscores. | None |
| Extract Hashtags<br>`extract-hashtags` | Find #tags containing Unicode letters, numbers and underscores. | None |
| Escape Regex Text<br>`regex-escape` | Escape metacharacters so text can be used literally in a regular expression. | None |
| Regex Tester<br>`regex-tester` | Find bounded Rust-regex matches with byte offsets. Backreferences and look-around are unsupported. | Pattern (`pattern`): text; default `\w+`<br>Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive` |
| Extract Regex Matches<br>`regex-match-extractor` | Return one complete match per line using Rust regex syntax. | Pattern (`pattern`): text; default `\w+`<br>Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive` |
| Split by Regex<br>`regex-splitter` | Split text at regular-expression matches and return the parts as JSON. | Pattern (`pattern`): text; default `\w+`<br>Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive` |
| Base64 Encoder<br>`base64` | Encode UTF-8 text as standard or URL-safe Base64 with padding. | Alphabet (`alphabet`): `Standard` / `URL-safe`; default `Standard` |
| Base64 Decoder<br>`base64-decode` | Decode Base64 into UTF-8 text; accepts whitespace and optional padding. | Alphabet (`alphabet`): `Standard` / `URL-safe`; default `Standard` |
| Hex Encoder<br>`hex-encoder` | Encode UTF-8 bytes as lowercase hexadecimal. | None |
| Hex Decoder<br>`hex-decoder` | Decode paired hexadecimal bytes into UTF-8 text; whitespace is ignored. | None |
| URL Component Encoder<br>`url-encoder` | Percent-encode UTF-8 text as one URL component, preserving only unreserved characters. | None |
| URL Decoder<br>`url-decoder` | Decode percent escapes into UTF-8 text; choose whether + represents a space. | Plus sign handling (`plus`): `Keep literal +` / `+ means space`; default `Keep literal +` |
| HTML Encoder<br>`html-entities` | Escape &, <, >, single quotes and double quotes for HTML text. | None |
| HTML Decoder<br>`html-decode` | Decode numeric character references and amp, lt, gt, quot, apos and nbsp; leave other names unchanged. | None |
| Base32 Encode / Decode<br>`base32-encoder` | Encode UTF-8 text or strictly decode RFC 4648 Base32. Decoded output must be UTF-8. | Operation (`direction`): `Encode` / `Decode`; default `Encode` |
| Text Diff<br>`text-diff` | Compare lines with a shortest insertion/deletion sequence. Limited to one million comparison cells. | Compare with (`other`): multiline text; default empty |
| Lorem Ipsum<br>`lorem-ipsum` | Generate a chosen number of plain-text sample paragraphs. | Paragraphs (`paragraphs`): number; default `3` |
| Bold Unicode Text<br>`bold-text-generator` | Map Latin letters and digits to mathematical bold characters. Other characters remain unchanged. | None |
| Italic Unicode Text<br>`italic-text-generator` | Map Latin letters to mathematical italic characters. Other characters remain unchanged. | None |
| Circled Text<br>`bubble-text` | Map Latin letters and digits to circled characters. Other characters remain unchanged. | None |
| Strikethrough Text<br>`strikethrough-text` | Add a combining strike to each visible grapheme. Display depends on the destination font. | None |
| Shuffle Lines<br>`shuffle-lines` | Shuffle up to 10,000 LF-separated lines with OS randomness. Duplicate and empty lines remain. Preserve keeps CRLF/LF separators in their original positions; LF normalizes them. The final-newline state remains unchanged. Bare carriage returns are rejected. A shuffle can equal its input. | Line endings (`endings`): `Preserve` / `LF`; default `Preserve` |
| Random picker<br>`random-picker` | Pick lines with OS randomness; output is a JSON string array. Blank lines and spaces are entries; a final newline is not an extra entry. CRLF and LF are line endings. | Number of results (1–1,000) (`count`): number; default `1`<br>Allow the same entry again (`replacement`): `No` / `Yes`; default `No`<br>Duplicate lines (`duplicates`): `Distinct entries` / `Distinct values`; default `Distinct entries` |

| Cursive Text Generator<br>`cursive-text-generator` | Map ASCII letters to Unicode script; legacy letterlike exceptions are handled. Unsupported text stays unchanged. | Weight (`weight`): `Regular` / `Bold`; default `Regular` |
| Fancy Text Generator<br>`fancy-text-generator` | Produce copyable Unicode presentation characters. Fullwidth maps ASCII punctuation as well as letters/digits, retaining spaces. | Style (`style`): `Script` / `Bold script` / `Double-struck` / `Fraktur` / `Monospace` / `Fullwidth`; default `Double-struck` |
| Fancy Text to Plain Text<br>`fancy-to-plain-text` | Decode supported mathematical, circled and fullwidth forms; broader NFKC normalization and small-cap decoding are explicit choices. | Normalization (`mode`): `Supported styles` / `Unicode NFKC`; default `Supported styles`<br>Decode small caps (`small_caps`): `No` / `Yes`; default `No` |
| Small Caps Text<br>`small-caps-text` | Map 24 ASCII letters to phonetic small-cap approximations. Q/q, X/x and unsupported characters remain unchanged. | Letters to transform (`letters`): `All ASCII letters` / `Lowercase only`; default `All ASCII letters` |
| Upside Down Text<br>`upside-down-text` | Turn supported lowercase letters and paired punctuation; optionally reverse grapheme clusters within each line. | Character order (`order`): `Reverse and turn` / `Turn only`; default `Reverse and turn` |

### Data (29)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| JSON Formatter<br>`json-formatter` | Format JSON with selectable indentation. Object keys are ordered alphabetically. | Indentation (`indent`): `2 spaces` / `4 spaces` / `Tab`; default `2 spaces` |
| JSON Minifier<br>`json-minifier` | Remove unnecessary whitespace while preserving JSON values. | None |
| JSON Validator<br>`json-validator` | Check JSON syntax and show its root type and size. | None |
| Sort JSON Keys<br>`json-sort-keys` | Sort object keys recursively, retaining array order. | Indentation (`indent`): `2 spaces` / `4 spaces` / `Tab`; default `2 spaces` |
| JSON Escape<br>`json-escape` | Encode literal text as a quoted JSON string, including control characters. | None |
| JSON Unescape<br>`json-unescape` | Decode one quoted JSON string into literal text. | None |
| Flatten JSON<br>`json-flatten` | Flatten object properties to JSON Pointer keys. Arrays remain intact for an unambiguous round trip. | None |
| Unflatten JSON<br>`json-unflatten` | Rebuild objects from JSON Pointer keys. Rejects overlapping or conflicting paths. | None |
| JSON Path Query<br>`json-path` | Query properties, array indices and wildcards. Supports $.name, $[0], $['name'] and $[*]; no filters or recursive descent. | JSON path (`path`): text; default `$` |
| JSON Schema Generator<br>`json-schema` | Infer a Draft 2020-12 schema from an example. All observed object properties are required; review it before use. | None |
| JSON Diff<br>`json-diff` | Compare JSON values and produce an RFC 6902 patch from the input to the revised value. Changed arrays are replaced as a whole. | Revised JSON (`revised`): multiline text; default `{}` |
| JSON to TypeScript<br>`json-to-typescript` | Infer a TypeScript type from JSON examples. Arrays become unions of observed element types. | Type name (`type_name`): text; default `RecordData` |
| JSON to CSV<br>`json-to-csv` | Convert an array of objects to a table. Missing values and null become empty cells; nested values become JSON text. | Output delimiter (`output_delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| JSON to SQL INSERT<br>`json-to-sql` | Generate ANSI SQL inserts from an array of objects. Missing values become NULL; nested objects and arrays are rejected. | SQL table name (`table`): text; default `records` |
| CSV Formatter<br>`csv-formatter` | Parse and rewrite a table with consistent quoting and LF line endings. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| CSV Validator<br>`csv-validator` | Validate quoting, equal row lengths and unique, nonempty column names. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| CSV Analyzer<br>`csv-analyzer` | Report row counts, missing cells, distinct values and text lengths by column. No type coercion is applied. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| Missing Value Analyzer<br>`csv-missing` | Count empty and whitespace-only cells by column and list affected data-row numbers. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| CSV Cleaner<br>`csv-cleaner` | Trim cell edges, remove empty rows or remove repeated rows while preserving the first occurrence. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Trim cell edges (`trim`): `Yes` / `No`; default `Yes`<br>Remove empty rows (`empty`): `Yes` / `No`; default `Yes`<br>Remove duplicate rows (`deduplicate`): `Yes` / `No`; default `No` |
| CSV Delimiter Converter<br>`csv-delimiter-converter` | Change a table's delimiter without splitting quoted fields or embedded line breaks. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Output delimiter (`output_delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| CSV to JSON<br>`csv-to-json` | Convert each table row into an object. Cell values remain strings, preserving leading zeroes and identifiers. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma` |
| CSV to TSV<br>`csv-to-tsv` | Convert comma-separated data to tab-separated data with quoted multiline cells preserved. | None |
| TSV to CSV<br>`tsv-to-csv` | Convert tab-separated data to comma-separated data with quoted multiline cells preserved. | None |
| Duplicate Row Finder<br>`csv-duplicates` | Compare complete rows exactly. Choose all duplicate rows, repeated copies, unique rows or a deduplicated table. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Rows to return (`mode`): `All duplicates` / `Repeated copies` / `Unique only` / `Deduplicate`; default `All duplicates` |
| Sort and Filter Data<br>`csv-sort-filter` | Filter one column by a literal substring, then sort as text or exact JSON decimals. Empty column name selects the first column; numeric exponents are limited to ±100,000. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Column name (`column`): text; default empty<br>Keep rows containing (empty keeps all) (`contains`): text; default empty<br>Match case (`case`): `Yes` / `No`; default `Yes`<br>Sort order (`order`): `Original` / `Ascending` / `Descending`; default `Ascending`<br>Compare as (`comparison`): `Text` / `Number`; default `Text` |
| Column Splitter<br>`csv-split-column` | Split a column on a literal separator. The final part retains the remainder; missing parts become empty cells. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Column name (empty selects first) (`column`): text; default empty<br>Split separator (`separator`): text; default ` `<br>Number of parts (2–64) (`parts`): number; default `2` |
| Column Merger<br>`csv-merge-columns` | Join selected columns in the supplied order. Use [] to select the first two columns. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>Column names as a JSON array (`columns`): text; default `[]`<br>Join separator (`separator`): text; default ` `<br>New column name (`name`): text; default `merged`<br>Remove original columns (`remove`): `Yes` / `No`; default `Yes` |
| CSV to SQL INSERT<br>`csv-to-sql` | Generate ANSI SQL inserts with quoted identifiers. Every CSV cell is a text literal, including empty cells. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>SQL table name (`table`): text; default `records` |
| SQL INSERT Generator<br>`sql-insert-generator` | Build ANSI SQL statements from a table with column headers. Strings and identifiers are escaped separately. | Input delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon` / `Pipe`; default `Comma`<br>SQL table name (`table`): text; default `records` |

### Developer (22)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| SQL IN Clause Generator<br>`sql-in-clause` | Build an IN clause from one value per line. Text is SQL-escaped; numeric mode accepts JSON numbers only. | Value type (`kind`): `Text` / `Number`; default `Text` |
| Query String Parser<br>`query-string-parser` | Decode up to 10,000 query pairs without losing duplicate keys or order. Invalid escapes and UTF-8 are rejected; empty segments are ignored. | Plus signs (`plus`): `Form space` / `Literal plus`; default `Form space` |
| Query String Builder<br>`query-string-builder` | Encode a JSON array of string pairs, preserving order and repeated keys. Uses form encoding; up to 10,000 pairs. | Encode spaces (`space`): `Plus` / `Percent-20`; default `Plus`<br>Prefix (`prefix`): `None` / `?`; default `None` |
| URL Parser<br>`url-parser` | Inspect an absolute HTTP(S) URL locally. Rejects credentials, whitespace, backslashes and malformed escapes. Host/path normalize; default ports report null. No address is contacted. | None |
| UTM Link Builder<br>`utm-builder` | Add campaign parameters to an HTTP(S) URL. Keeps unrelated raw query components and fragments. Source, medium and campaign are required; existing lowercase UTM keys are replaced or rejected. | Source (`source`): text; default empty<br>Medium (`medium`): text; default empty<br>Campaign (`campaign`): text; default empty<br>Term (optional) (`term`): text; default empty<br>Content (optional) (`content`): text; default empty<br>Existing UTM values (`existing`): `Replace` / `Error`; default `Replace` |
| UTM Cleaner<br>`utm-cleaner` | Remove only the five standard UTM campaign keys. Keeps other raw query components, duplicate keys, encoding and fragments unchanged. Does not visit the URL. | Key comparison (`case`): `Exact lowercase` / `Ignore case`; default `Exact lowercase` |
| Semantic Version Parser<br>`semver-parser` | Parse a strict major.minor.patch version, with optional prerelease and build metadata. No leading v or surrounding whitespace. | None |
| Semantic Version Calculator<br>`semver-calculator` | Bump a version or compare precedence. Bumps clear prerelease/build metadata; precedence comparisons ignore build metadata. | Operation (`operation`): `Bump major` / `Bump minor` / `Bump patch` / `Compare precedence`; default `Bump patch`<br>Other version (comparison only) (`other`): text; default empty |
| Permission Calculator<br>`chmod-calculator` | Convert the ordinary nine Unix permission bits. Special setuid, setgid and sticky bits are unsupported. Produces text only; never changes a file. | Input format (`format`): `Octal` / `Symbolic`; default `Octal` |
| Conventional Commit Builder<br>`conventional-commit` | Build a commit message without running Git. Trims field edges; rejects control characters and line breaks in the summary. Scope accepts ASCII letters, digits and /._-. | Type (`type`): `feat` / `fix` / `docs` / `style` / `refactor` / `perf` / `test` / `build` / `ci` / `chore` / `revert`; default `fix`<br>Scope (optional) (`scope`): text; default empty<br>Breaking change (`breaking`): `No` / `Yes`; default `No`<br>Body (optional) (`body`): multiline text; default empty<br>Footer (optional) (`footer`): multiline text; default empty |
| Unicode Code Point Converter<br>`code-point-converter` | Convert up to 10,000 Unicode scalar values to U+ tokens or back. Rejects surrogate code points and invalid tokens. | Direction (`direction`): `Text to code points` / `Code points to text`; default `Text to code points` |
| Unicode Inspector<br>`unicode-inspector` | Inspect up to 10,000 Unicode scalars, grapheme count, UTF-8 length and NFC text. Code points reveal invisible characters; this is not a character-name database. | None |
| IPv4 decimal converter<br>`ip-converter` | Convert IPv4 addresses and unsigned 32-bit decimal integers locally. No hostname lookup. | Direction (`mode`): `IPv4 to unsigned decimal` / `Unsigned decimal to IPv4`; default `IPv4 to unsigned decimal` |
| Subnet calculator<br>`subnet-calculator` | Summarize an IPv4 or IPv6 CIDR range without listing addresses. First/last include all addresses, not only usable hosts. | None |
| Mock JSON Generator<br>`mock-json` | Generate an ordered array of synthetic row objects from strict typed descriptors; integers remain exact signed 64-bit values. | Rows (`rows`): integer 1–1000; default `10` |
| Mock CSV Generator<br>`mock-csv` | Generate a header and synthetic rows from the same descriptor schema, preserving column order and quoted embedded newlines. | Rows (`rows`): integer 1–1000; default `10`<br>Delimiter (`delimiter`): `Comma` / `Tab` / `Semicolon`; default `Comma`<br>Null cell text (`null`): text; default empty<br>Spreadsheet formula handling (`formula`): `Prefix formulas` / `Preserve text`; default `Prefix formulas` |
| XML Validator<br>`xml-validator` | Check UTF-8 XML 1.0 syntax and namespaces; report root, element/attribute counts and maximum depth. Reject DTDs; no schema validation or external-resource loading. | None |
| XML Formatter<br>`xml-formatter` | Reindent element-only layout; preserve original markup, mixed-content, CDATA, character-reference and xml:space subtrees. | Indentation (`indent`): `2 spaces` / `4 spaces` / `Tab`; default `2 spaces` |

| IP Range to CIDR<br>`ip-range-to-cidr` | Produce the minimal ascending CIDR cover of an inclusive same-family IPv4/IPv6 range, without enumerating or contacting addresses. | First IP address (`start`): text; default `192.0.2.1`<br>Last IP address (`end`): text; default `192.0.2.6` |
| Subnet Splitter<br>`cidr-splitter` | Split a canonical network into equal-sized child networks. Require zero host bits and no more than 4096 children. | Child prefix length (`prefix`): whole number at least the parent prefix and at most 32/128 for IPv4/IPv6; default `26` |
| IPv6 Inspector<br>`ipv6-calculator` | Show compressed, expanded, exact integer, hexadecimal and reverse-DNS representations; report mapped IPv4 separately. No DNS lookup or routing inference. | None |
| Git Branch Name Generator<br>`git-branch-name` | Convert an ASCII title into a lowercase hyphenated branch name, at most 128 bytes. Reject non-ASCII/empty slugs rather than transliterating; never execute Git. | Branch prefix (`prefix`): `feature` / `fix` / `chore` / `docs` / `refactor` / `test` / `None`; default `feature` |

XML tools accept at most 128 element levels, 20,000 syntax nodes and 20,000
attributes, within the shared input/output limits. Formatting replaces eligible
layout whitespace with LF indentation; use validation when all whitespace must
stay unchanged. It preserves the optional initial BOM and adds no final newline.
See the [XML fixtures](testing/utilities-xml.json) for precise preservation rules.

### Calculators (43)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| Length converter<br>`length-converter` | Convert metric and international customary lengths. | From (`from`): `mm` / `cm` / `m` / `km` / `in` / `ft` / `yd` / `mi` / `nmi`; default `m`<br>To (`to`): `mm` / `cm` / `m` / `km` / `in` / `ft` / `yd` / `mi` / `nmi`; default `ft` |
| Weight converter<br>`weight-converter` | Convert mass using avoirdupois ounces and pounds. | From (`from`): `mg` / `g` / `kg` / `tonne` / `oz` / `lb` / `stone`; default `kg`<br>To (`to`): `mg` / `g` / `kg` / `tonne` / `oz` / `lb` / `stone`; default `lb` |
| Area converter<br>`area-converter` | Convert square units, acres and hectares. | From (`from`): `mm²` / `cm²` / `m²` / `km²` / `in²` / `ft²` / `yd²` / `acre` / `hectare`; default `m²`<br>To (`to`): `mm²` / `cm²` / `m²` / `km²` / `in²` / `ft²` / `yd²` / `acre` / `hectare`; default `ft²` |
| Volume converter<br>`volume-converter` | Convert volumes; US and imperial gallons are distinct. | From (`from`): `mL` / `L` / `m³` / `US fl oz` / `US cup` / `US pint` / `US gallon` / `imperial gallon`; default `L`<br>To (`to`): `mL` / `L` / `m³` / `US fl oz` / `US cup` / `US pint` / `US gallon` / `imperial gallon`; default `US gallon` |
| Speed converter<br>`speed-converter` | Convert speeds including nautical miles per hour. | From (`from`): `m/s` / `km/h` / `mph` / `ft/s` / `knots`; default `km/h`<br>To (`to`): `m/s` / `km/h` / `mph` / `ft/s` / `knots`; default `mph` |
| Data size converter<br>`bytes-converter` | Decimal prefixes use 1000; binary prefixes use 1024. | From (`from`): `bit` / `byte` / `kB` / `MB` / `GB` / `TB` / `KiB` / `MiB` / `GiB` / `TiB`; default `byte`<br>To (`to`): `bit` / `byte` / `kB` / `MB` / `GB` / `TB` / `KiB` / `MiB` / `GiB` / `TiB`; default `KiB` |
| Temperature converter<br>`temperature-converter` | Convert temperatures at or above absolute zero. | From (`from`): `Celsius` / `Fahrenheit` / `Kelvin`; default `Celsius`<br>To (`to`): `Celsius` / `Fahrenheit` / `Kelvin`; default `Fahrenheit` |
| Unit converter<br>`unit-converter` | Convert compatible units of length, mass, area, volume, speed, data, temperature or time. | From (`from`): `mm` / `cm` / `m` / `km` / `in` / `ft` / `yd` / `mi` / `nmi` / `mg` / `g` / `kg` / `tonne` / `oz` / `lb` / `stone` / `mm²` / `cm²` / `m²` / `km²` / `in²` / `ft²` / `yd²` / `acre` / `hectare` / `mL` / `L` / `m³` / `US fl oz` / `US cup` / `US pint` / `US gallon` / `imperial gallon` / `m/s` / `km/h` / `mph` / `ft/s` / `knots` / `bit` / `byte` / `kB` / `MB` / `GB` / `TB` / `KiB` / `MiB` / `GiB` / `TiB` / `Celsius` / `Fahrenheit` / `Kelvin` / `second` / `minute` / `hour` / `day` / `week`; default `m`<br>To (`to`): `mm` / `cm` / `m` / `km` / `in` / `ft` / `yd` / `mi` / `nmi` / `mg` / `g` / `kg` / `tonne` / `oz` / `lb` / `stone` / `mm²` / `cm²` / `m²` / `km²` / `in²` / `ft²` / `yd²` / `acre` / `hectare` / `mL` / `L` / `m³` / `US fl oz` / `US cup` / `US pint` / `US gallon` / `imperial gallon` / `m/s` / `km/h` / `mph` / `ft/s` / `knots` / `bit` / `byte` / `kB` / `MB` / `GB` / `TB` / `KiB` / `MiB` / `GiB` / `TiB` / `Celsius` / `Fahrenheit` / `Kelvin` / `second` / `minute` / `hour` / `day` / `week`; default `cm` |
| Number base converter<br>`number-base-converter` | Convert signed integers between bases 2–36, within 128-bit magnitude. | Input base (`from`): number; default `16`<br>Output base (`to`): number; default `10` |
| Percentage calculator<br>`percentage-calculator` | Calculate a percentage, the percentage represented by a part, or an adjusted value. | Calculation (`operation`): `Percent of value` / `Part as percent` / `Increase by percent` / `Decrease by percent`; default `Percent of value`<br>Percentage or total (`other`): number; default `15` |
| Percentage change<br>`percentage-change` | Calculate (final − initial) / &#124;initial&#124; × 100, using a nonzero initial value. | Final value (`other`): number; default `100` |
| Average and statistics<br>`average-calculator` | Calculate mean, median, range and population/sample standard deviation for up to 10,000 values. | None |
| Weighted average<br>`weighted-average` | Calculate an average using nonnegative weights with a positive total. | Weights in the same order (`weights`): text; default `1, 1` |
| Ratio calculator<br>`ratio-calculator` | Reduce two nonnegative integers to their simplest ratio. | Second integer (`other`): text; default `1080` |
| Aspect ratio calculator<br>`aspect-ratio` | Reduce pixel dimensions and scale proportionally to a new width. | Original height in pixels (`height`): number; default `1080`<br>New width in pixels (`target`): number; default `1280` |
| Resolution calculator<br>`resolution-calculator` | Calculate pixel count, megapixels and uncompressed image storage. | Height in pixels (`height`): number; default `1080`<br>Bytes per pixel (`channels`): `1` / `3` / `4` / `6` / `8`; default `4` |
| DPI and print size<br>`dpi-calculator` | Convert pixel dimensions to physical size at the requested pixel density. | Height in pixels (`height`): number; default `2000`<br>Pixels per inch (`dpi`): number; default `300` |
| GCD and LCM<br>`gcd-lcm` | Find the greatest common divisor and least common multiple of nonnegative integers. | None |
| Fraction calculator<br>`fraction-calculator` | Add, subtract, multiply or divide two signed fractions; reduce the result exactly. | Second fraction (`other`): text; default `1/6`<br>Operation (`operation`): `Add` / `Subtract` / `Multiply` / `Divide`; default `Add` |
| Modulo calculator<br>`modulo-calculator` | Compute a nonnegative Euclidean remainder using a positive divisor. | Positive divisor (`divisor`): text; default `3` |
| Factorial calculator<br>`factorial-calculator` | Calculate n! exactly for integers from 0 through 34. | None |
| Prime number checker<br>`prime-checker` | Test an integer up to 1 trillion by bounded trial division. | None |
| Exponent and root calculator<br>`exponent-calculator` | Calculate real powers or integer roots; non-real results are rejected. | Operation (`operation`): `Power` / `Root`; default `Root`<br>Exponent or root degree (`power`): number; default `3` |
| Logarithm calculator<br>`logarithm-calculator` | Calculate a logarithm of a positive number in a positive base other than 1. | Logarithm base (`base`): number; default `10` |
| Quadratic equation solver<br>`quadratic-solver` | Solve ax² + bx + c = 0, including linear and complex-root cases. | Coefficient b (`b`): number; default `-3`<br>Coefficient c (`c`): number; default `2` |
| Proportion calculator<br>`proportion-calculator` | Solve a / b = c / x for x, with nonzero a and b. | b (`b`): number; default `3`<br>c (`c`): number; default `4` |
| Roman numeral converter<br>`roman-numerals` | Convert canonical Roman numerals and integers from 1 to 3999. | None |
| Date difference<br>`date-difference` | Count calendar days between Gregorian dates; the end is excluded. | End date YYYY-MM-DD (`end`): text; default `2026-12-31` |
| Add or subtract days<br>`add-days` | Shift a Gregorian date by a signed number of calendar days. | Days to add (negative to subtract) (`days`): number; default `7` |
| Working days calculator<br>`working-days` | Count Monday–Friday dates from start inclusive to end exclusive. Public holidays are not removed. | End date YYYY-MM-DD (`end`): text; default `2026-12-31` |
| ISO week number<br>`week-number` | Find the ISO week-year and Monday-based week number. | None |
| Unix timestamp<br>`unix-timestamp` | Convert Unix seconds and UTC dates. Leap seconds and local time zones are not used. | Direction (`mode`): `Seconds to UTC` / `UTC to seconds`; default `Seconds to UTC` |
| UTC date formatter<br>`iso-8601-formatter` | Format a date or UTC date-time as YYYY-MM-DDTHH:MM:SSZ. Input offsets are not accepted. | None |
| Duration calculator<br>`duration-calculator` | Add or subtract signed durations in hours:minutes:seconds. | Second duration (`other`): text; default `00:45:00`<br>Operation (`operation`): `Add` / `Subtract`; default `Add` |
| Random integer generator<br>`random-number` | Generate unbiased signed 64-bit integers with inclusive bounds and OS randomness. Repeated values are allowed. | Minimum (inclusive) (`minimum`): number; default `1`<br>Maximum (inclusive) (`maximum`): number; default `100`<br>Number of results (1–1,000) (`count`): number; default `1` |
| Dice and coin roller<br>`dice-roller` | Roll fair dice or flip coins using OS randomness. Dice allow 2–1,000,000 sides; the sides field is ignored for coins. | Roll (`mode`): `Dice` / `Coin`; default `Dice`<br>Sides per die (`sides`): number; default `6`<br>Number of results (1–1,000) (`count`): number; default `1` |
| Percentile Calculator<br>`percentile-calculator` | Find a percentile using linear type-7 interpolation at (n−1)p, or nearest rank ceil(np). At 0%/100%, return the minimum/maximum. Invalid values are never skipped. | Percentile (0–100) (`percentile`): number; default `50`<br>Quantile method (`method`): `Linear (type 7)` / `Nearest rank`; default `Linear (type 7)`<br>Blank fields (`missing`): `Reject blanks` / `Skip blank fields`; default `Reject blanks` |
| Standard Deviation Calculator<br>`standard-deviation` | Calculate population deviation (divide by n) or sample deviation (divide by n−1) with centered, scaled arithmetic. Sample deviation requires two observations. | Deviation basis (`basis`): `Population` / `Sample`; default `Population`<br>Blank fields (`missing`): `Reject blanks` / `Skip blank fields`; default `Reject blanks` |
| Statistics Calculator<br>`statistics-calculator` | Summarize count, sum, mean, median, quartiles, range, modes, variance and deviation. Median averages the middle pair; the selected quantile method applies to quartiles. Singleton sample statistics are null. Overflow and variance underflow produce explicit errors. | Quantile method (`method`): `Linear (type 7)` / `Nearest rank`; default `Linear (type 7)`<br>Blank fields (`missing`): `Reject blanks` / `Skip blank fields`; default `Reject blanks` |

| Number to Words<br>`number-to-words` | Write a signed i64 integer in English short-scale words, preserving a minus sign as “minus”. British style adds “and” within hundreds and before a final sub-100 group. | English style (`style`): `American` / `British`; default `American` |
| Electricity Cost Calculator<br>`electricity-cost-calculator` | Constant-load kWh = watts × daily hours × days / 1000; multiply exact energy by the supplied tariff for cost. No fixed charges or inferred tariffs. | Power in watts (`watts`): default `1500`<br>Hours per day (`hours`): default `2.5`<br>Number of days (`days`): default `30`<br>Price per kWh (`price`): default `0.20` |
| Fuel Cost Calculator<br>`fuel-cost-calculator` | Calculate litres using L/100 km or km/L, then multiply the exact amount by the supplied price. | Distance in kilometres (`distance`): default `350`<br>Consumption or efficiency (`efficiency`): default `6.8`<br>Consumption unit (`basis`): `Litres per 100 km` / `Kilometres per litre`; default `Litres per 100 km`<br>Price per litre (`price`): default `1.75` |
| Running Pace Calculator<br>`pace-calculator` | Pace = elapsed time / distance; speed = distance / elapsed hours. Unit selection reinterprets the distance rather than converting it. | Elapsed time (`duration`): H:MM:SS; default `0:25:00`<br>Distance (`distance`): default `5`<br>Distance unit (`unit`): `Kilometres` / `Miles`; default `Kilometres` |

### Design (14)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| Color values<br>`color-tools` | Convert an opaque HEX color to RGB, HSL, HSV and relative luminance. | None |
| Contrast checker<br>`contrast-checker` | Check two opaque sRGB colors against WCAG 2.2 text contrast thresholds. | Background HEX (`background`): text; default `#ffffff` |
| Pixels and rem converter<br>`px-to-rem` | Convert pixels and rem/em using an explicit reference font size. | Reference font size (px) (`root`): number; default `16`<br>Direction (`mode`): `px to rem/em` / `rem/em to px`; default `px to rem/em` |
| Viewport unit calculator<br>`viewport-calculator` | Convert pixels and vw/vh/vmin/vmax using supplied viewport dimensions. | Viewport width (px) (`width`): number; default `1440`<br>Viewport height (px) (`height`): number; default `900`<br>Viewport unit (`unit`): `vw` / `vh` / `vmin` / `vmax`; default `vw`<br>Direction (`mode`): `px to viewport` / `viewport to px`; default `px to viewport` |
| 8-pixel grid calculator<br>`grid-calculator` | Find the nearest lower, upper and rounded 8-pixel grid values. | None |
| Spacing scale<br>`spacing-calculator` | Generate a linear spacing scale from a positive base unit. | Number of steps (1–24) (`steps`): number; default `12` |
| Type scale<br>`type-scale` | Generate a modular typography scale above and below a base size. | Scale ratio (>1) (`ratio`): number; default `1.25`<br>Steps each side (1–12) (`steps`): number; default `5` |
| Golden ratio calculator<br>`golden-ratio` | Split a positive total into lengths whose ratio is φ. | None |
| CSS clamp generator<br>`clamp-generator` | Generate a fluid font-size between two viewport widths. Sizes are converted to rem. | Maximum size (px) (`max`): number; default `32`<br>Minimum viewport (px) (`min_width`): number; default `320`<br>Maximum viewport (px) (`max_width`): number; default `1280`<br>Root font size (px) (`root`): number; default `16` |
| Responsive font calculator<br>`responsive-font-calculator` | Generate fluid font-size CSS and calculate sizes at five viewport widths. | Maximum size (px) (`max`): number; default `32`<br>Minimum viewport (px) (`min_width`): number; default `320`<br>Maximum viewport (px) (`max_width`): number; default `1280`<br>Root font size (px) (`root`): number; default `16` |
| Border radius CSS<br>`border-radius` | Generate four-corner border-radius CSS in pixels. | Top-right radius (px) (`top_right`): number; default `8`<br>Bottom-right radius (px) (`bottom_right`): number; default `8`<br>Bottom-left radius (px) (`bottom_left`): number; default `8` |
| Box shadow CSS<br>`css-shadow` | Generate a CSS box shadow with offsets, blur, spread and an opaque HEX color. | Vertical offset (px) (`y`): number; default `4`<br>Blur radius (px) (`blur`): number; default `12`<br>Spread (px) (`spread`): number; default `0`<br>Shadow HEX color (`color`): text; default `#777777`<br>Placement (`inset`): `Outside` / `Inset`; default `Outside` |
| Text shadow CSS<br>`text-shadow-generator` | Generate CSS text-shadow from offsets, blur and an opaque HEX color. | Vertical offset (px) (`y`): number; default `1`<br>Blur radius (px) (`blur`): number; default `2`<br>Shadow HEX color (`color`): text; default `#777777` |
| Linear gradient CSS<br>`gradient-generator` | Generate a two-color CSS linear gradient from opaque HEX colors. | End color HEX (`end`): text; default `#eeeeee`<br>Angle (degrees) (`angle`): number; default `90` |

### Security (15)

| Tool / ID | Operation | Options |
| --- | --- | --- |
| Text Hash<br>`hash-generator` | Hash the exact UTF-8 input. SHA-1 is offered only for legacy checksums, not security-sensitive uses. | Algorithm (`algorithm`): `SHA-256` / `SHA-384` / `SHA-512` / `SHA-1 (legacy)`; default `SHA-256` |
| JWT Decoder<br>`jwt-decoder` | Decode a three-part JWT header and payload locally. Decoding does not verify its signature or establish trust. | None |
| JWT Signer<br>`jwt-generator` | Sign JSON claims with HS256, HS384 or HS512. Use a random key at least as long as the hash output; claims are not encrypted. | HMAC algorithm (`algorithm`): `HS256` / `HS384` / `HS512`; default `HS256`<br>Key encoding (`key_format`): `Base64` / `UTF-8` / `Hex`; default `Base64`<br>Secret key (`key`): masked secret; default empty |
| JWT Inspector<br>`jwt-inspect` | Verify a pinned HMAC algorithm and inspect expiry, not-before, issuer and audience separately. This is not an authentication decision. | HMAC algorithm (`algorithm`): `HS256` / `HS384` / `HS512`; default `HS256`<br>Key encoding (`key_format`): `Base64` / `UTF-8` / `Hex`; default `Base64`<br>Secret key (`key`): masked secret; default empty<br>Unix seconds (blank uses current time) (`time`): number; default empty<br>Expected issuer (optional) (`issuer`): text; default empty<br>Expected audience (optional) (`audience`): text; default empty |
| UUID Generator<br>`uuid-generator` | Generate random version-4 UUIDs using operating-system entropy. | Number to generate (`count`): number; default `1` |
| One-Time Code<br>`totp-generator` | Generate an RFC 6238 TOTP code from a Base32 secret. The result is a snapshot; run again for a new time window. | Base32 secret (at least 16 decoded bytes) (`secret`): masked secret; default empty<br>HMAC hash (`algorithm`): `SHA-1` / `SHA-256` / `SHA-512`; default `SHA-1`<br>Code digits (`digits`): `6` / `7` / `8`; default `6`<br>Time step in seconds (`period`): number; default `30`<br>Unix seconds (blank uses current time) (`time`): number; default empty |
| Password Generator<br>`password-generator` | Generate passwords by uniformly sampling your selected alphabet. Character classes are allowed, not guaranteed in every result. | Characters per result (`length`): number; default `24`<br>Number to generate (`count`): number; default `1`<br>Characters (`alphabet`): `Letters, digits & symbols` / `Letters & digits` / `Unambiguous`; default `Letters, digits & symbols` |
| PIN Generator<br>`pin-generator` | Generate unbiased numeric PINs. Leading zeros are preserved. | Digits per PIN (`length`): number; default `6`<br>Number to generate (`count`): number; default `1` |
| Random Base64<br>`random-base64` | Encode fresh operating-system random bytes as padded Base64. | Random bytes per result (`bytes`): number; default `32`<br>Number to generate (`count`): number; default `1` |
| Random Hex<br>`random-hex` | Encode fresh operating-system random bytes as lowercase hexadecimal. | Random bytes per result (`bytes`): number; default `32`<br>Number to generate (`count`): number; default `1` |
| Random String<br>`random-string` | Generate strings with unbiased sampling from distinct characters in your alphabet. Control characters are rejected. | Characters per result (`length`): number; default `24`<br>Number to generate (`count`): number; default `1`<br>Allowed characters (`alphabet`): text; default `ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789` |
| Secret Key Generator<br>`secret-generator` | Generate a cryptographic key from 16–4096 random bytes. Use 32 bytes and Base64 for Encrypt Text. | Random bytes per result (`bytes`): number; default `32`<br>Number to generate (`count`): number; default `1`<br>Encoding (`encoding`): `Base64` / `Base64URL` / `Hex`; default `Base64` |
| Redact Text<br>`text-redactor` | Replace exact terms or matching patterns in text. Review the output: this is not a document/PDF redaction tool or a guarantee that all personal data was found. | Match (`mode`): `Literal terms` / `Regex pattern` / `Email addresses`; default `Literal terms`<br>Terms (one per line) or regex pattern (`pattern`): multiline text; default empty<br>Comparison (`case`): `Case-sensitive` / `Ignore case`; default `Case-sensitive`<br>Replacement (`replacement`): text; default `[REDACTED]` |
| Encrypt Text<br>`encrypt-text` | Encrypt up to 750 KiB of UTF-8 text with AES-256-GCM and a fresh random nonce. Keep your separate 32-byte key; the versioned envelope contains no recovery key. | 32-byte key encoded as Base64 (`key`): masked secret; default empty |
| Decrypt Text<br>`decrypt-text` | Authenticate and decrypt a Polymath AES-256-GCM v1 envelope. Any wrong key or modified envelope is rejected. | 32-byte key encoded as Base64 (`key`): masked secret; default empty |

### Business (10)

These calculators use labelled numeric options and do not require primary text
input. Amounts are nonnegative decimal strings with at most two fractional
digits and a maximum of 1 trillion currency units. Use one common currency.
Arithmetic uses checked integers; monetary totals round half away from zero to
two decimal places, while unit prices, CPC/CPM and percentages display four.
No currency conversion, tax rules or fees are inferred. Rates allow four
fractional digits; discount, tip and commission range from 0–100%, markup from
0–10000%. Signs, grouping separators and exponents are rejected.

| Tool / ID | Operation | Options |
| --- | --- | --- |
| Discount Calculator<br>`discount-calculator` | Savings = price × rate / 100, rounded to cents; final price = price − savings. | Original price (`price`): amount; default `100.00`<br>Discount (`rate`): percent; default `20` |
| Tip Calculator<br>`tip-calculator` | Tip = bill × rate / 100, rounded to cents; total = bill + tip. | Bill amount (`bill`): amount; default `100.00`<br>Tip (`rate`): percent; default `15` |
| Split Bill Calculator<br>`split-bill` | Allocate whole cents with exact conservation; the first remainder people pay one extra cent. | Total to split (`total`): amount; default `100.00`<br>Number of people (`people`): integer 1–1000000; default `3` |
| Unit Price Comparison<br>`unit-price` | Compare price/quantity using exact fractions before rounding. Both quantities must use the same unit. | Price A (`price_a`): amount; default `10.00`<br>Quantity A (`quantity_a`): positive decimal; default `2`<br>Price B (`price_b`): amount; default `12.00`<br>Quantity B (`quantity_b`): positive decimal; default `3`; quantities allow four fractional digits and maximum 1 billion |
| Commission Calculator<br>`commission-calculator` | Compute one flat commission and the amount remaining from sales. | Sales amount (`sales`): amount; default `1000.00`<br>Commission (`rate`): percent; default `5` |
| Markup Calculator<br>`markup-calculator` | Add a percentage of cost to find selling price; markup uses cost as its denominator. | Cost (`cost`): amount; default `80.00`<br>Markup on cost (`rate`): percent; default `25` |
| Profit Margin Calculator<br>`profit-margin` | Profit = revenue − cost; margin divides profit by revenue, markup divides by cost. Zero-denominator percentages are JSON null. | Revenue (`revenue`): amount; default `100.00`<br>Cost (`cost`): amount; default `80.00` |
| Break-even Calculator<br>`break-even-calculator` | Whole units = ceiling(fixed cost / (price − variable cost)); contribution must be positive. Report revenue and surplus at that quantity. | Fixed cost (`fixed`): amount; default `1000.00`<br>Selling price per unit (`price`): amount; default `25.00`<br>Variable cost per unit (`variable`): amount; default `10.00` |
| Cost per Click Calculator<br>`cpc-calculator` | CPC = spend / clicks. | Campaign spend (`spend`): amount; default `125.00`<br>Clicks (`clicks`): integer 1–1000000000000; default `200` |
| Cost per Thousand Impressions<br>`cpm-calculator` | CPM = spend × 1000 / impressions. | Campaign spend (`spend`): amount; default `125.00`<br>Impressions (`impressions`): integer 1–1000000000000; default `50000` |

### Business source candidates (7; acceptance pending)

These seven tools produce JSON with the formula, assumptions and rounding used.
They require labelled options and reject nonblank primary text input. Each field
is limited to 64 UTF-8 bytes; output is at most 16 KiB. Amount inputs are
nonnegative decimals up to 1 trillion currency units with at most two decimal
places. Counts are integers from 0 to 1 trillion, with strictly positive
denominators. Hours/week accept 0.01–168 with two decimal places; weeks/year are
integers 1–52; billable share accepts 0.01–100% with two decimal places. Signs,
grouping separators and exponents are rejected.

Calculations use checked integer arithmetic and retain unrounded intermediates.
Displayed amounts have two decimal places, percentages four, and ratios and
annual billable hours six; rounding is half away from zero, except that the
required freelance hourly rate rounds upward to the next cent. Use one currency
and a matching measurement period. Taxes, fees, exchange rates, inflation,
overtime premiums and market demand are not inferred.

| Tool / ID | Formula and interpretation | Options / defaults |
| --- | --- | --- |
| Conversion Rate Calculator<br>`conversion-rate` | Unique converted visitors ÷ unique visitors × 100. Converted visitors cannot exceed visitors; count each person once. | `converted=25`, `visitors=1000`; visitors must be positive |
| Click-through Rate Calculator<br>`ctr-calculator` | Counted clicks ÷ impressions × 100. Repeated clicks may produce more than 100%; this is not a unique-user probability. | `clicks=50`, `impressions=10000`; impressions must be positive |
| Freelance Rate Calculator<br>`freelance-rate-calculator` | Billable hours/year = hours × weeks × billable% ÷ 100. Required hourly rate = (income target + business costs) ÷ billable hours, rounded upward to cents. | `income=60000.00`, `costs=12000.00`, `hours=40`, `weeks=48`, `billable=75` |
| Hourly and Annual Pay Calculator<br>`salary-calculator` | Annual = hourly × hours × weeks; hourly = annual ÷ (hours × weeks); monthly = annual ÷ 12; weekly = annual ÷ supplied paid weeks. Gross pay only. | `amount=25.00`, `basis=Hourly` or `Annual`, `hours=40`, `weeks=52` |
| Revenue Calculator<br>`revenue-calculator` | Unit price × whole units sold; gross revenue, not profit. | `price=19.99`, `units=250` |
| Return on Ad Spend<br>`roas-calculator` | Attributable revenue ÷ ad spend; also reports the multiple × 100 as a percentage. Costs are not subtracted. | `revenue=10000.00`, `spend=2500.00`; spend must be positive |
| Return on Investment<br>`roi-calculator` | (Final total value including returned principal − initial cost) ÷ initial cost × 100. Losses are negative; return is not annualized. | `value=12500.00`, `cost=10000.00`; cost must be positive |

## Executable examples and validation

The [tool tracker](TOOLS_PROGRESS.md) records source and validation status. Shared
fixtures cover [Text/Security](testing/utilities-text-security.json),
[Data](testing/utilities-data.json), [Calculators/Design](testing/utilities-numbers.json),
[Developer](testing/utilities-developer.json), [IP/random](testing/utilities-network-random.json),
[Statistics](testing/utilities-statistics.json), [Business](testing/utilities-business.json),
[Unicode presentation](testing/utilities-text-extra.json),
[Mock data](testing/utilities-mock-data.json), [XML](testing/utilities-xml.json),
[Everyday arithmetic](testing/utilities-everyday-numbers.json) and
[IP/branch tools](testing/utilities-network-extra.json). All twelve fixture catalogues
passed baseline core acceptance; the [receipt](testing/utilities-validation.md) records that run.
The expanded source adds [Design](testing/utilities-design-generators.json),
[text codecs](testing/utilities-text-codecs.json) and
[Business metrics](testing/utilities-business-metrics.json), bringing the shared
fixture set to 15 catalogues. Their source/candidate checks are recorded separately above.
The [native receipt](testing/utilities-native-receipt.json) covers representative
macOS mobile-preview forms and exact synthetic UUID copying with conceal metadata.
The [file-panel receipt](testing/utilities-files-native-receipt.json) records
real import, cancellation, export and reopening on that 188-tool build. These
receipts do not establish all-form coverage, native acceptance of the expanded
198-tool build, third-party clipboard behavior or packaged Android behavior.

## Maintaining this guide

The [user decision snapshot](tool-scope/user-choices.json) controls tool scope.
The filtered registry in [`crates/local-tools`](../crates/local-tools/src/lib.rs)
controls app availability; [`src/utilities.rs`](../src/utilities.rs) owns session and UI
limits. Update this catalogue, counts and platform status when adding tools.
Count distinct registered IDs against the reference inventory, rather than
subtracting every new internal helper from 548. Record targeted core tests,
native interaction checks and Android import/export evidence separately before
claiming a delivered release supports the new batch.
