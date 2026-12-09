# Next PDF Tools integration batch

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
