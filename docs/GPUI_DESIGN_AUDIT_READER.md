# GPUI Reader and PDF Tools design audit

## Direction and evidence

Reading this as a native document workspace for focused reading and editing, with a restrained, familiar visual language. The latest clarification prioritizes matching the existing egui elements, layout, controls, and behavior before further improvements. Density is balanced, visual variance low, and motion limited to useful feedback. The legacy UI is the baseline; no discretionary redesign is part of the remaining port.

This review applies `taste-design` and `design-taste-frontend` to the existing `DESIGN.md` contract. Their semantic color, hierarchy, truthful state, spacing, and audit guidance applies. Web frameworks, marketing heroes, perpetual animation, and replacing the licensed Inter font do not fit this native migration. No new design package or remote service is required.

Legacy evidence is in `gpui-app/artifacts/legacy-baseline-20261111-191110/`: Reader, PDF Tools, organize-pages, light/dark screenshots and widget bounds. The capture used generated documents and an explicitly enabled local bridge. New-renderer evidence is in `gpui-app/artifacts/parity-native-20261111-190906/`; the first PDF raster passed, but subsequent mouse navigation exposed a harness coordinate problem. That run is **not** a successful workflow parity result.

## Visual contract

| Role | Light | Dark |
| --- | --- | --- |
| Page surround | `#f2f2f2` | `#121212` |
| Reader chrome | `#fafafa` | `#1f1f1f` |
| Divider | `#e4e4e4` | `#353535` |
| Primary text | `#1c1c1c` | `#f4f4f4` |
| Secondary text | `#575757` | `#bdbdbd` |

Retain one Reader blue accent, real document colors, embedded Inter, and the existing icon assets. Apply 125% scale consistently. The implementation derives dimensions from the legacy Reader: 208-point tool catalog, 36-point auxiliary rail and mode bar, 44-point reading footer, and 34-point catalog rows. Page gutters keep floating tools outside document content. Auxiliary panels begin closed. Forms and notices remain bounded and readable.

The hierarchy is document first, persistent navigation second, contextual tools third. Reader hides the editing catalog; PDF Tools exposes the same retained session. Light and dark chrome must not recolor the document. Controls need visible hover/focus states, discoverable names, and stable hit targets. Narrow windows must compact tool search and wrap or relocate commands before clipping.

## Workflow audit

| Workflow | Current implementation | Remaining acceptance work |
| --- | --- | --- |
| PDF and Office reading | Retained engine session, bounded worker rendering; Office creates an in-memory PDF | Verify light/dark, narrow/full width, resize and restored reading position |
| Navigation | Page entry, previous/next, outline links, zoom, fit, view rotation, full screen; bounded batches of real thumbnails; single, continuous, two-page and continuous two-page layouts | Native validation of all layouts, zoom, selection, thumbnails and position restoration |
| Find and copy | Document search with cancellation, match navigation, glyph selection and clipboard; separate catalog command search | Keyboard and mouse tests on rotated pages |
| Forms | Text, checkbox, radio and choice fields; draft state participates in dirty guard | Native field edit, undo, save and reopen verification |
| Annotations | Selection markup, notes/text, ink drawing, flattening | Placement, annotation editing/deletion and comment panel parity |
| PDF editing | Several engine-backed page, text, watermark, redaction and OCR operations | Catalog presence does not imply all actions are implemented; audit every legacy command |
| Saving and history | Engine undo/redo and new-copy save; originals preserved | Native round trip and host unsaved-work guard verification |
| Export | Current-page PDF/PNG, text, Word, HTML and RTF | Export options and selected-page/batch equivalents |
| Protected files | Masked password input, retry and worker open | Wrong/right password native flow and no password disclosure |
| Auxiliary panels | Outline/forms, real thumbnails, attachment Save As, layer visibility, signature validity/details and comment navigation/delete | Native checks; attachment open-in-tab, deeper signature and comment-edit workflows |
| Printing and signing | Typed signature text; print-ready PDF handed to Preview using a private temporary file, matching the existing application policy | Native handoff verification; cryptographic signing and full print settings remain incomplete |

Unsupported commands must report an honest limitation. A decorative button, generic notice, page-number list, or alternate action cannot count as the original feature. Do not mark the migration complete while these gaps remain.

