# PDF Print parity audit

The original Reader's Print dialog is `reader/crates/ui-egui/src/print_ui.rs`; `commands.rs` routes `print.dialog` to `open_print`. The combined application's `src/print.rs` Preview handoff is supplied to **Writer** by `src/services.rs::writer`. It does not replace Reader's original Print dialog. The earlier GPUI PDF Preview handoff therefore covered local output delivery, not PDF printing parity; the original settings dialog is now mounted.

## Original controls

| Group | Controls and behavior |
| --- | --- |
| Destination | Installed printers, default-printer marker, Save as PDF, printer Properties. On macOS/CUPS, Properties shows grouped driver options and only stores changes for the selected printer. |
| Job | Copies 1–999, Collate, Print in grayscale, Two-sided Off/long edge/short edge. |
| Paper | US Letter, US Legal, Tabloid, A3, A4, A5. |
| Pages to Print | All, Current page, Pages range supporting page labels, Selected pages when present. All/odd/even pages in range and Reverse pages. |
| Size | Fit, Actual size, Shrink oversized pages, Custom scale 1–1000%. |
| Poster | Tile scale 10–1000%, Overlap 0–144 pt, Cut marks. |
| Multiple | 2/4/6/9/16 pages per sheet; horizontal, horizontal reversed, vertical, vertical reversed, cut-and-stack order; page borders and auto-rotation. Cut-and-stack rejects duplex and explains physical stacking. |
| Booklet | Both sides/front only/back only; left/right binding. |
| Orientation | Auto portrait/landscape, Portrait, Landscape. |
| Comments & Forms | Document, Document and markups, Document and stamps, Form fields only. |
| Preview | Live imposed sheet preview with page thumbnails, crop placement, borders/cut marks; previous/next sheet; sheet count; paper size in inches. Original preview is 320×380 points with a 12-point inset. |
| Actions | Print or Save as PDF depending on destination, Cancel. Invalid page/layout settings disable submission and display the error. |

## Engine support and implementation boundary

`pdfcraft_engine::print` already exposes `Settings`, layout/selection functions, six paper sizes, and the spooler. `Session::print_pdf` enforces printing permissions and generates a separate imposed PDF. The original commits pending form input before printing, retains draft preferences between documents, resets selected-page choices when unavailable, and uses actual selected pages when present.

The pre-port GPUI PDF adapter printed all pages with default settings and opened a private temporary PDF in Preview. The required port included the complete retained settings dialog, printer enumeration/options on workers, bounded/cancelable preview generation, selected-page integration, explicit native save, and CUPS job submission after the user presses Print. Native acceptance should use synthetic PDFs and Save as PDF for page order, geometry, N-up/booklet/poster, and form-content checks. Do not submit a physical job during automated QA. Driver controls should be inspected without changing global printer defaults.

## GPUI port checkpoint

The retained dialog is mounted in `pdf_print_view.rs`, with control groups in `pdf_print_controls.rs` and the original toolkit-free draft in `pdf_print_backend.rs`. Printer discovery and CUPS properties run on workers; properties remain scoped to the selected printer. The preview renders the actual imposed PDF, including annotations, clipping, poster marks, and page borders. It retains one raster and one bounded preview document, debounces input, and rejects stale work after edits/closure. Output remains separate from the authored document and undo history.

All listed settings are exposed, with narrow-window scrolling and fixed action buttons. Cmd-P, toolbar Print and the original command route open the dialog. Physical submission happens only after Print; Save as PDF uses the native destination picker. Pending form typing is applied first. Per-process print preferences survive closing/reopening dialogs and moving between documents. Current GPUI Reader has no multi-page selection set, so Selected pages is intentionally unavailable rather than inferred from text selection. Windows-specific global printer-preferences changes are not used.

The dialog and subsequent scroll correction passed the integrated 110-test build. Native acceptance of the tested output/layout subset is recorded below. `pdf_print_native.py` explicitly selects Save as PDF and never submits a physical printer job. It checks A4 landscape geometry, two-up sheet/content output, booklet side count, poster controls, dark narrow padding and original source hashes. Backend regressions cover labeled ranges, selected-page ordering, cut-stack/duplex validation, per-printer driver choices, imposition and preserved document history. Physical CUPS submission and every driver-specific setting have not been exercised by automation.

## First native result

On the 106-test binary `0376c52bf774700016310dbeeb7384e0bb402531969b14061f252904c4262700`, `pdf-print-native-20261111-233614/report.json` opens the original control groups, enumerates the real configured printer, renders the imposed PDF preview, and selects Save as PDF. No physical job is submitted. The run stops before output: Vision merges the adjacent “Two-sided Paper” labels, and the attempted scrolling reveals that the settings column is stretched to the clipped body height. The helper now resolves the Paper substring when necessary; source cross-axis alignment preserves the settings column's intrinsic height for scrolling. The title and section labels also use the original print typography instead of Home's larger headings. These fixes require the next native gate; print output acceptance remains pending.


## Verified output and padded layout

QA binary `1ae5cad3ab612c82c28e7d2e4e57704f08d885409aaa8d0126f8579b2ab026bd` verifies the scroll correction and real Save as PDF output. `pdf-print-native-20261112-001155/report.json` passed 13 checks through A4 landscape (841.89×595.28 points), two-up output (one sheet retaining both pages), and booklet output (two sides). Its final Poster assertion checked labels before scrolling them into view; that failed report is retained. The helper now scrolls explicitly. Vision's omission of isolated one-digit menu labels is handled by the visible final `16` row and the original fixed row geometry, with the resulting PDF still checked.

The scoped remaining run `pdf-print-native-20261112-001448/report.json` passes all five checks, including reachable Poster controls, original bytes and the 640-point dark Print dialog. Full/light and narrow/dark captures were inspected after owned processes stopped: dialog padding and fixed action buttons stay inside the window, and settings scroll to the lower controls. No physical printer job was submitted.

`pdf-print-native-20261112-001155/output-validation.json` adds 11 checks on the actual outputs: each original page appears exactly once in A4, two-up and booklet output; the two-up border option emits two stroked rectangles; source bytes match a fresh deterministic fixture; all native processes used the same binary and were stopped. This validates these original print workflows, not untested driver options, all possible page orders, or selected-page integration.
