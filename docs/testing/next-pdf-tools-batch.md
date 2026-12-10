# Next PDF Tools integration batch

## Current proposal: eight existing workflows

**Read-only plan, 10 December 2026; not implemented or tested by this review.**
Prioritize the eight inventory IDs below from the tracker's **188 existing
capability / unverified** rows. They perform common document tasks through the
existing Reader engine; none is a new text-codec alias. Counts stay unchanged.
The previous four-tool plan and its receipt remain below as historical evidence.

Sources: [existing PDF/Files audit](existing-pdf-files-audit.md),
[inventory](../research/jellykit/tools.csv), [tracker](../TOOLS_PROGRESS.md),
Reader [catalogue](../../../reader/crates/engine/src/catalog.rs),
[commands](../../../reader/crates/engine/src/commands.rs),
[UI dispatch](../../../reader/crates/ui-egui/src/commands.rs) and
[automation schemas](../../../reader/crates/automation/src/tools.rs).
The December 9 audit is historical: image export is now labeled
**Images (PNG, JPEG, TIFF, WebP)**, and odd/even extraction, date and geometry
presets already exist. Do not reimplement or recount those changes.

### Entry points and minimum integration

Keep operations in **PDF Tools**, using the active Reader document, permissions,
selection, undo/redo, dialogs and file services. Add inventory-search aliases
and deep links where needed; no new PDF workspace, parser or generic Utilities
form. A deep link must open a usable workflow, not silently perform an edit.

| Exact inventory ID | Existing user entry / command | Small gap to finish |
| --- | --- | --- |
| `pdf-merge` | PDF Tools → Combine files → Add files to combine; `page.combine` | Discoverable **Merge PDFs** route; PDF-only preset retaining ordered sources, ranges and existing field-conflict controls. Use the existing Combine result and Save a copy flow; preserve general multi-format Combine separately. |
| `pdf-split` | Organize pages → Split; `page.split` | Confirm split-method labels, explicit destination and resulting-file list are reachable; report partial completion/cancellation honestly. |
| `pdf-extract` | Organize pages → Extract; `page.extract` | Clear selected-range summary and saved-result handoff. Default to copying; do not inherit stale delete-after state. Combined extraction already disallows source deletion. |
| `pdf-delete-pages` | Organize pages → Delete; `page.delete` | Show selected physical page numbers and retained count before confirmation; make Undo and Save a copy visible. This does not detect blank pages. |
| `pdf-reorder` | Organize pages → Page grid; `page.organize`; Move earlier / Move later and drag | Expose **Reorder pages** alias and brief movement instructions. Existing [grid buttons](../../../reader/crates/ui-egui/src/canvas/organize.rs) already avoid a drag-only workflow; verify their boundaries and save behavior. |
| `pdf-rotate` | Organize pages → Rotate; existing `page.rotate_dialog` | Route the utility to the degrees/range/subset/orientation dialog; existing `page.rotate` immediately rotates clockwise. Distinguish saved page rotation from temporary view rotation. |
| `pdf-page-numbers` | Edit a PDF → Header and footer; `edit.header_footer` | Add **Visible page numbers** preset using a page token, with position/start/range preview. Preserve prior unrelated marks. `page.number` edits page labels and is not this tool. |
| `pdf-watermark` | Edit a PDF → Watermark; `edit.watermark` | Expose text/image choices, opacity, placement and range with a preview; distinguish Add from explicitly replacing existing watermarks. |

### Synthetic API and output checks

Use two fixture PDFs: A–D and E–F, with distinct visible and extractable page
tokens, mixed portrait/landscape sizes, an internal link, bookmarks and two
same-named form fields. Use fresh copies per test. `doc` below means a freshly
opened fixture's ID; API pages are physical **1-based** numbers. The following
are headless Reader tool names and argument examples, **not** parameter objects
for the combined host's `engine.execute` (which opens native dialogs only).

