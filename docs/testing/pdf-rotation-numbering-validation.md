# Rotate and visible page numbers: focused validation

10 December 2026. **28 distinct focused tests passed.** These are Reader engine,
dialog-host and integration tests on synthetic PDFs, not native mouse/keyboard,
installer or Android acceptance. The completed inventory baseline remains
202/548; both workflows remain outside that baseline.

## Results

| Package / target | Test filter | Passed |
| --- | --- | ---: |
| `pdfcraft-engine --lib` | `catalog::tests::rotate_catalogue_entry_opens_options_without_an_immediate_edit` | 1 |
| `pdfcraft-ui-egui --lib` | `dialogs::page_dialogs::rotate_tests` | 6 |
| `pdfcraft-ui-egui --lib` | `page_number` | 4 |
| `pdfcraft-ui-egui --test it` | `marks::page_numbers_` | 2 |
| `pdfcraft-engine --lib` | `fixed_date` | 2 |
| `pdfcraft-ui-egui --lib` | `date_` | 9 |
| `pdfcraft-ui-egui --test it` | `marks::date_` | 3 |
| `pdfcraft-ui-egui --test it` | `marks::phone_date_` | 1 |

The first run passed 11 tests, then integration compilation failed because its
new fixture referenced `pdfcraft_organize::LabelStyle`, unavailable to that crate.
Changing the fixture to the existing `pdfcraft_engine::LabelStyle` re-export
resolved compilation. The remaining 17 tests passed without rerunning the first
11. No production change was needed for this failure.

The [initial receipt](pdf-rotation-numbering-tests.json) preserves the failure;
the [resumed receipt](pdf-rotation-numbering-tests-resumed.json) records successful
completion. Both contain commands, exact test names, log and executable hashes,
and matching original/restored Reader lock hashes. Logs are archived under
[`artifacts/pdf-rotation-numbering-tests`](../../artifacts/pdf-rotation-numbering-tests),
approximately 376 KiB total. Receipt log paths resolve from the host repository
root; executable paths identify local build artifacts and are not bundled logs.

## Verified scope

Rotate opens its options instead of immediately editing. Hosted confirmation
rejects a different active document, a changed revision or a missing target;
cancel leaves bytes/history untouched. Opening selection survives later selection
changes. Physical parity/orientation filters, empty matches, dialog replacement,
undo/redo and saved-byte reopen pass.

Visible page numbers default to footer center, plain numbers, start 1 and all
pages. Tests cover preset restoration, switching/cancellation/stale documents,
position/range validation, preview placement, selected-page sequence, existing
headers and logical labels, undo and saved output reopen. Shared fixed-date
behavior and the existing narrow phone-layout harness remain passing. This
phone-layout test is an egui harness, not an Android device run.

Headless behavior continues through `page_rotate` and `doc_header_footer`.
The new visible-number preset is `edit.page_numbers`; `page.number` edits labels.
Selected pages receive consecutive printed numbers; total-page tokens retain
the full document count. No new PDF engine, dependency or runtime was added.

## Reproduce safely

From the combined checkout, use the [Reader test configuration and lockfile
procedure](pdf-tools-batch-validation.md#reproducing-focused-reader-tests).
Generate the configuration with `packaging/reader-test-config.py`, uniquely back
up Reader's lockfile, seed it from the host lock and restore it in a `finally` or
shell trap even on failure. Verify the restored SHA-256 and unchanged host lock.

Run each row above serially with `CARGO_BUILD_JOBS=1`, its package/target/filter,
`cargo test --offline --manifest-path ../reader/Cargo.toml --config "$reader_test_config"`
and `-- --test-threads=1`. Only the first invocation omits `--locked`; subsequent
commands use it. Zero matching tests is a validation failure. Do not run Cargo
concurrently with the host build.

The first run started with 10.92 GiB free. After the fixture correction, the
remaining tests reused compiled dependencies and started with 7.93 GiB free;
completion left 7.43 GiB. The runner stopped on any failure and would terminate
its owned Cargo process group below 4.5 GiB. No native app, release or snapshot
was produced by these tests. Broader option/permission/native save-picker checks,
cross-platform checks, full CI and package delivery remain pending.

## Source reconstruction

After both Reader lock restorations were verified, the migration snapshot was
refreshed and all 13 source repositories passed offline patch/tree/hash checks.
A separate bootstrap verification passed for Reader and `framework/craft-libs`.
Manifest SHA-256:
`a3dcbb1a5eda10b0ba716586117b9f4f5c47c049bc76dcd36bfaf7309eac1b2c`.
The [source receipt](../../artifacts/pdf-rotation-numbering-tests/source-verification.json)
links the archived logs. This verifies reconstruction, not a new build or package.
