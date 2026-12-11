# PDF front/back interleaving: validation record

Date: 10 December 2026. **30 focused regressions and scoped native confirmation/desktop visual review passed; native save/reopen remains pending.**
No new installer or completed inventory row is claimed by this record yet.
The baseline remains **202 of 548** implemented tools with passing core/focused
tests. Mac app/DMG acceptance comes first; Android and Windows are separate.

## Workflow and contract

In **PDF Tools → Interleave front/back scans**, use the existing Combine files
workspace. Add exactly two PDFs: fronts first, backs second. Reorder the list to
swap roles. Optional page ranges retain their specified physical-page order;
blank ranges select all pages. **Reverse back pages** reverses the selected back
sequence. Unequal counts stop by default; **Append remaining pages** explicitly
keeps the unmatched pages after the alternating sequence. The visible preview
shows the first 12 source/page pairs and the total when longer.

**Interleave** starts a background job and opens a new, unsaved `Interleaved.pdf`;
it does not modify either source. Save that new document deliberately using the
existing PDF save workflow. The output is unencrypted. Source extraction rights
are checked; protected inputs require a password with the needed permissions.
The UI renames colliding form fields rather than merging them. Renamed-field
scripts are not rewritten. Ordinary **By file** combining remains available.

The headless tool is `doc_interleave`, also exposed as command `page.interleave`.
Required arguments are `fronts` and `backs`; options are `front_pages`,
`back_pages`, `front_password`, `back_password`, `reverse_back`,
`append_remainder`, `field_conflicts` (`rename` default or explicit `merge`),
`out`, and `open`. Without `out`, opening a new unsaved document is the default.
Headless `out` must name a new file: publication is synced and refuses to replace
an existing destination, including one created during processing. Source/output
paths follow configured automation roots; passwords are not echoed.

Each source is limited to **128 MiB and 10,000 pages**, page-range text to
**4,096 bytes**, and combined selected output to **10,000 pages**. These are
input/selection bounds, not hard process-memory or CPU quotas. Regular local
file reads are bounded; Unix nonblocking open prevents waiting on a FIFO.
Sources are grouped before copying to retain shared resources, links and one
bookmark per source. The saved bytes are reopened and page-checked before
publication. Existing new-PDF save policy removes typed password-field values.

UI cancellation discards the result; the engine checks cancellation between
stages, while an active parse, combine or encode stage finishes first. Closing
the Combine tab or changing its source revision prevents a late job result from
opening. Options are disabled while running. The synchronous headless call has
no separate cancellation endpoint.

## Source and regression coverage

| Area | Source |
| --- | --- |
| Bounded selections, alternating plan, permissions and cancellable assembly | `reader/crates/engine/src/interleave.rs` |
| Per-source page-count cache and grouped import | `reader/crates/organize/src/import/combine.rs` |
| New-file delivery and bounded reads | `reader/crates/automation/src/pdf_tool_presets/interleave.rs` |
| Headless registration | `reader/crates/automation/src/{tools,dispatch}.rs` |
| Native job, preview and lifecycle | `reader/crates/ui-egui/src/workflows/combine_ui/interleave.rs` |
| Controls and source staging | `reader/crates/ui-egui/src/workflows/combine_ui/{view,session}.rs` |
| Discovery and automation options | `reader/crates/engine/src/{commands,catalog}.rs`, `reader/crates/ui-egui/src/app/control.rs` |

