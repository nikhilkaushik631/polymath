# Tool implementation and test progress

## Current scope: user decisions

The [13 December 2026 user snapshot](tool-scope/user-choices.json) supersedes the
all-548 implementation plan: **341 reject, 10 keep, 197 pending**. Rejected tools
are removed from dedicated entry points and direct selection. Reuse existing
features for kept tools and implement only verified gaps. **Do not implement new
pending tools.** Existing pending entries remain available until reviewed.

| Source surface | Removed / previous entries | Remaining |
| --- | ---: | ---: |
| Utilities | 220 / 291 | 71 |
| Images tools | 14 / 41 | 27 |
| Media tools | 15 / 36 | 21 |
| PDF task directory | 8 / 23 | 15, including 13 runnable |
| Business generators | 9 / 10 | 1 |

Shared Reader/editor operations, file-format support, existing user documents and
undo remain available. Opening a saved business draft is intentionally preserved;
creating a rejected generator through its dedicated entry is blocked. These
source counts are verified by 273 retained runtime cases, 469 rejected-route
checks and 12 focused component tests. The emitted executable passes strict
signature verification; Cargo stopped at the storage reserve. This is not a
completed full build or new installer delivery. See [current validation](tool-scope/VALIDATION.md).
See [scope rules and the ten kept tools](tool-scope/README.md).

## Historical implementation and validation records

The following batch narratives, counts, test receipts and per-tool ledger describe
the earlier source snapshots. They are retained for provenance, not current menu
availability or authorization to continue every planned tool. In particular,
**202/548 is a historical acceptance baseline**, not the reduced-scope target.
The decision snapshot above takes precedence over older “planned” or “remaining”
instructions below. Historical validation does not verify the scope changes.


Four [icon workspaces](ICON_TOOLS.md) are registered under **Utilities → Images**: Favicon Generator, Image to ICO, Letter or Emoji Favicon and App Icon Generator. Current source contains **291 Utilities**, including **93 additional source candidates**, with **1,308 positives in 33 catalogues**. The [icon verification record](testing/icon-tools-validation.json) separates core, worker, controller, decoder and isolated API and actual-app runtime evidence from native/release acceptance. The first combined-app catalogue run passed the preceding 1,298 cases, then exposed an icon worker protocol incompatibility. The corrected protocol passes 13 focused worker tests; the corrected 291-tool development build succeeds, its signature verifies, and all 1,308 runtime cases pass. Native workflow checks and release acceptance remain pending. The accepted **202/548** baseline and delivered installer are unchanged.

The preceding four [SVG workspaces](SVG_WORKSPACES.md) brought the registry to **287 Utilities**, with **1,298 positives in 32 catalogues**: Viewer, Inspector, Optimizer and SVG to PNG. Production core/worker tests, combined-app/test-target compilation, 54 controller/component tests, four reviewed ready-state captures, twelve independent API examples and the actual child-process PNG save path pass. Shared Utilities pass 357 unit and 51 integration tests. All **1,298 cases passed through the actual Mac executable**, including twelve SVG cases. Cargo stopped at the storage reserve after linking; the emitted executable passed signature verification, but this is not a successful full build or package receipt. Native dialog/clipboard checks, full-app test-suite execution and release acceptance remain pending. See [production evidence](testing/svg-workspaces-validation.json); earlier [prototype evidence](testing/svg-workspaces-prototype-validation.json) remains historical. The accepted **202/548** baseline and delivered installer are unchanged.

The preceding generated-assets snapshot contained **283 tools**, with **1,286 positives in 31 catalogues**. Three [generated asset workspaces](GENERATED_ASSETS.md) now have production implementations: CSS grain, backgrounds/textures and placeholder images. The core passes 20 tests; shared tools pass 355 unit tests, four asset integration tests and the catalogue-coverage check. Production host/components pass 26 tests, plus the final source-pane regression; 128 component states were reviewed, including four corrected source captures. Combined-app compilation and library test type-checking pass. Full-app test execution, native Copy/Save, signed runtime and release acceptance remain pending; [validation](testing/generated-assets-validation.json) records the separate repository-wide check failures. The accepted **202/548** release baseline and delivered installer are unchanged.

The [HTTP Client and cURL Converter](REQUEST_WORKSPACES.md) bring source registrations to **280** and the corpus to **1,260 positives in 30 catalogues**. All 1,260 cases passed on the signed **0.9.4, build 72** development candidate, executable SHA-256 `802fab0d1dc79a6036eb1aef88bef8075c444ff75be5477fae715be930df5a4d`; see the [signed-runtime receipt](testing/request-workspaces-receipts/signed-runtime.json). Core and transport checks, 25 request tests, four integrated workflow tests and final source verification pass. Eight final desktop/narrow light/dark captures were reviewed. Native request checks remain pending, and the delivered DMG is unchanged. The earlier reset/repaint race after 1,208 passing runtime cases is fixed; its failure receipts remain preserved. Superseded development bundles were retired for storage. The accepted release baseline remains **202/548**.

Native File Hash and File Compare passed seven scoped Copy/Save/cancellation checks on the signed candidate; [receipt](testing/file-tools-receipts/native-hash-compare.json). Folder, Hex, ZIP, file-list paste and retention checks remain pending. The latest folder attempt produced correct totals on retry but stopped at an offscreen test-window input guard; the harness now sets and verifies a bounded initial viewport. An earlier transient analysis error remains unresolved.

Six preceding [file workspaces](FILE_WORKSPACES.md) brought the source registry to **278 Utilities**, with **1,206 bounded positive cases in 29 catalogues**. Production file-core/shared-tool tests passed (29 + 351), app integration compiled and 67 focused app tests passed. The narrow Hash scroll defect and reset-cleanup race are corrected. Five full-app workspace tests, eight dashboard tests, 48 reviewed captures and all 1,206 signed-runtime cases pass. Native OS workflow and release acceptance remain pending. That signed development snapshot contained **278 tools**; the accepted baseline stays **202/548**. See [file validation](testing/file-tools-validation.json).

Five preceding [time workspaces](TIME_WORKSPACES.md) brought the source registry to
**272 Utilities**, with **1,185 positive cases in 28 catalogues**. The focused
core integration passed all four tests after a documented correction to the
fixture projection (original expected values unchanged). Four focused host tests,
thirteen component tests and 48 final visual states passed. That signed development
snapshot contained **272 tools**; all 1,185 runtime cases passed. All 26 scoped native calculation, Copy/Save/cancel, navigation and timing checks passed. Release delivery remains pending. See [time validation](testing/time-workspaces-validation.json).
The accepted baseline remains **202/548**.

Four [YAML/JSON and SQL routes](STRUCTURED_FORMATTERS.md) brought the preceding source
registry to **267 Utilities**, with **1,057 positive cases in 27 catalogues**.
The core passed 319 unit tests and all 124 positive/27 rejection fixtures.
The app passed 46 UI tests and review of 80 visual states. The signed development
candidate passed **1,057 runtime cases across 267 Utilities**, plus **24 focused
native Open/Copy/Save/cancel/reopen checks** across scoped runs. Earlier test-locator
failures remain recorded. Release gates are tracked in the [validation record](testing/structured-formatters-validation.json).
The accepted baseline remains **202/548**.

Four [HTML/CSS formatter/minifier routes](MARKUP_FORMATTERS.md) are now registered,
bringing that preceding source snapshot to **263 Utilities**. The signed development app includes
these tools. Core, component, 52 visual-state checks and all 933 signed-app runtime cases
passed, along with all 24 focused native Open/Copy/Save/cancel/reopen checks. Release verification remains pending.

The preceding source adds [identifier, regex and timestamp workspaces](DEVELOPER_IDS_TIME.md).
That earlier registry had **259 IDs**, with **820 positive cases in 25 catalogues**.
The signed development candidate passed all 820 runtime cases, 266 core unit
tests, nine focused UI tests, seven shared-state regressions and scoped review
of 52 visual states. Actual regex timeout, child cleanup and recovery passed.
See the [verification record](testing/developer-ids-time-validation.json).
Native file-picker checks and release installer delivery remain pending. The
accepted baseline stays **202/548**.

The preceding source batch added three [Developer workflows](DEVELOPER_WORKFLOWS.md):
Git command reference, Gitignore generator and Cron helper. That registry had
**256 IDs**, with **695 positive cases in 24 catalogues**. All 695 cases passed
on the signed development candidate, together with focused native editing, copy,
save and reopen checks. See the [verification record](testing/developer-workflows-validation.json);
DMG acceptance remains pending and the accepted baseline stays **202/548**.

The QR scanner is a new source candidate: **253 Utilities IDs, 23 catalogues and
620 positive cases**. Image, explicit paste and camera controls use a dedicated
workspace. The signed Mac development candidate passed all 620 runtime cases,
focused native import/copy/cancel checks, reviewed component UI states and the
final source check. Physical-camera and release-DMG acceptance remain pending.
See [QR scanner](QR_SCANNER.md). The accepted baseline stays **202/548**.

The preceding six QR/barcode candidates extended Utilities to **252 registered IDs**.
They cover eight QR payload modes and five linear barcode formats, with dedicated
previews and SVG/PNG exports. That source catalogue had **605 cases in 22 sets**.
See [Code generators](CODE_GENERATORS.md) and their [contract](testing/code-generators-contract.md).
Core, UI, native exports and independent saved-file scans passed on the signed
Mac development candidate; see the [verification record](testing/code-generators-validation.json).
Release DMG and other-platform checks remain separate. The accepted baseline remains 202/548.

The preceding four Developer references extended Utilities to **246 registered IDs**:
ASCII Table, HTTP Status Codes, HTTP Headers Reference and MIME Type Lookup.
Their [contract](testing/developer-reference-contract.md) records observed controls,
original implementation choices and precise file-inspection limits. That source
catalogue had **553 cases in 21 sets**; source registrations do not change the
202/548 acceptance baseline. The signed development candidate passed all 553 runtime
cases, 231 core unit tests, 20 integration tests and 16 focused host tests. All four
native search/copy/save/reopen workflows passed; light/dark forms were reviewed. See
[Developer references](DEVELOPER_REFERENCES.md) and the
[verification receipt](testing/developer-references-validation.json).

The new [Business documents workspace](BUSINESS_DOCUMENTS.md) has ten source
document types with shared native editing, separate drafts, exact decimal
calculation, actual PDF page preview and a Writer/PDF adapter. Its original
grouped chooser shares Polymath's native typography, controls and focus states.
It does **not** add ten accepted IDs or
change the Utilities registration count. Core checks cover 49 independent Decimal
cases; [workflow validation](testing/business-documents-validation.md) tracks
component, export and remaining native/release gates separately.

This tracker covers **548 distinct tool IDs** from the existing
[reference inventory](research/jellykit/catalogue.json), with its
[source baseline](research/jellykit/source-baseline.json). It is updated from the
current egui source, not a list of delivered installer/APK capabilities.

The current Images workspace adds **41 image-task presets** in a separate native
library: conversion, transformations, 19 effects and inspection. The latest nine
add Sepia, Duotone, Colorize, Gamma, Hue shift, Vignette, Film grain, Pencil sketch
and Halftone. Original Polymath controls, typography and Original/Result previews
follow the existing workspace design; color fields support typed hex values and
a bounded picker with Done/Escape.

The current source passes 54 focused tests and 58 reviewed GPU captures; the
signature-verified linked Mac candidate passes 181 running-app cases across all
41 routes and 106 independent pixel/export fixtures. Cargo stopped at its disk
reserve after linking; packaging and native input acceptance remain pending.
See the [current image validation](testing/image-tonal-validation.json) and
[tonal/artistic formulas](testing/image-tonal-contract.md). These are source
candidates, not additions to the accepted count. The earlier
[32-task spatial receipt](testing/image-spatial-validation.json) records 42 tests,
64 form/profile cases, 52 pixel/export cases and 30 reviewed captures.
The [27-task native receipt](testing/image-effects-validation.json) records its
separate 61 running-app checks. Earlier receipts do not verify newer source.
[Image tools contracts](testing/image-tools-contract.md) retain reference-specific
gaps. GIF/SVG input, non-ASCII watermark text, Android provider integration and
final signed installer acceptance remain outside these image batches.

The initial [Media tools library](MEDIA_TOOLS.md) implements seven dedicated desktop
forms beside the preserved Video timeline. Source includes direct trim, true audio
removal, WAV/M4A extraction, audio ranges/fades/gain/channels, ordered joins with
gaps or crossfades, metadata and frame/waveform previews. Component verification
passed 21 tests, 45 actual jobs and 80 reviewed GPU captures; all seven running-app
export workflows and silent playback/cancellation passed. Both final host light/dark
captures were reviewed after correcting the mode-bar background. Cargo stopped at
its disk reserve after linking; the signed linked candidate was tested. See the
[scoped receipt](testing/media-tools-validation.json).
These seven IDs remain outside the accepted baseline; no package has been replaced.

Eight further audio source candidates extend that same library: fades, channel
routing, audio inspection, waveform PNGs, WAV precision/resampling, speed, tempo
and pitch. Their [contract](testing/audio-tools-contract.md),
[observed controls](testing/audio-tools-reference-options.json) and
[independent fixture plan](testing/audio-tools-independent-fixtures.md) keep
implementation and acceptance separate. The [current validation](testing/audio-tools-validation.json)
passed 33 component tests, 45 baseline media jobs and 52 additional audio jobs.
Visual review covers 59 desktop and 59 narrow states plus both library dashboards;
all 15 running-app exports, inspector PNG output, silent playback/cancellation and
Reader transitions passed. Quick verification passed. Cargo stopped at its disk
reserve after linking; the strictly verified signed executable was tested separately.
Native mouse/picker, listening-quality and packaged-release gates remain pending;
accepted IDs and installed packages are unchanged.

