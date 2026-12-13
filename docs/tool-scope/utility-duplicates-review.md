# Utilities duplication review — files and visual tools

Reviewed 13 December 2026 against the 71 retained Utilities IDs in `docs/validation/macos-0.9.5/catalogue.json` (`checks[].id`, distinct). This is a source-route audit, not a new runtime test. Text/Data versus Writer/Sheets is reviewed separately.

## Decision

**No complete original-module workflow duplicates confirmed in this subset.** Keep the following Utilities entries until an equivalent original-module action exists. Shared encoders, viewing a file, or a subset of a multi-action tool does not establish replacement parity. No scope decisions or user choices were modified by this review.

| Exact Utility ID | Existing module/action checked | Evidence and parity limitation |
|---|---|---|
| `zip-create` | Reader → open archive → Extract all / selected; Compress → compress files | Reader extraction exists at `src/archive_view.rs:278` and `:330`. Utilities also creates new archives (`src/utilities_files/workspace.rs:1324`, `:1358`) and can extract a selection as a new ZIP (`:1529`). Compress accepts PDF, Office, raster images, audio and video, not archives (`src/compress_engine.rs:78`). Its `ZipWriter` at `:503` repacks an existing Office file inside `compress_office` (`:481`); it is not a user ZIP-creation action. The original Reader does not replace creation or selection-as-ZIP. |
| `file-compare` | Home/Reader file lists and document viewing | Utilities compares every byte and reports difference count, first offset, context and hashes (`src/utilities_files/workspace.rs:703`, `:724`, `:742`). Home lists selected-folder files (`src/home_view.rs:159`, `:205`); no byte-comparison action found in original module routes. |
| `folder-inspector` | Home → Add folder → Library | Home lists supported files, newest first, up to 100 per folder (`src/home_view.rs:185`, `:205`). Utilities reports logical storage totals and grouping by folder/category (`src/utilities_files/workspace.rs:768`, `:786`, `:820`, `:903`). Listing a library folder is partial overlap, not storage-analysis parity. |
| `hex-viewer` | Reader source/file preview | Utilities offers bounded paged byte viewing, byte search and numeric inspection (`src/utilities_files/workspace.rs:1011`, `:1045`, `:1228`). No corresponding original Reader action was found. |
| `favicon-generator`, `text-favicon`, `image-to-ico`, `app-icon-generator` | Images → Export; Image Tools → Convert / Resize | Exact output contracts are in `crates/local-tools/src/icons.rs:9`, `:18`, `:27`, `:36`: website manifest/installation package, multi-frame ICO, text/emoji rendering, and 19-size app-icon ZIP. Original Images export formats (`../lightcraft/crates/engine/src/export/options.rs:5`) omit ICO and icon packages. Image Tools output formats (`src/image_tools_core.rs:31`) are PNG/JPEG/WebP/AVIF. Resizing/exporting a raster alone does not replace these tools. |
| `svg-to-png` | Images input/export; Whiteboard → Export PNG | Images recognised formats omit SVG (`../lightcraft/crates/codecs/src/sniff.rs:9`). Whiteboard PNG export renders its own board through `self.svg()` (`src/whiteboard.rs:3112`), rather than the supplied SVG source; it uses board bounds and a 4096px limit. Utility accepts SVG source with scale/custom width and transparency (`crates/local-tools/src/svg.rs:52`). No equivalent original-module source-to-PNG action found. |
| `svg-optimizer` | Whiteboard → Export SVG; Compress | Whiteboard serializes its own board (`src/whiteboard.rs:3084`); Compress excludes SVG (`src/compress_engine.rs:78`). Utility cleans supplied SVG with adjustable numeric precision and preview (`crates/local-tools/src/svg.rs:43`). Neither existing action replaces this. |
| `aspect-ratio`, `dpi-calculator`, `color-tools`, `palette-generator`, `grid-calculator` | Images resize/export and drawing color controls | Utility contracts cover proportional arithmetic, physical print dimensions, HEX→RGB/HSL/HSV/luminance, generated harmonies, and grid calculation (`crates/local-tools/src/numbers.rs:307`, `:334`, `:503`, `:553`; `crates/local-tools/src/design_generators.rs:65`). Editing an image size/color is related but does not provide these result/report workflows. No full equivalent original UI route confirmed. |

## Media and remaining scope

The retained 71 Utilities contain no dedicated video/audio conversion, trimming or compression entries. The separate Media Tools catalogue is a different workspace and was not reclassified in this Utilities-only review. Existing Reader playback, Video timeline and Compress flows must remain available.

QR/barcode tools were checked against original host routes: the `qr_camera` helper is used by the utility scanner, not evidence of an older independent QR module. No original-module parity was established for `qr-generator`, `qr-scanner`, `barcode-generator` or `vcard-qr`.

## Validation limits

Read the actual registry, host workspace actions, Reader archive actions, original Images format/export enums, Whiteboard export and Compress dispatch. No build, GUI interaction, new generated binary, or runtime verification was performed. Evidence of absence is limited to the reviewed current source routes; do not turn it into a claim that a shared engine cannot support the feature later. Preserve the authoritative manual-choice snapshot and use a Utilities-only policy if subsequent reviews establish additional duplicates.

## Original PDF module boundary

The PDF Tools module predates Utilities (`fb0b83e`, 28 October 2026). The
548-item inventory and Utilities arrived in `5507538`/`4f7e5dd` on 9 December;
the current PDF directory was added in `485eb80` on 11 December. Its working
commands delegate to Reader, but none of those 13 PDF IDs is a Utilities entry.
The existing PDF module and Reader routes are preserved. Sharing their engine is
not itself evidence of an extra Utilities tool to remove.

Four exact duplicates **inside Utilities** are consolidated separately in
[the Text/Data review](utility-text-data-duplicates-review.md) and
[the manifest](utility-consolidation.json), reducing the directory from 71 to 67.