| ID | Positive API case and exact expected fact | Invalid / boundary and export-reopen checks |
| --- | --- | --- |
| `pdf-merge` | `doc_combine {paths:[A_D,E_F], field_conflicts:"rename", out:new.pdf, open:false}` → A,B,C,D,E,F; colliding names remain separate. | Reject missing/non-PDF preset sources and unauthorized protected input. Test two one-page files, repeated source and source ranges. Reopen: counts/order, retained target links/bookmarks and field values; hash both sources. Do not claim `merge` coalesces logical fields: current shared-name behavior needs precise wording. |
| `pdf-split` | `doc_split {doc,every:2,out_dir:fresh}` on A–F → AB, CD, EF. Also verify `before:[3,5]`. | Reject zero interval, out-of-range cuts and conflicting modes rather than silently selecting one. Test interval 1, interval ≥ page count, one-page source and last partial group. Reopen every part; collision must not silently replace another file. |
| `pdf-extract` | `page_extract {doc,pages:[1,3,5],delete:false,out:new.pdf,open:false}` → A,C,E. | Reject page 0, page > count and empty selection; check duplicate/range behavior is explicitly documented. Test first/last/single-page and separate outputs. Reopen count/content/retained destinations; source hash and page count remain unchanged. Separate delete-after remains opt-in and requires successful writes first. |
| `pdf-delete-pages` | `page_delete {doc,pages:[2,4]}` on A–F → A,C,E,F; Undo restores A–F, Redo restores result. | Reject missing/out-of-range selection and deletion of every page; verify duplicate IDs cannot cause extra deletion. Save to a new PDF and reopen; inspect content/count and surviving link/bookmark destinations. Source file bytes stay unchanged. |
| `pdf-reorder` | `page_move {doc,pages:[3],to:1}` → C,A,B,D,E,F. | Reject 0/out-of-range page and destination; test no-op, first/last moves and discontiguous selected blocks. Native Move earlier/later at ends must disable correctly. Undo/redo and saved/reopened order must agree, with no page loss or duplication. |
| `pdf-rotate` | `page_rotate {doc,pages:[2],degrees:90}` → only B rotates; `doc_page_geometry` confirms swapped display dimensions. | Reject 45° and invalid pages. Test −90°, 180°, 360° no-op, inherited rotation and rotated crop boxes; subset/orientation filters must leave nonmatching pages unchanged. Save/reopen and render, then check Undo. |
| `pdf-page-numbers` | `doc_header_footer {doc,footer_center:"<<1>>",start_number:1,replace:false}` → visible 1–6 on A–F, unchanged logical page labels. | Reject start 0, invalid pages and nonfinite/invalid geometry. Test subset [2,3], custom start, first/last pages and existing header content. Specify whether numbering uses physical page offsets before asserting custom-start results. Extract text and render reopened output; repeat/update/remove must not erase unrelated marks. |
| `pdf-watermark` | `doc_watermark {doc,text:"DRAFT",pages:[2,3],opacity:0.25,rotation:45,replace:false}` → DRAFT on B/C only. | Reject empty/missing content, bad image path, opacity outside 0–1 and nonfinite values. Test 0/1 opacity, behind/front and a tiny local synthetic image. Reopen: extracted text plus rendered placement/opacity; retain original page text and preexisting marks. Undo/redo and explicit update/remove must remain scoped. |

These are required outcomes, not assertions that current implementations already
meet every edge case. A failed safety/fidelity check blocks that ID's promotion;
fix the shared engine narrowly instead of weakening the expected result.

### Native acceptance, bounds and delivery

For each ID, complete one real native route → option/selection → Apply → Save a
copy sequence on an owned Mac candidate, then reopen the saved output. Cover
keyboard-accessible selection, outer dialog scrolling, errors and cancellation;
API success alone does not establish native access. Confirm changing tabs while
a picker is open cannot apply results to the wrong document. Test no-document
and restricted-permission disabled states. Keep Android/Windows separate.

Audit existing byte/page/range limits before the batch; Merge/Split can amplify
memory and file counts. Use checked counts and the existing worker/cancellation
paths; do not claim current generic Combine is already bounded like Interleave.
Declare finite source/output limits and reject oversize jobs before allocation.
Small fixtures suffice for ordinary behavior; boundary tests should exercise
planners/guards without writing thousands of files. Use fresh scratch output,
at most two retained native captures per workflow and a compact structural
receipt; remove only this run's generated intermediates. Preserve the shared
Cargo cache and serialize builds. No full rebuild is needed for this plan.

