# Writer and Sheets complete-target UI applicability and validation checklist

Source review dated 2026-12-16. This is a validation plan, not a declaration that the candidate builds, passes tests, or is installed. Root owns serial compilation. No Cargo commands were run for this checklist.

## Executed selected regressions, 16 December

Root's completed serial runs pass **19 distinct Writer tests** and **61 Sheets
executions covering 59 distinct tests**. The [verified engine receipt](../testing/full-upstream-engine-acceptance.json) verifies every
actual test name and case/log hash. Sheets' spill-list and large-source search
cases each also run within the 40-test data-compatibility group; those are the
only repeated tests in the current 196-execution engine catalogue.

Sheets' seven resource regressions and two calc allocation-budget tests pass,
as do the target page setup, header paste, chart rotation and embedded update
guard cases. These results supersede earlier runtime-pending source checkpoints
for those selected tests. They do not check every catalog row or close broader
formula/text-allocation audit limitations. The latest complete host run12 passes
**815 tests, 0 failures and 38 ignored** out of 853, in 620.00 seconds of execution
and 701.04 seconds including the command's build phase. The
[host receipt](../testing/full-upstream-host-acceptance.json) preserves exact
log/binary hashes and worker paths; earlier 803/8/38 and 812/2/38 checkpoints
and focused fixes remain historical. Scoped Writer review and Sheets Pareto/
Page Setup native results are in the
[native receipt](../testing/full-upstream-native-acceptance.json). Neither those
routes nor the host pass certify every checklist row or the optimized release,
which remains pending.

## Frozen inputs and scope

- Writer: `6098dbd252fc007f304f9e645cdd38c92eb6434e`; baseline `72ca96a27c795d6289775f6c12954c2cdbd62908`.
- Sheets: `0a7149122223aeceef92076189c9a6ab55c7f03b`; baseline `97f2754c1ddf4caddff865015563d7f342b34c52`.
- Full source trees are staged, including engine/UI/import/export and final upstream followups. This avoids selectively dropping UI upgrades while cherry-picking engine fixes.
- The exhaustive inventory below covers **529 Writer catalog rows (504 distinct commands) and 306 Sheets catalog rows (296 distinct commands)**. Catalog rows measure breadth only. Parameters distinguish several features sharing one command ID. Noncatalog UI actions and interactive surfaces have additional checks below.
- Upstream parity documents report 517/529 Writer and 282/296 Sheets engine registrations. These are upstream documentation counts, not fresh candidate results or claims that every UI interaction works. Existing upstream gaps remain gaps.
- Paths in the inventories are relative to the corresponding staged engine. Test references are candidate files containing the command string; they are starting points for test selection, not proof of direct behavioral coverage.

## Shared release gates and policy decisions

- [ ] Root's staged host compiles with a single shared craft-libs/egui/winit dependency graph; only one Cargo process and existing shared cache.
- [ ] Light and dark native captures at 125% show neutral chrome, readable selected/disabled controls, narrow adjustable sidebars and bounded menus/dialogs.
- [ ] Keyboard, pointer, focus, accessibility names, Escape and undo/redo work on representative controls in every menu family; context-menu and command-search routes agree.
- [ ] Current and parked unsaved documents, comment drafts and cell edits survive tab changes and cancellation; stale dialogs never mutate a newly active document.
- [ ] Normal host launch starts no independent engine agent listener or update flow. Optional combined control remains explicit, authenticated and loopback-only.
- [ ] Host routes external links; no automatic cloud integration, telemetry, add-in-store setup, online translation, launcher agent registration or global client-setting changes.
- [ ] File/folder/microphone operations use existing native picker/permission flows. Only user-selected folders are listed. Dictation remains bundled local whisper; narration remains macOS voices.
- [ ] Preserve every existing asset license and attribution. Screenshot fixtures use synthetic documents and application windows, never unrelated desktop content.
- [ ] Mobile command toolbar, reflow/grid viewport, scroll/select modes, safe areas and IME remain usable; do not let desktop chrome cover mobile controls.
- [ ] Imported/exported file fidelity and independent undo behavior are checked for features that alter model structure; a menu opening alone is insufficient.

## Writer menu and behavior acceptance

| Surface | Applicability and required user-visible checks | Focused existing/new anchors |
| --- | --- | --- |
| File, host tabs, Options | Open/save/save-as/recover/export/print with current and parked documents; cancel and failed-save behavior; revision-aware chrome stays live; hosted unsaved dialogs use the original document ID. | `crates/ui-egui/src/app/files.rs`, `src/tests.rs::host_tab_close_preserves_current_and_parked_comment_drafts`, `src/tests/chrome.rs` |
| Home, text input, clipboard | Plain/rich/image clipboard priorities; restored external clipboard; empty image-only events; pending formatting after ribbon focus; IME and selection behavior. | `system_clipboard.rs` matching/stale/empty-event regressions, `keys/tests.rs`, `tests_typing.rs` |
| Insert, fields, objects | Date pictures and locale/time formatting, tables, pictures, equations, text boxes, special characters; selection/focus returns to the document; undo and format roundtrip. | `engine/src/cmd/insert/items.rs`, `ui-egui/src/tests/ribbon.rs::typing_after_a_table_grid_pick_goes_into_the_new_table`, contextual UI tests |
| Design, Layout, References, Mailings | Themes/page geometry, paragraph and font dialogs, references/citations, mail merge and previews remain local; bounded dialogs at narrow window sizes. | `ui-egui/src/tests/dialogs.rs`, command-specific engine tests, Zotero opt-in paths |
| Review, comments | Delete menu: single/all/resolved; nested replies and cycles; resolved/open thread state; comment drafts; selections remain on same visible text; one undo step; reopen document roundtrip. | `cmd/review/tests.rs::bulk_comment_deletion_preserves_selection_identity_and_redo`, `delete_all_resolved_comments_*`, `delete_resolved_rejects_invalid_ids_and_handles_parent_cycles`, `ui-egui/src/tests/ribbon.rs::review_delete_menu_removes_resolved_or_all_comments_and_undoes` |
| Review, changes and proofing | Accept/reject selected/all changes, move navigation, protection, spelling pane focus and document targeting; unsupported online translation stays gated. | `cmd/review/tests.rs` revision-reference checks, proofing pane regressions |
| View and Read Mode | Zoom steps from fit modes, read-mode table/image geometry, navigation, return to editing, no stale cached ribbon/status state. | `ui-egui/src/tests/ribbon.rs::view_tab_zoom_steps_from_the_shown_zoom_in_fit_modes`, `canvas/tests.rs`, target Read Mode tests |
| Draw, Developer, contextual tabs | Ink, controls, table/equation/picture/shape/chart context; correct selection and text entry; capability gaps are shown rather than simulated. | Relevant ribbon/canvas/contextual tests; source inventory below |
| Native JSON and formats | Keep target depth bound 192 and small-stack safeguards; deep supported table JSON roundtrip, hostile depth refusal, DOCX/PDF regression fixtures. | `engine/src/tests.rs::deep_tables_opened_from_a_word_file_reopen_from_a_json_save`, `native_json_nesting_stays_bounded`, docx/formats tests |

Writer host APIs retained: `use_host_file_tabs`, `document_unsaved_in_host`, `has_unsaved_documents_in_host`, `close_document_in_host`, `activate_in_host`, `frame_input`. Target slot revision closures, accessible focus invalidation and hosted unsaved-dialog types were retained; do not replace them with baseline files to resolve compile errors.

## Sheets menu and behavior acceptance

| Surface | Applicability and required user-visible checks | Focused existing/new anchors |
| --- | --- | --- |
| File, host tabs, Options | New/open/save/import/export/print; edit commit/cancel; failed-save and multiple workbook flows; selected folders and host close routing. | `ui-egui/src/backstage.rs`, app editing/close tests, format roundtrip tests |
| Home and grid input | Format Cells, clipboard, Paste Data, copied/cut cells, find/replace, fill, IME, protected cells, merged/RTL grids; bounded dialogs at 125%. | `ui-egui/tests/it/insert_copied_cells.rs`, `protected_cell.rs`, `right_to_left.rs`, `interface_scale.rs` |
| Insert, chart, picture, controls | Native dialogs and contextual menus, resize/select/delete, equation editing, form-control actions; chart/pivot export fidelity. | `ui-egui/tests/it/form_controls.rs`, `floating_pictures.rs`, `pivot_pane.rs`, chart tests |
| Page Layout | Page Setup margins, orientation and order load existing settings; stale dialog after workbook/sheet switch refuses; one undo; print/PDF/XLSX consistency. | `page_setup_orientation.rs`, `page_setup_margins.rs`, `page_setup_page_order.rs` |
| Formulas | Insert Function, names, relative references, dynamic arrays/spills and error displays; function coverage is separate from ribbon coverage. | calc/function tests and `docs/function-parity.md`; formula bar/name-manager UI tests |
| Data, validation | Typed dropdown search, bounded rows and bottom-edge popup; literal quoting; spill sources; tail membership beyond 200K; explicit incomplete checking; no false invalid circle. | `ui-egui/tests/it/validation_list_search.rs`, engine `validation_list_search_reads_a_huge_source_within_its_budget`, `cmd/data/validation.rs::resource_tests` |
| Data, filter/import/pivot | Cascading filter choices, clipboard delimiter import, blank fields, advanced filter destinations, grouped outline, table expansion, refresh and pivot pane changes. | `cascading_filter_values.rs`, `outline.rs`, `table_headings.rs`, import/export engine tests |
| Review, protection and notes | Comments/notes/spelling and protection error states; cloud lookup/translation/coauthoring remain gated. | protected-cell and comments UI tests; engine review regressions |
| View and window arrangement | Freeze/split panes, tabs, zoom, scroll, multiple workbook focus and host activation font reset. | `tab_split.rs`, `zoom_dialog.rs`, `touch_pan.rs` |
| Automate / Python | Preserve local explicit macro/Python behavior and existing sandbox/permission restrictions; no automatic process/service launch during normal navigation. | `python_mode.rs`, `python_hidden.rs`, `python_cell_edit.rs`; engine macro tests |

Sheets host APIs/fields retained: `activate_in_host`, public `frame_input`, `embedded_host`, `host_external_links`. Host sets interface scale 125; mobile overrides 100. Target dialog `view_target` and page-setup workbook/sheet identity were retained.

### Validation-resource fix acceptance

Seven engine regressions passed in the recorded serial run:

- [x] `resource_tests::dropdown_text_budget_covers_reference_spill_computed_and_scalar_sources`.
- [x] `resource_tests::dropdown_text_budget_preserves_complete_utf8_and_quoted_entries`.
- [x] `resource_tests::exhausted_list_check_is_explicit_and_preserves_workbook_and_history`.
- [x] `resource_tests::generated_formula_lists_respect_work_before_building_their_output`.
- [x] `resource_tests::literal_search_decodes_only_the_requested_prefix_with_quoted_semantics`.
- [x] `resource_tests::sparse_final_row_membership_never_materializes_a_column`.
- [x] `resource_tests::streaming_membership_keeps_spill_values_and_stored_cell_precedence`.

