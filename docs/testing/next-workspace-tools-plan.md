# Next workspace tool batch

Read-only planning, 11 December 2026. Based on the 548-ID [inventory](../research/jellykit/catalogue.json), the 232-Utilities source snapshot and existing Reader, Images and Video implementations. The four everyday helpers registered afterward (236 Utilities total) are outside this audit. **No counts, implementation or acceptance are promoted here.** Earlier audits are source evidence, not completed-tool receipts.

## Recommendation: 23 PDF workflows, in four shared acceptance groups

This is the largest coherent next batch supported by the inspected existing engines without adding a codec/runtime. Most operations already work through PDF Tools; the work is discoverable entry points, precise contracts, repairing exposed gaps and proving saved output. Reuse the current PDF session, selection, permission checks, undo and export queue. Do not rebuild PDF editing in Utilities or count a shortcut as a new engine.

Add a searchable **PDF Tools** task menu grouped as Pages, Marks, Export and Inspect. Task selection opens the actual relevant dialog/panel, retaining the current document. If no document is open, request one and resume that task. Expose disabled reasons. Use the existing themed controls, compact labels, a scrollable body and fixed confirmation actions. Properties shortcuts must select the correct tab; generic Properties opening is insufficient.

| Exact inventory ID | Current entry point | Required integration and acceptance |
| --- | --- | --- |
| `pdf-merge` | Combine files, `page.combine` | Explicit file order; new destination; reopen confirms A→B page sequence and retained sources. |
| `pdf-split` | Organize → Split, `page.split` | Label actual supported split modes; result list and collision policy; verify every output, including remainder. |
| `pdf-extract` | Organize → Extract, `page.extract` | Selected/range preview; source deletion off by default; exact saved subset. |
| `pdf-delete-pages` | Organize → Delete, `page.delete` | Confirm target range; deleting every page rejected; undo/redo and reopened order. |
| `pdf-duplicate` | Organize → Duplicate, `page.duplicate` | Show insertion position; copy resources without broken links/form names; reopened count/order. |
| `pdf-reorder` | Organize grid, `page.organize` | Keyboard Move before/after alongside drag; verify a nontrivial permutation. |
| `pdf-reverse` | Organize → Reverse, `page.reverse` | Make current rule explicit: ≥2 selected reverses selection; otherwise whole document. Confirm scope before mutation. |
| `pdf-rotate` | Organize → Rotate, `page.rotate_dialog` | Reuse current revision-bound dialog; finish native save/reopen for selected range, direction and orientation filters. Do not redo the existing focused fixes. |
| `pdf-page-numbers` | Edit → Page numbers, visible-number preset | Reuse current source work; verify printed text, starting value, range and placement. Page labels do not satisfy this ID. |
| `pdf-header-footer` | Edit → Header/footer, `edit.header_footer` | Verify left/center/right content, ranges, update/remove and source text preservation. |
| `pdf-bates` | Edit → Bates, `edit.bates` | Test start, digit width, prefix and sequence across saved pages; no duplicate IDs after update. |
| `pdf-watermark` | Edit → Watermark, `edit.watermark` | Verify actual supported text/image modes, opacity, rotation and ranges; update/remove preserved. |
| `pdf-annotate` | Comments, `comment.note` / `comment.highlight` | Add/edit a note and text highlight; keyboard close/cancel; reopen annotation text/coordinates. Broader annotation types remain separately scoped. |
| `images-to-pdf` | Create → Images, `create.images` | File order and page-fit/orientation options; verify transparent/portrait/landscape inputs and new output. |
| `pdf-to-images` | Export → Images, `export.image` | Rename misleading PNG-only menu; expose existing PNG/JPEG/TIFF, range, DPI/quality. Verify page dimensions and format bytes. |
| `pdf-images` | Export → All images, `export.all_images` | Distinguish embedded extraction from page rasterization; validate original image dimensions, repeats, masks and collision-safe names. |
| `pdf-to-text` | Export → Text, `export.text` | UTF-8 output, range and page-separator contract; disclose scanned pages need OCR; verify Unicode and ordering limits. |
| `pdf-attachments` | Attachments side panel → Save | Discoverable task route; list embedded filename/size; validate saved bytes, duplicate names and cancellation. |
| `pdf-flatten` | Prepare form → Flatten, `form.flatten` | Show irreversible-on-save consequence; verify field appearances remain and interactive fields disappear; undo before saving. |
| `pdf-fonts` | Properties → Fonts | Direct tab route; show fonts/embedding/subsets from current document revision, including after edits. |
| `pdf-inspector` | Properties → Description/Custom | Clearly separate read-only inspection and editable metadata; cancel preserves source; saved changes reopen correctly. |
| `pdf-version` | Properties → Advanced | Direct read-only report; distinguish header version and effective catalog override if present; test both before claiming complete inspection. |
| `pdf-size-analyzer` | Properties → Space Audit | Show bytes/percentages and accounting scope; current in-memory edits and on-disk file size must not be conflated. |

Implementation evidence: Reader [catalog](../../../reader/crates/engine/src/catalog.rs), [command dispatch](../../../reader/crates/ui-egui/src/commands.rs), [page dialogs](../../../reader/crates/ui-egui/src/dialogs/page_dialogs.rs), [marks](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs), [export](../../../reader/crates/ui-egui/src/workflows/export_ui.rs), [properties](../../../reader/crates/ui-egui/src/dialogs/properties.rs), [attachments](../../../reader/crates/ui-egui/src/panels/attachments.rs). The existing bridge dispatch opens dialogs; command acknowledgement is not proof of completion.