No new runtime, codec pack, model download or external conversion process is
needed for these PDF-only paths. Reader engine/organize inherit
`MIT OR Apache-2.0`; preserve existing notices. Do not copy reference-site code,
branding or private PDFs. Mark source work, focused tests, native acceptance and
DMG delivery separately; retain the original fixtures and source hashes in the
receipt. No completed count or installer claim changes until execution passes.

## Earlier four-tool batch — original plan

**Original plan, 9 December 2026.** The four integrations now have source changes;
combined-app compilation, 123 focused tests and scoped Mac native acceptance passed. Broader platform and option acceptance remains. See the
[implementation and validation record](pdf-tools-batch-validation.md). This document
preserves the intended contracts and acceptance criteria. The
[existing PDF/Files audit](existing-pdf-files-audit.md) covers the broader inventory.

## Integration boundary

Use the existing Reader/PDF Tools session, permissions, dirty state, undo history,
host file service and jobs. Do not add a second PDF editor to the text Utilities
registry. [Workspace activation](../../src/main.rs) switches the same Reader
instance into PDF Tools. The combined bridge opens PDF dialogs through
`engine.execute` → `ui.command`; it does not accept arbitrary headless parameters.
Discover the actual dialog controls for acceptance tests.

Implement these four inventory gaps in this order. Existing merge, split, rotate,
PNG and JPEG exports should gain discoverable routes without being counted as
new engine operations. In particular, the catalogue's “Image (PNG)” row already
opens a PNG/JPEG/TIFF dialog: rename the row, preserve the format selector and
existing JPEG quality control.

## 1. Odd/even extraction — `pdf-extract-odd-even`

**Reuse:** [ExtractFacts](../../../reader/crates/ui-egui/src/dialogs/page_dialogs.rs)
and [ExtractOptions / extract_selection](../../../reader/crates/ui-egui/src/workflows/files.rs).
The separate-file path defers deletion until writes succeed, with document/generation
checks. Review found the combined-output path previously deleted source pages after
opening an unsaved output tab. The new implementation disallows that deletion;
combined extraction leaves the source intact.

Add a clearly labeled **Subset: All / Odd / Even** control alongside the existing
page range, output name and separate-files option. Parity means physical 1-based
page numbers, not printed page labels or positions within a selected subset.
An explicit Odd/Even preset starts with the whole document; a range narrows it.
Resolve to a bounded page-index vector rather than constructing a huge comma list.
Preserve document order. Default “Delete pages after extracting” to off.

An empty result is an error with Export disabled: Even on a one-page PDF must
not fall back to the current page or create an empty file. No open document also
disables the action. Do not silently inherit a stale remembered destructive option.

**Acceptance:** six synthetic pages A–F → Odd produces A,C,E; Even produces
B,D,F; range 2–5 plus Odd produces C,E. A one-page Even request writes nothing.
Cancel keeps source bytes and dirty state unchanged. Reopen each saved PDF and
check count, order and retained content; separately test authorized delete-after
success, undo and a document switch while the save picker is open.

## 2. Per-page geometry — `pdf-page-dimensions`

**Reuse:** [PageInfo](../../../reader/crates/render/src/inspect/model.rs),
[Document::page_boxes / page_user_units](../../../reader/crates/engine/src/document.rs)
and the Properties dialog. Current Properties reports only the first page size.

Provide a read-only, scrollable per-page report: physical page number, page label,
rotation, displayed width/height, effective MediaBox and effective CropBox.
Offer points, mm and inches, with raw user-space box coordinates labeled
separately. Display dimensions include `/UserUnit` and swap width/height for
90°/270° rotation. Report both effective paper and visible crop dimensions;
do not call the displayed CropBox size the MediaBox size.

The existing [box helper](../../../reader/crates/organize/src/boxes.rs) resolves
inheritance/defaults and intersects CropBox with MediaBox. It does not return
literal PDF syntax. Label the report “effective boxes”; missing raw boxes are
not proof that the file declared Letter paper. The renderer can substitute a
612×792 layout fallback for invalid geometry. Report unavailable/invalid geometry
instead of presenting a fallback as an inspected physical measurement. Treat
missing/mismatched box and unit arrays as unavailable, not an empty document.
Use virtualized rows; bounded CSV/JSON export is optional follow-up work.

