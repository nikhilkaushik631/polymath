# Existing PDF and Files workflows: source audit

**Scope:** 61 PDF IDs and 12 Files IDs from the [implementation tracker](../TOOLS_PROGRESS.md).
**Evidence level:** read-only source inspection, 9 December 2026. No app was
launched, no Cargo build/test ran, and no output was generated for this audit.
“Wired source workflow” means a catalogue/host route and handler exist; it does
not mean runtime, installed-release or Android acceptance passed. Tracker rows
are deliberately not promoted by this document.

## Reuse the existing workspaces

PDF Tools and Reader share a PDF session. The [PDF tool catalogue](../../../reader/crates/engine/src/catalog.rs)
contains native groups such as Organize pages, Edit a PDF, Export a PDF, Create a
PDF and Combine files. Their commands are routed by the [Reader UI dispatcher](../../../reader/crates/ui-egui/src/commands.rs).
Home → PDF Tools exposes editing/organization; an ordinary file open first uses
Reader. Use the existing document, selection, permissions, undo history,
parameter dialogs and export queue rather than creating a parallel Utilities PDF
editor. New inventory aliases should deep-link to a group/command and expose
availability, not count a disabled or planned command as implemented.

For file tasks, use Files for selecting/managing sources, Reader for previews,
Archives for ZIP browse/extract/create, Images for photo batches, and Compress
for new compressed copies. General binary/recursive folder tools still need
bounded implementations; image-library operations are not arbitrary-file tools.

## Important corrections to earlier mappings

- **Printed page numbers are not page labels.** `page.number` opens numbering of
  page labels. Visible page numbers belong to Header and footer → Insert Page
  Number. Bates numbering already seeds a header/footer token.
- **JPEG export is already selectable.** Export a PDF has an “Image (PNG)” row,
  but its [dialog](../../../reader/crates/ui-egui/src/workflows/export_ui.rs)
  supports PNG, JPEG and TIFF, page ranges, DPI and JPEG quality. The catalogue
  label remains unchanged in source; rename it to “Images (PNG, JPEG, TIFF)”
  when implementing the next batch. No new JPEG or PNG encoder is needed.
- **Properties is not every inspector.** Advanced has version, file size, first
  page size and counts. Fonts and Space Audit are separate tabs. A read-only
  color-space list and full PDF object/xref tree were not established; first-page
  size is not a per-page geometry report.
- **ZIP no longer always requires a system process.** `archive_view.rs` uses
  native `zip::ZipArchive` for ZIP; RAR/7z use platform extraction support and are
  explicitly rejected on Android. Android's folder chooser selects app-owned
  Documents folders, not an arbitrary external provider tree. Exporting an
  extracted folder elsewhere needs a separate provider/share integration.
- **Office preview is not a saved conversion.** DOCX/PPTX can render to in-memory
  PDF for Reader. Saving a PDF copy is an explicit Writer/Slides operation.
  Markdown/plain text use Writer; `office_preview.rs` does not list those input
  extensions. HTML source viewing does not establish HTML rendering/export.
- **Secure redaction needs semantic verification.** Existing mark/apply/sanitize
  commands must be tested for removed text/resources after saving, not just black
  pixels. Password tools require known authorized credentials; they are not
  unknown-password bypass tools.

## Automation and discovery

Use the existing authorized local bridge only when enabled. Discover the actual
connected binary before sending commands:

```json
{"method":"engine.commands","params":{"workspace":"tools"}}
{"method":"engine.execute","params":{"workspace":"tools","command":"export.image","params":{}}}
{"method":"ui.state","params":{"workspace":"tools"}}
```

These are request shapes for `polymath_call`; opening a PDF first is required for
most operations. The [host adapter](../../src/automation.rs) maps Reader/PDF Tools
`engine.execute` to `ui.command` and rejects nonempty engine parameter objects.
It opens the native command/dialog; it is not a headless parameterized converter.
Discover `ui.*` dialog controls instead of guessing fields, or use the separate
Reader CLI for supported parameterized jobs. Archive extraction currently has no
dedicated `app.archive.*` bridge methods, and Compress uses its native queue.
Do not send archive commands to the PDF adapter or equate a successful command
acknowledgment with a completed export.

## Test recipes (not executed)

Keep all fixtures synthetic and use a fresh output folder. Hash source files
before/after each test, save a copy, reopen it and inspect both structure and
rendering. For destructive edits, verify undo/redo and cancellation. Record app
version, platform, exact command/options, resulting files and any limit/failure.

