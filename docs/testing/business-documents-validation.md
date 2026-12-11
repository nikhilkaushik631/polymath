# Business document candidate validation

Date: 2026-12-11. Mac source candidate; no installed app, DMG, APK or Windows
package was replaced. The 242-tool registry and accepted 202/548 baseline remain
unchanged. Ten document types share one original native workbench.

## Core and independent arithmetic

- `python3 tests/business_documents_decimal.py --check`: passed, 49 fixtures
  (27 positive, 22 rejected). Golden values come from Python Decimal with half-up
  rounding, not from the Rust implementation.
- `cargo test --locked --offline -p polymath-local-tools`: passed, 219 unit tests
  and 15 integration tests, including all 49 document fixtures.
- A subsequent ten-test document rerun passed after adding printed discount/tax
  rates and shipping taxability to validated document details.
- `./packaging/verify.sh quick`: passed again after the final UI correction and
  integration changes. Existing workspace warnings remain.

The first document run passed nine tests and failed the independent fixture test:
two positive fixtures incorrectly put payment/time-entry dates after issue date.
The generator now uses consistent dates, adds explicit future-date rejections,
and retains the application's date checks. The failed run is not counted as a
pass. Fixture SHA-256:
`620adc42e07778ec68d0666a5c6cd4125aa9c011c86486ed39eee9429c81c106`.

## Component and PDF checks

The focused component harness imports the actual workbench, renderer, theme,
workspace colors and fonts from source. It avoids linking the entire application
again on a nearly full disk. Its results do not establish full-host native input,
system-panel behavior or packaged acceptance. The final run passed **15 tests**;
the two explicitly ignored evidence tests were then run separately and passed.
See the [machine receipt](business-documents-validation.json).

The pointer tests found a real body/footer overlap: columns inherited the full
parent height and intercepted Undo clicks. Reserving a clipped central body
after the footer fixed it. Unnesting action buttons also fixed narrow wrapping.
Final tests cover pointer Undo, removed-item restoration with stable identity,
draft switching, pending-load cancellation, accessible input labels, all ten
document forms at two sizes, persistent narrow Review and painted footer bounds. Fields have explicit stable identities within each
draft; opening a replacement changes the identity namespace. Two further tests
verify separate text undo/caret state across document types and prevent undo
from resurrecting an earlier file. These caught focus loss when a status label
disappeared; persistent field IDs fixed it. The test respects egui cursor/selection
undo snapshots while asserting that the complete undo/redo stack stays with
its document.
Earlier failed runs and diagnostics are retained rather than counted as passes.

All four final GPU images were reviewed: wide light/dark, narrow light editing
and narrow dark review. These render the actual component with Polymath's fonts
and colors at 125%; they are not captures of the installed app or full host shell.

`tests/business_documents_pdf.py` independently checks synthetic exports using
Poppler: ten document types plus a 200-row invoice, expected values and content,
A4 page dimensions, text bounds, row order and repeated table headings. All
**11 PDFs passed**. The large invoice has 13 pages. Three selected page renders
were reviewed: the short invoice and first/last pages of the large invoice.
Final renders were byte-identical to those reviewed images even though PDF
container bytes differed. Exhaustive visual pagination and Reader reopen are
separate checks.

Reproduce the focused checks with cached dependencies:

```sh
python3 tests/business_documents_decimal.py --check
cargo test --locked --offline -p polymath-local-tools
python3 tests/business_documents_component.py --capture --pdf
python3 tests/business_documents_pdf.py artifacts/business-documents-component/run-<id>/pdfs --report /tmp/business-pdf-check.json
```

The standalone runner enforces a three-GiB reserve and a 180-second deadline,
records source/dependency hashes, and removes its successful test executable.
Five superseded failed-test executables were hash-checked and retired after
completion, reclaiming 849,040,368 bytes. Logs, small PDFs and screenshots remain.
Final whole-workspace quick verification passed with approximately 5.2 GiB free.

## Remaining acceptance

- Native system Open/Save dialogs, cancellation, overwrite confirmation and
  interrupted durable writes.
- Actual Writer handoff while an unrelated document has unsaved edits and undo
  history; source inspection indicates safe new-document insertion.
- PDF reopen/print and full pagination review, including long Unicode fields.
- Full application dashboard search/navigation, keyboard flow and close guards.
- Page-accurate preview: the current pane is explicitly a content review.
- Additional reference options, including customs-specific proforma fields;
  no full reference feature-parity claim.
- Signed release build, DMG verification and final security audit. Android work
  remains separate; this workspace is currently compiled for desktop only.

Preserve the shared cache and a 3 GiB free-space reserve. No cold release build,
duplicate application bundle or installer is created by the focused checks.