**Acceptance:** MediaBox [0,0,612,792], CropBox [18,36,594,756], rotation 90°,
UserUnit 1 → paper 792×612 pt and visible 720×576 pt. UserUnit 2 doubles both;
720 pt is 10 in / 254 mm. Include inherited boxes, negative origins, mixed
portrait/landscape, missing CropBox, and invalid geometry. Inspection must never
dirty the document or alter bytes. Verify rows update after crop/rotation/undo.

## 3. Explicit date stamp — `pdf-add-date`

**Reuse:** [Header/footer marks](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs)
already support six positions, page ranges, preview, date tokens and undoable
`Edit::AddHeaderFooter`. The [session clock](../../../reader/crates/engine/src/session/view.rs)
has a local-date helper, but it falls back to 1970 on clock failure; do not silently
use that fallback for a new stamp.

Open a dedicated preset with an editable ISO Gregorian date `YYYY-MM-DD`, a
position, page range, font size and margins. Default the field once at dialog
open to today's device-local date; show the resolved value and local UTC offset.
If local date cannot be obtained, require an explicit date. The chosen calendar
date is fixed text, not a dynamic token: preview, midnight crossing, save/reopen
and later timezone changes must not change it. No timestamp or timezone is printed
unless separately requested. A user-entered date is not converted between zones.
Validate real calendar dates (including leap years). Keep existing header/footer
content intact; replacing existing marks requires an explicit, clearly scoped action.

**Acceptance:** stamp 2028-02-29 on pages 2–3; reject 2027-02-29 and malformed
dates. Inspect extracted text and rendering after save/reopen, verify untouched
pages/header/footer content, undo/redo and cancellation. Inject UTC±offset clocks
around midnight to verify the default date; hold the dialog over midnight to
verify the confirmed date remains fixed. Never use real documents for this test.

## 4. Direct WebP page export — `pdf-to-webp`

**Reuse:** [Exporter](../../../reader/crates/engine/src/export.rs) already renders
the displayed working state with range selection and progress. This batch adds
cooperative cancellation; the prior export notice offered no Cancel action.
Reader directly depends on the current
[craft-image-codecs crate](../../../framework/craft-libs/crates/image-codecs/Cargo.toml),
whose [WebP encoder](../../../framework/craft-libs/crates/image-codecs/src/codecs/webp.rs)
has an unconditional pure-Rust `image-webp` lossless path. Images uses a separate
legacy framework checkout; do not introduce that dependency into Reader.

Add WebP to `ImageFormat`, format labels/extensions, dialog choice and existing
queued export. Initial contract: **lossless WebP**, one file per selected page,
72/96/150/300/600 DPI choices, default 150. Do not show a lossy-quality slider for
lossless output or promise smaller files than PNG. Rendered PDF pages currently
have a white background; preserve that and correctly unpremultiply RGBA if a
future transparent render path reaches the encoder. No PNG intermediate file.

Codec source is available without optional features on macOS, Windows, Linux,
Android and wasm32; this is source availability, not a build/runtime claim for
those targets. Saving remains through each host's file/provider service; browser
downloads and Android document-provider writes need their own acceptance tests.
The current raster queue budgets up to 1 GiB and permits one oversized page.
Before mobile release, set a smaller explicit phone budget and checked pixel/
encoded-output bounds, reject a page exceeding the hard cap, and stream page
outputs rather than collecting a whole document. Show any effective DPI reduction.

**Acceptance:** synthetic two-page PDF at 72 DPI → two RIFF/WEBP files with known
page dimensions; lossless decode matches the same rendered pixels. Test rotated
and cropped pages, a document with unsaved edits, unusual dimensions and rejection
before large allocation. Preserve source hashes; never overwrite without the
existing explicit replacement flow. Cancel must stop work, report any already
written pages truthfully and leave no falsely completed/partial destination.

## Completion evidence

Each tool needs focused engine/UI regressions, one saved-output reopen check and
320×640 light/dark form captures with usable scroll, labels and footer controls.
Record binary hash, platform, exact synthetic fixture/options and output facts.
macOS preview screenshots do not establish Android file-provider or device memory
behavior. Keep source availability, implementation, tests and phone acceptance as
separate tracker claims. No new network service or external process is needed.