| Recipe | Fixture and checks |
| --- | --- |
| P1 — pages | Six pages labeled A–F, mixed portrait/landscape and one bookmark. Check order/count, selected vs unselected pages, links/bookmarks, undo and new output names. |
| P2 — conversion | Synthetic DOCX, Markdown, text, PPTX and two images with known dimensions. Compare page count, Unicode text, font fallback, layout and source hashes. |
| P3 — geometry | Mixed page sizes with content near every edge. Check MediaBox/CropBox, visual clipping versus actual content scaling, page-specific rotation and saved geometry. |
| P4 — marks/editing | Editable text and image PDF. Check subset ranges, tokens, alignment, repeat update/remove, retained original content and annotation persistence. |
| P5 — forms/security | Disposable AcroForm, known-password PDF, synthetic sensitive token and test signature identity. Check field flattening, permission enforcement, password changes and content removal; never use real credentials. |
| P6 — export/compress | PDF with text, alpha image and repeated embedded image. Check signatures/extensions, dimensions/DPI, image extraction versus rasterization, reading order, output size and cancellation. |
| P7 — inspection | Known metadata/fonts/version plus mixed page sizes and attachments. Compare each displayed field to known fixture facts; inspect saved and dirty-document states separately. |
| P8 — viewing/compare | Six-page PDF and a second version with one word/image changed. Test fit, scrolling, selection, split/compare output, fullscreen navigation and Escape without app closure. |
| P9 — print/imposition | Six numbered pages. Check N-up/booklet ordering, blank padding, sheet orientation, margins and a real saved PDF if that destination exists; printing alone is not export parity. |
| F1 — archives | ZIP with nested folders, duplicate/traversal/link entries and an existing destination name. Safe entries extract to a fresh folder; unsafe paths stay disabled. Check byte identity, cancellation and Android app-local destination behavior. |
| F2 — image batches | Two synthetic images with differing dimensions and names. Check selected-only export, format/size options, collision handling and source preservation. |
| F3 — general files | Equal/different same-size binaries, UTF-8 text, extension mismatch, nested directory and a link. These are future acceptance fixtures for missing Files integrations, not existing verified actions. |

## Per-ID routing and gaps

All 73 IDs are covered below. Source links point to the concrete command UI or
best adjacent implementation examined. “Missing integration” is not an enabled
button; it identifies where a future action belongs. For a wired PDF row without
a specialized source link, use the command dispatcher plus catalogue above.

### PDF