The preceding eight Video candidates extended the Media library to 23 source tasks: resize,
crop, rotate, speed, conversion, compression, frame archives and thumbnail sheets.
The original native forms share typed transforms, source/result previews and
progressive controls. [Contracts](testing/video-tools-contract.md),
[observed controls](testing/video-tools-reference-options.json) and the
[independent fixture plan](testing/video-tools-independent-fixtures.md) describe
coverage. The preceding [engine and native validation](testing/video-tools-validation.json)
passed 48 component tests, 178 independent jobs and 23 running-app workflows.
The newer [density pass](testing/media-density-validation.json) passes 53
component tests, 308 rendered states and quick verification, reusing unchanged
engine output evidence by exact hashes. Source rows and footers are compact;
transform preview controls sit beside the comparison. Three bounded Mac links
stopped at storage reserves, and their partial executables were retired. Native
layout verification, physical input/listening and release gates remain pending.
The accepted baseline and installed packages are unchanged.

Seven Audio analysis/generator candidates now extend the source library to 30:
normalize, spectrogram, tone, binaural, keypad, sweep and metronome tools.
The [control inventory](testing/audio-generators-reference-options.json),
[numerical contract](testing/audio-lab-contract.md) and
[validation](testing/audio-lab-validation.json) distinguish original signal choices
from observed capabilities. 66 component tests and 107 new independent output
cases passed; all 178 earlier Media output cases reran successfully. The real
300-second synthesis benchmark passed in about 1.29 seconds. Final UI verification
reran 66 tests and 388 captures; both desktop and narrow reviews passed with
documented limitations. A single-threaded LLD Mac link also hit the disk reserve;
its incomplete executable was retired. Current running-app/package acceptance
remains pending; the accepted-tool baseline is unchanged.

Three more Media candidates extend the source library to 33: `reverse-audio`,
`remove-silence` and `noise-generator`. The [original signal contract](testing/audio-finish-contract.md)
fixes frame/channel preservation, silence-run rules and deterministic noise.
The [capability inventory](testing/audio-finish-reference-options.json) explicitly
leaves unobserved reference controls unknown. The [current validation](testing/audio-finish-validation.json)
records 79 final component tests, 340 independent output cases (55 new) and
426 reviewed states. The final UI-only pass reused unchanged engine evidence by
exact hashes; quick verification passed. Real 300-second square/pink-noise WAVs
rendered in about 1.18/2.35 seconds. The signed Mac debug build and all 33
authenticated host workflows passed. Full native visual review still needs an
idle foreground session; physical input/listening and package acceptance remain
pending. These IDs are not newly accepted or packaged.

**202 tools have implementations with passing core/focused tests: 198 in Utilities and four in PDF Tools.**
The verified Utilities baseline is 198; four PDF operations use the existing document workspace. **93 additional tools are registered in source (291 Utilities total): eight Design generators, six text codecs, seven Business calculators, seven supplied-rate calculators, six request/URL tools, four calendar, amount-in-words, clock and supplied-rate tax helpers, two markup extractors, four social-text tools, four Developer references, six QR/barcode generators, a QR scanner, three Git/Cron workflows, three identifier/regex/time tools, four HTML/CSS formatters/minifiers, four YAML/JSON/SQL tools, five time workspaces, six file workspaces, two HTTP/cURL workspaces, three generated-asset workspaces, four SVG workspaces and four icon workspaces.** They remain outside the completed **202/548** count; 346 inventory IDs are outside that acceptance baseline.

The preceding four-helper batch is registered in **Calculators**. Schema validation
for that snapshot confirmed **18 catalogues, 403 cases and 236 unique IDs**. The [registered integration checks](testing/utilities-236-integration-receipt.json) passed 167 core unit/nine integration tests, 67 focused UI checks, 39 independent full-JSON goldens and eight new GPU form cases. Quick verification and the Mac debug build also passed; native export/reopen and package acceptance remain pending. Historical 232-tool receipts below remain
bound to their previous source snapshot. All four IDs have original inventory
category **Utilities**, despite the app’s **Calculators** placement.

The preceding two Text source candidates are `markdown-link-extractor` and
`strip-html-tags`. That snapshot’s fixtures covered **19 catalogues, 443 positive cases and
238 unique IDs**. The final locked, offline core run passed **190 unit and 11 integration
tests**, including 40 new goldens and nine rejection cases after the HTML safety
checks. The final focused host run passed **78 tests** with two ignored and the
two exhaustive suites skipped. Those 238-tool desktop/narrow suites passed on
the preceding snapshot, which also retained one ambiguous-selector test failure.
Four final GPU cases produced 12 reviewed PNGs. The rebuilt Mac debug app passed
**all 443 runtime cases across 238 IDs**. Two native Run clicks passed with
API-populated fixtures, and both captured results were reviewed. A later [native
file follow-up](testing/utilities-markup-files-validation.json) passed eight scoped
import/cancel/export/reopen checks on that 238-tool binary. File integrity passed;
a missing emoji glyph with system fonts disabled limits visual acceptance.
Broader native editing, packaging and audit remain pending. The [markup validation record](testing/utilities-markup-validation.json)
keeps those scopes separate. Earlier 236-tool receipts do not cover these additions.

The preceding four Social source candidates are `caption-formatter`, `line-break-formatter`,
`hashtag-formatter` and `thread-splitter`, placed in **Utilities → Text** but
originally categorized **Social**. That snapshot’s fixtures comprised **20 catalogues,
513 positive cases and 242 IDs**. [Contracts](testing/social-tools-contract.md)
and [70 positive/14 negative cases](testing/utilities-social-tools.json) are recorded.
That batch’s core run passed **209 unit and 15 integration tests**, including
**19 Social unit tests** and those fixtures. Host checks passed **86 tests with
two ignored**, including both complete **242-tool desktop/narrow suites**.
Three final workflow/visibility tests passed using the recovered linked test
executable after a Cargo storage-guard interruption, not a successful Cargo run.
They cover short/long posts at 960/360-point widths and exact Copy. The [final GPU
review](testing/utilities-242-final-render-review.json) covers **12 cases across six
tools in light/narrow-dark, with 38 retained images**: 36 byte-identical to prior
reviewed frames and two changed thread images individually reviewed. Post text
and the singular count are corrected; this is not blanket visual acceptance.
Quick verification and the Mac development build passed (SHA-256
`d89b925595e7b70dad7b43c08cb0631636be8954dcb506795a2ecf2203461f38`), together with all **513 runtime fixtures**.
Six scoped native Run clicks passed: four Social tools, one Unicode thread and
Uppercase reached through dashboard category/search/open/Run/return navigation.
Four Social, six dashboard and one Unicode screenshot were reviewed. The joined
woman-technologist emoji displays separate monochrome components despite correct
bytes/counts; full Unicode shaping is not established. Full native field editing,
file panels, a current DMG, release validation and audit remain pending; see
[batch evidence](testing/utilities-social-validation.json).
Caption/line-break intentionally share one engine; neither ID is claimed as a
separate algorithm. Thread counter limitations are explicit. Earlier 238-tool
receipts remain historical. None of this increases the accepted **202/548** baseline.

The shared Utilities layout now has compact headers and a compact rail highlighting
the active category. Completed results use a resizable side-by-side pane at
content widths of at least 760 points; narrow forms stack their content. The Run
footer stays fixed and Tab follows reading order. All 236 forms passed ordinary
desktop/narrow execution checks before the Tab follow-up; the final ten layout
regressions passed afterward. The app build succeeded with SHA-256
`0b67f53681826336a8703c395eaaa0b2a9dd2a0910350a0f70c5264f34947185`. That exact binary passed all
[403 host cases across 236 IDs](testing/utilities-layout-catalogue-receipt.json)
and [16 native Design render checks](testing/utilities-layout-design-native-receipt.json)
on a diagnostic rerun. The [layout receipt](testing/utilities-layout-validation.json)
retains scope and earlier failures. All 16 light/dark screenshots were
individually reviewed. Native input, divider dragging, clipboard and file-picker
acceptance remain pending. This is not all-form visual approval or new DMG/APK delivery;
At that snapshot, counts remained **202/548 accepted, 236 Utilities registrations
and 27 image candidates**. The [Design render baseline](testing/utilities-design-render-receipt.json)
remains historical evidence for its own binary, not this layout.

The subsequent [Utilities visual polish](testing/utilities-polish-validation.json) adds real Inter font weights, compact category cards, clearer search and input surfaces, flat option groups and a fixed action footer. A 320px toolbar overflow found by testing was fixed; the focused rerun passed 74 tests, with two visual tests ignored and two previously passing catalogue suites excluded. Separate GPU checks produced 16 dashboard and 22 representative form captures. The final Mac debug build passed, with four native dashboard captures and 16 Design render checks on a rerun. The earlier same-binary blank Design preview remains unresolved and retained in the receipt. Native input/export and installer acceptance remain pending; tool counts are unchanged.

The current PDF task directory is a **navigation integration**, not 23 additional completed tools. It groups 23 exact inventory IDs into four task families, with **19 safe dialog/panel/tab routes** and **four guarded shortcuts** offering explicit paths through the original Reader catalogue. The [Properties/directory refinement](testing/pdf-properties-directory-refinement-receipt.json) passed **32 PDF tests; three capture tests were ignored in that run**, plus quick verification. Separate GPU review covers four directory captures (GPU07) and four Properties captures (GPU03). Strict accessibility-tree checks reach all 12 revision actions; headless wheel events and keyboard focus reveal the last action; opening an older revision preserves the original document. Direct Fonts, Advanced and Space Audit routes preserve document/view state and an unapplied Properties draft. Earlier [Header/footer evidence](testing/tool-window-refinement-receipt.json) covers eight anchors represented by four unique images, focused-box insertion, cancellation and resize preservation. The separate [Watermark/Background run](testing/pdf-watermark-layout-receipt.json) passed two behavioral tests and quick verification; all four GPU images of the actual Reader dialogs were reviewed. These are two additional tests after the 32-test PDF suite, across separate focused runs, not one 34-test run. These are scoped layout/behavior checks, not native save/reopen, complete workflow or package acceptance. Android keeps its existing PDF Tools UI. That PDF snapshot retained **202 accepted baseline / 44 candidate Utilities / 242 registered Utilities**; the current registry totals are listed above.