Both calc output-budget regressions and the 40-test data-compatibility group also pass. The latter includes dense-tail membership and the separately selected spill/large-source checks. Exact names and hashes are in the [verified engine receipt](../testing/full-upstream-engine-acceptance.json).

- [ ] Complete the native validation-dropdown and editor interaction routes on the candidate.
- [ ] Preserve the documented evaluator/text-allocation limitations; these focused passes do not constitute a general resource audit.

## Shared-framework compile reconciliation

The initial root `check-all.log` identified three Writer call-site errors and one Sheets shape variant error. Candidate source now adapts these interfaces; the next root check and tests remain required.

- Writer accessibility runs use the laid-out cluster direction and table-cell rotation, split mixed-direction runs, and supply character geometry to the shared directional access API. Regressions: `a11y::tests::mixed_direction_access_runs_preserve_logical_text_and_character_geometry` and `a11y::tests::rotated_access_runs_follow_the_cells_reading_direction`.
- Writer mobile navigation refreshes options from the app's animation preference before each tool pass; initial inactive state uses no animation. Print jobs retain the XPS vector route explicitly; raster fallback remains an explicit driver decision.
- Sheets chart rotation supports immutable paint chunks through copy-on-write, keeps child transforms, and rotates child clipping bounds. Regression: `chartview::tests::rotated_paint_chunks_preserve_shared_sources_and_child_transforms`.
- Rustfmt parsed/formatted these four changed source files. No Cargo or test execution was performed by the adapting agent.

## Verification order

1. Root's one staged-host check first; resolve actual type/API errors without rolling back full target UI.
2. Root runs targeted engine regressions (Writer review/native JSON/clipboard-related engine behavior; Sheets validation/page setup/import/spill), reusing the shared target cache.
3. Root runs named native UI regressions and existing upstream UI suites selected by changed behavior. `packaging/test-upstream-crate.py` can prepare isolated workspaces; test execution remains serial and must use the staged dependency graph.
4. Inspect real light/dark native result at 125%, narrow and standard widths; capture accessible menu state and document result. Check both host workspace switching and supported mobile paths.
5. Verify local-only normal launch, signed candidate and release packaging separately. Exporting source is not release acceptance.

## Exhaustive catalog checklist

Every row below is still **unchecked for runtime acceptance**. “Retain” means applicable source behavior, not measured parity. A missing candidate test anchor requires a focused test or manual behavior record before claiming that item verified. Shared IDs can represent different parameterized actions and must be exercised separately when behavior differs.

### Writer: all 529 catalog entries