## Validation gate

Run only one integrated Cargo build through the root agent. Then use `gpui-app/tests/parity_native.py` with generated fixtures and test-owned processes. Fix coordinate delivery before interpreting mouse failures. Capture Reader and Tools in both themes at wide and 640-point widths, inspect all page edges, and test navigation, selection, find, forms, annotations, undo/redo, save and reopen. Record screenshot paths and exact output checks. Screen capture alone does not establish working controls.

The latest layout revision is awaiting the integrated compilation and native gate. Existing backend regressions cover bounded rendering, search, edit/undo/save/reopen and source preservation; these do not replace native interaction checks. Native Reader checks passed for light/dark rendering, previous/next pages, outline navigation and document Find (`parity-native-20261111-193402/report.json`, eight assertions). The wide Tools catalog capture passed separately (`parity-native-20261111-193631/report.json`). Subsequent native checks stopped on macOS window visibility failures; no successful save/password workflow is inferred from those incomplete runs. The harness now rejects transformed Stage Manager thumbnails and uses guarded WindowServer input plus explicit authenticated app activation.

## Advanced PDF tools checkpoint

The first page/security slice passed the integrated 83-test gate and native output checks on QA binary `6666b9e75f7dffaf02782f52e256f5ed07b30ad135c9e2abf7477bfbc1c1bb78`. The crop run (`pdf-tools-native-20261111-212737/report.json`) verified an 18-point left/top crop and native Undo restoring full page bounds before stopping at a wrapped-label OCR locator. The scoped follow-up (`pdf-tools-native-20261111-212920/report.json`) passed 20 checks: password protection, decrypt/reopen at narrow dark size, split output counts, page replacement retaining original annotations, and unchanged source hashes. These results apply to the named workflows, not the whole catalog.

Combine Files now has retained ordered sources, per-file page ranges, mixed PDF/image/text conversion, password unlock, source selection/sorting, move/remove and list undo/redo, and creates an unsaved generated PDF tab. Its backend and host passed the subsequent 86-test gate. Native acceptance is tracked separately by `pdf_combine_native.py`; no passing result is inferred from compilation. Original drag-reordering and resizable columns remain gaps.

The next source checkpoint ports Reduce File Size and the PDF Optimizer's Images, Discard Objects, Discard User Data and Clean Up tabs, with space audit, worker progress/cancellation, and a retained copy after a canceled save picker. This checkpoint awaits compilation and `pdf_optimize_native.py`. The fixture checks require actual PDF content/metadata and source preservation, plus narrow dark dialog padding. Full Prepare Form creation/properties, comment editing/import/export, advanced export options, and print settings remain substantial work.

The Optimizer checkpoint passed the 91-test integrated gate. Native run `pdf-optimize-native-20261111-215205/report.json` passed 17 assertions on binary `6b62c20eced0c2d0553c6f5d52e3532efc7a0efe252dc91280aa806f0f720a15`: Reduce and Advanced saved copies retain both pages/text, default reduction preserves metadata, selected metadata removal applies, and the source hash stays unchanged. Wide/light and 640-point/dark modal captures were inspected; wrapped tabs, scrolling content, and action padding remain bounded. A separate Reader regression was visible after native Save: the fit-width canvas became blank with 0% zoom. The source now measures allocated page width and uses an explicit proportional height; the native test now requires visible page text after each save. This fix awaits the next build/run.

Prepare Form is now mounted for the next gate: all nine component types, click/drag placement, selected-widget movement/resizing, field labels/handles, detect/reset/flatten, tab ordering, and General/Appearance/Position/Options dialogs. Edits preserve untouched scripts and appearances; pending properties participate in the dirty guard. `pdf_forms_native.py` is prepared for actual saved-field/rectangle, undo/redo/delete and narrow reopen assertions, but has not run. Multi-field arrangement, duplicate-across-pages, Format/Validate/Calculate/Actions tabs, and form data import/export remain explicit gaps. Do not infer their support from catalog labels.