### Efficient verification

Use four tiny synthetic fixture families: **P** six lettered mixed-orientation pages with bookmark/link/shared image; **M** text pages plus AcroForm; **E** Unicode text, alpha image, repeated embedded image and one attachment; **I** controlled fonts/version/custom metadata. Give every ID a case with its own expected output; share fixture generation and candidate startup, not success assertions.

1. Core/engine: positive, invalid range, permission refusal, cancellation and source/destination collision tests. Capture document/revision on dialog open; reject stale answers after document switch/edit. Use new-output publication without replacing a source or an existing destination.
2. Shared UI: every task opens its intended state; fields, Run/Cancel and results are reachable in desktop light/narrow dark at 125%; Escape closes the dialog without closing the app. Inspector refreshes must follow active revision.
3. One owned native session per group: select the task, edit a parameter, confirm, **Save a copy through the native picker**, reopen and independently verify page order/geometry/text/annotations/embedded bytes. Hash originals before/after. Inspect actual screenshots; do not substitute GPU form checks for native acceptance.
4. Storage: sequential jobs and one build, ≤6-page/low-resolution fixtures, temporary output budget 64 MiB per group. Proposed raster guard: ≤16 MiPixels per output page and one decoded page at a time. Add explicit limits to any path lacking them; these are proposed bounds, not statements of current engine enforcement.

The existing interleave workflow is a separate finish-first gate: [30 focused checks and scoped confirmation](pdf-interleave-validation.md) do not yet establish native save/reopen. Do not count it again as merge. Already accepted odd/even extraction, page dimensions, fixed date and WebP are excluded above. `pdf-delete-blank` is misleadingly named **Remove Pages by Range** in the inventory and duplicates deletion; it is not blank-page detection. `pdf-organizer`, `pdf-studio`, generic viewers and PNG/JPEG shortcut IDs are not extra independent operations in this batch.

## Next image batch: 22 IDs after one transparency-safe adapter

Exact candidates: `image-convert`, `batch-convert`, `jpg-to-png`, `jpg-to-webp`, `png-to-jpg`, `png-to-webp`, `webp-to-jpg`, `webp-to-png`, `bmp-to-png`, `avif-to-jpg`, `avif-to-png`, `image-resize`, `batch-resize`, `image-crop`, `batch-crop`, `image-rotate`, `batch-rotate`, `image-flip`, `image-watermark`, `image-metadata`, `image-dimensions`, `remove-metadata`.

Reuse Images selection/export/preview and the codec/geometry crates, with operation-specific panels. Conversion presets share one implementation but each listed input/output pair needs an actual roundtrip fixture; they are inventory mappings, not eleven independent codecs. Batch tools require multi-file ordering, mixed dimensions, per-file failure/cancel and duplicate-basename receipts beyond single-file success.

**Blocking semantic gap:** [codecs `to_working`](../../../lightcraft/crates/codecs/src/lib.rs) flattens alpha onto white; the photographic develop/export pipeline cannot silently serve generic transparent-image conversion, resize or crop. Add a bounded RGBA-preserving adapter using existing decoders/encoders; preserve alpha for PNG/WebP and expose JPEG background color. Existing [resize/export options](../../../lightcraft/crates/engine/src/export/options.rs) allow up to 512 MP enlargement, too large for the intended 8 GB Mac batch budget: add a lower tool-specific decoded/output-memory ceiling. AVIF is currently enabled by default in [codec features](../../../lightcraft/crates/codecs/Cargo.toml), but a successful candidate decode is still required; no HEIF promise or new dependency download.

Current routes: Reader **Edit image → Images**; **Crop & Rotate**; top-bar **Export**; **Info → All Metadata**. [Export UI](../../../lightcraft/crates/ui-egui/src/dialogs/export.rs), [develop controls](../../../lightcraft/crates/engine/src/cmd/develop.rs), [metadata query](../../../lightcraft/crates/engine/src/cmd/query.rs) and [watermark renderer](../../../lightcraft/crates/engine/src/export/watermark.rs) supply foundations. Metadata removal must verify EXIF/GPS/XMP absence and disclose retained color profile/re-encoding. Use asymmetric pixel grids, alpha edges and orientation-tagged fixtures; reopen, check dimensions/pixels/tags, source hashes and no partial publication. Named effects, privacy redaction and full photo-editor parity are excluded.

## Media comes after the PDF/image jobs

A realistic first Mac media group is `video-trim`, `mute-video`, `extract-audio`, `audio-trimmer`, `audio-joiner`, `audio-volume`, `video-inspector`: reuse [Video](../../src/video_editor.rs) and [pipeline](../../src/video_pipeline.rs), exposing exact ranges, channel/gain options and output summaries. Probe known color-bar/tone fixtures, then reopen exports and inspect duration, orientation and audio streams. Audio extraction must actually write the chosen audio artifact, not play a video's soundtrack.

Existing desktop output is MP4/M4A through local FFmpeg/ffprobe; there is no general WAV/WebM/tempo/reverse implementation merely because playback or compression exists. Native runtime absence must yield an actionable unavailable state. Android rejects audio-only and several edits, so this plan makes no APK parity claim. Keep waveform/spectrogram, capture devices, synthesis and secure redaction out of this reuse batch until dedicated implementations and tests exist.