The existing **212-tool debug candidate** passed 275 host catalogue cases, 126 core tests, seven integration tests and 32 Utilities UI/preview tests. The **219-tool source** passed 134 core tests and seven integration tests. Its successful [Utilities UI rerun](testing/utilities-219-ui-receipt.json) passed 36 tests, including 438 isolated form cases across all 219 tools in desktop light and portrait dark layouts. The [HTML suite](testing/html-219-focused-receipt.json) passed 25 focused checks, including a real End Show control click inside the egui harness. These are not native OS input or exhaustive option-editing checks. Earlier font-failure receipts are preserved. The [219-tool Mac debug build](testing/utilities-219-host-build-receipt.json) and quick verification passed. Native acceptance and package delivery remain pending; the completed **202/548** baseline is unchanged.
All 198 passed 106 core unit tests and seven integration tests, covering 223
shared positive cases across 198 unique IDs. See the [validation receipt](testing/utilities-validation.md).
The previous [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests. Its 17 shared fixture catalogues contain 364 cases across 232 IDs; this schema count is not a candidate or native execution result. The [232-tool headless UI suite](testing/utilities-232-ui-receipt.json) passed 45 tests, including 464 form cases across desktop light and narrow dark layouts, sensitive copying, atomic rejection and request-editor boundary checks. The [232-tool Mac debug build and quick verification](testing/utilities-232-host-build-receipt.json) passed, and the [candidate catalogue](testing/utilities-232-host-catalogue-receipt.json) passed all 364 cases across 232 IDs. Native acceptance of those 13 additions and package delivery remain pending.
The previous 232-tool shared-form snapshot passed [464 GPU-rendered form checks](testing/utilities-232-form-design-receipt.json) across all 232 source tools in desktop light and narrow dark at 125% scale. Coverage combines `review-05` with final batches 01/02; all three manifests match that snapshot’s recorded source hashes and test executable, with no missing or duplicate tool/profile pairs. These checks exercise actual Run, fixture results and field/action reachability. Scoped image-review receipts for that snapshot cover 22 representative IDs only. [Quick verification, repeated 156 core unit/seven integration tests and the Mac debug build](testing/utilities-232-form-build-receipt.json) also passed. Native input, Design previews, all-option/error cases, packaging and the final security audit remain separate gates. The subsequent native dashboard attempt stopped on the owned-window foreground guard with zero native Run calls; the Design sequence did not run. The accepted **202/548** count is unchanged.

The historical [219-tool host catalogue](testing/utilities-219-host-catalogue-receipt.json) passed all 300 positive cases on its rebuilt dashboard candidate. Native checks for the newest tools and final package acceptance remain separate gates.

The [dashboard and tool-tile check](testing/utilities-dashboard-receipt.json) passed 40 focused UI tests, quick verification and a Mac debug build on 11 December. A guarded native workflow selected a category, searched by keyboard, opened a tool tile, ran Uppercase, returned and reopened it with its result and unsaved state intact. The dashboard groups tools into seven categories and gives individual tools bordered icon tiles. This does not update the installer or increase the completed inventory count.

The shared Utilities UI suite passed 14 tests at the 171-tool milestone.
Representative macOS native checks on the 188-tool build, narrow-window visual
review and whole-host save/reopen checks passed. Native Utilities file-panel checks also passed on that candidate. The ten newest forms also passed [198-tool native checks](testing/utilities-198-native-receipt.json). The 198-tool candidate also passed all 223 positive host cases across the baseline IDs; see [host catalogue checks](testing/utilities-host-catalogue-receipt.json). All-form
native coverage, Android/Windows interaction and new packages remain pending.
Existing engine mappings are not counted as newly implemented tools; no row
establishes complete cross-platform parity or a delivered installer/APK.

The following status-summary table is the historical 267-Utility snapshot; the current per-tool ledger below also tracks later time/file and separate media/image candidates.

| Status | IDs | Meaning |
| --- | ---: | --- |
| implemented, core + scoped Mac passed; acceptance incomplete | 10 | Core tests and one documented Mac case per tool passed, with narrow light/dark form review and outer scrolling; see the [latest-form receipt](testing/utilities-198-native-receipt.json). |
| implemented, core passed; acceptance incomplete | 188 | Core checks passed. The [earlier representative Mac receipt](testing/utilities-native-receipt.json) and [file-panel receipt](testing/utilities-files-native-receipt.json) cover selected workflows, not all 188 forms. |
| implemented, focused + scoped Mac passed; acceptance incomplete | 4 | PDF Tools batch: extraction subsets, geometry, fixed date, lossless WebP. Combined-app compilation, 123 focused tests and a full scoped Mac native sequence passed; [broader acceptance and packages remain pending](testing/pdf-tools-batch-validation.md). |
| implemented source; acceptance pending | 69 | Eight Design generators, six text codecs, seven Business calculators, seven supplied-rate calculators, six request/URL tools, four calendar, amount-in-words, clock and supplied-rate tax helpers, two markup extractors, four social-text tools, four Developer references and six QR/barcode generators and a QR scanner plus three Git/Cron workflows and three identifier/regex/time tools plus four HTML/CSS formatters/minifiers and four YAML/JSON/SQL tools; registered source, with validation recorded per batch, excluded from the completed baseline. |
| existing capability / unverified | 180 | Existing code path or partial foundation; exact options and outputs remain unverified. |
| planned | 97 | No dedicated implementation established; implement or demonstrate a workflow first. |

At the 198-tool baseline, Utilities UI groups are Text 65, Data 29, Developer 22, Calculators 43, Design 14,
Security 15 and Business 10. These differ from the inventory's primary categories below.
All 198 baseline IDs and 82 candidate IDs match the reference inventory, with no extras. Current source groups are Text 71, Data 31, Developer 52, Calculators 59, Design 29, Security 15, Business 17 and Files 6 (280 total).

Scoped Mac acceptance means one positive case per tool, native outer-form scrolling,
visible result actions, and reviewed 320×640 light/dark captures. It does not cover
every input option, inner result scrolling, or Android/Windows interaction. The
[latest-form receipt](testing/utilities-198-native-receipt.json) records review
provenance separately from the raw reports, whose visual-review fields remain pending.
No row claims a new tested DMG, Windows installer or APK.

Four PDF integrations passed compilation, 123 focused tests and scoped native acceptance on macOS. **Broader option/platform acceptance and packages remain pending**. The formerly ignored preview regression now passes.
They remain outside the 198 core-tested Utilities count; see the
[PDF batch validation record](testing/pdf-tools-batch-validation.md).

The latest baseline batch added four [everyday arithmetic tools](../crates/local-tools/src/everyday_numbers.rs)
and four [IP/branch helpers](../crates/local-tools/src/network_extra.rs), with 17
shared examples. The preceding XML pair provides validation and conservative
formatting. Business, Unicode presentation and mock-data tools remain in the
registry with their own contracts and fixtures.

## Current implementation order and completion gates

1. Verify that rejected entries disappear from each tool directory/search and
   cannot be selected or run through direct app/worker entry points.
2. Check the ten kept IDs against existing workflows. Reuse matching behavior;
   define and implement only missing requirements. Leave pending tools unchanged.
3. Exercise retained tools with positive, invalid and boundary inputs, plus
   export/reopen where relevant. Check that shared document opening, editing and
   undo still work after removing dedicated tool entries.
4. Run coordinated Mac build/runtime checks before packaging. Record source,
   development runtime and signed installer acceptance separately; do not infer
   Windows or Android acceptance from Mac tests.

A successful build or existing button alone does not complete a tool. Preserve
old receipts and add current evidence instead of relabeling historical results.

## How to test the implemented tools

Source audits guide reuse of existing workspaces:

- [PDF and Files workflows](testing/existing-pdf-files-audit.md): current commands, UI routes, gaps and synthetic-file test recipes.
- [Images, Design and Media workflows](testing/existing-images-media-audit.md): editing/export entry points, platform limits and output checks.
- [Next Utilities batch](testing/next-utilities-batch.md): proposed option and output contracts for further native helpers.

Separate from those source audits, the [native receipt](testing/utilities-native-receipt.json)
records representative macOS execution, visual review and sensitive-copy metadata.

These audits establish source evidence, not runtime acceptance.

The [Utilities guide](UTILITIES.md) documents all controls and limits. The shared
JSON fixture catalogues contain input, string-valued parameters, expected output
or assertions, and export extensions:

- [Text and Security examples](testing/utilities-text-security.json).
- [Data and Developer examples](testing/utilities-data.json).
- [Calculator and Design examples](testing/utilities-numbers.json).
- [New Developer examples](testing/utilities-developer.json).
- [New IP and random examples](testing/utilities-network-random.json).
- [New statistical examples](testing/utilities-statistics.json).
- [Business examples](testing/utilities-business.json).
- [Business metric candidates](testing/utilities-business-metrics.json).
- [Design generator candidates](testing/utilities-design-generators.json).
- [Text codec candidates](testing/utilities-text-codecs.json).
- [Unicode presentation examples](testing/utilities-text-extra.json).
- [Mock JSON/CSV examples](testing/utilities-mock-data.json).
- [XML examples](testing/utilities-xml.json).
- [Everyday arithmetic examples](testing/utilities-everyday-numbers.json).
- [Additional IP/branch examples](testing/utilities-network-extra.json).

For a manual check, open **Home → Utilities**, search the fixture's tool ID/name,
use **Reset tool → Clear tool** to start with defaults, enter its input and
options, choose **Run tool**, and compare the complete result
with the fixture. Test **Copy result**, **Save result**, and reopening the saved
file. JSON expectations compare parsed values; exact-text expectations include
whitespace and line endings. Random generators use structural assertions rather
than expecting the same output on successive runs. Use synthetic fixtures for
screenshots and keep credentials out of shared receipts.

The Rust integration tests consume the same JSON files so documented examples
and executable expectations cannot drift independently. From the repository
root, run one Cargo process at a time with the shared target cache:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked -p polymath-local-tools
CARGO_BUILD_JOBS=1 cargo test --offline --locked -p polymath-local-tools --test data_catalogue
```

The first command covers all registered native tool tests, including the fixture
suites. The second isolates the 30 Data/Developer examples. These commands are
instructions; the receipt records the completed 198-tool core run. Core tests do not
replace native UI, Android provider, clipboard, lifecycle or packaged-app tests.
The direct editor accepts 16 KiB; import/API accepts up to 1 MiB including
options, and output is bounded to 4 MiB. Include those boundaries in acceptance.

## Historical inventory coverage by primary category

This historical table counts the **291 Utilities source registrations**, including 93 candidates, before applying the user selection. It is not an active backlog.
It does not increase the completed 202/548 baseline. The 257 IDs outside Utilities
include the four validated PDF tools and other existing editor capabilities.

| Category | Inventory IDs | Registered in Utilities source | Outside Utilities | Recommended home for remaining work |
| --- | ---: | ---: | ---: | --- |
| Text | 61 | 53 | 8 | Utilities / Writer |
| Data | 25 | 21 | 4 | Utilities / Sheets |
| Developer | 91 | 82 | 9 | Utilities / Reader |
| Utilities | 79 | 68 | 11 | Utilities |
| Design | 33 | 28 | 5 | Utilities / Images / Slides |
| Security | 20 | 12 | 8 | Utilities; existing document protection where applicable |
| Pdf | 61 | 0 | 61 | PDF Tools / Reader / Compress |
| Images | 86 | 5 | 81 | Images / Reader / Compress |
| Media | 40 | 0 | 40 | Video / Reader / Compress |
| Files | 12 | 5 | 7 | Files / Archives / Images |
| Business | 23 | 13 | 10 | Utilities / Sheets |
| Social | 17 | 4 | 13 | Utilities / Images / Slides |
| **Total** | **548** | **291** | **257** | |

## Historical per-tool implementation ledger

Consult the [user decisions](tool-scope/user-choices.json) before acting on any
row. A historical planned row does not authorize implementation; rejected rows
remain here only to retain source and validation context.

Source links identify mapped code, not completed acceptance. Existing capability
rows may have only a partial foundation; their next-step notes preserve that gap.
Planned rows deliberately carry no affirmative implementation evidence. All
remaining workspace assignments are recommendations, not new modules delivered
in this pass.

### Text

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Bold Text Generator<br>`bold-text-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Bubble Text<br>`bubble-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| camelCase<br>`camel-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Case Converter<br>`case-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Character Counter<br>`character-counter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CONSTANT_CASE<br>`constant-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Cursive Text Generator<br>`cursive-text-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text_extra.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| dot.case<br>`dot-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Duplicate Word Finder<br>`duplicate-word-finder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract Emails<br>`extract-emails` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract Hashtags<br>`extract-hashtags` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract Mentions<br>`extract-mentions` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract Numbers<br>`extract-numbers` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract Phone Numbers<br>`extract-phone-numbers` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Extract URLs<br>`extract-urls` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Fancy Text Generator<br>`fancy-text-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text_extra.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Fancy Text to Plain Text<br>`fancy-to-plain-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text_extra.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Find & Replace<br>`find-replace` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| HTML to Markdown<br>`html-to-markdown` | Utilities / Writer | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/io.rs); Writer imports/exports HTML/Markdown through its document model; host HTML routes to read-only Reader by default. No dedicated loss-aware conversion flow or fidelity verification here. |
| Italic Text Generator<br>`italic-text-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| kebab-case<br>`kebab-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| LaTeX Editor<br>`latex-editor` | Reader / LaTeX | existing capability / unverified | [Mapped source](../src/source_view.rs); Mac explicitly compiles saved source to PDF but source remains read-only and bundle is a limited TeX subset. Android has source/PDF viewing only; no compiler runtime or live LaTeX editor. |
| Line Counter<br>`line-counter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Line Numbers<br>`line-numbers` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Lorem Ipsum<br>`lorem-ipsum` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| lowercase<br>`lowercase` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Markdown Diff<br>`markdown-diff` | Utilities / Writer | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/tools/compare.rs); Writer compares documents or supplied revised plain text and creates revisions; no arbitrary-code/JSON side-by-side diff utility. Markdown source semantics are not preserved by rich-document comparison. |
| Markdown Editor<br>`markdown-editor` | Utilities / Writer | existing capability / unverified | [Mapped source](../src/source_view.rs); Reader has rendered Markdown/source toggle and outline; Writer edits imported document content and exports Markdown. No synchronized raw-Markdown editor/live preview equivalent confirmed. |
| Markdown Formatter<br>`markdown-formatter` | Utilities / Writer | planned | No standalone Markdown Formatter workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Markdown Link Extractor<br>`markdown-link-extractor` | Utilities → Text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/markdown_links.rs): CommonMark links/images/autolinks and resolved references, visible text/title/destination/UTF-8 spans, filters, exact-destination deduplication and JSON/URL-line output. Inert destinations; bounded extraction errors rather than partial results. [Shared goldens](testing/utilities-markup-tools.json) passed in the final core run; [validation](testing/utilities-markup-validation.json) records scope, with final host/GPU/runtime checks and one API-populated native Run case passed. [Scoped native file checks](testing/utilities-markup-files-validation.json) also passed on the historical 238-tool binary, with a disabled-system-font emoji limitation; broader native editing, current package and audit gates remain pending. |
| Markdown Preview<br>`markdown-preview` | Utilities / Writer | existing capability / unverified | [Mapped source](../src/source_view.rs); Reader has rendered Markdown/source toggle and outline; Writer edits imported document content and exports Markdown. No synchronized raw-Markdown editor/live preview equivalent confirmed. |
| Markdown to HTML<br>`markdown-to-html` | Utilities / Writer | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/io.rs); Writer imports/exports HTML/Markdown through its document model; host HTML routes to read-only Reader by default. No dedicated loss-aware conversion flow or fidelity verification here. |
| Markdown TOC Generator<br>`markdown-toc` | Utilities / Writer | existing capability / unverified | [Mapped source](../src/source_view.rs); Heading outline/document TOC exist, but no generated Markdown TOC text with configurable anchor conventions and insertion. |
| Paragraph Counter<br>`paragraph-counter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| PascalCase<br>`pascal-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| path/case<br>`path-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Reading Time<br>`reading-time` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Remove Duplicate Lines<br>`remove-duplicate-lines` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Remove Empty Lines<br>`remove-empty-lines` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Remove Extra Spaces<br>`remove-extra-spaces` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Repeated Phrase Finder<br>`repeated-phrase-finder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Reverse Lines<br>`reverse-lines` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Sentence case<br>`sentence-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Sentence Counter<br>`sentence-counter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Shuffle Lines<br>`shuffle-lines` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Slug Generator<br>`slug-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Small Caps Text<br>`small-caps-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text_extra.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Smart Quotes to Straight<br>`smart-quotes` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| snake_case<br>`snake-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Sort Lines<br>`sort-lines` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Strikethrough Text<br>`strikethrough-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Strip HTML Tags<br>`strip-html-tags` | Utilities → Text → HTML to plain text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/html_text.rs): HTML5 tokenization/entity decoding; readable lines, single line or preserved text; optional image alt text. Suppresses head/script/style/template contents; no rendering, CSS visibility evaluation or sanitization claim. [Shared goldens](testing/utilities-markup-tools.json) passed in the final core run after safety checks; [validation](testing/utilities-markup-validation.json) records scope, with final host/GPU/runtime checks and one API-populated native Run case passed. [Scoped native file checks](testing/utilities-markup-files-validation.json) also passed on the historical 238-tool binary, with a disabled-system-font emoji limitation; broader native editing, current package and audit gates remain pending. |
| Text Analyzer<br>`text-analyzer` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Text Cleaner<br>`text-cleaner` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Text Diff<br>`text-diff` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Title Case<br>`title-case` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Trim Whitespace<br>`trim-whitespace` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| UPPERCASE<br>`uppercase` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Upside Down Text<br>`upside-down-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text_extra.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Whitespace Visualizer<br>`whitespace-visualizer` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Word Counter<br>`word-counter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |

### Data

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Column Merger<br>`csv-merge-columns` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Column Splitter<br>`csv-split-column` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Analyzer<br>`csv-analyzer` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Charts<br>`csv-chart` | Utilities / Sheets | existing capability / unverified | [Mapped source](../../sheets/crates/engine/src/cmd/insert/chart.rs); Workbook chart creation exists after importing CSV; dedicated CSV chart wizard, dimension inference and format-specific exports need integration/testing. |
| CSV Cleaner<br>`csv-cleaner` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Delimiter Converter<br>`csv-delimiter-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Formatter<br>`csv-formatter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Studio<br>`csv-studio` | Utilities / Sheets | existing capability / unverified | [Mapped source](../src/source_view.rs); Sheets supplies CSV/TSV editing; Utilities now provides validation, cleaning, analysis and missing-value reports. A unified table/profile/chart/export studio still needs integration. Reader preview alone is read-only and permits ragged rows. |
| CSV to JSON<br>`csv-to-json` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV to TSV<br>`csv-to-tsv` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSV Validator<br>`csv-validator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Duplicate Row Finder<br>`csv-duplicates` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Diff<br>`json-diff` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Formatter<br>`json-formatter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Schema Generator<br>`json-schema` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Studio<br>`json-studio` | Utilities / Sheets | existing capability / unverified | [Mapped source](../src/source_view.rs); Reader opens JSON as read-only highlighted text; Utilities now provides formatting, JSONPath results, schema generation and conversion. A visual tree explorer and unified JSON studio still need integration. Sheets native serialization is not arbitrary JSON-table import. |
| JSON to CSV<br>`json-to-csv` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Validator<br>`json-validator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Viewer<br>`json-viewer` | Utilities / Sheets | existing capability / unverified | [Mapped source](../src/source_view.rs); Reader opens JSON as read-only highlighted text; Utilities now provides formatting, JSONPath results, schema generation and conversion. A visual tree explorer and unified JSON studio still need integration. Sheets native serialization is not arbitrary JSON-table import. |
| Missing Value Analyzer<br>`csv-missing` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Percentile Calculator<br>`percentile-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/statistics.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Sort & Filter Data<br>`csv-sort-filter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Standard Deviation Calculator<br>`standard-deviation` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/statistics.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Statistics Calculator<br>`statistics-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/statistics.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| TSV to CSV<br>`tsv-to-csv` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |

### Developer

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| ASCII Table<br>`ascii-table` | Utilities | source candidate / scoped Mac checks passed | [Developer reference guide](DEVELOPER_REFERENCES.md), [observed contract](testing/developer-reference-contract.md) and [independent fixtures](testing/utilities-developer-references.json). Local structured lookup, dedicated native entry/detail view; MIME includes bounded content inspection. [Scoped Mac verification](testing/developer-references-validation.json): native query/search/copy/save/reopen passed for all four tools; light/dark forms reviewed. Final release acceptance remains pending. |
| Axios Code Generator<br>`axios-generator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Base32 Encode / Decode<br>`base32-encoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Base64 Decoder<br>`base64-decode` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Base64 Encoder<br>`base64` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Browser Info<br>`browser-info` | Utilities | planned | No standalone Browser Info workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| chmod Calculator<br>`chmod-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Code to Image<br>`code-to-image` | Utilities | planned | No standalone Code to Image workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Conventional Commit Builder<br>`conventional-commit` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Cron Expression Helper<br>`cron-helper` | Utilities / Developer | implemented source; acceptance pending | [Native workflow guide](DEVELOPER_WORKFLOWS.md), [behavior contract](testing/developer-workflow-contract.md), and [independent fixtures](testing/utilities-developer-workflows.json). Core, reviewed UI and scoped signed-candidate native checks passed; [verification](testing/developer-workflows-validation.json). Final DMG acceptance pending. |
| CSS Formatter<br>`css-formatter` | Utilities | implemented source; acceptance pending | Dedicated source/result workspace with language drafts, explicit formatting/minification, comments and indentation options, exact Copy/Save, bounded input/output. Core and component checks passed; see [validation](testing/markup-formatters-validation.json). Native/package gates remain. |
| CSS Minifier<br>`css-minifier` | Utilities | implemented source; acceptance pending | Dedicated source/result workspace with language drafts, explicit formatting/minification, comments and indentation options, exact Copy/Save, bounded input/output. Core and component checks passed; see [validation](testing/markup-formatters-validation.json). Native/package gates remain. |
| CSS Playground<br>`css-playground` | Utilities | planned | No standalone CSS Playground workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| CSV to SQL INSERT<br>`csv-to-sql` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| cURL Converter<br>`curl-converter` | Utilities → Developer | source candidate; app integration in progress | [Request workspaces](REQUEST_WORKSPACES.md); offline import/validation/code generation and explicit native HTTP Send. Core and transport checks passed; native/package gates pending. |
| cURL Generator<br>`curl-generator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Diff Checker<br>`diff-checker` | Utilities | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/tools/compare.rs); Writer compares documents or supplied revised plain text and creates revisions; no arbitrary-code/JSON side-by-side diff utility. Markdown source semantics are not preserved by rich-document comparison. |
| fetch() Code Generator<br>`fetch-generator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Git Branch Name Generator<br>`git-branch-name` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_extra.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| Git Command Reference<br>`git-commands` | Utilities / Developer | implemented source; acceptance pending | [Native workflow guide](DEVELOPER_WORKFLOWS.md), [behavior contract](testing/developer-workflow-contract.md), and [independent fixtures](testing/utilities-developer-workflows.json). Core, reviewed UI and scoped signed-candidate native checks passed; [verification](testing/developer-workflows-validation.json). Final DMG acceptance pending. |
| GitHub URL Parser<br>`github-url-parser` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Gitignore Generator<br>`gitignore-generator` | Utilities / Developer | implemented source; acceptance pending | [Native workflow guide](DEVELOPER_WORKFLOWS.md), [behavior contract](testing/developer-workflow-contract.md), and [independent fixtures](testing/utilities-developer-workflows.json). Core, reviewed UI and scoped signed-candidate native checks passed; [verification](testing/developer-workflows-validation.json). Final DMG acceptance pending. |
| Hash Generator<br>`hash-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Hex Decoder<br>`hex-decoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Hex Encoder<br>`hex-encoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| HTML / CSS / JS Playground<br>`html-playground` | Utilities | planned | No standalone HTML / CSS / JS Playground workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| HTML Decoder<br>`html-decode` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| HTML Encoder<br>`html-entities` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| HTML Formatter<br>`html-formatter` | Utilities | implemented source; acceptance pending | Dedicated source/result workspace with language drafts, explicit formatting/minification, comments and indentation options, exact Copy/Save, bounded input/output. Core and component checks passed; see [validation](testing/markup-formatters-validation.json). Native/package gates remain. |
| HTML Minifier<br>`html-minifier` | Utilities | implemented source; acceptance pending | Dedicated source/result workspace with language drafts, explicit formatting/minification, comments and indentation options, exact Copy/Save, bounded input/output. Core and component checks passed; see [validation](testing/markup-formatters-validation.json). Native/package gates remain. |
| HTTP Client<br>`http-client` | Utilities → Developer | source candidate; app integration in progress | [Request workspaces](REQUEST_WORKSPACES.md); offline import/validation/code generation and explicit native HTTP Send. Core and transport checks passed; native/package gates pending. |
| HTTP Headers Reference<br>`http-headers-reference` | Utilities | source candidate / scoped Mac checks passed | [Developer reference guide](DEVELOPER_REFERENCES.md), [observed contract](testing/developer-reference-contract.md) and [independent fixtures](testing/utilities-developer-references.json). Local structured lookup, dedicated native entry/detail view; MIME includes bounded content inspection. [Scoped Mac verification](testing/developer-references-validation.json): native query/search/copy/save/reopen passed for all four tools; light/dark forms reviewed. Final release acceptance remains pending. |
| HTTP Status Codes<br>`http-status` | Utilities | source candidate / scoped Mac checks passed | [Developer reference guide](DEVELOPER_REFERENCES.md), [observed contract](testing/developer-reference-contract.md) and [independent fixtures](testing/utilities-developer-references.json). Local structured lookup, dedicated native entry/detail view; MIME includes bounded content inspection. [Scoped Mac verification](testing/developer-references-validation.json): native query/search/copy/save/reopen passed for all four tools; light/dark forms reviewed. Final release acceptance remains pending. |
| HTTPie Command Generator<br>`httpie-generator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| IP Address Converter<br>`ip-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_random.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| IP Range to CIDR<br>`ip-range-to-cidr` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_extra.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| IPv6 Calculator<br>`ipv6-calculator` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_extra.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| JavaScript Playground<br>`javascript-playground` | Utilities | planned | No standalone JavaScript Playground workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| JSON Escape<br>`json-escape` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Flatten<br>`json-flatten` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Minifier<br>`json-minifier` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Sort Keys<br>`json-sort-keys` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON to SQL INSERT<br>`json-to-sql` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON to TypeScript<br>`json-to-typescript` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Unescape<br>`json-unescape` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSON Unflatten<br>`json-unflatten` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JSONPath Tester<br>`json-path` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JWT Decoder<br>`jwt-decoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| JWT Generator / Signer<br>`jwt-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Keyboard Inspector<br>`keyboard-tester` | Utilities | planned | No standalone Keyboard Inspector workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| MIME Type Lookup<br>`mime-lookup` | Utilities | source candidate / scoped Mac checks passed | [Developer reference guide](DEVELOPER_REFERENCES.md), [observed contract](testing/developer-reference-contract.md) and [independent fixtures](testing/utilities-developer-references.json). Local structured lookup, dedicated native entry/detail view; MIME includes bounded content inspection. [Scoped Mac verification](testing/developer-references-validation.json): native query/search/copy/save/reopen passed for all four tools; light/dark forms reviewed. Final release acceptance remains pending. |
| Mock CSV Generator<br>`mock-csv` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/mock_data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Mock Data Generator<br>`mock-data-generator` | Utilities | planned | No standalone Mock Data Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Mock JSON Generator<br>`mock-json` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/mock_data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Morse Code Translator<br>`morse-code` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| Nano ID Generator<br>`nanoid-generator` | Utilities | source candidate | [Native workflow](DEVELOPER_IDS_TIME.md) and [behavior contract](testing/developer-ids-time-contract.md); core, UI and platform evidence tracked separately. |
| Query String Builder<br>`query-string-builder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Query String Parser<br>`query-string-parser` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Regex Escape<br>`regex-escape` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Regex Match Extractor<br>`regex-match-extractor` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Regex Patterns<br>`regex-library` | Utilities | source candidate | [Native workflow](DEVELOPER_IDS_TIME.md) and [behavior contract](testing/developer-ids-time-contract.md); core, UI and platform evidence tracked separately. |
| Regex Splitter<br>`regex-splitter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Regex Tester<br>`regex-tester` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| ROT13<br>`rot13` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| SemVer Calculator<br>`semver-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SemVer Parser<br>`semver-parser` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SQL Formatter<br>`sql-formatter` | Utilities → Developer | implemented source; acceptance pending | 13 explicit lexical dialect policies; Format/Minify, keyword case, indentation and compact operators. Preserves protected source tokens; no SQL execution or complete grammar validation. [Contract and limits](STRUCTURED_FORMATTERS.md); core unit suite passed, host/native/package acceptance pending. |
| SQL IN Clause Generator<br>`sql-in-clause` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SQL INSERT Generator<br>`sql-insert-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/data.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SQL Minifier<br>`sql-minifier` | Utilities → Developer | implemented source; acceptance pending | 13 explicit lexical dialect policies; Format/Minify, keyword case, indentation and compact operators. Preserves protected source tokens; no SQL execution or complete grammar validation. [Contract and limits](STRUCTURED_FORMATTERS.md); core unit suite passed, host/native/package acceptance pending. |
| Subnet / CIDR Calculator<br>`subnet-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_random.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Subnet Splitter<br>`cidr-splitter` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_extra.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| Text ⇄ ASCII Codes<br>`ascii-converter` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| Text ⇄ Binary<br>`binary-converter` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| Text ⇄ Octal<br>`octal-converter` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| Text ⇄ Unicode Code Points<br>`code-point-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Timestamp Converter<br>`timestamp-converter` | Utilities | source candidate | [Native workflow](DEVELOPER_IDS_TIME.md) and [behavior contract](testing/developer-ids-time-contract.md); core, UI and platform evidence tracked separately. |
| Unicode Character Inspector<br>`unicode-inspector` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Unicode Escape Converter<br>`unicode-converter` | Utilities | implemented source; acceptance pending | Registered in the 212-tool debug candidate; core/shared UI checks and all 25 codec host cases passed. [Contracts and limits](testing/next-local-tools-batch.md); native/package acceptance pending. |
| URL Cleaner<br>`url-cleaner` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/request_tools.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-request-tools-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| URL Decoder<br>`url-decoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| URL Encoder<br>`url-encoder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/text.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| URL Parser<br>`url-parser` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| User-Agent Inspector<br>`user-agent` | Utilities | planned | No standalone User-Agent Inspector workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| UTM Cleaner<br>`utm-cleaner` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| UTM Link Builder<br>`utm-builder` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/developer.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| UUID Generator<br>`uuid-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| XML Formatter<br>`xml-formatter` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/xml.rs); UTF-8 XML 1.0, no DTD or external resources; six shared fixtures plus malformed-input and resource-bound checks passed. [Latest-form macOS native checks](testing/utilities-198-native-receipt.json) passed; remaining platform acceptance pending. |
| XML Validator<br>`xml-validator` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/xml.rs); UTF-8 XML 1.0, no DTD or external resources; six shared fixtures plus malformed-input and resource-bound checks passed. [Latest-form macOS native checks](testing/utilities-198-native-receipt.json) passed; remaining platform acceptance pending. |
| YAML Formatter<br>`yaml-formatter` | Utilities → Data | implemented source; acceptance pending | Three data modes, 2/4-space indentation, YAML key sorting, bounded aliases and exact JSON numbers. Comments, anchors and source style are not retained. [Contract and limits](STRUCTURED_FORMATTERS.md); core unit suite passed, host/native/package acceptance pending. |
| YAML ⇄ JSON<br>`yaml-json` | Utilities → Data | implemented source; acceptance pending | Three data modes, 2/4-space indentation, YAML key sorting, bounded aliases and exact JSON numbers. Comments, anchors and source style are not retained. [Contract and limits](STRUCTURED_FORMATTERS.md); core unit suite passed, host/native/package acceptance pending. |