The next mounted form checkpoint also adds Format, Validate, Calculate and Actions tabs, preserving multiline JavaScript/notation through the shared text input. Form-data import/export supports XFDF, FDF, XML, CSV and text; comments use XFDF/FDF; multiple FDF/XFDF/PDF inputs merge into CSV. GPUI's format chooser precedes its native path picker because its picker API has no original rfd format-filter control; this placement difference is explicit. Two further backend tests cover data round trips/undo and retained advanced property scripts. `pdf_form_data_native.py` checks actual action scripts and imported/exported values after native edits. These additions are awaiting the integrated compiler and native gates; they are not validated parity claims.

The print baseline was corrected after tracing service ownership. See `GPUI_PRINT_PARITY_AUDIT.md`: the existing Preview hook belongs to Writer, while original Reader exposes its own complete print dialog and spooler settings. PDF printing remains incomplete in GPUI.

## Native follow-up on the 99-test checkpoint

All mounted form/property/data modules passed the integrated 99-test gate. Native binary `4663a322eb9051af809487ef61186b065b3cc57d4d7749ea3a76aa1e3e105b4f` still fails the new post-save page-visibility assertion (`pdf-optimize-native-20261111-221343/report.json`): output saves correctly, but the Reader canvas becomes blank with 0% shown. The proportional-height change did not resolve this; read-only geometry diagnostics are now available for the next gate.

The form creation run stopped at a harness focus mistake before creation; its tool-search helper now clicks the actual sidebar input. The data-properties run (`pdf-form-data-native-20261111-221820/report.json`) reached the real Format tab, Number category and decimal input. It then stopped because Vision missed the visibly present dollar glyph; the fixture now uses the text-labeled CHF currency choice. The inspected dialog has bounded padding and scrollable content, but saved form/action/data acceptance remains pending. No field output success is claimed from these partial runs.

On binary `34613dc4f1c919786fa2ef6a834577cda62de0b439a0a84fd691f77cb17d882a`, the optimizer follow-up (`pdf-optimize-native-20261111-231205/report.json`) captured unchanged cached image dimensions (1224×1584) and width (620 pixels), but canvas height changed from 802.5 pixels to zero after Save. The source now assigns the definite proportional height directly to Canvas, avoiding a percentage-height child, and refuses zero/nonfinite zoom measurements. This targeted correction awaits its native rerun.

`pdf-forms-native-20261111-231310/report.json` passed 13 checks through native field creation, rename, required flag, tooltip, default value, exact saved rectangle, and saved Undo/Redo. Delete removed the field, but the next Save shortcut failed to open its picker after the focused Delete control disappeared; successful form operations now restore Reader focus. Delete/save and narrow reopen acceptance remain pending.

`pdf-form-data-native-20261111-231552/report.json` saved and verified Number/CHF formatting and range validation. The action script was absent because the generic Add locator matched the “Add an Action” heading while the actual button was below the fold. The helper now requires the exact Add button and scrolls outside the editor. The inspected multiline Script field also painted clipped glyphs despite its visible wide border; its wrapper now has explicit flex/width bounds, with shared input investigation coordinated separately. Action/data import-export output and the visual correction remain unverified.

## Verified post-save canvas correction

On the 106-test binary `0376c52bf774700016310dbeeb7384e0bb402531969b14061f252904c4262700`, `pdf-optimize-native-20261111-233443/report.json` passes all 19 checks. Both Reduce and Advanced saves retain visible page text; authenticated geometry stays 620×802.5 pixels before and after either save, and zoom remains 0.8104575. PDF page/content/metadata assertions, original source hash, space audit and narrow dark optimizer checks pass. The previous attempt stopped safely at a foreground-input guard before the save dialog; no input was posted to another app. This result verifies the direct canvas-height correction rather than merely successful file output.

The full Prepare Form native run `pdf-forms-native-20261111-233731/report.json` passes 18 checks on the same 106-test binary: field creation, saved General/Appearance/Position/Options changes, exact rectangle, Undo/Redo saved copies, Delete followed by Save, byte-identical original source, and dark 640-point reopen/properties. The post-deletion Reader-focus correction is verified. These results cover the tested Text field workflow; they do not establish multi-field arrangement or every field type's native behavior.

