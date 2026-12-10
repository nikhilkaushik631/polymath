# Local PDF tools in Polymath

Open **Home → PDF Tools** for editing, combining, organizing, compressing, OCR, protection, redaction, export and related actions. The Mac desktop task directory groups common workflows; **All Reader tools** opens the complete original catalogue, including editing, compression, OCR and protection. Opening a PDF for editing from Reader or Home opens that file in PDF Tools with the Edit controls selected. **Editing & review**, below a section divider, holds text/image editing, comments, forms, signing and other document work. The separate Reader workspace stays focused on reading PDFs and source files. This is a navigation change, not a claim that every iLovePDF feature has been implemented. [Local OCR](OCR.md) explains the English model, on-demand progress and language limits.

## Task directory (focused UI checks and scoped layout review passed)

The current Mac desktop source has a searchable, 212-point PDF task rail with four groups: **Organize pages**, **Annotate & stamp**, **Convert & export**, and **Inspect document**. Each task has its own compact surface with a description. At narrow desktop widths the complete directory scrolls above the document, using 65% of the available height up to 420 points. The first task and its usable action fit at 360×640 and 125% scale while at least 160 points remain for the document canvas. Search and category controls have visible outlines; directory actions are at least 34 points tall. **Hide task directory** gives the canvas more room; **Browse PDF tools** returns to the retained search. Explicit **Edit PDF** entry continues directly to Reader's editing controls. Android retains its existing PDF Tools path in this Mac-first change.

The directory maps 23 inventory tasks. Nineteen have safe existing dialog/panel/tab routes; this is an entry-point count, not completed-workflow acceptance. Tasks requiring a PDF stay disabled until one is open; **Open PDF** uses Reader's existing picker. Merge and Images to PDF have their own input selection. Reader remains mounted, keeping documents, undo histories, asynchronous file intake and dialogs available.

**Document fonts**, **PDF version** and **Space audit** now open Reader's existing Properties session on **Fonts**, **Advanced** and **Space Audit** respectively. Opening a tab applies no changes; an existing Properties draft is retained. Reader owns font refresh and revision-aware space measurement. Advanced also contains editable settings, which still require explicit confirmation.

Four shortcuts remain guarded: delete, duplicate, reverse and flatten need dedicated scope/confirmation flows. Their cards explain the existing path and provide **Open All Reader tools**, rather than executing an immediate edit. **All Reader tools** keeps the complete original catalogue accessible. No PDF editing capability is claimed missing merely because this directory's shortcut is incomplete. The three direct-tab routes passed focused regressions for tab selection, no-document refusal and preservation of bytes, revision, dirty state, view and unapplied Properties draft.

The latest [Properties/directory refinement](testing/pdf-properties-directory-refinement-receipt.json) passed **32 PDF tests with three capture tests ignored** in the ordinary run, plus quick verification. Separate GPU review covered four directory captures (GPU07) and four Properties captures (GPU03), in desktop light and narrow dark. Strict accessibility-tree checks reached all 12 revision actions; actual headless wheel events and keyboard focus revealed the last revision. Opening an older revision created a separate document while preserving source bytes, title and clean state. Restricted Security actions and the three direct tabs also passed their scoped checks. Directory fixtures show a labeled Reader placeholder; they do not verify a native document canvas or OS save dialogs.

The earlier refinement checks cover Header/footer field/action layout at 125%, insertion into the focused box, cancellation preserving the PDF, and resizing without losing drafts or the insertion target. Its separate GPU review covered eight anchors represented by four unique images. See the [scoped refinement receipt](testing/tool-window-refinement-receipt.json). The initial [metadata-only receipt](../artifacts/pdf-tool-catalogue-metadata/receipt.json) remains historical evidence. Native save/reopen, broader workflow acceptance, the final security audit and a new DMG remain pending; no completion counts are promoted.

Watermark and Background now use wrapping Acrobat-style page-range controls. The separate [Watermark/Background verification](testing/pdf-watermark-layout-receipt.json) passed **two behavioral tests** and quick verification; all **four GPU images of the actual Reader dialogs** were reviewed in desktop light and narrow dark. These two tests are additional to the earlier 32-test PDF suite, across separate focused runs—not one 34-test run. The [19-entry source design checklist](testing/pdf-tool-window-design-review.md) separates inspected mechanisms from rendered and native evidence.