### Utilities

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Add / Subtract Days<br>`add-days` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Age Calculator<br>`age-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/everyday_helpers.rs); Calendar age with explicit as-of date and leap-day birthday policy. [39 shared fixtures](testing/utilities-everyday-helpers.json); [Registered core/UI/GPU/debug checks](testing/utilities-236-integration-receipt.json) passed; native export/reopen and package verification pending. |
| Amount in Words (Cheque Writer)<br>`amount-in-words` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/everyday_helpers.rs); Exact hundredths, currency labels and International/Indian English grouping. [39 shared fixtures](testing/utilities-everyday-helpers.json); [Registered core/UI/GPU/debug checks](testing/utilities-236-integration-receipt.json) passed; native export/reopen and package verification pending. |
| Area Converter<br>`area-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Aspect Ratio Calculator<br>`aspect-ratio` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Average Calculator<br>`average-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Barcode Generator<br>`barcode-generator` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| BMI Calculator<br>`bmi-calculator` | Utilities | planned | No standalone BMI Calculator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Bytes Converter<br>`bytes-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CAGR Calculator<br>`cagr-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Calorie Calculator (TDEE)<br>`calorie-calculator` | Utilities | planned | No standalone Calorie Calculator (TDEE) workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Compound Interest<br>`compound-interest` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Contact QR Code (vCard)<br>`vcard-qr` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| Countdown<br>`countdown-timer` | Utilities → Calculators | source candidate; native OS verification pending | [Guide](TIME_WORKSPACES.md), [contract](testing/time-workspaces-contract.md) and [independent fixtures](testing/utilities-time-tools.json). Core checks passed; [host/UI/native and release gates](testing/time-workspaces-validation.json) remain separately tracked. |
| Countdown Timer<br>`timer` | Utilities | planned | No standalone Countdown Timer workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Date Difference<br>`date-difference` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Dice Roller & Coin Flip<br>`dice-roller` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_random.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Discount Calculator<br>`discount-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| DPI & Print Size<br>`dpi-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Duration Calculator<br>`duration-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| EAN-13 Barcode<br>`ean-barcode` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| Electricity Cost Calculator<br>`electricity-cost-calculator` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/everyday_numbers.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| EMI Calculator<br>`emi-calculator` | Utilities | existing capability / unverified | [Mapped source](../../sheets/crates/functions/src/financial.rs); FV/PV/PMT/NPER financial primitives exist. Dedicated assumptions, cash-flow schedule, fees/taxes, rounding and domain-specific output are unimplemented; not financial-calculator parity. |
| Exponent & Root Calculator<br>`exponent-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Factorial Calculator<br>`factorial-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Fraction Calculator<br>`fraction-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Fuel Cost Calculator<br>`fuel-cost-calculator` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/everyday_numbers.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| GCD & LCM Calculator<br>`gcd-lcm` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Inflation Calculator<br>`inflation-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| ISO 8601 Formatter<br>`iso-8601-formatter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Length Converter<br>`length-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Loan Calculator<br>`loan-calculator` | Utilities | existing capability / unverified | [Mapped source](../../sheets/crates/functions/src/financial.rs); FV/PV/PMT/NPER financial primitives exist. Dedicated assumptions, cash-flow schedule, fees/taxes, rounding and domain-specific output are unimplemented; not financial-calculator parity. |
| Logarithm Calculator<br>`logarithm-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Modulo Calculator<br>`modulo-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Mortgage Calculator<br>`mortgage-calculator` | Utilities | existing capability / unverified | [Mapped source](../../sheets/crates/functions/src/financial.rs); FV/PV/PMT/NPER financial primitives exist. Dedicated assumptions, cash-flow schedule, fees/taxes, rounding and domain-specific output are unimplemented; not financial-calculator parity. |
| Number Base Converter<br>`number-base-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Number to Words<br>`number-to-words` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/everyday_numbers.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| Percentage Calculator<br>`percentage-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Percentage Change<br>`percentage-change` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Pomodoro Timer<br>`pomodoro-timer` | Utilities | planned | No standalone Pomodoro Timer workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Prime Number Checker<br>`prime-checker` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Proportion Calculator<br>`proportion-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| QR Code Generator<br>`qr-generator` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| QR Code Scanner<br>`qr-scanner` | Utilities → Design | implemented source; acceptance pending | Image and explicit paste scanning, multiple-code results and opt-in Mac camera view. Core validation passed; host, visual, native and package gates pending. [Guide](QR_SCANNER.md). |
| Quadratic Equation Solver<br>`quadratic-solver` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Random Color Generator<br>`random-color` | Utilities | planned | No standalone Random Color Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Random Name Generator<br>`random-name` | Utilities | planned | No standalone Random Name Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Random Number Generator<br>`random-number` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_random.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Random Picker<br>`random-picker` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/network_random.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Ratio Calculator<br>`ratio-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Relative Time<br>`relative-time` | Utilities → Calculators | source candidate; native OS verification pending | [Guide](TIME_WORKSPACES.md), [contract](testing/time-workspaces-contract.md) and [independent fixtures](testing/utilities-time-tools.json). Core checks passed; [host/UI/native and release gates](testing/time-workspaces-validation.json) remain separately tracked. |
| Resolution Calculator<br>`resolution-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Roman Numeral Converter<br>`roman-numerals` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Rule of 72<br>`rule-of-72` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Running Pace Calculator<br>`pace-calculator` | Utilities | implemented, core + scoped Mac passed; acceptance incomplete | [Registry](../crates/local-tools/src/everyday_numbers.rs); core and public-fixture checks passed; [latest-form native checks](testing/utilities-198-native-receipt.json) passed on macOS; remaining platform acceptance pending. |
| Savings Goal Calculator<br>`savings-goal` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Scientific Calculator<br>`scientific-calculator` | Utilities | existing capability / unverified | [Mapped source](../../sheets/crates/functions/src/math.rs); Named math functions (including GCD/LCM/FACT/POWER/LOG/MOD/ROMAN) exist in a workbook; no standalone calculator, history, keypad or error/precision contract. |
| Scientific Calculator Pro<br>`scientific-calculator-pro` | Utilities | existing capability / unverified | [Mapped source](../../sheets/crates/functions/src/math.rs); Named math functions (including GCD/LCM/FACT/POWER/LOG/MOD/ROMAN) exist in a workbook; no standalone calculator, history, keypad or error/precision contract. |
| Simple Interest<br>`simple-interest` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| SIP Calculator<br>`sip-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/financial_math.rs); registered with named options and bounded outputs. [Contracts and fixtures](testing/next-financial-math-batch.md). [232-tool core suite](testing/utilities-232-core-receipt.json) passed 156 unit tests and seven integration tests; [headless form checks](testing/utilities-232-ui-receipt.json) passed. [Mac debug build/quick verification](testing/utilities-232-host-build-receipt.json) and [host catalogue checks](testing/utilities-232-host-catalogue-receipt.json) passed; native and package validation pending. |
| Speed Converter<br>`speed-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Split Bill Calculator<br>`split-bill` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Stopwatch<br>`stopwatch` | Utilities → Calculators | source candidate; native OS verification pending | [Guide](TIME_WORKSPACES.md), [contract](testing/time-workspaces-contract.md) and [independent fixtures](testing/utilities-time-tools.json). Core checks passed; [host/UI/native and release gates](testing/time-workspaces-validation.json) remain separately tracked. |
| Temperature Converter<br>`temperature-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Time Calculator<br>`time-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/everyday_helpers.rs); Clock difference/shift and signed duration arithmetic with explicit overnight policy. [39 shared fixtures](testing/utilities-everyday-helpers.json); [Registered core/UI/GPU/debug checks](testing/utilities-236-integration-receipt.json) passed; native export/reopen and package verification pending. |
| Time Zone Converter<br>`timezone-converter` | Utilities → Calculators | source candidate; native OS verification pending | [Guide](TIME_WORKSPACES.md), [contract](testing/time-workspaces-contract.md) and [independent fixtures](testing/utilities-time-tools.json). Core checks passed; [host/UI/native and release gates](testing/time-workspaces-validation.json) remain separately tracked. |
| Tip Calculator<br>`tip-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Unit Converter<br>`unit-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Unit Price Comparison<br>`unit-price` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Unix Timestamp<br>`unix-timestamp` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| UPC-A Barcode<br>`upc-barcode` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| VAT / GST / Sales Tax<br>`vat-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/everyday_helpers.rs); Supplied-rate net/gross tax using exact decimals and half-up cent rounding. [39 shared fixtures](testing/utilities-everyday-helpers.json); [Registered core/UI/GPU/debug checks](testing/utilities-236-integration-receipt.json) passed; native export/reopen and package verification pending. |
| Volume Converter<br>`volume-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Week Number<br>`week-number` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Weight Converter<br>`weight-converter` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Weighted Average<br>`weighted-average` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Wi-Fi QR Code<br>`wifi-qr` | Utilities → Design | source candidate / scoped Mac checks passed | [Native guide](CODE_GENERATORS.md), [observed contract](testing/code-generators-contract.md) and [independent fixtures](testing/utilities-code-generators.json). Shared QR/barcode modes retain dedicated previews and PNG/SVG export. [Core, UI, native export and independent scan checks](testing/code-generators-validation.json) passed; release/platform acceptance remains separate. |
| Working Days Calculator<br>`working-days` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| World Clock<br>`world-clock` | Utilities → Calculators | source candidate; native OS verification pending | [Guide](TIME_WORKSPACES.md), [contract](testing/time-workspaces-contract.md) and [independent fixtures](testing/utilities-time-tools.json). Core checks passed; [host/UI/native and release gates](testing/time-workspaces-validation.json) remain separately tracked. |

### Design

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| 8px Grid Calculator<br>`grid-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Background Generator<br>`background-generator` | Utilities / Images / Slides | existing capability / unverified | [Mapped source](../../slides/crates/engine/src/cmd/shape.rs); Actual gradient/pattern fill primitives exist in slides. No CSS gradient/code generator, dedicated downloadable background tool or reference inventory preset parity. |
| Border Radius<br>`border-radius` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Color Blindness Simulator<br>`color-blindness-simulator` | Utilities / Images / Slides | planned | No standalone Color Blindness Simulator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Color Picker<br>`color-tools` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Contrast Checker<br>`contrast-checker` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSS Blob Generator<br>`css-blob-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| CSS Button Generator<br>`css-button-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| CSS clamp() Generator<br>`clamp-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CSS Noise Generator<br>`css-noise-generator` | Utilities / Images / Slides | planned | No standalone CSS Noise Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| CSS Pattern Generator<br>`css-pattern-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Font Pairing<br>`font-pairing` | Utilities / Images / Slides | planned | No standalone Font Pairing workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Font Preview<br>`font-inspector` | Utilities / Images / Slides | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/font.rs); Document font resolution/availability commands exist; no standalone arbitrary-font-file metadata/glyph/variable-axis inspector confirmed. |
| Glassmorphism Generator<br>`glassmorphism-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Golden Ratio Calculator<br>`golden-ratio` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Gradient Generator<br>`gradient-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Mesh Gradient Generator<br>`mesh-gradient-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Neo-Brutalism Generator<br>`neo-brutalism-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Neumorphism Generator<br>`neumorphism-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Noise Texture Generator<br>`noise-texture-generator` | Utilities / Images / Slides | planned | No standalone Noise Texture Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Palette Generator<br>`palette-generator` | Utilities / Images / Slides | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/design_generators.rs); registered in the 212-tool debug candidate with local preview integration. Core/host checks passed; [native visual/interaction acceptance](testing/next-design-tools-batch.md) and packages pending. |
| Pattern Generator<br>`pattern-generator` | Utilities / Images / Slides | existing capability / unverified | [Mapped source](../../slides/crates/engine/src/cmd/shape.rs); Actual gradient/pattern fill primitives exist in slides. No CSS gradient/code generator, dedicated downloadable background tool or reference inventory preset parity. |
| px ⇄ rem / em Converter<br>`px-to-rem` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Responsive Font Calculator<br>`responsive-font-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Shadow Generator<br>`css-shadow` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Spacing Calculator<br>`spacing-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SVG Inspector<br>`svg-inspector` | Utilities → Design | source candidate / integration checks passed | [SVG guide](SVG_WORKSPACES.md), [production evidence](testing/svg-workspaces-validation.json) and [12 independent examples](testing/utilities-svg-tools.json). Native dialogs/clipboard, signed runtime and release acceptance remain pending. |
| SVG Optimizer<br>`svg-optimizer` | Utilities → Design | source candidate / integration checks passed | [SVG guide](SVG_WORKSPACES.md), [production evidence](testing/svg-workspaces-validation.json) and [12 independent examples](testing/utilities-svg-tools.json). Native dialogs/clipboard, signed runtime and release acceptance remain pending. |
| SVG to PNG<br>`svg-to-png` | Utilities → Design | source candidate / integration checks passed | [SVG guide](SVG_WORKSPACES.md), [production evidence](testing/svg-workspaces-validation.json) and [12 independent examples](testing/utilities-svg-tools.json). Native dialogs/clipboard, signed runtime and release acceptance remain pending. |
| SVG Viewer<br>`svg-tools` | Utilities → Design | source candidate / integration checks passed | [SVG guide](SVG_WORKSPACES.md), [production evidence](testing/svg-workspaces-validation.json) and [12 independent examples](testing/utilities-svg-tools.json). Native dialogs/clipboard, signed runtime and release acceptance remain pending. |
| Text Shadow Generator<br>`text-shadow-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Type Scale<br>`type-scale` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Viewport Unit Calculator<br>`viewport-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/numbers.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |

### Security

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| 2FA Code Generator (TOTP)<br>`totp-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Decrypt File<br>`decrypt-file` | Utilities | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/file.rs); Actual supported-office/PDF protection exists, but no authenticated encrypted container for arbitrary files or reference inventory-compatible encrypted-file workflow. |
| Decrypt Text<br>`decrypt-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Encrypt File<br>`encrypt-file` | Utilities | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/file.rs); Actual supported-office/PDF protection exists, but no authenticated encrypted container for arbitrary files or reference inventory-compatible encrypted-file workflow. |
| Encrypt Text<br>`encrypt-text` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| EXIF Remover<br>`exif-remover` | Utilities | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Image export can omit metadata (MetadataPolicy::None) and location. Need explicit standalone metadata-removal flow and output inspection; do not infer lossless stripping. |
| EXIF Viewer<br>`exif-viewer` | Utilities | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/files/probe.rs); Images probes/inspects photo metadata. A complete standalone EXIF/GPS/tag inspector with parity across formats is not demonstrated. |
| File Hash / Checksum<br>`file-hash` | Utilities | source candidate; native OS verification pending | Streaming SHA family/HMAC/checksum workflow; native app category Files, original inventory category Utilities. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| Key Pair Generator<br>`key-pair-generator` | Utilities | planned | No user-facing Key Pair Generator workflow found. Internal asset checksums, auth tokens, file protection and RAND formulas do not establish this capability. |
| Passphrase Generator<br>`passphrase-generator` | Utilities | planned | No user-facing Passphrase Generator workflow found. Internal asset checksums, auth tokens, file protection and RAND formulas do not establish this capability. |
| Password Generator<br>`password-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| PIN Generator<br>`pin-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Random Base64 / Key Generator<br>`random-base64` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Random Hex Generator<br>`random-hex` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Random String Generator<br>`random-string` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| RSA Key Generator<br>`rsa-key-generator` | Utilities | planned | No user-facing RSA Key Generator workflow found. Internal asset checksums, auth tokens, file protection and RAND formulas do not establish this capability. |
| Secret Key Generator<br>`secret-generator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| SSH Key Generator<br>`ssh-key-generator` | Utilities | planned | No user-facing SSH Key Generator workflow found. Internal asset checksums, auth tokens, file protection and RAND formulas do not establish this capability. |
| Text Redactor<br>`text-redactor` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Token Inspector<br>`jwt-inspect` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/security.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |

