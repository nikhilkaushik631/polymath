# PDF Tools batch: source and validation record

Date: 10 December 2026. **123 unique focused tests and the complete scoped Mac
native sequence passed.** Ten light/dark captures were reviewed. This verifies
four PDF integrations on a synthetic document in macOS mobile-preview mode;
broader option/platform acceptance, full CI, security audit and packaging remain.
The Utilities registry stays at 198; with these four PDF tools, 202 inventory IDs
have implemented paths and passing core/focused tests. No new installer, APK or
installed application was produced, and no personal document was used.
See the [native receipt](pdf-tools-batch-native-receipt.json) for exact scope.

## Entry points and contracts

| Inventory ID | Native command / headless tool | Behavior |
| --- | --- | --- |
| `pdf-extract-odd-even` | `page.extract_subset` / `page_extract_subset` | Opens extraction with Odd selected; choose All/Odd/Even, optionally narrow the physical page range. Odd/Even start from the whole document, preserve document order and refuse empty results. Ordinary All extraction retains its selected/current-page behavior. |
| `pdf-page-dimensions` | `file.page_dimensions` / `doc_page_geometry` | Opens Properties → Page dimensions: virtualized per-page report, points/mm/in, paper and visible crop sizes, UserUnit and rotation. Selected-page details separate declared/resolved coordinates from effective boxes. Invalid/fallback geometry is unavailable. |
| `pdf-add-date` | `edit.date` / `doc_add_date` | Captures one editable device-local ISO date with its UTC offset shown in the dialog. Six positions, page range, font and margins; preview and undoable edit. Saves literal text, preserves existing marks, refuses invalid Gregorian dates and stale documents. |
| `pdf-to-webp` | `export.webp` / `doc_export_webp` | Opens image export at 150 DPI with lossless WebP selected. One file per page, existing local file service, current working PDF including unsaved edits. JPEG quality is not shown for WebP. |

The catalogue also renames its generic image export to reflect PNG, JPEG, TIFF
and WebP. These commands use PDF Tools/Reader, not another Utilities text form.

The headless routes also resolve through `command_run`. Geometry is read-only,
paginated to 100 rows by default and at most 1,000 per request. Headless subset
extraction always preserves the source. Add date shares strict ISO/Gregorian
validation with the UI; its default is captured once, and an explicit date needs
no usable clock. The dedicated WebP tool accepts 18–1,200 DPI and rejects `format`
and `quality`; generic `doc_export_images` still defaults to PNG. The four new
integration modules in `reader/crates/automation/tests/it/pdf_*.rs` cover these
routes, working-document state, permissions and local path boundaries.

Extraction limits range text to 64 KiB and page selection to 100,000 pages.
The combined output opens an unsaved new tab and always preserves source pages.
Optional deletion is available only for separate files after successful writes,
with source document/revision guards. It defaults off each time the dialog opens.

Page image export has a 128 MiB working-set estimate, a checked 12 MiB RGBA raster
limit and a 32 MiB encoded output limit. PDF parsing/embedded-image caches are
additional. The encoded limit is checked after encoding; it is not an allocator
or process-memory guarantee. Oversized pages reduce DPI with disclosure; requests
still too large at 18 DPI fail. The renderer checks actual geometry before pixel
allocation, even if caller metadata disagrees. Generic PNG snapshot encoding
retains its existing behavior. Cancellation is cooperative: an active render,
encode or host write finishes first, then no further output is handed to the sink.
The result reports how many images were saved before a stop or failure.

## Source changes and focused tests

The refreshed source snapshot passed offline patch application and source hashes
for all 13 bundled checkouts, including the four automation routes and final UI
regressions. Reader's original lock was restored and byte-compared before export.
A separate bootstrap verification passed for Reader and the shared framework.
Manifest SHA-256: `8d45851d889a544ca315a39b8e9eeefbd6c1a8f81ac8b7c004272505fbe85e36`.
This verifies reconstruction integrity, not compilation or runtime behavior.