The [iLovePDF tool list](https://www.ilovepdf.com/) was reviewed on 2026-10-14 as a description of useful workflows. Its layout, icons, names and assets are not copied. We found open-source iLovePDF API clients, not source for the website; Polymath's implementation uses local, independently licensed Rust code.

| Workflow | Current local implementation | Gap to close |
| --- | --- | --- |
| Merge, split, organize, rotate, crop, page numbers | Reader's page and combine commands are available | Batch polish and larger-file testing |
| Compress, protect, unlock, redact, OCR, compare, PDF/A, forms | Reader has corresponding commands and panels | Check results with diverse real-world files; OCR language/model coverage is limited |
| PDF to Word, text, HTML, PNG, JPEG and TIFF | Reader export commands are available; lossless WebP is in the source batch below | DOCX fidelity varies; semantic Markdown export and full native WebP acceptance remain open |
| Word, spreadsheet, slides to PDF | Writer, Sheets and Slides have PDF export commands | A single Reader batch-conversion flow is not wired up |
| PDF to editable Excel or PowerPoint | Reader catalog marks these as planned | Table and slide reconstruction need new engines and fidelity tests |
| Repair damaged PDFs | The parser tolerates some damaged input | No dedicated Repair action or recovery report |
| Scan from a camera, request remote signatures, AI summary/translation, cloud workflows | No local equivalents in this build | Keep remote services out of the ordinary local app; consider opt-in local alternatives separately |

The strongest Rust foundation is [PdfCraft](https://github.com/storytold/pdfcraft), already forked as Reader. It already uses a vendored [lopdf](https://github.com/J-F-Liu/lopdf) for PDF structure work. [oxidizePdf](https://github.com/bzsanti/oxidizePdf) offers additional pure-Rust manipulation and PDF/A validation, and [pdf_oxide](https://github.com/yfedoseev/pdf_oxide) offers text/image extraction and PDF-to-Markdown ideas. These are research candidates, not added dependencies. Any integration needs a specific missing workflow, license review, and output tests before it replaces Reader code.

For coding agents, use `polymath_commands {workspace:"reader"}` and the Reader CLI's headless PDF tools. The PDF Tools sidebar uses the same tool-catalog IDs, so UI discovery and command discovery stay aligned.


## Current source batch (10 December 2026)

Four integrations are implemented in the migration sources: **Extract odd/even
pages**, **Page dimensions**, **Add date**, and **WebP images**. They reuse the
Reader session, permissions and existing save/undo paths. Combined-app checks
and candidate builds passed, along with **123 unique focused tests**. All four
also have headless tools: `page_extract_subset`, `doc_page_geometry`,
`doc_add_date` and `doc_export_webp`, with schemas and end-to-end regressions.
Date validation is shared between the UI and headless path.

The corrected light/dark dialogs were reviewed, native geometry scrolling passed,
and a separate native date-only check passed Escape, OK and Undo. Full four-tool
native sequence now passes, including programmatic confirmation, native folder export and source-preserving extraction.
The source snapshot was refreshed and verified; full CI and the requested security
audit have not run. These changes are not in a new APK/DMG. See the
[batch validation record](testing/pdf-tools-batch-validation.md) for commands,
bounds, source paths and remaining acceptance checks.


## Front/back scans (validation running)

The next Mac source workflow is **PDF Tools → Interleave front/back scans**.
Add two PDFs, fronts first and backs second. Set page ranges if needed, enable
**Reverse back pages** when the back scan is reversed, then check the order
preview. Unequal counts stop unless **Append remaining pages** is selected.
**Interleave** opens a new unsaved PDF; save it as a new file. Originals remain
unchanged, and the result is not password-protected. Cancel discards the result;
an operation already processing may finish in the background.

Limits are 128 MiB/10,000 pages per source and 10,000 selected output pages.
Headless users can discover `doc_interleave` / `page.interleave`; explicit output
must be a new file. Tests and Mac UI validation are in progress, so this workflow
is not added to the 202-tested-tool count or claimed in a delivered DMG yet.
See the [interleave validation record](testing/pdf-interleave-validation.md).

## Rotate and visible page numbers — focused tests passed

**Organize pages → Rotate** now opens the direction, page-range, parity and
orientation dialog. Confirmation is tied to the document revision and selection
at opening; switching documents or editing that document rejects a stale answer.
Explicit quick clockwise/counterclockwise commands remain available.

**Edit a PDF → Page numbers** opens a visible-number preset with format, position,
start and page-range controls. It defaults to plain numbers at the footer center,
starting at 1 across all pages. It preserves existing headers and logical page
labels. Selected pages count consecutively from the chosen start; a total-page
token uses the whole document's page count. The existing **Number pages** command
changes logical labels and is a separate operation.

Both use the existing undo and save paths. **28 focused tests passed**, including
15 shared date regressions. Native workflow acceptance, broader options and
DMG/APK delivery remain pending; these two rows do not increase the completed
202/548 baseline. See [results, archived logs and reproduction](testing/pdf-rotation-numbering-validation.md).