### Pdf

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Add Date to PDF<br>`pdf-add-date` | PDF Tools / Reader | implemented, focused + scoped Mac passed; acceptance incomplete | `edit.date`: fixed editable ISO date, six positions, page range and preview; preserves existing marks. [Source and validation record](testing/pdf-tools-batch-validation.md). |
| Add Margins to PDF<br>`pdf-margins` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Page boxes/crop foundation exists; automatic whitespace crop, content scaling to named sizes and added binding margins need exact workflow validation. |
| Add Page Numbers<br>`pdf-page-numbers` | PDF Tools / Reader | existing capability / unverified | Visible **Page numbers** preset (`edit.page_numbers`) adds numbered header/footer text, preserving logical labels and existing marks. Four unit and two integration checks passed; [results and reproduction](testing/pdf-rotation-numbering-validation.md). Native acceptance, broader options and package delivery remain pending; excluded from the 202 baseline. |
| Add Watermark<br>`pdf-watermark` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Bates Numbering<br>`pdf-bates` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Change PDF Password<br>`pdf-change-password` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Compare PDFs<br>`pdf-compare` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/compare.rs); PDF compare and side-by-side exist; blink/overlay/difference/per-page scoring exact target semantics need verification. |
| Compress PDF<br>`pdf-compress` | Compress | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Crop PDF<br>`pdf-crop` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Page boxes/crop foundation exists; automatic whitespace crop, content scaling to named sizes and added binding margins need exact workflow validation. |
| Delete Pages<br>`pdf-delete-pages` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Duplicate Pages<br>`pdf-duplicate` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Extract Odd or Even Pages<br>`pdf-extract-odd-even` | PDF Tools / Reader | implemented, focused + scoped Mac passed; acceptance incomplete | `page.extract_subset`: physical Odd/Even pages, range narrowing and empty-result rejection. Combined extraction preserves source pages; separate-file deletion follows successful saves. [Validation record](testing/pdf-tools-batch-validation.md). |
| Extract Pages<br>`pdf-extract` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Extract PDF Images<br>`pdf-images` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/workflows/export_ui.rs); Embedded-image extraction exists; verify handling of masks, colorspaces and duplicate images against target behavior. |
| Flatten PDF Form<br>`pdf-flatten` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| HTML to PDF<br>`html-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../src/source_view.rs); HTML/source viewing and document export are adjacent, not a browser-quality sanitized HTML print pipeline. Dedicated rendering/sanitization required. |
| Images to PDF<br>`images-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Markdown to PDF<br>`markdown-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../src/office_preview.rs); Writer/Slides local conversion and PDF export exist. Layout/fonts/script coverage vary; any-language fidelity is not guaranteed. |
| Merge Front & Back Scans<br>`pdf-interleave` | PDF Tools / Reader | existing capability / unverified | Direct front/back workflow and bounded automation are implemented; [30 focused regressions, scoped native confirmation and desktop visual review passed](testing/pdf-interleave-validation.md). Native Save/reopen and package acceptance remain pending, so this row is not promoted yet. |
| Merge PDF<br>`pdf-merge` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| N-up PDF (Pages per Sheet)<br>`pdf-n-up` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/automation/src/printing.rs); Print imposition supports n-up/booklet; stand-alone transformed PDF download and Android printing/export parity need verification. |
| Page Organizer<br>`pdf-organizer` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Annotator<br>`pdf-annotate` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Attachment Extractor<br>`pdf-attachments` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Booklet Maker<br>`pdf-booklet` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/automation/src/printing.rs); Print imposition supports n-up/booklet; stand-alone transformed PDF download and Android printing/export parity need verification. |
| PDF Color Space Inspector<br>`pdf-color-space` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Document properties/font/security/space-audit structures exist; verify every requested field and provide clearer utility entrypoint. |
| PDF Editor<br>`pdf-editor` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Font Inspector<br>`pdf-fonts` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Document properties/font/security/space-audit structures exist; verify every requested field and provide clearer utility entrypoint. |
| PDF Header & Footer<br>`pdf-header-footer` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Metadata<br>`pdf-inspector` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Page Counter<br>`pdf-page-counter` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Engine/page metadata has count and geometry. Latest APK receipt explicitly found no persistent page counter in compact rail; add visible phone counter. |
| PDF Page Size & Orientation<br>`pdf-page-dimensions` | PDF Tools / Reader | implemented, focused + scoped Mac passed; acceptance incomplete | `file.page_dimensions`: read-only per-page paper/crop geometry with rotation, UserUnit, units and explicit unavailable values. [Validation record](testing/pdf-tools-batch-validation.md). |
| PDF Presentation Mode<br>`pdf-presentation` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/app/window.rs); User-triggered fullscreen and keyboard navigation exist; phone fullscreen auto-prompt intentionally suppressed. |
| PDF Screenshot<br>`pdf-screenshot` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Snapshot selection exists; direct region-to-PNG save workflow and output-resolution controls need verification. |
| PDF Size Analyzer<br>`pdf-size-analyzer` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Document properties/font/security/space-audit structures exist; verify every requested field and provide clearer utility entrypoint. |
| PDF Structure Inspector<br>`pdf-structure` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Document properties/font/security/space-audit structures exist; verify every requested field and provide clearer utility entrypoint. |
| PDF Studio<br>`pdf-studio` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF to HTML<br>`pdf-to-html` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/compare.rs); HTML/simple HTML exporters exist; heuristic text semantics and reading order need fixture checks. |
| PDF to Images<br>`pdf-to-images` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/workflows/export_ui.rs); PNG/JPEG/TIFF raster export and DPI exist; keep resource limits rather than promise unbounded DPI. |
| PDF to JPG<br>`pdf-to-jpg` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/workflows/export_ui.rs); `export.image` already offers JPEG, page ranges and DPI and JPEG quality. The catalogue label “Image (PNG)” understates PNG/JPEG/TIFF support; verify saved format, dimensions and phone discoverability. |
| PDF to PNG<br>`pdf-to-png` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/workflows/export_ui.rs); `export.image` already offers PNG, page ranges and DPI. The catalogue label “Image (PNG)” understates PNG/JPEG/TIFF support; verify saved format, dimensions and phone discoverability. |
| PDF to Text<br>`pdf-to-text` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF to WebP<br>`pdf-to-webp` | PDF Tools / Reader | implemented, focused + scoped Mac passed; acceptance incomplete | `export.webp`: direct lossless page export, checked raster limits, disclosed DPI reduction and cooperative cancellation. [Validation record](testing/pdf-tools-batch-validation.md). |
| PDF Version Checker<br>`pdf-version` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/ui-egui/src/dialogs/properties.rs); Document properties/font/security/space-audit structures exist; verify every requested field and provide clearer utility entrypoint. |
| PDF Viewer<br>`pdf-viewer` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| PDF Word Counter<br>`pdf-word-counter` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Word count dialog exists; reading-time/per-page breakdown target coverage requires verification. |
| PowerPoint to PDF<br>`pptx-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../src/office_preview.rs); Writer/Slides local conversion and PDF export exist. Layout/fonts/script coverage vary; any-language fidelity is not guaranteed. |
| Protect PDF<br>`pdf-protect` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Redact PDF (secure)<br>`pdf-redact` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Search/area marks and apply/sanitize workflow exist. Test removal from content/resources rather than equating visual black boxes with redaction. |
| Remove Pages by Range<br>`pdf-delete-blank` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Catalogue description actually says delete explicit ranges, which existing Delete pages covers. Automatic blank-page detection is not established; do not infer it from tool slug. |
| Remove PDF Metadata<br>`pdf-remove-metadata` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Properties and sanitization foundation exists; expose narrow metadata-only removal preserving unrelated content and signatures expectations. |
| Reorder Pages<br>`pdf-reorder` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Resize PDF Pages<br>`pdf-resize` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Page boxes/crop foundation exists; automatic whitespace crop, content scaling to named sizes and added binding margins need exact workflow validation. |
| Restrict PDF Permissions<br>`pdf-restrict` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Reverse Pages<br>`pdf-reverse` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Rotate Pages<br>`pdf-rotate` | PDF Tools / Reader | existing capability / unverified | **Rotate** opens `page.rotate_dialog`; confirmation uses the original document revision and page selection. Catalogue regression plus six dialog checks passed, including cancellation, stale targets, filters, undo/redo and saved-byte reopen; [results](testing/pdf-rotation-numbering-validation.md). Native acceptance and package delivery remain pending; excluded from the 202 baseline. |
| Sign PDF<br>`pdf-sign` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Split PDF<br>`pdf-split` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Core operation has dispatched Reader/PDF Tools implementation. Verify exact settings, output fidelity/security and phone discoverability rather than treating command presence as tested parity. |
| Text to PDF<br>`text-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../src/office_preview.rs); Writer/Slides local conversion and PDF export exist. Layout/fonts/script coverage vary; any-language fidelity is not guaranteed. |
| Unlock PDF<br>`pdf-unlock` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../../reader/crates/engine/src/commands.rs); Authorized password/unlock workflow exists; cannot promise bypassing unknown strong passwords or ignoring restrictions. |
| Word to PDF<br>`docx-to-pdf` | PDF Tools / Reader | existing capability / unverified | [Mapped source](../src/office_preview.rs); Writer/Slides local conversion and PDF export exist. Layout/fonts/script coverage vary; any-language fidelity is not guaranteed. |

### Images

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Add Border & Frame<br>`image-border` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/print.rs); Print layout has image border/stroke/background; standalone padded/shadowed raster export needs a wrapper/new rendering path. |
| Add Caption to Image<br>`add-caption` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/watermark.rs); Text watermark renderer reusable; outlined arbitrary text/caption bars/meme layout workflow needs new controls and rendering. |
| Add Text to Image<br>`add-text-to-image` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/watermark.rs); Text watermark renderer reusable; outlined arbitrary text/caption bars/meme layout workflow needs new controls and rendering. |
| App Icon Generator<br>`app-icon-generator` | Utilities → Images | implemented source; acceptance pending | [Registry](../crates/local-tools/src/icons.rs), [icon guide](ICON_TOOLS.md) and [verification](testing/icon-tools-validation.json). Exports 19 iOS/Android PNG sizes in a ZIP from an image, letters or emoji; no ICNS or platform project metadata claim. Corrected full-app runtime, native and release acceptance remain pending. |
| AVIF to JPG<br>`avif-to-jpg` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| AVIF to PNG<br>`avif-to-png` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| Batch Compressor<br>`batch-compress` | Compress | existing capability / unverified | [Mapped source](../src/compress_engine.rs); Image compression queue exists; reference inventory-specific live quality preview/one-click WebP/folder workflow requires a wrapper. Presets may resize and only publish smaller results. |
| Batch Converter<br>`batch-convert` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Batch Crop to Ratio<br>`batch-crop` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/develop.rs); Crop and sync/batch export exist; batch aspect presets, padding/framing and per-image composition need a dedicated guided workflow. |
| Batch Resize<br>`batch-resize` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Batch Rotate<br>`batch-rotate` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Black & White Threshold<br>`threshold-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Blur & Redact<br>`image-redact` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Local masking/effects are reusable; irreversible redaction/pixelation and safe flattened output are not established. Do not equate reversible photo edits with privacy redaction. |
| Blur Image<br>`blur-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| BMP to PNG<br>`bmp-to-png` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| Browser Mockup<br>`browser-mockup` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Circle Crop<br>`circle-crop` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Color Blindness Check (Image)<br>`image-color-blindness` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Color Extractor<br>`color-extractor` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Colorize Image<br>`colorize-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Contact Sheet<br>`contact-sheet` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/contact_sheet.rs); Captioned contact-sheet PDF export exists; add image-output if reference inventory requires raster download. |
| Duotone Effect<br>`duotone-generator` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Edge Detection<br>`edge-detection` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Emboss Effect<br>`emboss-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Favicon Generator<br>`favicon-generator` | Utilities → Images | implemented source; acceptance pending | [Registry](../crates/local-tools/src/icons.rs), [icon guide](ICON_TOOLS.md) and [verification](testing/icon-tools-validation.json). Exports website PNGs, a multi-frame ICO, web manifest and installation HTML from an image, letters or emoji. Corrected full-app runtime, native and release acceptance remain pending. |
| Film Grain<br>`film-grain` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Gamma Correction<br>`gamma-correction` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| GIF Maker<br>`gif-maker` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| GIF to PNG<br>`gif-to-png` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/codecs/src/lib.rs); Still-image decoder/export may read GIF; animated frame selection/preservation and actual import path not verified. |
| Grayscale Image<br>`grayscale-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Green Screen Remover<br>`green-screen-remover` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Masks and alpha-capable formats are related primitives; dedicated transparency extraction/white-threshold/chroma-key and spill handling not established. Optional AI masks are not equivalent. |
| Halftone Generator<br>`halftone-generator` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Hue Shift<br>`hue-shift` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Image Combiner<br>`image-combine` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/contact_sheet.rs); Contact sheets/panorama are adjacent primitives, not fixed edge-to-edge raster stitching. New composition utility required. |
| Image Compare<br>`image-compare` | Images / Reader | existing capability / unverified | [Mapped source](../src/reader_tabs.rs); Reader side-by-side and editor before/after exist; arbitrary-image difference/slider utility needs validation or new UI. |
| Image Compressor<br>`image-compress` | Compress | existing capability / unverified | [Mapped source](../src/compress_engine.rs); Image compression queue exists; reference inventory-specific live quality preview/one-click WebP/folder workflow requires a wrapper. Presets may resize and only publish smaller results. |
| Image Converter<br>`image-convert` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Cropper<br>`image-crop` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Dimensions<br>`image-dimensions` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Effects<br>`image-effects` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/develop.rs); Curves/color grading/local effects/lens blur provide related primitives; exact named whole-image filter and export semantics need a dedicated implementation/verification. |
| Image Filters<br>`image-filters` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/develop.rs); Develop treatment/presets/effects cover core operation; map named presets carefully rather than promise matching aesthetics. |
| Image Flipper<br>`image-flip` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Metadata<br>`image-metadata` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/query.rs); Photo inspection and metadata exist; expose direct EXIF/GPS utility and verify raw field coverage. |
| Image Optimizer<br>`image-optimizer` | Images / Reader | existing capability / unverified | [Mapped source](../src/compress_engine.rs); Image compression queue exists; reference inventory-specific live quality preview/one-click WebP/folder workflow requires a wrapper. Presets may resize and only publish smaller results. |
| Image Resizer<br>`image-resize` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Rotator<br>`image-rotate` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Image Splitter<br>`image-split` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Image to ASCII Art<br>`image-to-ascii` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Image to Base64<br>`image-to-base64` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Image to ICO<br>`image-to-ico` | Utilities → Images | implemented source; acceptance pending | [Registry](../crates/local-tools/src/icons.rs), [icon guide](ICON_TOOLS.md) and [verification](testing/icon-tools-validation.json). Exports a PNG-backed ICO with selected 16, 24, 32, 48, 64, 128 and 256-pixel frames. Corrected full-app runtime, native and release acceptance remain pending. |
| Image Viewer<br>`image-viewer` | Images / Reader | existing capability / unverified | [Mapped source](../src/image_view.rs); Fit/zoom/pan/fullscreen and reader tabs exist; verify sequential keyboard browsing matches target workflow. |
| Image Watermark<br>`image-watermark` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Existing export/crop/orientation/metadata workflows cover core operation; add direct utility entrypoint and validate parameter/format behavior. |
| Invert Colors<br>`invert-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| JPG to PNG<br>`jpg-to-png` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| JPG to WebP<br>`jpg-to-webp` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| Laptop Mockup<br>`laptop-mockup` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Letter / Emoji Favicon<br>`text-favicon` | Utilities → Images | implemented source; acceptance pending | [Registry](../crates/local-tools/src/icons.rs), [icon guide](ICON_TOOLS.md) and [verification](testing/icon-tools-validation.json). Shapes one to four letter/emoji graphemes with installed Mac fonts and exports website icons with weight, color, shape and padding controls. Corrected full-app runtime, native and release acceptance remain pending. |
| macOS Window Frame<br>`macos-window-frame` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Meme Generator<br>`meme-generator` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/watermark.rs); Text watermark renderer reusable; outlined arbitrary text/caption bars/meme layout workflow needs new controls and rendering. |
| Palette from Image<br>`image-palette` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Phone Mockup<br>`phone-mockup` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Photo Editor<br>`photo-editor` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/develop.rs); Non-destructive crop/develop/local adjustments exist; generic annotation and freely layered photo composition are not established. |
| Photo to Pencil Sketch<br>`photo-to-sketch` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Pixelate<br>`image-pixelate` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Local masking/effects are reusable; irreversible redaction/pixelation and safe flattened output are not established. Do not equate reversible photo edits with privacy redaction. |
| Pixelate Image<br>`pixel-art-maker` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Placeholder Image Generator<br>`placeholder-image` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| PNG to JPG<br>`png-to-jpg` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| PNG to WebP<br>`png-to-webp` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| Posterize Image<br>`posterize-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Remove Metadata<br>`remove-metadata` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Export metadata policy exists, but byte-preserving EXIF/GPS removal without re-encoding is not established. |
| Remove Solid Background<br>`remove-background` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Masks and alpha-capable formats are related primitives; dedicated transparency extraction/white-threshold/chroma-key and spill handling not established. Optional AI masks are not equivalent. |
| Remove White Background<br>`remove-white-background` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Masks and alpha-capable formats are related primitives; dedicated transparency extraction/white-threshold/chroma-key and spill handling not established. Optional AI masks are not equivalent. |
| Rotate, Flip & Crop (Batch)<br>`image-transform` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/develop.rs); Crop and sync/batch export exist; batch aspect presets, padding/framing and per-image composition need a dedicated guided workflow. |
| Rounded Corners<br>`rounded-corners` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Screenshot Studio<br>`screenshot-studio` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Sepia Filter<br>`sepia-filter` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Sharpen Image<br>`sharpen-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Signature Extractor<br>`signature-extractor` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/masks.rs); Masks and alpha-capable formats are related primitives; dedicated transparency extraction/white-threshold/chroma-key and spill handling not established. Optional AI masks are not equivalent. |
| Solarize<br>`solarize-image` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-spatial-validation.json); dedicated image preset with strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| Sprite Sheet Generator<br>`sprite-sheet-generator` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Stitch Images (Side by Side)<br>`screenshot-stitch-horizontal` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/contact_sheet.rs); Contact sheets/panorama are adjacent primitives, not fixed edge-to-edge raster stitching. New composition utility required. |
| Stitch Screenshots (Vertical)<br>`screenshot-stitch-vertical` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/contact_sheet.rs); Contact sheets/panorama are adjacent primitives, not fixed edge-to-edge raster stitching. New composition utility required. |
| Vignette<br>`vignette-effect` | Images / Reader | source candidate / focused verification | [Implementation and evidence](testing/image-tonal-validation.json); dedicated effect with controls, strength, preview and new-copy export. Native/release acceptance and GIF/SVG parity remain pending. |
| WebP to JPG<br>`webp-to-jpg` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| WebP to PNG<br>`webp-to-png` | Images / Reader | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Import/export codecs support conversion foundation and batch export; add specific entrypoint, validate alpha/color/metadata and Android codec cases. |
| Windows Window Frame<br>`windows-window-frame` | Images / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |

### Media

Audio/video playback lives in Reader; audio editing currently lives inside the
Video workspace (**Add audio → Export audio**). There is no separate Audio
workspace. Desktop export uses local FFmpeg/ffprobe; Android supports a narrower
video-only export path and does not support audio/video compression. See the
[source and navigation audit](testing/existing-images-media-audit.md) for exact
entry points, platform limits and acceptance recipes. These are source findings,
not packaged-platform test results.

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Audio Fade In / Out<br>`audio-fade` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Audio Inspector<br>`audio-inspector` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Audio Joiner<br>`audio-joiner` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Audio Spectrogram<br>`audio-spectrogram` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Audio to WAV Converter<br>`audio-converter` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Audio Trimmer<br>`audio-trimmer` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Binaural Beats<br>`binaural-beats` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Change Audio Speed<br>`audio-speed` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Change Audio Volume<br>`audio-volume` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Change Tempo (Keep Pitch)<br>`audio-tempo` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Change Video Speed<br>`video-speed` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Compress Video<br>`video-compress` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Crop Video<br>`video-crop` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| DTMF Tone Generator<br>`dtmf-generator` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Extract Audio from Video<br>`extract-audio` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Frequency Sweep<br>`frequency-sweep` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| GIF Frame Extractor<br>`gif-frames` | Video → Media tools | source candidate / scoped checks passed | [GIF validation](testing/gif-tools-validation.json): 90 component tests, 417 independent cases and 486 reviewed states. Current Mac debug build and all 36 authenticated Media workflows pass; foreground input and release DMG gates remain. |
| Images to GIF<br>`gif-maker-media` | Video → Media tools | source candidate / scoped checks passed | [GIF validation](testing/gif-tools-validation.json): 90 component tests, 417 independent cases and 486 reviewed states. Current Mac debug build and all 36 authenticated Media workflows pass; foreground input and release DMG gates remain. |
| Metronome<br>`metronome` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Normalize Audio<br>`normalize-audio` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Pitch Shifter<br>`audio-pitch` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Remove Audio from Video<br>`mute-video` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Remove Silence<br>`remove-silence` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-finish-validation.json): 79 component tests, 340 independent output cases, 426 reviewed states and quick verification. Native/package gates are recorded separately. |
| Resize Video<br>`video-resize` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Reverse Audio<br>`reverse-audio` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-finish-validation.json): 79 component tests, 340 independent output cases, 426 reviewed states and quick verification. Native/package gates are recorded separately. |
| Rotate / Flip Video<br>`video-rotate` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Screen Recorder<br>`screen-recorder` | Video / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Stereo ↔ Mono<br>`stereo-to-mono` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Tone Generator<br>`tone-generator` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-lab-validation.json): 66 component tests, 107 new independent cases, 178 earlier cases rerun, real 300-second synthesis benchmark. Native and packaged acceptance pending. |
| Trim Video<br>`video-trim` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Video Converter (WebM / MP4)<br>`video-converter` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Video Frame Extractor<br>`video-frames` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Video Metadata<br>`video-inspector` | Video → Media tools | source candidate / scoped checks passed; acceptance pending | [Media tools](MEDIA_TOOLS.md); dedicated original native form and bounded local engine. [Validation](testing/media-tools-validation.json) records component, decoded output, rendered forms and seven host workflows; native input/package acceptance remains separate. |
| Video Thumbnails<br>`video-thumbnails` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/video-tools-validation.json); 48 component tests, 178 independent jobs, reviewed forms and 23 running-app workflows. [Density changes](testing/media-density-validation.json) pass component checks; native layout, physical input and packaged acceptance remain pending. |
| Video to GIF<br>`video-to-gif` | Video → Media tools | source candidate / scoped checks passed | [GIF validation](testing/gif-tools-validation.json): 90 component tests, 417 independent cases and 486 reviewed states. Current Mac debug build and all 36 authenticated Media workflows pass; foreground input and release DMG gates remain. |
| Voice Recorder<br>`voice-recorder` | Video / Reader | existing capability / unverified | [Mapped source](../src/voice.rs); Microphone/dictation infrastructure is not a general exportable audio recorder; implement recording controls/format choice. |
| Waveform Viewer<br>`audio-waveform` | Video → Media tools | source candidate / scoped checks passed | [Current validation](testing/audio-tools-validation.json); 33 tests, 97 media/audio jobs, reviewed forms and all 15 Mac host exports passed. Native input/listening and package acceptance remain pending. |
| Webcam Photo<br>`webcam-photo` | Video / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| Webcam Recorder<br>`webcam-recorder` | Video / Reader | planned | No dedicated equivalent found in scoped source audit; implement and validate this workflow. |
| White / Pink / Brown Noise<br>`noise-generator` | Video → Media tools | source candidate / scoped checks passed | [Validation](testing/audio-finish-validation.json): 79 component tests, 340 independent output cases, 426 reviewed states and quick verification. Native/package gates are recorded separately. |

### Files

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Archive Browser<br>`zip-browser` | Files / Archives | existing capability / unverified | [Mapped source](../src/archive_view.rs); Native ZIP listing/filter/selection/extraction implemented; preserve safety limits and new destination folders. |
| Batch Image Processor<br>`batch-images` | Images | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export/options.rs); Batch image export/compression exists; ZIP-packaged results and unified resize/convert queue need new wrapper. |
| Batch Rename<br>`batch-rename` | Files | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/manage.rs); Photo library rename exists; general file-pattern rename with ZIP download/new-copy semantics not implemented. |
| Duplicate File Finder<br>`duplicate-files` | Files | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/cmd/similar.rs); Photo duplicate/similarity machinery may help, but arbitrary-file exact content-hash duplicate finder not established. |
| File Compare<br>`file-compare` | Files | source candidate; scoped native checks passed; release pending | Streaming full-byte comparison, first offset, differing count and both SHA-256 digests. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| File Inspector<br>`file-inspector` | Files | existing capability / unverified | [Mapped source](../src/workspace.rs); Per-format detection/inspection exists, not arbitrary-file magic/hex inspector or broad content-based type utility. |
| File Size Analyzer<br>`file-size-analyzer` | Files | source candidate; native OS verification pending | Metadata-only logical totals, largest files and type/folder grouping. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| File Type Detector<br>`file-type-detector` | Files | existing capability / unverified | [Mapped source](../src/workspace.rs); Per-format detection/inspection exists, not arbitrary-file magic/hex inspector or broad content-based type utility. |
| Folder Overview<br>`folder-inspector` | Files | source candidate; native OS verification pending | Explicit folder selection with bounded metadata summaries and no symlink traversal. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| Hex Viewer<br>`hex-viewer` | Files | source candidate; native OS verification pending | Paged byte windows, overlapping search, numeric inspector and streamed dump export. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| ZIP Creator<br>`zip-create` | Files / Archives | source candidate; native OS verification pending | Store/Deflate creation plus bounded listing, selected extraction and repackaging through an isolated ZIP fork. [Guide](FILE_WORKSPACES.md); [core/app/signed verification and pending native/release gates](testing/file-tools-validation.json). |
| ZIP Extractor<br>`zip-tool` | Files / Archives | existing capability / unverified | [Mapped source](../src/archive_view.rs); Native ZIP listing/filter/selection/extraction implemented; preserve safety limits and new destination folders. |

### Business

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Break-even Calculator<br>`break-even-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Commission Calculator<br>`commission-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Conversion Rate Calculator<br>`conversion-rate` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| CPC Calculator<br>`cpc-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| CPM Calculator<br>`cpm-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Credit Note<br>`credit-note` | Utilities | planned | No standalone Credit Note workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| CTR Calculator<br>`ctr-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| Expense Report<br>`expense-report` | Utilities | planned | No standalone Expense Report workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Freelance Rate Calculator<br>`freelance-rate-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| Hourly ↔ Annual Salary<br>`salary-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| Invoice Generator<br>`invoice-generator` | Utilities | planned | No standalone Invoice Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Markup Calculator<br>`markup-calculator` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Packing Slip<br>`packing-slip` | Utilities | planned | No standalone Packing Slip workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Profit Margin Calculator<br>`profit-margin` | Utilities | implemented, core passed; acceptance incomplete | [Registry](../crates/local-tools/src/business.rs); core unit and catalogue tests passed; full UI/platform acceptance incomplete. |
| Proforma Invoice<br>`proforma-invoice` | Utilities | planned | No standalone Proforma Invoice workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Purchase Order Generator<br>`purchase-order` | Utilities | planned | No standalone Purchase Order Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Quote / Estimate Generator<br>`quote-generator` | Utilities | planned | No standalone Quote / Estimate Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Receipt Generator<br>`receipt-generator` | Utilities | planned | No standalone Receipt Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Revenue Calculator<br>`revenue-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| ROAS Calculator<br>`roas-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| ROI Calculator<br>`roi-calculator` | Utilities | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/business_metrics.rs); registered with labelled options and JSON formulas. Eight focused core tests cover [25 exact fixtures](testing/utilities-business-metrics.json); host form/native/package acceptance pending. |
| Simple Bill Generator<br>`bill-generator` | Utilities | planned | No standalone Simple Bill Generator workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |
| Timesheet to Invoice<br>`invoice-hours` | Utilities | planned | No standalone Timesheet to Invoice workflow found in the host workspace/action inventory. Requires a dedicated input/options/result workflow; generic document editing is not parity. |