`pdf-form-data-native-20261111-234003/report.json` passes 13 checks on the 106-test binary: saved Number formatting with CHF, range validation, multiline On Focus JavaScript, native XFDF import updating the saved field to 42, CSV export containing the field name/value, unchanged original bytes, and visible page content after export. The inspected Script capture shows all three lines correctly; the earlier collapsed multiline appearance is resolved. The successful optimizer post-save and dark narrow, form dark narrow, and final data-export captures were inspected after all test-owned processes stopped. Print output acceptance remains open as described in `GPUI_PRINT_PARITY_AUDIT.md`.


## Print output follow-up

The 110-test QA binary `1ae5cad3` verifies real A4 landscape, two-up with borders and both source pages, and booklet Save as PDF output. The remaining Poster controls and dark 640-point dialog pass a focused native run after adding the required scroll to the test. Padded bounds and reachable lower controls were inspected; all owned processes stopped and no physical jobs were submitted. See `GPUI_PRINT_PARITY_AUDIT.md` and `pdf-print-native-20261112-001155/output-validation.json` for the scoped reports, actual PDF checks, and remaining print limitations.

Comments threads/properties and original sort/filter controls are mounted for the next compiler gate. They are not part of the tested 110-test binary. `GPUI_COMMENTS_PARITY_AUDIT.md` records their draft guards, prepared native acceptance, and remaining canvas/default-style/summary gaps.


## Comments native checkpoint

The 122-test QA binary `acd4a506` includes real thread/reply/edit/status/checkmark, Properties and sort/filter controls. `pdf-comments-native-20261112-004951/report.json` passed 18 checks through serialized replies/status/mark, multiline edit and saved Undo; it stopped on an unnecessary OCR click inside an already-focused field. The corrected scoped continuation `pdf-comments-native-20261112-005223/report.json` passes all 25 remaining checks: search, author sort, status filter/reset, saved author/subject/lock, atomic property Undo, new note creation, unchanged source and dark 640-point reopen. Properties and narrow thread captures were inspected after owned PIDs stopped. `GPUI_COMMENTS_PARITY_AUDIT.md` separates these verified behaviors from pending canvas selection/move/resize, default styles, full filter combinations, and import/export acceptance. Hide All/Summary is mounted source for the next build, not part of this tested binary.


## 140-test summary and annotation geometry gate

On QA `35961375`, `pdf-comments-native-20261112-142046/report.json` passes all 17 visibility/summary checks, including actual raster hide/show, summary ordering and contents, unchanged source, immediate Save Copy from the generated tab without a page-focus workaround, and dark 640-point reopen. `pdf-comment-canvas-native-20261112-142148/report.json` passes 28 checks: native move/resize on a cropped Rotate90 page, actual saved annotation rectangles, Undo/Redo, preserved crop/rotation/source and dark narrow reopen. Both final narrow captures were inspected; page content and padded controls remain visible.

The compact selected comment header clips its long author label; body retention is verified separately. Default-style acceptance reached Properties/Blue but stopped on OCR punctuation in a visibly correct opacity label; saved default propagation and undo checks remain pending. Draw tools and style flyouts are isolated drafts, not part of this binary. See `GPUI_COMMENTS_PARITY_AUDIT.md` for failed reports retained alongside successful evidence and remaining original workflow gaps.

The subsequent default-style native gate `pdf-comments-native-20261112-150739/report.json` passes 14 checks on QA `87935d82`: actual Blue/45% next-note output, unchanged source and correct one-step Undo, with page content visible after each save. Native inspection also confirms the long default-action label still overflows its card in that binary; the test used its visible prefix. Width-constrained text children for both default and summary actions are a source correction awaiting the next narrow capture. Cross-document persistence/broadcast is not established by this NO_PREFS fixture.

### Fixed2618: full default label accepted; Draw keyboard follow-up

The narrow Comments sidebar now shows the entire default-style action on two wrapped lines within its existing padding. Native 153239 passes 15 checks, including real blue at 45% saved note dictionaries and unchanged Undo semantics; its full-label and post-save page captures were inspected. Draw 152954 remains failed at popup keyboard dismissal before first geometry creation (seven checks only). A scoped Escape/Tab action correction is mounted for the next gate, with explicit popup inspection and first-gesture output assertions prepared. No complete drawing/native parity claim is made.