Paths above are relative to `upstream-migration/`. Use the shared target and
single-job Reader test configuration described in the
[previous batch's reproduction procedure](pdf-tools-batch-validation.md#reproducing-focused-reader-tests).
Preserve and restore Reader's original lock; do not run another Cargo process
alongside the coordinator's build. The completed filters are:

| Package / target | Exact filter argument | Checks |
| --- | --- | --- |
| `pdfcraft-engine --lib` | `interleave::tests::` | Reversal/order, unequal/empty selections, bounds, reopen/bookmarks/source preservation, cancellation stages, field rename/merge |
| `pdfcraft-automation --lib` | `pdf_tool_presets::interleave::tests::` | Late destination refusal, staging cleanup, FIFO refusal |
| `pdfcraft-automation --test it` | `pdf_interleave::` | Saved output/reopen order, ranges, reversal, explicit remainder, invalid options, overwrite/root refusal, file-size limit, encryption/extraction rights |
| `pdfcraft-ui-egui --lib` | `workflows::combine_ui::interleave::tests::` | Preview/roles, invalid input, background result, cancel/close/stale source, protected running options |
| `pdfcraft-organize --lib` | `tests::a_file_split_around_another_is_copied_once_with_one_bookmark -- --exact` | Grouped resource/link/bookmark preservation foundation |
| `pdfcraft-organize --lib` | `tests::grouped_runs_keep_their_order_repeats_and_separate_files -- --exact` | Group ordering and repeated pages |
| `pdfcraft-organize --lib` | `tests::combine_grouped_renames_colliding_field_names -- --exact` | Grouped form-field conflict foundation |

Example shape: `cargo test --offline --config /tmp/polymath-reader-test.toml
-p pdfcraft-engine --lib interleave::tests::`. Match the resolved lock policy in
the linked procedure. A zero-test match is not a pass. Record actual counts,
logs/hashes and source/binary identities after the commands complete.

The coordinator's completed runs passed **7 engine, 7 automation integration,
2 publication/FIFO, 9 UI lifecycle, and 3 grouped-import regressions** (28 total,
zero failures). Local receipts are `/tmp/polymath-interleave-regressions.json`
and `/tmp/polymath-interleave-followup-tests.json`; each records its exact command,
exit status, duration and log path. The referenced logs contain nonzero passing
test counts. The [focused receipt](pdf-interleave-focused-receipt.json) preserves exact counts,
log hashes and Reader source identities; logs are retained under
`artifacts/pdf-interleave-focused/` before temporary build cleanup. These are focused Rust tests, not native window or DMG
acceptance.

## Native and release gates still to record

The [scoped native receipt](pdf-interleave-native-receipt.json) records API-staged
front/back files and reversal, one real Interleave click, an unsaved six-page
result, unchanged sources and desktop light/dark review. It does not establish
native option editing, Finder drag/drop, native Save/reopen or release acceptance.

Run `python3 tests/pdf_interleave_native.py --binary <candidate> --save-reopen`
to include the owned Save As/Open panels and independent PDFKit page-label
verification. The harness requests 1100 × 780 points. If macOS cannot confirm
a windowed state, it preserves that state and records the existing owned window's
actual dimensions instead; it does not toggle fullscreen to obtain a screenshot.
An actual desktop area of at least 980 × 650 points is required. The initial
212-tool runs stopped at window setup and do not establish Save/reopen acceptance.

- Synthetic front/back PDFs produce the expected physical order; both source
  hashes stay unchanged. Exercise reverse backs and unequal-count refusal.
- Inspect light/dark layout, keyboard focus, narrow-window scrolling, visible
  source roles and bounded preview. Test Cancel and close during queued work.
- Save through the owned native picker, reopen output, verify order/page count,
  and confirm no source replacement or unexpected dirty-state changes.
- Repeat new-tool acceptance on the signed Mac candidate; record its identity,
  mounted DMG verification and remaining limitations in the
  [Mac release plan](mac-tools-release-plan.md).

No full Reader CI, cross-platform, performance-at-limit or security-audit pass is
claimed. Shared grouped-import foundations do not substitute for runtime checks
of this new workflow. Record native results and candidate identity before
changing the tracker count.

## Combined-host raw input regression

Two additional [host regressions](host-tool-regressions-receipt.json) passed:
actual egui file-drop input stages both scans in Interleave (grid and list),
while an ordinary Reader drop opens a document. They found and fixed the
nested-scrolling contract violation in Combine; bounded collection viewports
retain internal scrolling. These use the eframe input hook, not a real Finder
drag. The native harness separately injects Reader’s drop control and exercises
the visible confirmation. The focused total is now 30; native acceptance is pending.

## Expanded native acceptance harness (prepared; not yet run)

The current `tests/pdf_interleave_native.py` has five bounded scenarios. Each
uses a fresh owned process, private run directory and synthetic front/back PDFs:

| `--scenario` | Native action and independent physical-page oracle |
| --- | --- |
| `forward` | Default options; A, B, C, D, E, F from two forward scans. |
| `reverse` (default) | Click Reverse back pages; physically stored F, D, B backs produce A, B, C, D, E, F. |
| `unequal-reject` | Click the disabled Interleave control for 3 fronts/2 backs; observe the blocker, no job/tab and unchanged sources. |
| `append-front` | First check unequal refusal, then click Append remaining pages; A, B, C, D, unmatched front E. |
| `append-back` | First check unequal refusal, then click reversal and explicit append; A, B, C, D, unmatched back E, physically first in the back source. |

Use `--save-reopen` for every successful scenario. The harness drives native
Save As, closes the exact clean saved document with Cmd-W, and reopens it through
the native Open panel. PDFKit independently checks every physical page label
both after saving and after reopening. Reader must report the expected path,
page count and clean state; output hashes and both source hashes must remain
unchanged. The refusal scenario has no output to save and records that explicitly.
Each run is limited to 300 seconds, 64 MiB of artifacts and a 1 MiB saved PDF.
Normal system fonts remain enabled. Two stable owned captures locate each exact
native control; ambiguous/moved controls fail without posting or retrying a click.
Picker confirmation still requires one owned panel, in-panel focus, exact
canonical destination metadata and a nonexisting Save destination. Missing AX
metadata fails diagnostically rather than weakening the guard.

Coordinator-only commands, sequentially with no other native automation running:

```sh
python3 tests/pdf_interleave_native.py --binary "$CANDIDATE" --scenario forward --save-reopen
python3 tests/pdf_interleave_native.py --binary "$CANDIDATE" --scenario reverse --save-reopen
python3 tests/pdf_interleave_native.py --binary "$CANDIDATE" --scenario unequal-reject
python3 tests/pdf_interleave_native.py --binary "$CANDIDATE" --scenario append-front --save-reopen
python3 tests/pdf_interleave_native.py --binary "$CANDIDATE" --scenario append-back --save-reopen
```

`$CANDIDATE` must be the coordinator's existing development executable, never an
installed app. The [harness preflight receipt](pdf-interleave-harness-preflight.json)
records **five passing pure Python checks** for explicit scenario oracles,
PDFKit-result rejection, disabled-state validation, unique-control selection and
nonoverwriting PDF fixtures. They do not run the app, PDFKit or AX and are not
new workflow acceptance. Existing 30 Rust/host checks and earlier native receipts
remain historical, separate evidence.

Remaining scope is explicit: source staging still uses Reader's control drop,
not Finder or a native input picker. Saved-page text does not prove complex
forms, links, fonts or appearance fidelity. This harness does not exercise
password dialogs, cancellation, native range editing, narrow keyboard traversal,
all locales, installed apps or a signed/mounted DMG. Retain and inspect new
reports/screenshots before changing the acceptance ledger.