| Done | Menu | Feature | Command | Applicability | Candidate test source |
| --- | --- | --- | --- | --- | --- |
| [ ] | File → Backstage | New | `file.new` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Open | `file.open` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | File → Backstage | Save | `file.save` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Save As | `file.saveAs` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Print | `file.print` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Print Markup | `file.printMarkup` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Close | `file.close` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/tests/chrome.rs` |
| [ ] | File → Backstage | Info | `file.info` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Properties | `file.properties` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Export PDF | `file.exportPdf` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Export Image | `file.exportPng` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Options | `file.options` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Options | Numerals | `view.numeral` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Options | Reset Default Formatting | `defaults.reset` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/defaults.rs` |
| [ ] | File → Backstage | Share | `file.share` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Protect Document | `file.protect` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | File → Backstage | Inspect Document | `file.inspect` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/tools/tests.rs` |
| [ ] | File → Backstage | Check Accessibility | `file.accessibility` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/tools/tests.rs` |
| [ ] | File → Backstage | Check Compatibility | `file.compatibility` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Version History | `file.versions` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | File → Backstage | Recover Unsaved | `file.recover` | Retain local feature; runtime pending | `crates/ui-egui/src/backstage/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | File → Backstage | New from Template | `file.newFromTemplate` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/mcp/tests/automation_roots.rs` |
| [ ] | File → Backstage | Save as Template | `file.saveTemplate` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | File → Backstage | Personal Templates | `file.listTemplates` | Retain local feature; runtime pending | `crates/mcp/tests/automation_roots.rs`, `crates/engine/src/cmd/user_templates.rs` |
| [ ] | Quick Access → Toolbar | Undo | `edit.undo` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Quick Access → Toolbar | Undo List | `edit.undoTo` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Quick Access → Toolbar | Redo | `edit.redo` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Quick Access → Toolbar | Repeat | `edit.repeat` | Retain local feature; runtime pending | `crates/engine/src/cmd/tools/tests.rs`, `crates/engine/src/tests/normal_template.rs` |
| [ ] | Quick Access → Toolbar | AutoSave | `file.autosave` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/chrome/tests.rs` |
| [ ] | Title Bar → Search | Search (Tell Me) | `tools.search` | Retain local feature; runtime pending | `crates/ui-egui/src/keys/tests.rs`, `crates/ui-egui/src/tests/chrome.rs` |
| [ ] | Home → Clipboard | Paste | `edit.paste` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Paste Keep Text Only | `edit.pasteText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Clipboard | Paste Merge Formatting | `edit.pasteMerge` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Clipboard | Paste Special | `edit.pasteSpecial` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Clipboard | Cut | `edit.cut` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Copy | `edit.copy` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Format Painter | `edit.formatPainter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Copy Formatting | `edit.copyFormat` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Paste Formatting | `edit.pasteFormat` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Clipboard | Clipboard Pane | `edit.clipboardPane` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/panes/tests.rs` |
| [ ] | Home → Font | Font | `format.font` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Font | Font Size | `format.size` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Home → Font | Increase Font Size | `format.growFont` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/engine/src/tests/font_sizes.rs` |
| [ ] | Home → Font | Decrease Font Size | `format.shrinkFont` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/engine/src/tests/font_sizes.rs` |
| [ ] | Home → Font | Change Case | `format.changeCase` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Font | Clear All Formatting | `format.clear` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Set As Default (Font dialog) | `format.setDefault` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/defaults.rs` |
| [ ] | Home → Font | Bold | `format.bold` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Home → Font | Italic | `format.italic` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Font | Underline | `format.underline` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Font | Double Underline | `format.doubleUnderline` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Underline Color | `format.underlineColor` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/colors.rs` |
| [ ] | Home → Font | Strikethrough | `format.strikethrough` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/icons.rs` |
| [ ] | Home → Font | Subscript | `format.subscript` | Retain local feature; runtime pending | `crates/ui-egui/src/announce.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Superscript | `format.superscript` | Retain local feature; runtime pending | `crates/ui-egui/src/announce.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Text Effects Outline | `format.outline` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Text Effects Shadow | `format.shadow` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Text Effects and Typography | `format.textEffects` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/wordart.rs` |
| [ ] | Home → Font | Text Highlight Color | `format.highlight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Font | Font Color | `format.color` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Font | Character Shading | `format.shading` | Retain local feature; runtime pending | `crates/ui-egui/src/colors.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Font Dialog | `format.fontDialog` | Retain local feature; runtime pending | `crates/ui-egui/src/control/tests.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Double Strikethrough | `format.doubleStrikethrough` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Small Caps | `format.smallCaps` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Emphasis Mark | `format.emphasisMark` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | All Caps | `format.allCaps` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Hidden | `format.hidden` | Retain local feature; runtime pending | `crates/engine/src/cmd/tools/tests.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Emboss | `format.emboss` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Engrave | `format.engrave` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Character Spacing | `format.spacing` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Character Scale | `format.scale` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Character Position | `format.position` | Retain local feature; runtime pending | `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Character Border | `format.border` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/icons.rs` |
| [ ] | Home → Font | Phonetic Guide | `format.phonetic` | Retain local feature; runtime pending | `crates/engine/src/cmd/phonetic.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Font | Enclose Characters | `format.enclose` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Paragraph | Bullets | `para.bullets` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Home → Paragraph | Numbering | `para.numbering` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Paragraph | Multilevel List | `para.multilevel` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Define New Multilevel List | `list.define` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/lists.rs` |
| [ ] | Home → Paragraph | Multilevel List Library | `list.multilevelPreset` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/tests_typing.rs` |
| [ ] | Home → Paragraph | Change List Level | `para.listLevel` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Paragraph | Restart Numbering | `para.restartNumbering` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Define New Bullet | `para.defineBullet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_bullet.rs` |
| [ ] | Home → Paragraph | Define New Number Format | `para.defineNumber` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Paragraph | Set Numbering Value | `para.setNumberingValue` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Paragraph | Decrease Indent | `para.outdent` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Increase Indent | `para.indent` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Paragraph | Sort | `para.sort` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/paragraph_sort.rs` |
| [ ] | Home → Paragraph | Show/Hide Marks | `view.marks` | Retain local feature; runtime pending | `crates/ui-egui/src/chrome/tests.rs`, `crates/ui-egui/src/icons.rs` |
| [ ] | Home → Paragraph | Align Left | `para.alignLeft` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | Home → Paragraph | Center | `para.alignCenter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Paragraph | Align Right | `para.alignRight` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Home → Paragraph | Justify | `para.justify` | Retain local feature; runtime pending | `crates/ui-egui/src/announce.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Distributed | `para.distribute` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Paragraph | Line Spacing | `para.lineSpacing` | Retain local feature; runtime pending | `crates/ui-egui/src/dialogs/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Add Space Before | `para.addSpaceBefore` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Remove Space After | `para.removeSpaceAfter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Shading | `para.shading` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/colors.rs` |
| [ ] | Home → Paragraph | Borders | `para.borders` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/home_borders_cells.rs` |
| [ ] | Home → Paragraph | Horizontal Line | `insert.horizontalLine` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Paragraph Dialog | `para.dialog` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Paragraph | Set As Default (Paragraph dialog) | `para.setDefault` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/defaults.rs` |
| [ ] | Home → Paragraph | Tabs | `para.tabs` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/rulers.rs` |
| [ ] | Home → Paragraph | Keep with Next | `para.keepNext` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Home → Paragraph | Keep Lines Together | `para.keepLines` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Home → Paragraph | Page Break Before | `para.pageBreakBefore` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/objects/tests.rs` |
| [ ] | Home → Paragraph | Widow/Orphan Control | `para.widowControl` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Home → Paragraph | Outline Level | `para.outlineLevel` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Paragraph | Hanging Indent | `para.hangingIndent` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Paragraph | Right-to-Left Text Direction | `para.rtl` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Paragraph | Left-to-Right Text Direction | `para.ltr` | Retain local feature; runtime pending | `crates/engine/src/tests/bidi.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | Home → Paragraph | Asian Typography | `para.asianTypography` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Home → Styles | Styles Gallery | `para.style` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Home → Styles | Normal | `para.normal` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Styles | Heading 1 | `para.heading1` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Styles | Heading 2 | `para.heading2` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Styles | Heading 3 | `para.heading3` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Home → Styles | Create a Style | `styles.create` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/fonts.rs` |
| [ ] | Home → Styles | Modify Style | `styles.modify` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Home → Styles | New Documents Based on This Template | `styles.setDefault` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/defaults.rs` |
| [ ] | Home → Styles | Update Style to Match | `styles.updateToMatch` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/galleries.rs` |
| [ ] | Home → Styles | Delete Style | `styles.delete` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_templates.rs` |
| [ ] | Home → Styles | Styles Pane | `styles.pane` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Styles | Style Inspector | `styles.inspector` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Home → Styles | Manage Styles | `styles.manage` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | Home → Styles | Apply Styles | `styles.apply` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | Home → Styles | Character Style | `format.charStyle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Home → Editing | Find | `edit.find` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Editing | Find Next | `edit.findNext` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/dialogs.rs` |
| [ ] | Home → Editing | Find Previous | `edit.findPrevious` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/dialogs.rs` |
| [ ] | Home → Editing | Advanced Find | `edit.advancedFind` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/panes/tests.rs` |
| [ ] | Home → Editing | Replace | `edit.replace` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/panes/tests.rs` |
| [ ] | Home → Editing | Replace All | `edit.replaceAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Home → Editing | Go To | `edit.goto` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Home → Editing | Select All | `select.all` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Home → Editing | Select Objects | `select.objects` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Home → Editing | Select Similar Formatting | `select.similar` | Retain local feature; runtime pending | `crates/engine/src/tests/similar.rs` |
| [ ] | Home → Voice | Dictate | `tools.dictate` | Host local whisper dictation; engine gap | `crates/ui-egui/src/ribbon/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Editor | Editor | `review.editor` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Pages | Cover Page | `insert.coverPage` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Pages | Blank Page | `insert.blankPage` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Pages | Page Break | `insert.pageBreak` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Tables | Insert Table | `insert.table` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Insert → Tables | Draw Table | `table.draw` | Retain local feature; runtime pending | `crates/ui-egui/src/chrome/tests.rs`, `crates/ui-egui/src/table_pen.rs` |
| [ ] | Insert → Tables | Convert Text to Table | `table.fromText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Insert → Tables | Excel Spreadsheet | `insert.spreadsheet` | Retain local feature; runtime pending | `crates/engine/src/cmd/tools/tests.rs`, `crates/mcp/src/tools.rs` |
| [ ] | Insert → Tables | Quick Tables | `table.quick` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/equation/tests.rs` |
| [ ] | Insert → Illustrations | Pictures | `insert.picture` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Illustrations | Online Pictures | `insert.onlinePicture` | Policy gate: remote service | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Illustrations | Shapes | `insert.shape` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Illustrations | Icons | `insert.icon` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Illustrations | 3D Models | `insert.model3d` | Upstream gap/window or OS reach; verify UI | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Illustrations | SmartArt | `insert.smartArt` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Insert → Illustrations | Chart | `insert.chart` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Insert → Illustrations | Screenshot | `insert.screenshot` | Upstream gap/window or OS reach; verify UI | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Illustrations | Drawing Canvas | `insert.canvas` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Insert → Add-ins | Get Add-ins | `addins.get` | Policy gate: remote service | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Media | Online Video | `insert.video` | Policy gate: remote service | `crates/ui-egui/src/dialogs/customize_keyboard.rs` |
| [ ] | Insert → Links | Link | `insert.link` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Insert → Links | Remove Link | `insert.removeLink` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Links | Bookmark | `insert.bookmark` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Insert → Links | Cross-reference | `insert.crossReference` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | Insert → Comments | Comment | `review.newComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Header & Footer | Header | `insert.header` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Header & Footer | Footer | `insert.footer` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Header & Footer | Page Number | `insert.pageNumber` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Header & Footer | Edit Header | `insert.editHeader` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Insert → Header & Footer | Edit Footer | `insert.editFooter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Header & Footer | Remove Header | `insert.removeHeader` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/insert/tests.rs` |
| [ ] | Insert → Header & Footer | Remove Footer | `insert.removeFooter` | Retain local feature; runtime pending | `crates/engine/src/cmd/insert/tests.rs` |
| [ ] | Insert → Header & Footer | Format Page Numbers | `layout.pageNumberFormat` | Retain local feature; runtime pending | `crates/engine/src/cmd/page/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | Insert → Header & Footer | Close Header and Footer | `insert.closeHeader` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Insert → Header & Footer | Different First Page | `layout.differentFirstPage` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/tests.rs`, `crates/engine/src/cmd/insert/tests.rs` |
| [ ] | Insert → Header & Footer | Different Odd & Even | `layout.differentOddEven` | Retain local feature; runtime pending | `crates/engine/src/cmd/insert/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Insert → Header & Footer | Link to Previous | `layout.linkToPrevious` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Insert → Text | Text Box | `insert.textBox` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Insert → Text | Quick Parts | `insert.quickParts` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/tools/tests.rs` |
| [ ] | Insert → Text | AutoText | `insert.autoText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Insert → Text | Document Property | `insert.docProperty` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Text | Field | `insert.field` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Text | WordArt | `insert.wordArt` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Insert → Text | Drop Cap | `insert.dropCap` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Insert → Text | Signature Line | `insert.signatureLine` | Retain local feature; runtime pending | `crates/ui-egui/src/icons.rs` |
| [ ] | Insert → Text | Date & Time | `insert.dateTime` | Retain local feature; runtime pending | `crates/engine/src/cmd/insert/items.rs`, `crates/ui-egui/src/dialogs/dialogs_insert/date_time.rs` |
| [ ] | Insert → Text | Object | `insert.object` | Retain local feature; runtime pending | `crates/mcp/tests/automation_roots.rs`, `crates/ui-egui/src/backstage/tests.rs` |
| [ ] | Insert → Text | Text from File | `insert.textFromFile` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/mcp/tests/automation_roots.rs` |
| [ ] | Insert → Symbols | Equation | `insert.equation` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Insert → Symbols | Ink Equation | `insert.inkEquation` | Upstream gap/window or OS reach; verify UI | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Symbols | Symbol | `insert.symbol` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Insert → Symbols | Nonbreaking Space | `text.nbsp` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Symbols | Nonbreaking Hyphen | `text.nbHyphen` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Insert → Symbols | Optional Hyphen | `text.optionalHyphen` | Retain local feature; runtime pending | `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Draw → Tools | Select | `draw.select` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs`, `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Draw → Tools | Lasso Select | `draw.lasso` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Draw → Tools | Eraser | `draw.eraser` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Draw → Pens | Pen | `draw.pen` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs` |
| [ ] | Draw → Pens | Pencil | `draw.pencil` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Draw → Pens | Highlighter | `draw.highlighter` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs`, `crates/ui-egui/src/icons.rs` |
| [ ] | Draw → Pens | Add Pen | `draw.addPen` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Draw → Convert | Ink to Shape | `draw.inkToShape` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | Draw → Convert | Ink to Math | `draw.inkToMath` | Upstream gap/window or OS reach; verify UI | `crates/ui-egui/src/ribbon/tests.rs`, `crates/ui-egui/src/app/command_board.rs` |
| [ ] | Draw → Insert | Drawing Canvas | `insert.canvas` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Draw → Replay | Ink Replay | `draw.replay` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs`, `crates/ui-egui/src/ink.rs` |
| [ ] | Design → Document Formatting | Themes | `design.theme` | Retain local feature; runtime pending | `crates/ui-egui/src/dialogs/tests.rs`, `crates/engine/src/tests/normal_template.rs` |
| [ ] | Design → Document Formatting | Style Set | `design.styleSet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/normal_template.rs` |
| [ ] | Design → Document Formatting | Colors | `design.themeColors` | Retain local feature; runtime pending | `crates/engine/src/cmd/design.rs` |
| [ ] | Design → Document Formatting | Fonts | `design.themeFonts` | Retain local feature; runtime pending | `crates/engine/src/cmd/design.rs` |
| [ ] | Design → Document Formatting | Paragraph Spacing | `design.paragraphSpacing` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/design.rs` |
| [ ] | Design → Document Formatting | Effects | `design.effects` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Design → Document Formatting | Set as Default | `design.setDefault` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/design.rs` |
| [ ] | Design → Page Background | Watermark | `design.watermark` | Retain local feature; runtime pending | `crates/engine/src/cmd/design.rs` |
| [ ] | Design → Page Background | Page Color | `design.pageColor` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | Design → Page Background | Page Borders | `design.pageBorders` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/design.rs` |
| [ ] | Layout → Page Setup | Margins | `layout.margins` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Layout → Page Setup | Orientation | `layout.orientation` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Layout → Page Setup | Size | `layout.size` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | Layout → Page Setup | Columns | `layout.columns` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Layout → Page Setup | Breaks | `layout.break` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Layout → Page Setup | Line Numbers | `layout.lineNumbers` | Retain local feature; runtime pending | `crates/engine/src/cmd/page/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_layout/tests.rs` |
| [ ] | Layout → Page Setup | Hyphenation | `layout.hyphenation` | Retain local feature; runtime pending | `crates/engine/src/cmd/page/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_layout/tests.rs` |
| [ ] | Layout → Page Setup | Fit One Page | `layout.fitOnePage` | Retain local feature; runtime pending | `crates/engine/src/tests/fit_one_page.rs`, `crates/engine/src/cmd/page/fit_page.rs` |
| [ ] | Layout → Page Setup | Page Setup Dialog | `layout.pageSetup` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Layout → Page Setup | Set As Default (Page Setup dialog) | `layout.setDefault` | Retain local feature; runtime pending | `crates/engine/src/tests/normal_template.rs`, `crates/engine/src/cmd/defaults.rs` |
| [ ] | Layout → Page Setup | Vertical Alignment | `layout.verticalAlign` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/normal_template.rs` |
| [ ] | Layout → Page Setup | Document Grid | `layout.documentGrid` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Layout → Page Setup | Section Direction | `layout.sectionRtl` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/insert/tests.rs` |
| [ ] | Layout → Page Setup | Text Direction | `layout.textDirection` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Layout → Paragraph | Indent | `para.indents` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Layout → Paragraph | Spacing | `para.spacing` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Layout → Arrange | Position | `arrange.position` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | Layout → Arrange | Wrap Text | `arrange.wrap` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Layout → Arrange | Bring Forward | `arrange.bringForward` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Layout → Arrange | Send Backward | `arrange.sendBackward` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Layout → Arrange | Selection Pane | `arrange.selectionPane` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Layout → Arrange | Align | `arrange.align` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Layout → Arrange | Group | `arrange.group` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Layout → Arrange | Rotate | `arrange.rotate` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | References → Table of Contents | Table of Contents | `references.toc` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Table of Contents | Add Text | `references.addText` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | References → Table of Contents | Update Table | `references.updateToc` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/odt_toc.rs` |
| [ ] | References → Table of Contents | Remove Table of Contents | `references.removeToc` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | References → Footnotes | Insert Footnote | `references.footnote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | References → Footnotes | Insert Endnote | `references.endnote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | References → Footnotes | Next Footnote | `references.nextFootnote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | References → Footnotes | Show Notes | `references.notes` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | References → Footnotes | Footnote Options | `references.noteOptions` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_notes.rs` |
| [ ] | References → Research | Researcher | `references.researcher` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | References → Citations | Insert Citation | `references.citation` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Citations | Manage Sources | `references.sources` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_refs/tests.rs` |
| [ ] | References → Citations | Style | `references.citationStyle` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Citations | Bibliography | `references.bibliography` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Captions | Insert Caption | `references.caption` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | References → Captions | Insert Table of Figures | `references.tableOfFigures` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs`, `crates/engine/src/cmd/references/tests.rs` |
| [ ] | References → Captions | Update Table of Figures | `references.updateFigures` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Captions | Cross-reference | `insert.crossReference` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Index | Mark Entry | `references.markEntry` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Index | Insert Index | `references.index` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Index | Update Index | `references.updateIndex` | Retain local feature; runtime pending | `crates/engine/tests/it/odt_toc.rs`, `crates/ui-egui/src/dialogs/dialogs_refs/tests.rs` |
| [ ] | References → Table of Authorities | Mark Citation | `references.markCitation` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Table of Authorities | Insert Table of Authorities | `references.tableOfAuthorities` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs`, `crates/engine/src/cmd/references/tests.rs` |
| [ ] | References → Table of Authorities | Update Table | `references.updateAuthorities` | Retain local feature; runtime pending | `crates/engine/src/cmd/citations/tests.rs` |
| [ ] | References → Fields | Update Fields | `references.updateFields` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/odt_fields.rs` |
| [ ] | Mailings → Create | Envelopes | `mailings.envelopes` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Mailings → Create | Labels | `mailings.labels` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Mailings → Start Mail Merge | Start Mail Merge | `mailings.start` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Start Mail Merge | Select Recipients | `mailings.recipients` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Mailings → Start Mail Merge | Edit Recipient List | `mailings.editRecipients` | Retain local feature; runtime pending | `crates/ui-egui/src/tests/dialogs.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Mailings → Start Mail Merge | Filter Recipients | `mailings.filterRecipients` | Retain local feature; runtime pending | `crates/ui-egui/src/tests/dialogs.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Mailings → Start Mail Merge | Sort Recipients | `mailings.sortRecipients` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs`, `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Write & Insert Fields | Highlight Merge Fields | `mailings.highlightFields` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Mailings → Write & Insert Fields | Address Block | `mailings.addressBlock` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Mailings → Write & Insert Fields | Greeting Line | `mailings.greetingLine` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Write & Insert Fields | Insert Merge Field | `mailings.insertField` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/windows/tests.rs` |
| [ ] | Mailings → Write & Insert Fields | Rules | `mailings.rules` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Write & Insert Fields | Match Fields | `mailings.matchFields` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs` |
| [ ] | Mailings → Preview Results | Preview Results | `mailings.preview` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs`, `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Next Record | `mailings.next` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs`, `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Previous Record | `mailings.previous` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | First Record | `mailings.first` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Last Record | `mailings.last` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Go to Record | `mailings.goToRecord` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Find Recipient | `mailings.findRecipient` | Retain local feature; runtime pending | `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Preview Results | Check for Errors | `mailings.checkErrors` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/mailings/tests.rs` |
| [ ] | Mailings → Finish | Finish & Merge | `mailings.finish` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Mailings → Finish | Print Documents | `mailings.printDocuments` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/windows/tests.rs` |
| [ ] | Review → Proofing | Spelling & Grammar | `review.spelling` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Proofing | Thesaurus | `review.thesaurus` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Review → Proofing | Word Count | `review.wordCount` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/chrome/tests.rs` |
| [ ] | Review → Speech | Read Aloud | `review.readAloud` | Retain local feature; runtime pending | `crates/engine/src/tests/documents.rs`, `crates/engine/src/cmd/speech.rs` |
| [ ] | Review → Accessibility | Check Accessibility | `file.accessibility` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/tools/tests.rs` |
| [ ] | Review → Accessibility | Alt Text | `view.altTextPane` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Review → Language | Translate | `review.translate` | Policy gate: remote service | `crates/ui-egui/src/ribbon/tests.rs`, `crates/ui-egui/src/app/command_board.rs` |
| [ ] | Review → Language | Language | `review.language` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Comments | New Comment | `review.newComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Review → Comments | Delete | `review.deleteComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Delete All Comments in Document | `review.deleteComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Delete All Resolved Comments | `review.deleteComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Previous | `review.previousComment` | Retain local feature; runtime pending | `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Next | `review.nextComment` | Retain local feature; runtime pending | `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Show Comments | `review.comments` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Comments | Resolve | `review.resolveComment` | Retain local feature; runtime pending | `crates/ui-egui/src/panes/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | Review → Comments | Reply | `review.reply` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/panes/tests.rs` |
| [ ] | Review → Tracking | Track Changes | `review.trackChanges` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Review → Tracking | Display for Review | `review.markup` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Review → Tracking | Show Markup | `review.showMarkup` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Review → Tracking | Reviewing Pane | `review.changes` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Tracking | Track Changes Options | `review.trackingOptions` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Review → Changes | Accept | `review.accept` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Changes | Reject | `review.reject` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Changes | Accept All | `review.acceptAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Changes | Reject All | `review.rejectAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Review → Changes | Previous Change | `review.previousChange` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Review → Changes | Next Change | `review.nextChange` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/review/tests.rs` |
| [ ] | Review → Compare | Compare | `review.compare` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/tools/tests.rs` |
| [ ] | Review → Compare | Combine | `review.combine` | Retain local feature; runtime pending | `crates/ui-egui/src/dialogs/dialogs_review.rs` |
| [ ] | Review → Protect | Block Authors | `review.blockAuthors` | Policy gate: remote service | `crates/ui-egui/src/ribbon/tests.rs`, `crates/ui-egui/src/app/command_board.rs` |
| [ ] | Review → Protect | Restrict Editing | `review.restrict` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Review → Ink | Hide Ink | `review.hideInk` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs` |
| [ ] | View → Views | Read Mode | `view.readMode` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | View → Views | Print Layout | `view.printLayout` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | View → Views | Web Layout | `view.webLayout` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | View → Views | Outline | `view.outline` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/page_number_formats_in_lists.rs` |
| [ ] | View → Views | Draft | `view.draft` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | View → Immersive | Focus | `view.focus` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | View → Immersive | Immersive Reader | `view.immersive` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Page Movement | Vertical | `view.vertical` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | View → Page Movement | Side to Side | `view.sideToSide` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Show | Ruler | `view.ruler` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/tests/markup.rs`, `crates/ui-egui/src/dialogs/dialogs_ribbon.rs` |
| [ ] | View → Show | Gridlines | `view.gridlines` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Show | Navigation Pane | `view.navigationPane` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/panes/tests.rs` |
| [ ] | View → Zoom | Zoom | `view.zoom` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | View → Zoom | 100% | `view.zoom100` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Zoom | One Page | `view.onePage` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Zoom | Multiple Pages | `view.multiplePages` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Zoom | Page Width | `view.pageWidth` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Zoom | Zoom In | `view.zoomIn` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Zoom | Zoom Out | `view.zoomOut` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/ribbon.rs` |
| [ ] | View → Dark Mode | Switch Modes | `view.darkMode` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | View → Window | New Window | `view.newWindow` | Retain local feature; runtime pending | `crates/ui-egui/src/windows/tests.rs` |
| [ ] | View → Window | Arrange All | `view.arrangeAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Window | Split | `view.split` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Window | View Side by Side | `view.sideBySide` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/windows/arrange.rs` |
| [ ] | View → Window | Synchronous Scrolling | `view.syncScroll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | View → Window | Switch Windows | `view.switchWindows` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | View → Macros | Macros | `tools.macros` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | View → Macros | Record Macro | `tools.recordMacro` | Retain local feature; runtime pending | `crates/engine/src/cmd/tools/tests.rs`, `crates/engine/src/tests/normal_template.rs` |
| [ ] | View → SharePoint | Properties | `file.properties` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Read Mode → View | Column Width | `view.readColumnWidth` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Read Mode → View | Page Color | `view.readPageColor` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | Read Mode → View | Layout | `view.readLayout` | Upstream gap/window or OS reach; verify UI | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/dialogs/customize_keyboard.rs` |
| [ ] | Developer → Controls | Rich Text Content Control | `developer.richText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Developer → Controls | Plain Text Content Control | `developer.plainText` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Developer → Controls | Picture Content Control | `developer.picture` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Building Block Gallery Content Control | `developer.buildingBlock` | Retain local feature; runtime pending | `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Check Box Content Control | `developer.checkBox` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Combo Box Content Control | `developer.comboBox` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs`, `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Drop-Down List Content Control | `developer.dropDown` | Retain local feature; runtime pending | `crates/engine/src/cmd/protect/tests.rs`, `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Date Picker Content Control | `developer.datePicker` | Retain local feature; runtime pending | `crates/engine/src/cmd/controls.rs`, `crates/ui-egui/src/content_controls.rs` |
| [ ] | Developer → Controls | Repeating Section Content Control | `developer.repeatingSection` | Retain local feature; runtime pending | `crates/engine/src/tests/paragraph_sort.rs`, `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Design Mode | `developer.designMode` | Retain local feature; runtime pending | `crates/engine/src/cmd/controls.rs` |
| [ ] | Developer → Controls | Properties | `developer.properties` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Table Design → Table Style Options | Table Style Options | `table.look` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_table_style.rs` |
| [ ] | Table Design → Table Styles | Table Styles | `table.style` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Table Design → Table Styles | New Table Style | `table.newStyle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_table_style.rs` |
| [ ] | Table Design → Table Styles | Modify Table Style | `table.modifyStyle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_table_style.rs` |
| [ ] | Table Design → Table Styles | Delete Table Style | `table.deleteStyle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Design → Table Styles | Shading | `table.shading` | Retain local feature; runtime pending | `crates/ui-egui/src/ribbon/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Table Design → Borders | Borders | `table.borders` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Table Design → Borders | Border Painter | `table.borderPainter` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Table Layout → Table | Select Table | `table.selectTable` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Table Layout → Table | Select Row | `table.selectRow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Table Layout → Table | Select Column | `table.selectColumn` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Table Layout → Table | Select Cell | `table.selectCell` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Table Layout → Table | View Gridlines | `table.viewGridlines` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Layout → Table | Properties | `table.properties` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests/dialogs.rs` |
| [ ] | Table Layout → Table | Alt Text | `table.altText` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/a11y_pane.rs` |
| [ ] | Table Layout → Table | Table Direction | `table.rtl` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/table_mouse/tests.rs` |
| [ ] | Table Layout → Draw | Draw Table | `table.draw` | Retain local feature; runtime pending | `crates/ui-egui/src/chrome/tests.rs`, `crates/ui-egui/src/table_pen.rs` |
| [ ] | Table Layout → Draw | Eraser | `table.eraser` | Retain local feature; runtime pending | `crates/engine/src/cmd/table_resize/tests.rs`, `crates/ui-egui/src/table_pen.rs` |
| [ ] | Table Layout → Rows & Columns | Delete Cells | `table.deleteCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/revision_checks.rs` |
| [ ] | Table Layout → Rows & Columns | Delete Rows | `table.deleteRow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/revision_checks.rs` |
| [ ] | Table Layout → Rows & Columns | Delete Columns | `table.deleteColumn` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/revision_checks.rs` |
| [ ] | Table Layout → Rows & Columns | Delete Table | `table.deleteTable` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/revision_checks.rs` |
| [ ] | Table Layout → Rows & Columns | Insert Above | `table.insertRowAbove` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/icons.rs` |
| [ ] | Table Layout → Rows & Columns | Insert Below | `table.insertRowBelow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Rows & Columns | Insert Left | `table.insertColumnLeft` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Rows & Columns | Insert Right | `table.insertColumnRight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Merge | Merge Cells | `table.merge` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Table Layout → Merge | Split Cells | `table.split` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_layout/tests.rs` |
| [ ] | Table Layout → Merge | Split Table | `table.splitTable` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Layout → Cell Size | AutoFit | `table.autofit` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Cell Size | Row Height | `table.rowHeight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Table Layout → Cell Size | Column Width | `table.columnWidth` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Layout → Cell Size | Distribute Rows | `table.distributeRows` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Cell Size | Distribute Columns | `table.distributeColumns` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Table Layout → Alignment | Alignment | `table.cellAlign` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/protect/tests.rs` |
| [ ] | Table Layout → Alignment | Text Direction | `table.textDirection` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Table Layout → Alignment | Cell Margins | `table.cellMargins` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Layout → Data | Sort | `table.sort` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/table_sort.rs` |
| [ ] | Table Layout → Data | Repeat Header Rows | `table.repeatHeader` | Retain local feature; runtime pending | `crates/engine/src/cmd/accessibility.rs` |
| [ ] | Table Layout → Data | Convert to Text | `table.toText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Table Layout → Data | Formula | `table.formula` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/table_formula.rs` |
| [ ] | Equation → Tools | Equation | `insert.equation` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Equation → Tools | Ink Equation | `insert.inkEquation` | Upstream gap/window or OS reach; verify UI | No direct string anchor found; inspect feature tests |
| [ ] | Equation → Conversions | Unicode | `equation.inputFormat` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/cmd/equation/tests.rs` |
| [ ] | Equation → Conversions | LaTeX | `equation.inputFormat` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/cmd/equation/tests.rs` |
| [ ] | Equation → Conversions | Convert | `equation.convert` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/ui-egui/src/equation_tab.rs` |
| [ ] | Equation → Conversions | Normal Text | `equation.normalText` | Retain local feature; runtime pending | `crates/ui-egui/src/equation_tab.rs` |
| [ ] | Equation → Symbols | Symbols | `equation.insertSymbol` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Fraction | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Script | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Radical | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Integral | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Large Operator | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Bracket | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Function | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Accent | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Limit and Log | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Operator | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Structures | Matrix | `equation.insertStructure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/engine/src/recovery/desktop/tests.rs` |
| [ ] | Equation → Equation Options | Change to Inline / Display | `equation.display` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/ui-egui/src/equation_tab.rs` |
| [ ] | Equation → Equation Options | Justification | `equation.justify` | Retain local feature; runtime pending | `crates/ui-egui/src/keys/tests.rs`, `crates/ui-egui/src/canvas/tests.rs` |
| [ ] | Equation → Equation Options | Equation Number (#) | `equation.number` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs`, `crates/ui-egui/src/equation_tab.rs` |
| [ ] | Equation → Equation Options | Structure Commands | `equation.structure` | Retain local feature; runtime pending | `crates/engine/src/cmd/equation/tests.rs` |
| [ ] | Outlining → Outline Tools | Promote to Heading 1 | `outline.promoteToHeading1` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Promote | `outline.promote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Outline Level | `outline.level` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Demote | `outline.demote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Outlining → Outline Tools | Demote to Body Text | `outline.demoteToBody` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Move Up | `outline.moveUp` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Move Down | `outline.moveDown` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Expand | `outline.expand` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Collapse | `outline.collapse` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Show Level | `outline.showLevel` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Outline Tools | Show Text Formatting | `outline.showFormatting` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Outlining → Outline Tools | Show First Line Only | `outline.firstLineOnly` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Outlining → Close | Close Outline View | `outline.close` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Picture Format → Adjust | Remove Background | `picture.removeBackground` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Picture Format → Adjust | Corrections | `picture.corrections` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Picture Format → Adjust | Color | `picture.color` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Picture Format → Adjust | Artistic Effects | `picture.effects` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Picture Format → Adjust | Transparency | `picture.transparency` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Picture Format → Adjust | Compress Pictures | `picture.compress` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Picture Format → Adjust | Change Picture | `picture.change` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/insert/tests.rs` |
| [ ] | Picture Format → Adjust | Reset Picture | `picture.reset` | Retain local feature; runtime pending | `crates/ui-egui/src/canvas/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Picture Format → Picture Styles | Picture Styles | `picture.style` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Picture Format → Picture Styles | Picture Border | `picture.border` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Picture Format → Accessibility | Alt Text | `picture.altText` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/ribbon/picture.rs` |
| [ ] | Shape Format → Accessibility | Alt Text | `object.altText` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/a11y_pane.rs` |
| [ ] | Picture Format → Size | Crop | `picture.crop` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Picture Format → Size | Size | `picture.size` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Picture Format → Size | Rotation | `arrange.rotation` | Retain local feature; runtime pending | `crates/engine/src/cmd/draw/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | SmartArt Design → Create Graphic | Add Shape | `smartArt.addShape` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_smart_art.rs` |
| [ ] | SmartArt Design → Create Graphic | Promote | `smartArt.promote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_smart_art.rs` |
| [ ] | SmartArt Design → Create Graphic | Demote | `smartArt.demote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_smart_art.rs` |
| [ ] | SmartArt Design → Create Graphic | Text Pane | `smartArt.textPane` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/tests.rs` |
| [ ] | SmartArt Design → Layouts | Layouts | `smartArt.layout` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | SmartArt Design → SmartArt Styles | Change Colors | `smartArt.colors` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/wordart.rs` |
| [ ] | SmartArt Design → Reset | Reset Graphic | `smartArt.reset` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Chart Design → Type | Change Chart Type | `chart.type` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/odt_charts.rs` |
| [ ] | Chart Design → Data | Edit Data | `chart.editData` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/dialogs/dialogs_chart.rs` |
| [ ] | Chart Design → Chart Layouts | Chart Title | `chart.title` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/odt_charts.rs` |
| [ ] | Chart Design → Chart Layouts | Legend | `chart.legend` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Chart Design → Chart Layouts | Data Labels | `chart.dataLabels` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Shape Format → Shape Styles | Shape Fill | `shape.fill` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Shape Format → Shape Styles | Shape Fill Gradient | `shape.fill` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Shape Format → Shape Styles | Format Shape Pane | `view.formatShapePane` | Retain local feature; runtime pending | `crates/ui-egui/src/format_shape.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Shape Format → Shape Styles | Shape Outline | `shape.outline` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/tests.rs` |
| [ ] | Shape Format → Shape Styles | Shape Effects | `shape.effects` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Shape Format → WordArt Styles | WordArt Quick Styles | `wordArt.style` | Retain local feature; runtime pending | `crates/engine/src/tests/wordart.rs`, `crates/ui-egui/tests/display_names.rs` |
| [ ] | Shape Format → WordArt Styles | Text Fill | `wordArt.textFill` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Shape Format → WordArt Styles | Text Outline | `wordArt.textOutline` | Retain local feature; runtime pending | `crates/engine/src/tests/wordart.rs` |
| [ ] | Shape Format → WordArt Styles | Text Effects Transform | `wordArt.transform` | Retain local feature; runtime pending | `crates/engine/src/tests/wordart.rs`, `crates/ui-egui/src/wordart_menus.rs` |
| [ ] | Shape Format → Text | Text Direction | `shape.textDirection` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/format_shape.rs` |
| [ ] | Shape Format → Text | Align Text | `shape.alignText` | Retain local feature; runtime pending | `crates/engine/src/cmd/objects/tests.rs`, `crates/ui-egui/src/format_shape.rs` |
| [ ] | Shape Format → Text | Create Link | `shape.link` | Retain local feature; runtime pending | `crates/engine/src/cmd/review/tests.rs`, `crates/engine/src/cmd/objects/tests.rs` |
| [ ] | Header & Footer → Navigation | Go to Header | `insert.editHeader` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/page/tests.rs` |
| [ ] | Header & Footer → Navigation | Go to Footer | `insert.editFooter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Header & Footer → Navigation | Previous Section | `hf.previous` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Header & Footer → Navigation | Next Section | `hf.next` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Header & Footer → Position | Header from Top | `hf.position` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Editing → Keyboard | Type Text | `text.insert` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Editing → Keyboard | New Paragraph | `text.newParagraph` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Editing → Keyboard | Line Break | `text.lineBreak` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/tests_typing.rs` |
| [ ] | Editing → Keyboard | Column Break | `text.columnBreak` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Tab | `text.tab` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Tab Character | `text.insertTab` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Backspace | `text.backspace` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/tests.rs` |
| [ ] | Editing → Keyboard | Delete | `text.delete` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Editing → Keyboard | Delete Previous Word | `text.deleteWordBack` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Delete Next Word | `text.deleteWordForward` | Retain local feature; runtime pending | `crates/engine/src/cmd/canvas.rs`, `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Editing → Keyboard | Move Paragraph Up | `para.moveUp` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Editing → Keyboard | Move Paragraph Down | `para.moveDown` | Retain local feature; runtime pending | No direct string anchor found; inspect feature tests |
| [ ] | Editing → Keyboard | Promote | `para.promote` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Demote | `para.demote` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Keyboard | Toggle Unicode Character | `text.toggleUnicode` | Retain local feature; runtime pending | `crates/engine/src/tests/typing.rs`, `crates/engine/src/tests_typing.rs` |
| [ ] | Editing → Keyboard | Spike | `edit.spike` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit.rs` |
| [ ] | Editing → Keyboard | Insert Spike | `edit.insertSpike` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit.rs` |
| [ ] | Editing → Navigation | Word Left | `caret.wordLeft` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Editing → Navigation | Word Right | `caret.wordRight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/bidi.rs` |
| [ ] | Editing → Navigation | Line Start | `caret.home` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Navigation | Line End | `caret.end` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Navigation | Paragraph Up | `caret.paraUp` | Retain local feature; runtime pending | `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Editing → Navigation | Paragraph Down | `caret.paraDown` | Retain local feature; runtime pending | `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Editing → Navigation | Document Start | `caret.docStart` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Editing → Navigation | Document End | `caret.docEnd` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Editing → Navigation | Page Up | `caret.pageUp` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Editing → Navigation | Page Down | `caret.pageDown` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/keys/canvas.rs` |
| [ ] | Editing → Navigation | Go Back | `edit.goBack` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Selection | Select Word | `select.word` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Editing → Selection | Select Sentence | `select.sentence` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Editing → Selection | Select Paragraph | `select.paragraph` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Selection | Extend Selection (F8) | `select.extend` | Retain local feature; runtime pending | `crates/engine/src/tests.rs` |
| [ ] | Editing → Selection | Column Selection | `select.column` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Editing → Fields | Show Field Codes | `view.fieldCodes` | Retain local feature; runtime pending | `crates/ui-egui/src/chrome/tests.rs`, `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Toggle Field Codes | `fields.toggleCode` | Retain local feature; runtime pending | `crates/engine/src/cmd/fields.rs`, `crates/ui-egui/src/canvas/context_menu.rs` |
| [ ] | Editing → Fields | Edit Field Code | `fields.setCode` | Retain local feature; runtime pending | `crates/ui-egui/src/tests.rs`, `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Unlink Fields | `fields.unlink` | Retain local feature; runtime pending | `crates/engine/src/tests/revision_checks.rs`, `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Lock Fields | `fields.lock` | Retain local feature; runtime pending | `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Unlock Fields | `fields.unlock` | Retain local feature; runtime pending | `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Next Field | `fields.next` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/fields.rs` |
| [ ] | Editing → Fields | Previous Field | `fields.previous` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/fields.rs` |
| [ ] | Tools → Proofing | AutoCorrect Options | `tools.autocorrect` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Tools → Proofing | Set Proofing Language | `review.language` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/typing.rs` |
| [ ] | Tools → Customize | Customize Ribbon | `tools.customizeRibbon` | Retain local feature; runtime pending | `crates/ui-egui/src/keytips/tests.rs`, `crates/engine/src/ribbon.rs` |
| [ ] | Tools → Customize | Customize Keyboard | `tools.customizeKeyboard` | Retain local feature; runtime pending | `crates/engine/src/keymap.rs`, `crates/ui-egui/src/dialogs/customize_keyboard.rs` |
| [ ] | Tools → Protection | Encrypt with Password | `file.encrypt` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |
| [ ] | Tools → Templates | Templates and Add-ins | `tools.templates` | Retain local feature; runtime pending | `crates/engine/src/cmd/templates.rs`, `crates/ui-egui/src/dialogs/dialogs_templates.rs` |
| [ ] | Tools → Views | Full Screen View | `view.fullScreenView` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/tests.rs` |

### Writer: UI-only command references beyond the catalog

These IDs are statically referenced in production UI sources; this list includes dispatch and routing IDs, not a claim that each is an independent public menu item. Exercise enabled routes, preserve explicit error/unsupported states, and gate external service/update/launcher actions.

| Done | UI action ID | Source reference |
| --- | --- | --- |
| [ ] | `ui.accessTree` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.alignmentGuides` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.animations` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.backstage` | `crates/ui-egui/src/keytips.rs` |
| [ ] | `ui.caretAnimation` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.changePicture` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.checkForUpdates` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.citations.provider` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.click` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.clickText` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.clipboard` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.closeDialog` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.closeWindow` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.collapseRibbon` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.contextMenu` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.crop` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.dark` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.dialog` | `crates/ui-egui/src/keytips.rs` |
| [ ] | `ui.discord` | `crates/ui-egui/src/keytips.rs` |
| [ ] | `ui.displayServer` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.fileBrowser` | `crates/ui-egui/src/print_page.rs` |
| [ ] | `ui.focus` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.focusRibbon` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.inspect` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.interfaceSize` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.keytips` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.language` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.linkTextBox` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.makeDefaultApp` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.openFileDialog` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.openRecipientList` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.paneDock` | `crates/ui-egui/src/panes/host.rs` |
| [ ] | `ui.parity` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.print` | `crates/ui-egui/src/printing.rs` |
| [ ] | `ui.printCancel` | `crates/ui-egui/src/printing.rs` |
| [ ] | `ui.printPage` | `crates/ui-egui/src/printing.rs` |
| [ ] | `ui.printSettings` | `crates/ui-egui/src/printing.rs` |
| [ ] | `ui.printSubmit` | `crates/ui-egui/src/printing.rs` |
| [ ] | `ui.quickAccessToolbar` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.quit` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.recentClear` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.recentRemove` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.recoveryDiscard` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.render` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.replayAt` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.resetInterfaceSize` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.resize` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.saveAsTemplate` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.saveChanges` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.screenshot` | `crates/ui-egui/src/control/handler.rs` |
| [ ] | `ui.scrollSpeed` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.startScreen` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.statusCount` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.tab` | `crates/ui-egui/src/keytips.rs` |
| [ ] | `ui.theme` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.touchpadScrollSpeed` | `crates/ui-egui/src/options.rs` |
| [ ] | `ui.zotero.` | `crates/ui-egui/src/zotero.rs` |
| [ ] | `ui.zotero.addEditBibliography` | `crates/ui-egui/src/app/command_board.rs` |
| [ ] | `ui.zotero.addEditCitation` | `crates/ui-egui/src/app/command_board.rs` |
| [ ] | `ui.zotero.addNote` | `crates/ui-egui/src/app/command_board.rs` |
| [ ] | `ui.zotero.refresh` | `crates/ui-egui/src/app/command_board.rs` |
| [ ] | `ui.zotero.removeCodes` | `crates/ui-egui/src/app/command_board.rs` |
| [ ] | `ui.zotero.setDocPrefs` | `crates/ui-egui/src/app/command_board.rs` |

### Sheets: all 306 catalog entries

| Done | Menu | Feature | Command | Applicability | Candidate test source |
| --- | --- | --- | --- | --- | --- |
| [ ] | File → File | New | `file.new` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | File → File | Open | `file.open` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | File → File | Save | `file.save` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | File → File | Save As | `file.saveAs` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | File → File | Close | `file.close` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | File → File | Print | `file.print` | Retain local feature; runtime pending | `crates/ui-egui/src/control/tests.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | File → Export | Export to PDF | `file.exportPdf` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | File → Export | CSV | `file.exportCsv` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | File → Export | Web Page | `file.exportHtml` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/mcp/src/folder_confinement_tests.rs` |
| [ ] | File → Info | Properties | `file.properties` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | File → Options | Options | `file.options` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/file_menu.rs` |
| [ ] | Home → Clipboard | Paste | `edit.paste` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Clipboard | Paste Special | `edit.pasteSpecial` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Clipboard | Cut | `edit.cut` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Home → Clipboard | Copy | `edit.copy` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Clipboard | Format Painter | `edit.formatPainter` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/format_painter.rs`, `crates/ui-egui/tests/it/header_autofit.rs` |
| [ ] | Home → Font | Font | `home.fontName` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Font | Font Size | `home.fontSize` | Retain local feature; runtime pending | `crates/ui-egui/tests/keytips.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | Home → Font | Increase Font Size | `home.increaseFontSize` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/ui-egui/tests/it/keyboard_shortcuts.rs` |
| [ ] | Home → Font | Decrease Font Size | `home.decreaseFontSize` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/ui-egui/tests/it/keyboard_shortcuts.rs` |
| [ ] | Home → Font | Bold | `home.bold` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Home → Font | Italic | `home.italic` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/macros/tests.rs` |
| [ ] | Home → Font | Underline | `home.underline` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/dialog_focus.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Font | Double Underline | `home.doubleUnderline` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Strikethrough | `home.strikethrough` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Superscript | `home.superscript` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Subscript | `home.subscript` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/format.rs` |
| [ ] | Home → Font | Borders | `home.borders` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Font | Draw Border | `home.drawBorder` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Font | Fill Color | `home.fillColor` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Font | Font Color | `home.fontColor` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/table_style_looks.rs` |
| [ ] | Home → Alignment | Top Align | `home.alignTop` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Alignment | Middle Align | `home.alignMiddle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Alignment | Bottom Align | `home.alignBottom` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Alignment | Orientation | `home.orientation` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/interaction.rs` |
| [ ] | Home → Alignment | Align Left | `home.alignLeft` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/dialog_focus.rs` |
| [ ] | Home → Alignment | Center | `home.alignCenter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/dialog_focus.rs` |
| [ ] | Home → Alignment | Align Right | `home.alignRight` | Retain local feature; runtime pending | `crates/ui-egui/tests/keytips.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | Home → Alignment | Decrease Indent | `home.decreaseIndent` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Alignment | Increase Indent | `home.increaseIndent` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Alignment | Wrap Text | `home.wrapText` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | Home → Alignment | Merge & Center | `home.mergeCenter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | Home → Alignment | Merge Across | `home.mergeAcross` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Home → Alignment | Merge Cells | `home.mergeCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/borders.rs` |
| [ ] | Home → Alignment | Unmerge Cells | `home.unmergeCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Home → Number | Number Format | `home.numberFormat` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/grid/tests.rs` |
| [ ] | Home → Number | Accounting Number Format | `home.accounting` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Number | Percent Style | `home.percent` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Number | Comma Style | `home.comma` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/interaction.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Number | Increase Decimal | `home.increaseDecimal` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/interaction.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Number | Decrease Decimal | `home.decreaseDecimal` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Styles | Conditional Formatting | `home.conditionalFormat` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/grid/tests.rs` |
| [ ] | Home → Styles | Clear Rules | `home.clearRules` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Styles | Manage Rules | `home.manageRules` | Retain local feature; runtime pending | `crates/ui-egui/tests/color_scale_rule.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Styles | Format as Table | `home.formatAsTable` | Retain local feature; runtime pending | `crates/engine/tests/it/table_resize_overlap.rs`, `crates/engine/tests/it/format_as_table_restyle.rs` |
| [ ] | Home → Styles | Cell Styles | `home.cellStyle` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Styles | New Cell Style | `home.newCellStyle` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/home.rs` |
| [ ] | Home → Cells | Insert Cells | `home.insertCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Home → Cells | Insert Sheet Rows | `home.insertRows` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Home → Cells | Insert Sheet Columns | `home.insertColumns` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Home → Cells | Insert Sheet | `home.insertSheet` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Home → Cells | Delete Cells | `home.deleteCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/command_sequence_fuzz.rs` |
| [ ] | Home → Cells | Delete Sheet Rows | `home.deleteRows` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Home → Cells | Delete Sheet Columns | `home.deleteColumns` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Home → Cells | Delete Sheet | `home.deleteSheet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Cells | Row Height | `home.rowHeight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Cells | AutoFit Row Height | `home.autofitRowHeight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/header_autofit.rs` |
| [ ] | Home → Cells | Column Width | `home.columnWidth` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/keytips.rs` |
| [ ] | Home → Cells | AutoFit Column Width | `home.autofitColumnWidth` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/header_autofit.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Cells | Default Width | `home.defaultWidth` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Cells | Hide Rows | `home.hideRows` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/src/grid/tests.rs` |
| [ ] | Home → Cells | Hide Columns | `home.hideColumns` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Home → Cells | Unhide Rows | `home.unhideRows` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/formula_popup.rs` |
| [ ] | Home → Cells | Unhide Columns | `home.unhideColumns` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/formula_popup.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Cells | Hide Sheet | `sheet.hide` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/sheet_tabs.rs`, `crates/ui-egui/tests/it/go_to_dialog.rs` |
| [ ] | Home → Cells | Unhide Sheet | `sheet.unhide` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/sort_dialog_columns.rs`, `crates/ui-egui/src/tabs.rs` |
| [ ] | Home → Cells | Rename Sheet | `sheet.rename` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Cells | Move or Copy Sheet | `sheet.move` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Cells | Tab Color | `sheet.tabColor` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/ui-egui/src/tabs.rs` |
| [ ] | Home → Cells | Protect Sheet | `review.protectSheet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Cells | Lock Cell | `home.lockCell` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Home → Cells | Format Cells | `home.formatCells` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Home → Editing | AutoSum | `formulas.autoSum` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/autosum_edit.rs` |
| [ ] | Home → Editing | Fill Down | `edit.fillDown` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Home → Editing | Fill Right | `edit.fillRight` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/dialog_focus.rs` |
| [ ] | Home → Editing | Fill Up | `edit.fillUp` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Editing | Fill Left | `edit.fillLeft` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Editing | Series | `edit.fillSeries` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/command_sequence_fuzz.rs` |
| [ ] | Home → Editing | Flash Fill | `edit.flashFill` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/dialog_focus.rs`, `crates/ui-egui/tests/it/keyboard_shortcuts.rs` |
| [ ] | Home → Editing | Clear All | `edit.clearAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Home → Editing | Clear Formats | `edit.clearFormats` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Home → Editing | Clear Contents | `edit.clearContents` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Home → Editing | Clear Comments | `edit.clearComments` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Editing | Clear Hyperlinks | `edit.clearHyperlinks` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Editing | Sort A to Z | `data.sortAscending` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Home → Editing | Sort Z to A | `data.sortDescending` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Home → Editing | Custom Sort | `data.sort` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Home → Editing | Filter | `data.filter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/data/tests.rs` |
| [ ] | Home → Editing | Clear Filter | `data.clearFilter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/popup_dismissal.rs` |
| [ ] | Home → Editing | Reapply | `data.reapply` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/filter_whitespace.rs` |
| [ ] | Home → Editing | Find | `edit.find` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Home → Editing | Replace | `edit.replace` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Home → Editing | Go To | `edit.goTo` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Home → Editing | Go To Special | `edit.goToSpecial` | Retain local feature; runtime pending | `crates/engine/src/tests/python_cells.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Home → Add-ins | Add-ins | `home.addIns` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Insert → Tables | PivotTable | `insert.pivotTable` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/pivot/tests.rs` |
| [ ] | Insert → Tables | Recommended PivotTables | `insert.recommendedPivotTables` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Insert → Tables | Table | `insert.table` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Insert → Illustrations | Pictures | `insert.picture` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Insert → Illustrations | Shapes | `insert.shape` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Insert → Illustrations | Icons | `insert.icons` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Insert → Illustrations | Diagram | `insert.smartArt` | Upstream gap/window or OS reach; verify UI | `crates/ui-egui/tests/display_names.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Insert → Illustrations | Screenshot | `insert.screenshot` | Upstream gap/window or OS reach; verify UI | `crates/engine/src/catalog.rs` |
| [ ] | Insert → Charts | Recommended Charts | `insert.recommendedCharts` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/interaction.rs` |
| [ ] | Insert → Charts | Charts | `insert.chart` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Insert → Charts | PivotChart | `insert.pivotChart` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivotchart_link.rs` |
| [ ] | Insert → Charts | Maps | `insert.map` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Insert → Sparklines | Sparklines | `insert.sparkline` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Insert → Filters | Slicer | `insert.slicer` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Insert → Filters | Timeline | `insert.timeline` | Upstream gap/window or OS reach; verify UI | `crates/engine/src/catalog.rs` |
| [ ] | Insert → Links | Link | `insert.link` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Insert → Comments | Comment | `review.newComment` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Insert → Text | Text Box | `insert.textBox` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/objects.rs` |
| [ ] | Insert → Text | Header & Footer | `pageLayout.headerFooter` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/interaction.rs` |
| [ ] | Insert → Text | Decorative Text | `insert.wordArt` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Insert → Text | Signature Line | `insert.signatureLine` | Upstream gap/window or OS reach; verify UI | `crates/engine/src/catalog.rs` |
| [ ] | Insert → Text | Object | `insert.object` | Upstream gap/window or OS reach; verify UI | `crates/ui-egui/tests/keytips.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Insert → Symbols | Equation | `insert.equation` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/ui-egui/tests/it/objects.rs` |
| [ ] | Insert → Symbols | Symbol | `insert.symbol` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/legacy_keytips.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Insert → Cell Controls | Checkbox | `insert.checkbox` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/ref_edit.rs` |
| [ ] | Draw → Tools | Pen | `draw.pen` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/drag_cursor.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Draw → Tools | Eraser | `draw.eraser` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/drag_cursor.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Draw → Tools | Lasso Select | `draw.lasso` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Draw → Convert | Ink to Shape | `draw.inkToShape` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/ink_roundtrip.rs` |
| [ ] | Page Layout → Themes | Themes | `pageLayout.theme` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Themes | Colors | `pageLayout.themeColors` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Page Layout → Themes | Fonts | `pageLayout.themeFonts` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Themes | Effects | `pageLayout.themeEffects` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Page Setup | Margins | `pageLayout.margins` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/ui-egui/tests/it/page_setup_margins.rs` |
| [ ] | Page Layout → Page Setup | Orientation | `pageLayout.orientation` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/ui-egui/tests/it/page_setup_orientation.rs` |
| [ ] | Page Layout → Page Setup | Size | `pageLayout.size` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Page Layout → Page Setup | Print Area | `pageLayout.printArea` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Page Setup | Breaks | `pageLayout.breaks` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Page Setup | Background | `pageLayout.background` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Page Layout → Page Setup | Print Titles | `pageLayout.printTitles` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Page Layout → Page Setup | Page Setup | `pageLayout.pageSetup` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/file_menu.rs` |
| [ ] | Page Layout → Scale to Fit | Scale to Fit | `pageLayout.scaleToFit` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/view.rs` |
| [ ] | Page Layout → Sheet Options | View Gridlines | `view.gridlines` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Sheet Options | Print Gridlines | `pageLayout.printGridlines` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Sheet Options | View Headings | `view.headings` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/zoom_dialog.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Page Layout → Sheet Options | Print Headings | `pageLayout.printHeadings` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Arrange | Bring Forward | `arrange.bringForward` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Page Layout → Arrange | Send Backward | `arrange.sendBackward` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Page Layout → Arrange | Selection Pane | `arrange.selectionPane` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Arrange | Align | `arrange.align` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Page Layout → Arrange | Group | `arrange.group` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Page Layout → Arrange | Rotate | `arrange.rotate` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Function Library | Insert Function | `formulas.insertFunction` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/ui-egui/tests/it/formula_locale.rs` |
| [ ] | Formulas → Function Library | Recently Used | `formulas.recentlyUsed` | Retain local feature; runtime pending | `crates/engine/tests/it/recently_used.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Function Library | Financial | `formulas.financial` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Function Library | Logical | `formulas.logical` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Function Library | Text | `formulas.text` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Function Library | Date & Time | `formulas.dateTime` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Function Library | Lookup & Reference | `formulas.lookupReference` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Function Library | Math & Trig | `formulas.mathTrig` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Function Library | More Functions | `formulas.moreFunctions` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/ribbon/formulas.rs` |
| [ ] | Formulas → Defined Names | Name Manager | `formulas.nameManager` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/formulas.rs` |
| [ ] | Formulas → Defined Names | Define Name | `formulas.defineName` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/macros/tests.rs` |
| [ ] | Formulas → Defined Names | Use in Formula | `formulas.useInFormula` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Defined Names | Create from Selection | `formulas.createFromSelection` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Formula Auditing | Trace Precedents | `formulas.tracePrecedents` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/ui-egui/tests/it/wheel_zoom.rs` |
| [ ] | Formulas → Formula Auditing | Trace Dependents | `formulas.traceDependents` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Formula Auditing | Remove Arrows | `formulas.removeArrows` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Formula Auditing | Show Formulas | `formulas.showFormulas` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/file_menu.rs` |
| [ ] | Formulas → Formula Auditing | Error Checking | `formulas.errorChecking` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Formula Auditing | Evaluate Formula | `formulas.evaluateFormula` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/long_operator_chains.rs` |
| [ ] | Formulas → Formula Auditing | Watch Window | `formulas.watchWindow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Formulas → Calculation | Calculation Options | `formulas.calculationOptions` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/file_menu.rs` |
| [ ] | Formulas → Calculation | Calculate Now | `formulas.calculateNow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/interaction.rs` |
| [ ] | Formulas → Calculation | Calculate Sheet | `formulas.calculateSheet` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Get & Transform Data | Get Data | `data.getData` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Data → Get & Transform Data | From Text/CSV | `data.fromTextCsv` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Data → Get & Transform Data | From Web | `data.fromWeb` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Data → Get & Transform Data | From Table/Range | `data.fromTableRange` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Data → Queries & Connections | Refresh All | `data.refreshAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/pivot/tests.rs` |
| [ ] | Data → Queries & Connections | Queries & Connections | `data.queriesConnections` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Data → Data Types | Stocks | `data.stocks` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Data → Data Types | Geography | `data.geography` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Data → Sort & Filter | Sort A to Z | `data.sortAscending` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Data → Sort & Filter | Sort Z to A | `data.sortDescending` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Data → Sort & Filter | Sort | `data.sort` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Data → Sort & Filter | Filter | `data.filter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/data/tests.rs` |
| [ ] | Data → Sort & Filter | Clear | `data.clearFilter` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/popup_dismissal.rs` |
| [ ] | Data → Sort & Filter | Reapply | `data.reapply` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/filter_whitespace.rs` |
| [ ] | Data → Sort & Filter | Advanced | `data.advancedFilter` | Retain local feature; runtime pending | `crates/engine/src/cmd/whatif/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Data Tools | Text to Columns | `data.textToColumns` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Data → Data Tools | Flash Fill | `data.flashFill` | Retain local feature; runtime pending | `crates/engine/src/fill.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Data Tools | Remove Duplicates | `data.removeDuplicates` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/data/tests.rs` |
| [ ] | Data → Data Tools | Data Validation | `data.validation` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/data/tests.rs` |
| [ ] | Data → Data Tools | Circle Invalid Data | `data.circleInvalid` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/interaction.rs` |
| [ ] | Data → Data Tools | Consolidate | `data.consolidate` | Retain local feature; runtime pending | `crates/engine/src/cmd/whatif/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Data Tools | Relationships | `data.relationships` | Upstream gap/window or OS reach; verify UI | `crates/engine/src/catalog.rs` |
| [ ] | Data → Forecast | Scenario Manager | `data.scenarioManager` | Retain local feature; runtime pending | `crates/engine/src/cmd/whatif/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Forecast | Goal Seek | `data.goalSeek` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/whatif/tests.rs` |
| [ ] | Data → Forecast | Data Table | `data.dataTable` | Retain local feature; runtime pending | `crates/engine/src/cmd/whatif/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Data → Forecast | Forecast Sheet | `data.forecastSheet` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/dialogs.rs` |
| [ ] | Data → Outline | Group | `data.group` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/outline.rs` |
| [ ] | Data → Outline | Ungroup | `data.ungroup` | Retain local feature; runtime pending | `crates/engine/src/cmd/data/tests.rs`, `crates/ui-egui/tests/it/dialog_focus.rs` |
| [ ] | Data → Outline | Subtotal | `data.subtotal` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/data/tests.rs` |
| [ ] | Data → Outline | Show Detail | `data.showDetail` | Retain local feature; runtime pending | `crates/engine/src/cmd/data/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Data → Outline | Hide Detail | `data.hideDetail` | Retain local feature; runtime pending | `crates/engine/src/cmd/data/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Data → Analysis | Analyze Data | `data.analyzeData` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Data → Analysis | Solver | `data.solver` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/ui-egui/tests/it/ref_edit.rs` |
| [ ] | Data → Analysis | Data Analysis | `data.analysisToolPak` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/python_cells.rs` |
| [ ] | Review → Proofing | Spelling | `review.spelling` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/dialogs.rs` |
| [ ] | Review → Proofing | Thesaurus | `review.thesaurus` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/spelling.rs` |
| [ ] | Review → Proofing | Workbook Statistics | `review.workbookStatistics` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/dialogs.rs` |
| [ ] | Review → Accessibility | Check Accessibility | `review.checkAccessibility` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/ui-egui/src/dialogs.rs` |
| [ ] | Review → Insights | Smart Lookup | `review.smartLookup` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Review → Language | Translate | `review.translate` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | Review → Comments | New Comment | `review.newComment` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | Review → Comments | Delete Comment | `review.deleteComment` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Review → Comments | Previous Comment | `review.previousComment` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/review.rs` |
| [ ] | Review → Comments | Next Comment | `review.nextComment` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/review.rs` |
| [ ] | Review → Comments | Show Comments | `review.showComments` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/comments_pane.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Review → Notes | New Note | `review.newNote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/edit/tests.rs` |
| [ ] | Review → Notes | Show/Hide Note | `review.showNote` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Review → Notes | Show All Notes | `review.showAllNotes` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/review.rs` |
| [ ] | Review → Notes | Convert to Comments | `review.convertToComments` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Review → Protect | Protect Sheet | `review.protectSheet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Review → Protect | Unprotect Sheet | `review.unprotectSheet` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Review → Protect | Protect Workbook | `review.protectWorkbook` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | Review → Protect | Allow Edit Ranges | `review.allowEditRanges` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Review → Changes | Show Changes | `review.showChanges` | Policy gate: remote service | `crates/engine/src/catalog.rs` |
| [ ] | View → Workbook Views | Normal | `view.normal` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/print/tests.rs` |
| [ ] | View → Workbook Views | Page Break Preview | `view.pageBreakPreview` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/file_menu.rs` |
| [ ] | View → Workbook Views | Page Layout | `view.pageLayout` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | View → Workbook Views | Custom Views | `view.customViews` | Retain local feature; runtime pending | `crates/engine/src/tests/seams.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | View → Show | Ruler | `view.ruler` | Retain local feature; runtime pending | `crates/engine/src/cmd/print/tests.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | View → Show | Formula Bar | `view.formulaBar` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/view.rs` |
| [ ] | View → Show | Gridlines | `view.gridlines` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | View → Show | Headings | `view.headings` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/zoom_dialog.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | View → Zoom | Zoom | `view.zoom` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/ui-egui/tests/it/borders.rs` |
| [ ] | View → Zoom | 100% | `view.zoom100` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/view.rs` |
| [ ] | View → Zoom | Zoom to Selection | `view.zoomToSelection` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | View → Window | New Window | `view.newWindow` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | View → Window | Arrange All | `view.arrangeAll` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/doc_windows.rs` |
| [ ] | View → Window | Freeze Panes | `view.freezePanes` | Retain local feature; runtime pending | `crates/mcp/src/tests.rs`, `crates/engine/src/tests.rs` |
| [ ] | View → Window | Freeze Top Row | `view.freezeTopRow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/formula_popup.rs` |
| [ ] | View → Window | Freeze First Column | `view.freezeFirstColumn` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/formula_popup.rs`, `crates/ui-egui/tests/it/keytips_generated.rs` |
| [ ] | View → Window | Unfreeze Panes | `view.unfreezePanes` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/custom_view_freeze.rs` |
| [ ] | View → Window | Split | `view.split` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keytips_generated.rs`, `crates/engine/src/catalog.rs` |
| [ ] | View → Window | Hide | `view.hideWindow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | View → Window | Unhide | `view.unhideWindow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/it/legacy_keytips.rs` |
| [ ] | View → Window | Switch Windows | `view.switchWindows` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/ui-egui/tests/doc_windows.rs` |
| [ ] | View → Macros | Macros | `view.macros` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/engine/src/catalog.rs` |
| [ ] | View → Macros | Record Macro | `macro.record` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/engine/src/tests/python_commands.rs` |
| [ ] | Automate → Scripting Tools | New Script | `automate.newScript` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Automate → Scripting Tools | All Scripts | `automate.allScripts` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/macros.rs` |
| [ ] | Automate → Scripting Tools | Record Actions | `automate.recordActions` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/seams.rs` |
| [ ] | Automate → Scripting Tools | Trust Scripts | `automate.trustScripts` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Developer → Controls | Button (Form Control) | `insert.button` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/ui-egui/tests/it/objects.rs` |
| [ ] | Developer → Controls | Spin Button (Form Control) | `insert.spinButton` | Retain local feature; runtime pending | `crates/engine/src/tests/macros.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Developer → Controls | Scroll Bar (Form Control) | `insert.slider` | Retain local feature; runtime pending | `crates/engine/src/tests/objects.rs`, `crates/engine/src/tests/controls.rs` |
| [ ] | Developer → Controls | Properties | `control.format` | Retain local feature; runtime pending | `crates/engine/src/tests/controls.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Table Design → Properties | Table Name | `table.rename` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Table Design → Properties | Resize Table | `table.resize` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/table_resize_overlap.rs` |
| [ ] | Table Design → Tools | Summarize with PivotTable | `table.summarizePivot` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Table Design → Tools | Remove Duplicates | `table.removeDuplicates` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Table Design → Tools | Convert to Range | `table.convertToRange` | Retain local feature; runtime pending | `crates/engine/tests/it/command_sequence_fuzz.rs`, `crates/engine/tests/it/table_convert_to_range.rs` |
| [ ] | Table Design → Tools | Insert Slicer | `table.insertSlicer` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Table Design → Table Style Options | Header Row | `table.headerRow` | Retain local feature; runtime pending | `crates/ui-egui/tests/it/keyboard_shortcuts.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Table Design → Table Style Options | Total Row | `table.totalRow` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/tests/it/command_sequence_fuzz.rs` |
| [ ] | Table Design → Table Style Options | Banded Rows | `table.bandedRows` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/insert.rs` |
| [ ] | Table Design → Table Style Options | First Column | `table.firstColumn` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/insert.rs` |
| [ ] | Table Design → Table Style Options | Last Column | `table.lastColumn` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/insert.rs` |
| [ ] | Table Design → Table Style Options | Banded Columns | `table.bandedColumns` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/insert.rs` |
| [ ] | Table Design → Table Styles | Table Styles | `table.style` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs`, `crates/engine/src/cmd/insert.rs` |
| [ ] | Chart Design → Chart Layouts | Add Chart Element | `chart.addElement` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Chart Design → Chart Layouts | Quick Layout | `chart.quickLayout` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Chart Design → Chart Styles | Change Colors | `chart.changeColors` | Retain local feature; runtime pending | `crates/engine/tests/it/chart_scatter_series_x.rs`, `crates/engine/src/catalog.rs` |
| [ ] | Chart Design → Chart Styles | Chart Styles | `chart.set` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/objects.rs` |
| [ ] | Chart Design → Data | Switch Row/Column | `chart.switchRowColumn` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/chart_data.rs` |
| [ ] | Chart Design → Data | Select Data | `chart.selectData` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/chart_data.rs` |
| [ ] | Chart Design → Type | Change Chart Type | `chart.changeType` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Chart Design → Location | Move Chart | `chart.move` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Format → Current Selection | Format Selection | `chart.formatSelection` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/tests/chart_data.rs` |
| [ ] | Format → Shape Styles | Shape Fill | `chart.shapeFill` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | Format → Shape Styles | Shape Outline | `chart.shapeOutline` | Retain local feature; runtime pending | `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Analyze → Show | Field List | `pivot.fieldList` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Analyze → Data | Refresh | `pivot.refresh` | Retain local feature; runtime pending | `crates/engine/src/tests.rs`, `crates/engine/src/cmd/pivot/tests.rs` |
| [ ] | PivotTable Analyze → Data | Change Data Source | `pivot.changeSource` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Analyze → Calculations | Fields, Items & Sets | `pivot.calculatedField` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Design → Layout | Grand Totals | `pivot.grandTotals` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Design → Layout | Subtotals | `pivot.subtotals` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Design → Layout | Report Layout | `pivot.reportLayout` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Design → PivotTable Styles | PivotTable Styles | `pivot.style` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Analyze → Fields | Add Field | `pivot.addField` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Fields | Remove Field | `pivot.removeField` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Fields | Move Field | `pivot.moveField` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Active Field | Value Field Settings | `pivot.valueSettings` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Filter | Filter | `pivot.filter` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |
| [ ] | PivotTable Analyze → Sort | Sort | `pivot.sort` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Group | Group Field | `pivot.group` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Active Field | Collapse Field | `pivot.collapse` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/tests/it/pivot_header_spaces.rs` |
| [ ] | PivotTable Analyze → Actions | Clear All | `pivot.delete` | Retain local feature; runtime pending | `crates/engine/src/cmd/pivot/tests.rs`, `crates/engine/src/catalog.rs` |

### Sheets: UI-only command references beyond the catalog

These IDs are statically referenced in production UI sources; this list includes dispatch and routing IDs, not a claim that each is an independent public menu item. Exercise enabled routes, preserve explicit error/unsupported states, and gate external service/update/launcher actions.

| Done | UI action ID | Source reference |
| --- | --- | --- |
| [ ] | `ui.backstage` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.dialog` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.message.dismiss` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.notice` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.notice.dismiss` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.printSettings` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.printSubmit` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.pythonMode` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.quickAnalysis` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.ribbonTab` | `crates/ui-egui/src/app/keys.rs` |
| [ ] | `ui.search` | `crates/ui-egui/src/keytips/keytip_table/generated.rs` |
| [ ] | `ui.selectionMode` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.window.beginResize` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.window.close` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.window.maximize` | `crates/ui-egui/src/app/commands.rs` |
| [ ] | `ui.window.minimize` | `crates/ui-egui/src/app/commands.rs` |