### Social

| Tool / ID | Native home | Status | Source / next step |
| --- | --- | --- | --- |
| Caption Formatter<br>`caption-formatter` | Utilities → Text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/social.rs); Blank-line protection, optional line/space cleanup and moving unique hashtags with Dots/Blank line separators; shared engine with Line Break Formatter. [Contracts](testing/social-tools-contract.md); [70 positive/14 negative fixtures](testing/utilities-social-tools.json). Core 209-unit/15-integration and host 86-test runs passed, including all 242 desktop/narrow forms; three final focused workflow/visibility tests passed via the recovered linked executable after a Cargo storage-guard interruption (not a Cargo pass). [Scoped GPU review](testing/utilities-242-final-render-review.json) covers 12 cases/38 images, including the corrected thread preview. Mac development build/quick check, 513 runtime fixtures and six scoped native Run clicks passed; Unicode shaping, broader native editing/file panels and current DMG/release/audit remain outside this acceptance scope. [Batch evidence](testing/utilities-social-validation.json). |
| Hashtag Formatter<br>`hashtag-formatter` | Utilities → Text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/social.rs); NFC phrase cleanup, CamelCase/Lowercase/As typed, case-insensitive uniqueness, alphabetical sort, maximum and space/line output. [Contracts](testing/social-tools-contract.md); [70 positive/14 negative fixtures](testing/utilities-social-tools.json). Core 209-unit/15-integration and host 86-test runs passed, including all 242 desktop/narrow forms; three final focused workflow/visibility tests passed via the recovered linked executable after a Cargo storage-guard interruption (not a Cargo pass). [Scoped GPU review](testing/utilities-242-final-render-review.json) covers 12 cases/38 images, including the corrected thread preview. Mac development build/quick check, 513 runtime fixtures and six scoped native Run clicks passed; Unicode shaping, broader native editing/file panels and current DMG/release/audit remain outside this acceptance scope. [Batch evidence](testing/utilities-social-validation.json). |
| Instagram Post (1080×1080)<br>`instagram-post-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| Instagram Story (1080×1920)<br>`instagram-story-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| Line Break Formatter<br>`line-break-formatter` | Utilities → Text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/social.rs); Same formatting engine and controls as Caption Formatter, exposed through its own exact inventory route; not an independent algorithm. [Contracts](testing/social-tools-contract.md); [70 positive/14 negative fixtures](testing/utilities-social-tools.json). Core 209-unit/15-integration and host 86-test runs passed, including all 242 desktop/narrow forms; three final focused workflow/visibility tests passed via the recovered linked executable after a Cargo storage-guard interruption (not a Cargo pass). [Scoped GPU review](testing/utilities-242-final-render-review.json) covers 12 cases/38 images, including the corrected thread preview. Mac development build/quick check, 513 runtime fixtures and six scoped native Run clicks passed; Unicode shaping, broader native editing/file panels and current DMG/release/audit remain outside this acceptance scope. [Batch evidence](testing/utilities-social-validation.json). |
| LinkedIn Banner (1584×396)<br>`linkedin-banner-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| LinkedIn Post (1200×627)<br>`linkedin-post-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| Open Graph Image (1200×630)<br>`og-image-maker` | Images / Slides | existing capability / unverified | [Mapped source](../src/whiteboard.rs); Text/shape/image composition and export are reusable; no social/OG template editor, platform safe areas or URL metadata renderer exists. |
| Profile Picture Maker<br>`profile-picture-maker` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| Social Character Counter<br>`social-character-counter` | Utilities | existing capability / unverified | [Mapped source](../../writer/crates/engine/src/cmd/review/proofing.rs); Writer exposes counts, but its lines are laid-out document lines, not newline counts. No reading-time/frequency analyzer or social-platform weighting/limits. |
| Social Image Maker<br>`social-image-maker` | Images / Slides | existing capability / unverified | [Mapped source](../src/whiteboard.rs); Text/shape/image composition and export are reusable; no social/OG template editor, platform safe areas or URL metadata renderer exists. |
| Social Image Resizer<br>`social-image-resizer` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| Thread Splitter<br>`thread-splitter` | Utilities → Text | implemented source; acceptance pending | [Rust source](../crates/local-tools/src/social.rs); Numbered posts with source-preserving grapheme/entity boundaries, X v3 weights, recognized Mastodon URL/handle concessions and SMS encoding budgets; Threads/Bluesky use composer grapheme counts, not full publishing validation. [Contracts](testing/social-tools-contract.md); [70 positive/14 negative fixtures](testing/utilities-social-tools.json). Core 209-unit/15-integration and host 86-test runs passed, including all 242 desktop/narrow forms; three final focused workflow/visibility tests passed via the recovered linked executable after a Cargo storage-guard interruption (not a Cargo pass). [Scoped GPU review](testing/utilities-242-final-render-review.json) covers 12 cases/38 images, including the corrected thread preview. Mac development build/quick check, 513 runtime fixtures and six scoped native Run clicks passed; Unicode shaping, broader native editing/file panels and current DMG/release/audit remain outside this acceptance scope. [Batch evidence](testing/utilities-social-validation.json). |
| X / Twitter Header (1500×500)<br>`x-header-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| X / Twitter Post Image (1600×900)<br>`x-post-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| YouTube Banner (2560×1440)<br>`youtube-banner-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
| YouTube Thumbnail (1280×720)<br>`youtube-thumbnail-image` | Images / Slides | existing capability / unverified | [Mapped source](../../lightcraft/crates/engine/src/export.rs); Photo crop and export sizing exist; platform dimensions, safe areas, round masks, preset selection and multi-size export need a dedicated workflow. Android font/export limitations remain. |
