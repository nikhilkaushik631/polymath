# JellyKit inventory and Polymath gap plan

**Research date: 9 December 2026. Scope: inventory and planning only.** No tools were implemented, application builds produced, runtimes installed or user documents uploaded in this pass.

JellyKit exposes **548 unique tools**, spread across **697 category appearances**. Many entries are conversion directions, size presets or related operations sharing an underlying engine. Polymath should implement those named capabilities through reusable native workflows, rather than create 548 unrelated screens.

## Complete inventory

- [All 548 tools, grouped by category](TOOLS.md): every tool name, official link and Polymath source finding.
- [Sortable CSV](tools.csv): category memberships, source evidence, gaps and platform notes for every tool.
- [Structured catalogue](catalogue.json): the same inventory plus category/status totals.
- [Browser observations](observations.json): what was actually inspected or tested, including offline behavior.
- [Polymath source baseline](source-baseline.json): commits and hashes of 104 referenced files. Sibling engines have integration changes; their commit IDs alone do not describe the audited source.

| Category | Listed on JellyKit | Unique primary tools |
| --- | ---: | ---: |
| [Images](https://jellykit.site/images/) | 99 | 86 |
| [PDF](https://jellykit.site/pdf/) | 62 | 61 |
| [Data](https://jellykit.site/data/) | 38 | 25 |
| [Developer](https://jellykit.site/developer/) | 134 | 91 |
| [Text](https://jellykit.site/text/) | 69 | 61 |
| [Design](https://jellykit.site/design/) | 45 | 33 |
| [Files](https://jellykit.site/files/) | 17 | 12 |
| [Utilities](https://jellykit.site/utilities/) | 91 | 79 |
| [Business](https://jellykit.site/business/) | 32 | 23 |
| [Social](https://jellykit.site/social/) | 33 | 17 |
| [Security](https://jellykit.site/security/) | 36 | 20 |
| [Media](https://jellykit.site/media/) | 41 | 40 |
| **Total** | **697 appearances** | **548 tools** |

Counts come from deduplicated category cards; primary ownership follows each card's `data-cat`. All 548 identifiers also matched the retrieved sitemap URLs. The sitemap fetch was capped at 1,000 URLs, so this is a cross-check, not a claim that every localized/content URL was crawled. [Career](https://jellykit.site/career/) shows a badge of 1 but contains a sponsored external Clave service card, not a local `/tools/` entry. It is excluded from 548.

The catalogue is complete for the observed category listings. Individual tools' nested options, output fidelity and edge cases were **not exhaustively exercised**. Detailed inspection sampled Settings, privacy, HTTP Client, LaTeX, Word Counter and media/editor descriptions. Treat advertised capabilities as requirements to investigate, not proof of correct implementation.

## What the “Local” option actually does

The **Local** control opens an explanatory status popover. It does not switch to a separate desktop edition or install an offline package. JellyKit describes browser-side processing with JavaScript/WebAssembly, Canvas and workers; results are saved using browser downloads. Projects and preferences stay in that browser profile, without account-based synchronization. [Privacy explanation](https://jellykit.site/privacy/)

Settings expose Light/Dark/System themes, sidebar collapse, recent-file metadata, tool history and local-data deletion. Optional copies of recent files are **off by default** and limited to **25 MB per file**; this is a recent-copy limit, not a universal processing limit. [Settings](https://jellykit.site/settings/)

### Observed offline and network behavior

| Check | Result | Implication |
| --- | --- | --- |
| Loaded Word Counter, then disabled networking | Synthetic input `one two three` produced 3 words and 13 characters | This loaded tool computed locally. |
| Reloaded the same page while offline | `ERR_INTERNET_DISCONNECTED` | Reliable offline reopening failed in this fresh research browser profile. |
| Service-worker registration | `/sw.js` returned 404; zero registrations and no controller | The site's offline-caching claim was not established in this test. |
| Web app manifest | Available; standalone display and root start URL | Install metadata exists; successful installation/offline launch was not verified. |
| Page networking | Analytics script and a successful POST to `analytics.jellykit.site/api/send` observed | “Local processing” does not mean zero network traffic. |
| HTTP Client interface | Direct requests to a user-specified endpoint, with CORS restrictions | This tool intentionally uses networking; no request was sent during the audit. |

The privacy page identifies self-hosted Umami visit/sponsor analytics. Observing those requests does **not** establish that document content is transmitted. Conversely, the generic HTTP Client FAQ's blanket no-network wording is inconsistent with its actual request interface. Use the specific behavior, not blanket marketing claims. [Privacy](https://jellykit.site/privacy/), [HTTP Client](https://jellykit.site/tools/http-client/)

The [LaTeX editor](https://jellykit.site/tools/latex-editor/) advertises an initial **approximately 130 MB TeX Live download**, then browser compilation. It exposes projects, multiple files, ZIP import/export, pdfLaTeX/XeLaTeX, automatic compilation, PDF preview and diagnostics; BibTeX/TikZ/Beamer support is advertised. Compilation and that download were deliberately not triggered.

The [video converter](https://jellykit.site/tools/video-converter/) describes real-time MediaRecorder conversion, with output availability depending on browser recording codecs. This is not evidence of unrestricted offline FFmpeg-equivalent conversion.

## Shared product features beyond individual tools

| Observed or advertised JellyKit feature | Polymath treatment proposed |
| --- | --- |
| Search with Cmd/Ctrl+K; categories; recommended/popular/recent/A–Z ordering | General tool registry with searchable aliases and platform availability. Keep PDF Tools' existing role clear. |
| File drop, paste and chooser; routing by input type | Reuse native open/import and Android document providers; show only compatible actions. |
| Favorites and recently used tools | Persist tool IDs locally; separate tool history from document history. |
| Recent names/thumbnails and optional small file copies | Reuse the library; make copied-file storage explicit and bounded. |
| Saved projects and local reopening | Reuse editor project formats; add utility sessions only where valuable. |
| Preview, copy, download and selected batch workflows | Consistent input/options/result controls; Save As/share on phones. Batch only when the operation supports it. |
| Related-tool suggestions | Link compatible follow-up operations, preserving the user's original. |
| Theme, sidebar and storage controls | Reuse Polymath themes; add tool-cache usage and targeted clearing. |
| Browser capability detection and background work | Detect native codecs/runtimes per platform; progress, cancellation and bounded jobs. |
| Language selector | Record as a product feature; translation completeness was not tested. Design future utilities for localization. |
| Free use without accounts; local processing | Retain Polymath's normal server-free operation. Any endpoint tool must run only on explicit user action. |
| PWA manifest, browser install/offline claim | Native Mac app/APK already supply installation; verify offline cold starts rather than reproduce a PWA shell. |
| Sponsor links, donation and contact | Site business features, not processing tools. No external sponsor service migration is proposed. |

Sources: [home](https://jellykit.site/), [settings](https://jellykit.site/settings/), [privacy](https://jellykit.site/privacy/), and category pages above. Visibility of a control is not proof that every flow was tested.

## Polymath gap findings

The baseline is egui source at `39ab2d33ae45efbfd465f813e98f2e61a2becd4c` plus the sibling working trees recorded above. This is **not** a GPUI audit or a new APK/Mac release acceptance run.

Later Windows integration/release changes through `7512755` are outside this audit baseline. They are preserved in the repository, but Windows availability must be read from [Windows parity](../../WINDOWS_PARITY.md), not inferred from this Mac/Android gap map. Source hashes describe the audited snapshot and may differ from newer code.

| Source classification | Tools | Interpretation |
| --- | ---: | --- |
| Existing workflow | 86 | A matching operation is exposed in an editor or utility. Dedicated entry points, options and cross-platform equivalence still need acceptance. |
| Partial foundation | 171 | Useful engine code exists, but the full tool, output behavior or platform support differs. |
| Not found | 289 | No dedicated workflow found in scoped host/engine searches; this is not proof that no reusable dependency exists. |
| Needs verification | 2 | GIF-to-PNG import/frame behavior and arbitrary-file duplicate detection need closer investigation. |

**These counts are not a parity percentage.** Several tools share code, and “existing” does not mean every JellyKit option works in the shipping APK.

| Family | Reuse | Main remaining work |
| --- | --- | --- |
| PDF | Reader page operations, annotation/forms, compression, signatures, redaction, conversions | Discoverable utility adapters; batch and fidelity checks; phone layout; conformance/security output validation. |
| Images | Lightcraft crop/develop, filters, metadata/export, resizing and formats | Dedicated presets, browser-style composition/annotation gaps, animation/vector workflows and output validation. Model-dependent cutouts remain conditional. |
| Text | Writer counts, case conversion, find/replace, comparison and Markdown import/export | Standalone text workflows, remaining case/cleanup/extraction operations, raw-source-preserving diff and live preview. |
| Data | Sheets CSV/TSV, filters, sorting, deduplication, split columns, charts and formulas | CSV/JSON studios, schema/dialect handling, profiling/cleaning reports and explicit interchange converters. |
| Developer | Source preview and some parser/formula primitives | JSON/YAML/XML/SQL tools, encoders, regex/URL/schema helpers, generators and explicit HTTP/playground execution design. |
| Design/social | Slides colors/shapes, Whiteboard composition and Images export | Color/contrast tools, CSS generators, platform dimensions/safe areas, social templates and Unicode text utilities. |
| Files | ZIP extraction; desktop RAR/7z reading; photo rename | ZIP creation/update, general file inspection/hash/compare/rename/duplicate workflows. |
| Utilities/business | Sheets math, date, unit, statistical and financial functions; Writer templates | Dedicated calculator inputs/assumptions and invoice/receipt/quote/expense document generators. |
| Security | Document-specific protection/redaction | General hashes, authenticated encryption, keys, secrets, JWT/TOTP and interoperability tests. Spreadsheet randomness is unsuitable for secrets. |
| Media | Reader playback; Video trim/join/export; desktop compression | Phone media compression, broader audio processing, recording, GIF/subtitle/conversion workflows and codec coverage. |
| LaTeX | Mac Tectonic compilation, diagnostics and PDF preview/save | Editable multi-file projects, asset/BibTeX management and explicit package coverage. Android compiler is absent. |

Every row in [the CSV](tools.csv) identifies its actual source files and its narrower gap. Paths are relative to the Polymath repository root, including sibling `../reader`, `../writer`, `../sheets`, `../slides` and `../lightcraft` paths.

### Platform and documentation cautions

- **PDF exports:** current Reader UI dispatch includes DOCX/PPTX/HTML/RTF, text and raster outputs; some guides lag behind it. Editable conversion uses heuristics and does not establish original-layout fidelity. Mac English OCR has approximately 11.7 MB of models; the APK has no OCR models.
- **Images:** export source includes advanced codecs, but packaged Android acceptance is incomplete. Optional subject segmentation references a roughly 3.4 GB SAM 3 model; mask commands do not mean a working bundled background remover. Do not add that download to default installations.
- **Video:** Mac depends on locally installed FFmpeg. Android export currently supports cuts, trim/reorder and original or muted audio, with explicit restrictions on titles, transitions and added audio. Android audio/video compression is unavailable.
- **Archives:** ZIP extraction is native; Android refuses RAR/7z. No general archive creation/encryption workflow was found. Desktop USB phone browsing is intentionally absent from the APK.
- **Data:** engine XLS import exists, but host routing still needs integration. Sheets' JSON workbook format is not an arbitrary JSON converter. Read-only syntax highlighting is not a formatter or validator.
- **LaTeX:** the bundled Mac compiler covers a bounded package subset; it does not establish JellyKit's advertised full TeX Live/project coverage. Android source/PDF viewing is separate from compilation.

These boundaries are source findings, supported by the per-tool evidence. Existing release receipts remain the authority for tested shipping behavior: [Android](../../ANDROID.md), [validation](../../VALIDATION.md), [LaTeX](../../LATEX.md), [media](../../MEDIA.md).

## Proposed implementation sequence

| Stage | Deliverable | Completion gate |
| --- | --- | --- |
| 1. Registry and reusable tool UI | Stable IDs/aliases, input/output contracts, search/favorites, platform/runtime indicators; compact portrait Android forms | Every catalogue row maps to a planned operation/preset or a documented exception; no dead controls or generic overflow dialogs. |
| 2. Existing engine adapters | PDF page/conversion actions, image resize/crop/export, compression, text counts/case and table transformations | Real input → preview → saved output on Mac and Android for each supported path; preserve originals. |
| 3. Deterministic utility core | Remaining text/data/developer transforms, calculators, file inspection, ZIP creation, color/CSS utilities | Unicode/encoding/quoting/precision and malformed/large-input fixtures; explicit limits; golden outputs or independent round trips. |
| 4. Templates and presets | Business documents, social images, platform sizes, layouts and batch presets | Typography/page-break/safe-area checks; readable phone inputs; reproducible exported documents/images. |
| 5. Security and explicit networking | Hashes, keys, encryption, TOTP/JWT; separate HTTP Client and isolated previews/playgrounds | Audited libraries, known-answer/interoperability vectors, explicit destination/secret handling, no unintended requests or execution. |
| 6. Advanced runtimes and media | Recording/audio/video/GIF/subtitle gaps, optional models/codecs, LaTeX project editing and future Android compiler evaluation | Runtime/license/storage budgets, offline operation after any explicit installation, cancellation and real-device performance. |
| 7. Full catalogue acceptance | Per-tool options/output checklist and release matrix | Each of 548 IDs has Mac and Android tested status, dependency requirements and documented limitations; “all features” claimed only for verified coverage. |

Stages are a dependency order, not an estimate of completion time. Security tools and media need dedicated validation, even when their UI appears small. A formatter, embedded preview and arbitrary code executor are different projects.

Use shared Rust operations with typed parameters and reusable egui controls. Alias tools such as conversion directions or social image dimensions can be preset entries with the same engine. Avoid embedding JellyKit's website: that would retain its availability/network dependencies and would not deliver native offline parity.

No JellyKit source-code reuse license was established from the inspected pages. Plan functional equivalents using Polymath engines or separately licensed, reviewed libraries; preserve their notices. The observed GitHub sponsor link is not evidence of a JellyKit source repository.

## Required acceptance and storage controls

1. For each tool, specify accepted inputs, options, output formats and behavior on failure before implementation. Attach the originating catalogue ID and source page.
2. Test offline cold launch, import, processing and export. Endpoint tools are explicit exceptions; never silently send file contents to a server.
3. Test phone portrait layouts, touch scrolling, text selection, keyboards, safe areas and compact headers/footers. Show read-aloud only when readable text exists.
4. Validate resulting files with independent readers/decoders where practical. Conversion existence alone does not establish fidelity; signatures, redaction and PDF conformance require specialized checks.
5. Measure runtime, peak memory, temporary disk use and cancellation. Record download/installed sizes and licenses before adding optional runtimes or models; keep heavy packs out of the default APK/DMG.
6. Keep a single current release artifact per target, clean task-owned temporary output, reuse build caches and run one Cargo build at a time. This research required no builds or model downloads.

The next implementation pass should begin with stages 1–2. The inventory remains the checklist for the full requested scope; this document does not mark unimplemented tools as complete.