- Extraction: `reader/crates/ui-egui/src/dialogs/page_dialogs.rs`,
  `workflows/files.rs` and `tests/it/pickers.rs`. Cases cover physical parity,
  reordered ranges, empty Even on one page, invalid/oversized ranges, protected
  source pages and preset routing.
- Geometry: `reader/crates/engine/src/document/page_geometry.rs` and its tests;
  `ui-egui/src/dialogs/properties/geometry.rs` and Properties session refresh.
  Cases cover inheritance, negative origins, crop intersections, rotation,
  UserUnit, invalid/mismatched geometry, units and crop/rotate/undo. The real-shell
  phone regression in `tests/it/control.rs` covers wheel access to lower details
  while the footer stays fixed.
- Date: `reader/crates/engine/src/session/view.rs`, shared `date_stamp.rs`, engine `tests.rs`,
  `ui-egui/src/dialogs/marks_ui.rs` and `tests/it/marks.rs`. Cases cover injected
  offsets/invalid clocks, leap dates, literal text, page range, existing headers,
  cancel, saved PDF reopen and undo/redo.
- WebP: `reader/crates/engine/src/export.rs`, `export_webp_tests.rs`, renderer
  allocation guard, `ui-egui/src/workflows/export_ui.rs` and `tests/it/export.rs`.
  Cases cover RIFF/WEBP and decoded pixels, crop/rotation/unsaved edits, actual
  versus supplied geometry, DPI limits, cancellation and partial-output counts.
  Automation also has a dedicated WebP preset and command-routing regression.

The engine, UI unit/integration and automation checks below passed. Their
machine-readable receipt, log hashes and test-executable hashes are in
[PDF batch test results](pdf-tools-batch-tests.json). `cargo fmt --all -- --check`
passed in the combined checkout; direct formatting and whitespace checks passed
for the changed Reader files. These checks do not replace native visual and
interaction acceptance. Reader's full `cargo xtask ci` was **not run**: it spans
the workspace, WASM and additional checks beyond this local batch's capacity and
scope. Validation uses the host quick check and focused tests; this is not a
full-CI pass. The tracker contains exactly 548 rows: 198 core passed,
4 PDF integrations with scoped Mac acceptance, 188 existing/unverified
and 158 planned.

## Storage and validation restart

The preceding pass could not build because the SSD cache was disconnected. The
owner subsequently requested this Mac only. The dangling link was replaced with
one local shared target directory; the SSD contents remain untouched. Development
and test profiles omit debug symbols and incremental copies to reduce storage.
Initial free internal space was approximately 25 GiB. See
[Build storage](../BUILD_STORAGE.md) for the current location and limits.
The latest storage checkpoint is approximately 9 GiB free internally and an
11 GiB shared cache. Completed test executables and a duplicate native-link
intermediate were removed after validation; dependency caches were preserved.
These are point-in-time sizes, not a fixed storage budget or a new package size.
The first native candidate build passed in 12 minutes 59 seconds
(`/tmp/polymath-pdf-native-build.log`). The subsequent quick check passed in
11.57 seconds, and the rebuilt candidate was captured for theme review. Further
phone-layout fixes subsequently passed focused tests and native date interaction
checks. The full scoped four-tool native interaction sequence subsequently passed.

Validation has resumed locally, with one Cargo job. Results below must be updated
from completed checks; a running build is not a pass.

## Reproducing focused Reader tests

The combined checkout's `./packaging/verify.sh quick` passed on 9 December:
exit 0 after 8 minutes 41 seconds, with warnings and no errors. The log is
`/tmp/polymath-pdf-local-quick.log`.
Testing `pdfcraft-engine` directly from that workspace was rejected because Cargo
cannot test a dependency with dev dependencies outside its owning workspace.
Reader's own manifest is therefore required. Its normal lock and git-based
framework patches differ from Polymath's; do not run it without the overrides.