| Tool ID | User route / command | Source finding | Test / missing integration |
| --- | --- | --- | --- |
| `docx-to-pdf` | Open in Writer → Save As → PDF copy<br>`Writer file.saveAs, discover current parameters` | Wired source workflow; [source](../../docs/WRITER.md) | P2: export a synthetic document, reopen PDF and compare headings, paragraphs, fonts and source bytes. Markdown/text are not handled by office_preview.rs directly. |
| `html-to-pdf` | HTML source viewing is adjacent; no browser-quality HTML-to-PDF path established<br>`No confirmed dedicated command` | Missing integration; [source](../../../reader/crates/ui-egui/src/commands.rs) | P2: define local HTML/CSS rendering and sanitization before adding export. Do not substitute an HTML source screenshot. |
| `images-to-pdf` | PDF Tools → Create a PDF → Images<br>`create.images` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P2: import two differently oriented images; inspect fit, orientation and page order. |
| `markdown-to-pdf` | Open in Writer → Save As → PDF copy<br>`Writer file.saveAs, discover current parameters` | Wired source workflow; [source](../../docs/WRITER.md) | P2: export a synthetic document, reopen PDF and compare headings, paragraphs, fonts and source bytes. Markdown/text are not handled by office_preview.rs directly. |
| `pdf-add-date` | PDF Tools → Edit a PDF → Header and footer → Insert Date; or Fill & Sign → Date<br>`edit.header_footer / sign.fill.date` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs) | P4: inspect inserted date and range. An arbitrary-date-on-every-page preset still needs a clear alias/parameter flow. |
| `pdf-annotate` | PDF Tools → Add comments<br>`comment.note / comment.highlight` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P4: add a note and highlight, save/reopen; verify annotation content and placement. |
| `pdf-attachments` | Reader/PDF Tools → right side panel → Attachments → Save attachment<br>`Attachments panel action` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/panels/attachments.rs) | P6: save a synthetic attachment and compare bytes; test duplicate names and cancel. |
| `pdf-bates` | PDF Tools → Edit a PDF → Bates numbering<br>`edit.bates` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P4: choose digit width/start/prefix; verify sequence over saved pages. |
| `pdf-booklet` | Reader/PDF Tools → Print → layout/imposition settings<br>`print.dialog` | Partial workflow; [source](../../../reader/crates/ui-egui/src/workflows/print_ui/body.rs) | P9: inspect imposed preview on six numbered pages. A standalone transformed-PDF save and Android print provider behavior still require proof. |
| `pdf-change-password` | PDF Tools → Protect a PDF → Protect using password<br>`protect.password` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: set known test passwords/permissions; save/reopen, check correct/incorrect passwords and allowed operations. Password changes require authorization on the open document. |
| `pdf-color-space` | Prepress color conversion is adjacent; Properties has no dedicated color-space list<br>`prepress.convert_colors is conversion, not inspection` | Missing integration; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: add an inspection-only color-resource report; do not advertise conversion UI as a read-only color inspector. |
| `pdf-compare` | Open two PDFs → PDF Tools → Compare files<br>`doc.compare` | Partial workflow; [source](../../../reader/crates/ui-egui/src/workflows/compare_ui.rs) | P8: choose older/newer versions; inspect text differences, visual shading and report. Blink/overlay/scoring behavior is not established. |
| `pdf-compress` | Home → Compress → add PDF; or PDF Tools → Compress a PDF<br>`optimize.reduce / optimize.advanced` | Wired source workflow; [source](../../src/compress_engine.rs) | P6: save a new compressed copy, compare size/rendering/text and preserve the original; no size reduction must be reported honestly. |
| `pdf-crop` | PDF Tools → Organize pages → More → Crop pages / Set page boxes<br>`page.crop / page.boxes` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/pageboxes.rs) | P3: crop a copy; verify crop bounds and unchanged content outside crop; auto-white-margin detection is not established. |
| `pdf-delete-blank` | PDF Tools → Organize pages → Delete<br>`page.delete` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: select pages B and D; delete, undo, redo, save/reopen. The latter ID means explicit ranges, not blank-page detection. |
| `pdf-delete-pages` | PDF Tools → Organize pages → Delete<br>`page.delete` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: select pages B and D; delete, undo, redo, save/reopen. The latter ID means explicit ranges, not blank-page detection. |
| `pdf-duplicate` | PDF Tools → Organize pages → More → Duplicate pages<br>`page.duplicate` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: duplicate B; verify count and adjacent duplicate after reopen. |
| `pdf-editor` | Reader → Edit in PDF Tools → Edit a PDF<br>`edit.edit_text` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P4: edit a supported text span and image placement on a copy; reopen and compare rendering. |
| `pdf-extract` | PDF Tools → Organize pages → Extract<br>`page.extract` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: enter 1,3,5; keep Delete pages after extracting off; inspect new file and unchanged source. |
| `pdf-extract-odd-even` | PDF Tools → Organize pages → Extract, with explicit page list<br>`page.extract` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/page_dialogs.rs) | P1: explicitly enter 1,3,5 or 2,4,6. Add discoverable Odd/Even presets; the extraction dialog currently accepts page text, not a dedicated parity button. |
| `pdf-flatten` | PDF Tools → Prepare a form → Flatten form fields<br>`form.flatten` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: fill two fields, flatten a copy, verify appearance retained and interactive fields removed. |
| `pdf-fonts` | Document properties → Fonts<br>`file.properties` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: inspect font names/embedding/subsets against the controlled PDF. |
| `pdf-header-footer` | PDF Tools → Edit a PDF → Header and footer<br>`edit.header_footer` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs) | P4: set left header/right footer over a subset, save/reopen, then update/remove. |
| `pdf-images` | PDF Tools → Export a PDF → Export all images<br>`export.all_images` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/workflows/export_ui.rs) | P6: extract embedded images from a synthetic PDF; distinguish source image dimensions from rendered page output. |
| `pdf-inspector` | Reader/PDF Tools → Document properties → Description / Custom<br>`file.properties` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: compare title/author/custom values to fixture metadata; editing fields requires save confirmation. |
| `pdf-interleave` | Reuse Combine files and Organize pages<br>`page.combine / page.organize` | Missing integration; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: front/back scan interleaving still needs a bounded ordering preset, reverse-back option and page-count mismatch handling. |
| `pdf-margins` | Reuse Organize pages → Set page boxes<br>`page.boxes` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/pageboxes.rs) | P3: page-box editing exists; named paper resize, content scaling and added binding margins need explicit controls and tests. |
| `pdf-merge` | PDF Tools → Combine files → Add files to combine<br>`page.combine` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: add A then B; inspect ordered combined pages and save a new PDF. |
| `pdf-n-up` | Reader/PDF Tools → Print → layout/imposition settings<br>`print.dialog` | Partial workflow; [source](../../../reader/crates/ui-egui/src/workflows/print_ui/body.rs) | P9: inspect imposed preview on six numbered pages. A standalone transformed-PDF save and Android print provider behavior still require proof. |
| `pdf-organizer` | PDF Tools → Organize pages → Page grid<br>`page.organize` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: drag page C before A, save/reopen and verify page text order. |
| `pdf-page-counter` | Document properties → Advanced → Number of pages<br>`file.properties` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: verify page count after edits; add a persistent compact phone counter without requiring Properties. |
| `pdf-page-dimensions` | Document properties → Advanced → Page size<br>`file.properties` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: existing row reads the first page only. Add per-page dimensions/rotation for mixed-size documents. |
| `pdf-page-numbers` | PDF Tools → Edit a PDF → Header and footer → Insert Page Number<br>`edit.header_footer` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs) | P4: put a page-number token in a footer and inspect visible numbers on all saved pages. page.number changes page labels, not printed footer content. |
| `pdf-presentation` | Reader → Full screen command<br>`view.full_screen` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/app/window.rs) | P8: enter fullscreen, navigate and Escape back to the same page; document presentation is separate from Slides presenter mode. |
| `pdf-protect` | PDF Tools → Protect a PDF → Protect using password<br>`protect.password` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: set known test passwords/permissions; save/reopen, check correct/incorrect passwords and allowed operations. Password changes require authorization on the open document. |
| `pdf-redact` | PDF Tools → Redact a PDF → mark/search → Apply redactions<br>`redact.mark / redact.search / redact.apply` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/tools/redact_ui.rs) | P5: redact a synthetic unique token, then verify both rendering and extraction/resource absence after save. Never count a black overlay as proof. |
| `pdf-remove-metadata` | Reuse Remove hidden information / document properties<br>`protect.remove_hidden / redact.sanitize / file.properties` | Partial workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: add a metadata-only preset with explicit scope; broad sanitization can remove other content. Preserve the original and explain signature effects. |
| `pdf-reorder` | PDF Tools → Organize pages → Page grid<br>`page.organize` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: drag page C before A, save/reopen and verify page text order. |
| `pdf-resize` | Reuse Organize pages → Set page boxes<br>`page.boxes` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/pageboxes.rs) | P3: page-box editing exists; named paper resize, content scaling and added binding margins need explicit controls and tests. |
| `pdf-restrict` | PDF Tools → Protect a PDF → Protect using password<br>`protect.password` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: set known test passwords/permissions; save/reopen, check correct/incorrect passwords and allowed operations. Password changes require authorization on the open document. |
| `pdf-reverse` | PDF Tools → Organize pages → More → Reverse pages<br>`page.reverse` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: select all pages; verify F through A after reopen; repeat with a subset. |
| `pdf-rotate` | PDF Tools → Organize pages → Rotate; extended Rotate pages dialog<br>`page.rotate / page.rotate_dialog` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: rotate selected portrait pages 90°, verify unchanged unselected pages and undo. |
| `pdf-screenshot` | Reader/PDF Tools → Take a snapshot, then drag a region<br>`edit.snapshot` | Partial workflow; [source](../../../reader/crates/ui-egui/src/canvas/selection.rs) | P8: test region clipboard contents; direct PNG Save and explicit DPI are still integration tasks. |
| `pdf-sign` | PDF Tools → Fill & Sign → Signature; certificate signing remains a separate action<br>`sign.fill.signature / sign.digital` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: place a synthetic handwritten signature; separately test certificate signing with a disposable test identity. A visual signature is not certificate validation. |
| `pdf-size-analyzer` | Document properties → Advanced / Space Audit<br>`file.properties` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: compare file bytes and live audit categories before/after edits; label saved-size versus current-document estimates. |
| `pdf-split` | PDF Tools → Organize pages → Split<br>`page.split` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P1: split the six-page document; reopen every result and check counts/order. |
| `pdf-structure` | Document properties → Advanced gives summary counts only<br>`file.properties` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: counts for tags/forms/comments/layers/attachments/scripts exist, not an established object/xref tree inspector. Define that richer scope before implementing. |
| `pdf-studio` | Reader → Edit in PDF Tools → Edit a PDF<br>`edit.edit_text` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P4: edit a supported text span and image placement on a copy; reopen and compare rendering. |
| `pdf-to-html` | PDF Tools → Export a PDF → HTML web page<br>`export.html` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P6: inspect exported HTML and resources, then render it; compare text order and retained formatting. |
| `pdf-to-images` | PDF Tools → Export a PDF → Image (PNG), then choose Format<br>`export.image` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/workflows/export_ui.rs) | P6: choose PNG or JPEG and 150 DPI for selected pages; verify file signatures, pixel dimensions, page count and JPEG quality effect. The entry label understates JPEG/TIFF support. |
| `pdf-to-jpg` | PDF Tools → Export a PDF → Image (PNG), then choose Format<br>`export.image` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/workflows/export_ui.rs) | P6: choose PNG or JPEG and 150 DPI for selected pages; verify file signatures, pixel dimensions, page count and JPEG quality effect. The entry label understates JPEG/TIFF support. |
| `pdf-to-png` | PDF Tools → Export a PDF → Image (PNG), then choose Format<br>`export.image` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/workflows/export_ui.rs) | P6: choose PNG or JPEG and 150 DPI for selected pages; verify file signatures, pixel dimensions, page count and JPEG quality effect. The entry label understates JPEG/TIFF support. |
| `pdf-to-text` | PDF Tools → Export a PDF → Text (plain)<br>`export.text` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/workflows/export_ui.rs) | P6: verify known text, punctuation, order and page range; scans require OCR separately. |
| `pdf-to-webp` | Reuse PDF raster export and Images WebP export<br>`export.image, then Images export` | Missing integration; [source](../../../reader/crates/ui-egui/src/commands.rs) | P6: PNG intermediate is available; direct page-to-WebP needs integration, alpha/quality options and bounded memory. |
| `pdf-unlock` | PDF Tools → Protect a PDF → Enter permissions password / Remove security<br>`protect.unlock / protect.remove` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P5: unlock only with the known authorized password; save/reopen a separate copy; verify restrictions changed. |
| `pdf-version` | Document properties → Advanced → PDF version<br>`file.properties` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/properties.rs) | P7: compare reported version with fixture structure/header. |
| `pdf-viewer` | Home → Reader → Open PDF<br>`app.open / app.preview` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/commands.rs) | P8: fit, scroll, select/copy text and navigate the six-page fixture; test narrow portrait layout. |
| `pdf-watermark` | PDF Tools → Edit a PDF → Watermark<br>`edit.watermark` | Wired source workflow; [source](../../../reader/crates/ui-egui/src/dialogs/marks_ui.rs) | P4: apply a text watermark to a subset, verify placement and later update/remove. |
| `pdf-word-counter` | Reader/PDF Tools → Word count command<br>`file.word_count` | Partial workflow; [source](../../../reader/crates/ui-egui/src/dialogs/word_count_ui.rs) | P7: compare synthetic words across selected pages and document; reading-time presets require separate verification. |
| `pptx-to-pdf` | Open in Slides → PDF export; Reader office preview is an in-memory route<br>`Slides export/save, discover current parameters` | Wired source workflow; [source](../../src/office_preview.rs) | P2: compare slide count, aspect ratio, shapes and text with the rendered PDF; export explicitly to keep a file. |
| `text-to-pdf` | Open in Writer → Save As → PDF copy<br>`Writer file.saveAs, discover current parameters` | Wired source workflow; [source](../../docs/WRITER.md) | P2: export a synthetic document, reopen PDF and compare headings, paragraphs, fonts and source bytes. Markdown/text are not handled by office_preview.rs directly. |