From the combined checkout, generate a temporary configuration. The generator
only prints TOML; it reads every host `[patch.crates-io]` path and resolves the
shared cache through `packaging/build-path.py`. It changes no locks, caches or
source files, and runs no build. The output uses absolute paths, one job, and
unoptimized development/test profiles without debug symbols or incremental data.

```sh
reader_test_config=$(mktemp /tmp/polymath-reader-test.XXXXXX)
python3 packaging/reader-test-config.py > "$reader_test_config"
reader_lock_backup=$(mktemp /tmp/polymath-reader-lock.XXXXXX)
cp ../reader/Cargo.lock "$reader_lock_backup"
cp Cargo.lock ../reader/Cargo.lock
```

Keep the backup path until all commands finish, including failed runs. Only the
first test invocation omits `--locked`: it resolves Reader's additional test
dependencies offline, starting from the host lock. Do not run another Cargo
process concurrently or change dependency versions to bypass an offline failure.

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --manifest-path ../reader/Cargo.toml \
  --config "$reader_test_config" -p pdfcraft-engine --lib fixed_date \
  -- --test-threads=1
shasum -a 256 ../reader/Cargo.lock
CARGO_BUILD_JOBS=1 cargo test --locked --offline --manifest-path ../reader/Cargo.toml \
  --config "$reader_test_config" -p pdfcraft-ui-egui --test it marks::date_preset \
  -- --test-threads=1
CARGO_BUILD_JOBS=1 cargo test --locked --offline --manifest-path ../reader/Cargo.toml \
  --config "$reader_test_config" -p pdfcraft-ui-egui --test it marks:: \
  -- --skip bookmarks:: --test-threads=1
CARGO_BUILD_JOBS=1 cargo test --locked --offline --manifest-path ../reader/Cargo.toml \
  --config "$reader_test_config" -p pdfcraft-automation --test it pdf_ \
  -- --skip automation:: --skip batch:: --test-threads=1
CARGO_BUILD_JOBS=1 cargo test --locked --offline --manifest-path ../reader/Cargo.toml \
  --config "$reader_test_config" -p pdfcraft-automation --test it \
  automation::exporting_images_and_text_through_tools -- --exact --test-threads=1
```

Use the same config and resolved lock for the other focused engine/UI filters.
Integration names begin `marks::`, `pickers::`, `export::` or `control::`, without an `it::`
prefix; zero matched tests is a failure to validate. Synthetic fixtures and
scripted file services need no personal documents, native file picker or phone.
No extra feature flags are required. Record the resolved lock SHA-256 with the
test results, then restore Reader's original lock even if a test failed:

```sh
cp "$reader_lock_backup" ../reader/Cargo.lock
cmp "$reader_lock_backup" ../reader/Cargo.lock
```

The dependency-free shared date validator was also tested directly with `rustc`;
this is one standalone test, not a rerun of the whole engine suite:

```sh
date_validator_test=$(mktemp /tmp/polymath-date-validator.XXXXXX)
rustc --edition 2024 --test ../reader/crates/engine/src/date_stamp.rs -o "$date_validator_test"
"$date_validator_test"
rm "$date_validator_test"
```

Restore and compare the original lock **before refreshing upstream snapshots**;
the temporary test-resolution lock must not enter Reader's patch/overlay bundle.

The current run saved its original lock at
`/tmp/polymath-reader-lock-before-tests.lock` and uses
`/tmp/polymath-reader-test.toml`. Offline resolution added ten already-cached
packages. After the initial focused suite, the original Reader lock was
restored and compared with the backup. Any subsequent focused reruns use the
same controlled procedure and must restore it again before snapshot refresh. The resolved test lock SHA-256 remains
`3228a0f088400f769fa39939a2e6e3f1ff26c4a1fd4bf510c75ec274922d1e67`. These temporary paths are a run record, not required
locations for future runs. The host lock remains unchanged by this procedure.

## Completed behavioral checks

Cargo runs used one job, the temporary Reader configuration above, offline
resolution and one test thread. The initial run built in 4m59s. The final runs
below passed; earlier test-fixture failures and their corrections are
described after the table. The date phone-layout regression passed after the
intrinsic-grid footer correction and is included in the unique count.

| Package / target | Filter | Passed | Log |
| --- | --- | ---: | --- |
| `pdfcraft-engine --lib` | `fixed_date` | 2 | `/tmp/polymath-pdf-engine-tests.log` |
| `pdfcraft-engine --lib` | `document::page_geometry::tests` | 7 | `/tmp/polymath-pdf-geometry-tests.log` |
| `pdfcraft-engine --lib` | `export::` | 10 | `/tmp/polymath-pdf-export-tests.log` |
| `pdfcraft-ui-egui --lib` | `date_` | 9 | `/tmp/polymath-pdf-ui-tests.log` |
| `pdfcraft-ui-egui --lib` | `dialogs::marks_ui::tests` | 12 | `/tmp/polymath-pdf-marks-unit.log` |
| `pdfcraft-ui-egui --lib` | `dialogs::page_dialogs::extraction_tests` | 2 | `/tmp/polymath-pdf-extraction-unit.log` |
| `pdfcraft-ui-egui --lib` | `workflows::files::tests` | 9 | `/tmp/polymath-pdf-files-unit.log` |
| `pdfcraft-ui-egui --lib` | `dialogs::properties::geometry::tests` | 3 | `/tmp/polymath-pdf-geometry-ui.log` |
| `pdfcraft-ui-egui --lib` | `workflows::export_ui::webp_job_tests` | 3 | `/tmp/polymath-pdf-webp-jobs.log` |
| `pdfcraft-ui-egui --test it` | `marks::`, with `--skip bookmarks::` | 12 | `/tmp/polymath-pdf-marks-final.log` |
| `pdfcraft-ui-egui --test it` | `pickers::` | 35 | `/tmp/polymath-pdf-pickers-integration.log` |
| `pdfcraft-ui-egui --test it` | `export::` | 2 | `/tmp/polymath-pdf-export-integration.log` |
| `pdfcraft-automation --test it` | `automation::exporting_images_and_text_through_tools --exact` | 1 | `/tmp/polymath-pdf-automation-tests.log` |
| `pdfcraft-ui-egui --test it` | `marks::date_preview_shows_the_selected_rotated_page_and_visible_literal_overlay` | 1 | `/tmp/polymath-pdf-date-preview.log` |
| `pdfcraft-ui-egui --test it` | `marks::the_preview_shows_the_page_the_range_selects_under_the_marks --ignored` | 1 | `/tmp/polymath-pdf-original-preview.log` |
| `pdfcraft-ui-egui --test it` | `control::page_dimensions_scrolls_to_lower_details_with_a_fixed_footer_on_a_phone --exact` | 1 | `/tmp/polymath-pdf-phone-geometry.log` |
| `pdfcraft-ui-egui --test it` | `marks::phone_date_form_keeps_the_date_and_footer_controls_inside_the_dialog --exact` | 1 | `/tmp/polymath-pdf-phone-date-grid.log` |
| `pdfcraft-ui-egui --test it` | `marks::`, with `--skip bookmarks::` (final layout rerun) | 15 | `/tmp/polymath-pdf-final-layout-marks.log` |
| `pdfcraft-ui-egui --test it` | `control::page_dimensions_scrolls_to_lower_details_with_a_fixed_footer_on_a_phone --exact` (final layout rerun) | 1 | `/tmp/polymath-pdf-final-layout-geometry.log` |
| `pdfcraft-automation --test it` | `pdf_ --skip automation:: --skip batch::` | 16 | `/tmp/polymath-pdf-presets-api-verified.log` |
| `pdfcraft-ui-egui --test it` | `control::fixed_date_control_confirm_after_cancel_geometry_and_escape_applies_and_undoes --exact` | 1 | `/tmp/polymath-pdf-control-date-lifecycle.log` |
| Standalone `rustc --test` | `reader/crates/engine/src/date_stamp.rs` | 1 | `/tmp/polymath-date-validator.log` |

The UI unit rows represent 38 successful test executions and **32 unique tests**:
six date tests also ran in the marks module. The broad `date_` filter additionally
matches existing password validation, language and comment-date regressions.
Adding 19 engine, 53 UI integration and one existing automation test gives 105.
The 16 new automation regressions, one standalone date-validator test and one
control-channel date lifecycle regression bring
the total to **123 unique passing tests**. Repeated executions are counted once.
These totals do not change the catalogue's core-tested tool
count. The earlier marks-module run skipped one existing preview test. It was
subsequently run explicitly and passed, and its ignore annotation was removed;
there are now **zero unresolved ignored tests** in this focused receipt.

These checks include fixed literal date text after save/reopen, existing marks,
geometry inheritance and undo, RGBA/WebP pixel equality, actual raster allocation
limits, cancellation and existing PNG export regressions. UI unit coverage also
checks restoration of the general marks draft, stale picker rejection, physical
extraction parity and bounds, combined-output deletion refusal, geometry display
units and refresh, and cancellation/write counts for queued WebP jobs.

Test compilation required API alignment in existing fixtures: `create_ui`'s
`FailingWrites` now implements `pending_pick`, and the overlapping-export test
passes shared `Arc` bytes. Integration fixtures in `fill_sign`, `forms` and
`search_position` use `ZoomScheme::PHOTOSHOP`; the picker fixture implements
`pending_pick`. Five save-picker tests now answer with `Picked::Saved`, which the
current framework requires for Save dialogs, instead of the `Picked::Paths`
answer used by Open/folder dialogs. Their file-content, dirty-state, tab-count
and save-target assertions remain intact; this was a fixture mismatch, not a
production save defect.

The date-cancel fixture now freezes the clock because reconstructing its minimal
PDF stamps `ModDate`; elapsed time must not make unchanged saved bytes differ.
It additionally checks working bytes, edit generation and dirty state. The WebP
test checks the accessible Format combo's selected value rather than assuming
that value appears as a separate label. These test-only fixes preserve the
behavioral expectations. The completed runs above passed, including the date
phone-layout regression. Full native acceptance remains pending. The source snapshot has been refreshed.

## Additional preview verification

The existing header/footer preview test covers selected-page pixels and overlay
geometry (the upstream F-161 report), which Add date also uses. It was explicitly
run and passed, then enabled for ordinary runs. A new
`marks::date_preview_shows_the_selected_rotated_page_and_visible_literal_overlay`
case also passed, checking a distinct rotated second page, literal date placement,
paint order and actual clips. Both are included in the unique count. The final
marks rerun passed all 15 cases with zero ignored
(`/tmp/polymath-pdf-final-layout-marks.log`); the three
geometry unit tests also passed again (`/tmp/polymath-pdf-final-geometry-ui.log`).
These repeat executions do not increase the unique count.

## Native inspection and corrections

The synthetic candidate exposed mixed themes in Page dimensions: the modal and
semantic controls were light, but raw egui labels and page buttons inherited a
dark host style. The report now uses shared `Text`, `Button`, `Divider` and
`SelectableText` controls. A rebuilt capture confirmed readable light-theme
contrast. Selected page buttons now use the primary variant and retain their
selected accessibility state; unselected pages use the secondary variant.

The all-four-dialog light/dark gallery in
`artifacts/pdf-tools-batch-native/run-lizucj5_/` exposed low-contrast extraction
scope/safety notes and the phone WebP explanation. Those three notes now use
shared semantic `Text`; the corrected gallery was subsequently reviewed in
`run-donsricq`. The earlier gallery
also showed the date field and footer clipping at phone width. The new
`marks::phone_date_form_keeps_the_date_and_footer_controls_inside_the_dialog`
regression first failed because OK extended to x=334 beyond the 320-point
viewport (`/tmp/polymath-pdf-phone-date.log`). The intrinsic-grid footer correction
passed the same strict viewport assertions
(`/tmp/polymath-pdf-phone-date-grid.log`), followed by all 15 marks integration tests.

Geometry scrolling was a product defect: `ParamDialog` treated every tabbed form
as a single collection, disabling its outer body scroll. The geometry page list
owns only its own inner scroll; units and lower details are outside that list.
The shared dispatch now disables outer scrolling only when a caller explicitly
requests collection ownership. The real-shell 320×640 regression passed with
1.25 pixels per point: pointer/wheel events over the initial Dimensions in
caption reveal the fully painted Effective CropBox label while OK and Cancel
remain fixed. Native scrolling later reached the lower geometry details with
the footer visible; this does not complete the four-tool acceptance gate.

An initial native run encountered the harness's outside-modal pointer guard;
its scroll targeting was corrected. A later ScreenCaptureKit startup failure was
transient capture infrastructure evidence. Native pointer delivery was also
corrected before the scrolling defect was isolated. Gallery captures and failed
interaction attempts do not establish full native acceptance.

The local corrected gallery report (`artifacts/pdf-tools-batch-native/run-donsricq/report.json`)
contains eight light/dark dialog captures and two lower-geometry-detail captures,
which were reviewed. Its native geometry scroll checks passed. The run stopped
at `Timed out: fixed date applied` during programmatic confirmation; its overall
status is not a pass.

The later local date-only report (`artifacts/pdf-tools-batch-native/run-o7jfdwv6/report.json`)
passed on candidate SHA-256
`69696565ce24ba3df2baeed557b908fff4c6eda566cebaa78424e66772ac24de`.
It exercised Escape against the rendered modal, a native pointer click on OK,
dirty-state/Undo behavior and unchanged source bytes. It does **not** establish
rendered date-text correctness, saved native output acceptance, or extraction,
geometry and WebP acceptance in that run. Those output contracts have separate
headless tests. Both receipts concern macOS mobile-preview mode, not a phone.
The final source snapshot was refreshed and verified; these receipts do not certify
every later source change or a new release.

## Final native result and remaining gates

The final sequence passed in local `artifacts/pdf-tools-batch-native/run-f5euyp0r/`
on candidate `4ebb27c55ccf9a8dc43ba9c641abad873e0b5865da165262418913c44bb4ea8f`.
The [committed native receipt](pdf-tools-batch-native-receipt.json) records report,
script and capture hashes. It covers all four dialogs in both themes, native
geometry scrolling, rendered Escape dismissal, native and programmatic date
confirmation/Undo, a real folder picker producing three 300×400 lossless WebP
files, and odd-page extraction producing two pages while preserving the source.
All ten final form/detail captures passed visual review; the Millimetres selector
has a nonblocking ellipsis at narrow width.

Two different issues were resolved. The combined app now requests a repaint when
an editor control reply completes, so logic-only replies can be followed by the
UI pass that consumes dialog results. The new exact control regression and native
programmatic date replay pass. Separately, the folder picker was already open:
macOS exposes Reader's standalone panel as `AXWindow` with identifier `open-panel`.
The test helper now recognizes that exact owned-window identity and retains its
foreground/input guards. Export-only and full-sequence native runs pass. The
startup harness also waits for complete endpoint JSON before reading discovery.

An exploratory broad test filter also hit an unrelated existing metadata-save
error-message assertion expecting “Save As”; that assertion failed. It is
recorded in the test receipt, remains outside the focused 123-test set, and is
one reason this report does not claim a full-suite pass.

Remaining work before a broadly accepted release:

1. Broaden native option/keyboard/disabled-state/preview coverage, native saved
   PDF reopen checks, overwrite/cancel behavior and document switching during picks.
   Focused engine/UI tests already cover many of these semantics, but are separate
   evidence from native interaction.
2. Verify Android providers, device memory/touch/IME/accessibility, and Windows.
3. Run full CI and the requested security review before packaging. No new DMG or
   APK exists for this batch; installed releases remain unchanged.

Source snapshots and focused-test/native receipts are complete for this scope.
Do not interpret the four IDs as complete cross-platform parity or delivery.