### Files

| Tool ID | User route / command | Source finding | Test / missing integration |
| --- | --- | --- | --- |
| `batch-images` | Images → batch export; Home → Compress for a compression queue<br>`Images command discovery; Compress has native UI only` | Partial workflow; [source](../../../lightcraft/crates/ui-egui/src/export_task.rs) | F2: select two images and export at chosen dimensions/format; direct ZIP bundling/unified resize-convert queue remains missing. |
| `batch-rename` | Images has photo rename; Files lacks a general previewed pattern-renaming flow<br>`Photo-library operation only` | Missing integration; [source](../../../lightcraft/crates/engine/src/cmd/manage.rs) | F2: use synthetic photos for existing rename; general Files needs collision preview, undo/new-copy semantics and provider tests. |
| `duplicate-files` | Images similarity/duplicate search is adjacent<br>`Photo-library search only` | Missing integration; [source](../../../lightcraft/crates/engine/src/cmd/similar.rs) | F3: arbitrary files need exact streamed content hashes, cancellation and non-destructive result selection. Similar-looking images are not equal file bytes. |
| `file-compare` | Files → planned compare action; reuse Reader split only for visual inspection<br>`No confirmed arbitrary-file byte comparison API` | Missing integration; [source](../../src/reader_tabs.rs) | F3: compare equal files, differing same-size files, binary files and Unicode text; choose exact vs textual comparison explicitly. |
| `file-inspector` | Reader format dispatch and per-format inspection exist<br>`app.open / document.inspect are format-specific` | Partial workflow; [source](../../src/workspace.rs) | F3: add bounded magic/header inspection and explicit confidence; extension routing is not a general content-based detector. |
| `file-size-analyzer` | Files → planned folder metadata/size inspection<br>`No confirmed recursive analysis command` | Missing integration; [source](../../src/mobile.rs) | F3: inspect only a chosen directory, bound recursion/entry count, skip links by default and report unreadable entries. |
| `file-type-detector` | Reader format dispatch and per-format inspection exist<br>`app.open / document.inspect are format-specific` | Partial workflow; [source](../../src/workspace.rs) | F3: add bounded magic/header inspection and explicit confidence; extension routing is not a general content-based detector. |
| `folder-inspector` | Files → planned folder metadata/size inspection<br>`No confirmed recursive analysis command` | Missing integration; [source](../../src/mobile.rs) | F3: inspect only a chosen directory, bound recursion/entry count, skip links by default and report unreadable entries. |
| `hex-viewer` | Reader → planned read-only binary view<br>`No confirmed hex viewer command` | Missing integration; [source](../../src/source_view.rs) | F3: add virtualized offset/hex/ASCII rows without full-file allocation and preserve source bytes. |
| `zip-browser` | Home → Archives or Files/Open → choose ZIP → filter/select → Extract selected / Extract all<br>`app.open can open; no app.archive.* export API` | Wired source workflow; [source](../../src/archive_view.rs) | F1: list nested entries, filter, extract selected/all to a new folder and compare bytes; cancel leaves only partial new output. |
| `zip-create` | Files / Archives → planned Create archive<br>`Existing archive UI is an extractor` | Missing integration; [source](../../src/archive_view.rs) | F1: create a new archive from chosen synthetic files, reopen and compare entries/bytes; reject output/source collisions. Reuse ZIP library without adding a second archive workspace. |
| `zip-tool` | Home → Archives or Files/Open → choose ZIP → filter/select → Extract selected / Extract all<br>`app.open can open; no app.archive.* export API` | Wired source workflow; [source](../../src/archive_view.rs) | F1: list nested entries, filter, extract selected/all to a new folder and compare bytes; cancel leaves only partial new output. |

## Small integrations with the best reuse

1. Add aliases/routes from the tool inventory to existing PDF commands, including
   JPEG/PNG format presets, footer page-number/date presets, Fonts/Advanced/Space
   Audit tabs, and Attachments. Preserve the active file/selection and report
   permission-based disabled states.
2. Add Odd/Even extraction and front/back interleave presets on the existing page
   and combine workflows. Validate page lists and mismatched scan lengths before
   changing a document.
3. Expose a persistent compact page counter and a read-only per-page geometry
   report. Keep the generic Properties dialog for editing metadata.
4. Connect page rasterization to the existing WebP encoder, with bounded DPI and
   output-size options. Keep PDF-region snapshot Save separate from clipboard
   capture. These need glue and output tests, not new editor shells.
5. Add archive list/extract inspection automation and a Files → Create ZIP action
   using the existing ZIP dependency. Android directory export/provider handoff
   must be explicit; app-private extraction is not external folder access.

HTML rendering, full PDF structure/color-space inspection, general duplicate
files, hex viewing and recursive directory analysis are larger missing behaviors.
Do not label them complete because related engine code or a per-format viewer
exists. Follow the tracker gates and attach runtime evidence before promoting any
of these mappings to tested implementation status.
