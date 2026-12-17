# Reader and Slides frozen-target applicability and UI acceptance

Prepared 16 December 2026. **Source reconciliation is not UI acceptance.** This checklist records the staged implementation boundary and tests available; no Cargo command, native run or screenshot capture was performed by this agent during this pass. Parent-owned combined compiler/test results must be recorded separately. Installed Polymath 1.0.2 is untouched.

## Executed selected regressions, 16 December

The [verified engine receipt](../testing/full-upstream-engine-acceptance.json) records **16 distinct Reader tests** and **47 distinct
Slides tests** from root's completed serial runs. Reader includes the embedded
update guard. Slides' 18 groups include 32 media tests, including the completed
H.264 high-depth/common conversion and audio-free Bink follow-ups, plus 15
editing/Find/transition, embedding, PPTX and insertion-policy tests. Actual names,
case receipt hashes and log hashes are retained; this supersedes earlier
source-only or 25-media-test checkpoints for these selected cases.

The broad native checklist below remains open beyond the scoped candidate
receipts. Headless tests do not certify every native menu, display hotplug,
signed playback or format. The latest complete host run12 passes **815 tests,
0 failures and 38 ignored** out of 853, in 620.00 seconds of execution and
701.04 seconds including the command's build phase. The
[host receipt](../testing/full-upstream-host-acceptance.json) records the actual
log/binary hashes and test workers. Historical 812/2/38 and earlier results,
including the Settings format and compact Slides theme corrections, are retained.
The [native receipt](../testing/full-upstream-native-acceptance.json) records
bounded routes separately. Optimized release/delivery remains pending.

## Scope and complete effects disposition

Reader: `c34c6c5a0bd86d466f9f814c14b4cfdaa55cd7e2` → `52ba155a1f29d9b241c1edd4cbdd86ec287a7c6e`.
Slides: `62b8306b698c32e449de443e35c8223c6b579365` → `d989c4616d13f48e693c22ba17d4c3a63fc51cd2`.

The unit of advancement is each complete final target tree, including fixes, reversions, deletions, formats and tests. It is not a selection of command additions or commit subjects. All changed paths are covered by these mutually exclusive disposition groups; counts come from `git diff --name-only BASE TARGET` in the preserved live repositories. Path counts measure source scope, not independent user features or accepted behavior.

| Final-target path group | Reader | Slides | Disposition in combined Mac app |
| --- | ---: | ---: | --- |
| `crates/ui-egui/**` | 175 | 229 | Target native UI and tests retained; host lifecycle, chrome, dialogs, scale, privacy and local feature overlays reconciled. Runtime verification pending. |
| `crates/automation/**`, `crates/mcp/**` | 37 | 8 | Target document operations retained. Combined bridge stays explicit opt-in; standalone agent discovery/startup is gated in embedded editors. |
| Other `crates/**` | 273 | 106 | Full target engine, import/export, render, text, media, security and supporting library changes retained, including internal fixes without new controls. Exercise through native workflows and relevant library fixtures. |
| `apps/**` | 40 | 27 | Target standalone hosts/CLI/web source retained in stage; their executable startup, web presenter and platform packaging are outside the combined Mac launch path. Reusable library behavior remains applicable. |
| `.github/**`, `packaging/**`, `xtask/**`, root Cargo/lock/toolchain/rustfmt/deny files and `.gitignore`/`.gitmodules` | 45 | 20 | Retained as target support where locally applicable; dependency paths adapted to canonical staged framework. Upstream release/nightly/install workflows are not executed or substituted for Polymath packaging. |
| All remaining paths | 36 | 18 | Root policy/docs/licenses/assets and support retained or reconciled against local policy. Reader's three `vendor/lopdf` parser changes are applicable runtime compatibility changes. Current AGENTS policy, original Polymath assets and attribution remain authoritative; upstream trademark artwork/promotional branding is not restored to the combined UI. |
| **Total changed paths** | **606** | **408** | Complete source boundary; not a claim of complete behavioral verification. |

Review evidence: `reader/resolution.json`, `slides/resolution.json`, each repo's `files.json` and `conflicts/` snapshots under this `_review` directory. Conflict decisions cover 37 Reader and 40 Slides paths; clean merges and host adapters were also inspected. Test/compile follow-up can change recorded file hashes and must be reflected in final evidence.

Explicit adaptations/exclusions:

- One host runtime: Reader/Slides reuse Polymath's installed runtime. Slides `new_in_host` explicitly skips standalone `embed::install`, while preserving fonts, binding and command catalog setup. Actual workspace switches call `activate_in_host(ctx)`.
- Host owns window title, tabs, menu, theme and 125% scale. Reader navigation remains in the bottom footer; the target standalone top/rail placement preference does not replace that host layout. Slides starts with narrow hidden thumbnails, hidden notes and presenter mode off; native controls can reveal them.
- Embedded editors do not start standalone agents or run their automatic updater loop. Target agent-related crate features/types remain where required by preferences/protocols; this is runtime gating, not a claim that all agent code is absent. Legitimate explicitly enabled combined control APIs remain.
- Standalone nightly self-isolation, install-location hints, launchers, update delivery, Linux/Windows/web host details and separate CLI/server entry points are not requirements to activate inside Polymath. Target source is preserved where compatible; none authorizes a server, download, install, network document transfer or second app identity on normal launch.
- Target filesystem/OCR/model-discovery code is not blanket authorization for background folder scans. Verify host-selected-folder boundaries and explicit model choices. Use already present fixtures/models; do not download models for this checklist.
- Local additions remain: Reader WebP export, interleave, date/page-number presets, deletion/stale-confirm safety, external-link handoff and read-only previews; Slides media-source/AAC handling, native fullscreen observation, host display enumeration and notes/sidebar preferences.

## Reader: changed effect families and reachability

These are acceptance groups over the full target delta. “Changed” includes bug fixes to existing tools; it does not imply every item is a newly introduced feature.

| Effect family | Concrete native route or command | Acceptance observation |
| --- | --- | --- |
| Safe page deletion and organize | Thumbnail context menu, Organize context/action controls and Delete/Backspace; page-delete command | Every entry opens confirmation, defaults to Cancel, identifies singular/plural pages. Cancel/Escape/Return are safe; selection/document/revision changes cannot delete a stale target. Confirm once, undo once; rejected edits preserve view and anchor. |
| Navigation, fullscreen, rulers and page boxes | Bottom navigation fullscreen control; `view.full_screen_with_menu_bar`, `view.rulers`; Preferences page-box visibility | Bottom toolbar remains at 125%; four-digit page field and zoom fit. macOS native fullscreen exit and Escape restore usable editor. F11 is deliberately not the Mac shortcut. Art/trim/bleed boxes rotate and remain opt-in. |
| Header/footer, watermark, background and Bates | All tools → Edit PDF → Header and footer (`edit.header_footer.update`); Bates numbering → `edit.bates_files`; retained date/page-number presets | Captions, preview, rotation presets and final buttons fit. Update preserves the selected existing mark and range. Multi-file Bates continues numbering in new copies, refuses collisions, preserves originals. |
| Optimize, printing and color/ink analysis | All tools → Audit space usage (`optimize.audit`); PDF Optimizer; Print/print-production tools | Audit actually opens; optimizer groups and controls fit. Test reverse pages persistence, image/form dimensions, overprint/spot conversion/ink rename correctness with target fixtures. No invented pass from UI opening alone. |
| Comments, attachments, forms and JavaScript/XFA | Comments panel/Attach file; attachment tabs; Forms field menu; document script/form actions | Copy/paste comments and fields, change marked text range, field tab order, focus and multiline preview. Embedded go-to links open the right attachment/page. Permission-gated export remains disabled when copying is forbidden. XFA/script results survive save/reopen. |
| Measurements | Measure tools: angle, radius, diameter, scale and saved groups | Typed real-world units, decimal separators, saved/grouped measurements and scrolling final actions work. Deletion/redaction/page removal drops affected group entries. Malformed/over-limit geometry is refused without partial edits. |
| OCR, compare and reading | OCR engine/language controls; Compare selected pages; reading-color preferences | Available local engines/languages are enumerated without unexpected downloads. Missing packs give an actionable error. Selected-page comparison and pending-page reading background are correct. |
| Text, images, crop, redaction, signing, accessibility and PDF compatibility | Edit text/image controls; crop → Set Page Boxes; Redact/Sanitize; Sign/certificate viewer; accessibility tools | Undo/focus survive tab switches and dialogs; image crop/opacity/placement survive reopen; unsupported operations fail explicitly. Verify actual redaction sanitization, signature validation and accessibility outcomes with library tests, not screenshots. |
| Retained local format/tools | Export WebP; Combine interleave; date/page-number presets; host office/video preview | New target layout exposes the existing additions, preserves originals, and keeps read-only previews read-only. |

Reader source anchors: `crates/engine/src/{catalog,commands}.rs`, `crates/ui-egui/src/commands/catalog.rs`, `chrome/view_rail.rs`, `editing.rs`, `dialogs/marks_ui.rs`, `dialogs/combine_ui/view.rs`. Target `view.rail.top`/`view.rail.in_rail` are standalone placement controls; host footer placement is intentional.

## Slides: changed effect families and reachability

The target replaces much of the native shell/catalog/widget implementation. Newly introduced catalog files are **not** evidence that all their commands are new functionality. Check existing workflows across the rewrite as well as new format fixes.

| Effect family | Concrete native route or command | Acceptance observation |
| --- | --- | --- |
| Host shell, ribbon and panes | Home ribbon, command palette, Preferences (`app.preferences`), Slides toggle; View → Notes/Ruler/Grid/Guides | One host chrome, 125% scale, restrained neutral theme, narrow sidebars. No duplicate title/menu. Typed interface-size edits commit intentionally; reset works. Notes/thumb choices persist through workspace switches. Empty deck and collapsed ribbon stay usable. |
| Open/save/close, dialogs and clipboard | File open/save/export; `app.openDialog`, `file.save`, `app.exportDialog`; native Edit menu and ribbon paste | Already-open decks focus their existing document. Pickers remain nonblocking and retain captured targets. Cancel/discard/save guard current document state. Paste into text, notes and shapes uses the right clipboard content and only one undo step. |
| Presentation and presenter | Slide Show ribbon → `show.start`/`show.presenter`; `show.end`; Cmd+Shift+Enter | Single screen keeps the presentation in one usable window. Hotplug query updates eligibility; unavailable native count falls back to target second-display detection. One input pass per frame, transition click finishes once, hidden slides/end screen/wheel/animations/media clocks remain correct. Escape and macOS native fullscreen exit end show without losing the deck. |
| Canvas, selection, guides, text and Find | Home → Find (`app.find`); View rulers/guides; shape/text editing, Shift-drag pictures | No click/keystroke duplication. Cancelled drags clear guides; selection reveals current slide. Find arrows target the correct pane. Text tabs, whole-word search, symbol bullets, inherited sizes and hyperlink contrast survive format/save round trips. |
| Pictures, fills, tables, charts and SmartArt | Insert → Pictures (`app.insertPictureDialog`); format panes; table/SmartArt galleries | EMF/WMF physical sizing, VML previews, GIF animation, gradient/group fills and alpha are correct. Shift-drag and table insertion/merge sizing preserve layout and undo. SmartArt identity, icon accessibility and chart titles/plot space remain valid. |
| Review, comparison, reuse and accessibility | Review → Compare (`app.compareDialog`); Home → Reuse Slides (`app.reuseSlidesDialog`); accessibility/spelling/thesaurus | Reuse/compare preserve selected target and formatting; spelling correction undo is isolated. Accessibility detects reading order, nondescription links, table headers and filename-only alt text; dialogs fit and expose actions. |
| Masters, notes, animation, media and export | View masters/Notes Page; Animation and Transitions ribbons; Insert Audio/Video; Export | Master/layout sizing and notes survive save. Hidden media, AAC/file-backed sources and animation triggers behave in show. Export rejects extension mismatches; PPTX/PDF/image/TXT and BOM/codepage outline import are checked with appropriate fixtures. |
| Target localization and automation | Language preference and existing opted-in combined bridge | Catalog labels and literal caller paths/labels remain correct. Normal launch does not start agents; direct commands respect permissions and structured errors. Standalone web presenter is outside Mac-host UI acceptance. |

Slides source anchors: `crates/ui-egui/src/app/catalog.rs`, `ribbon/{home,insert,view,slide_show,review}.rs`, `show/{ui,tests}.rs`, `app.rs`, `app/control.rs`, `state.rs`. Host `src/main.rs` uses `set_host_display_count`, `new_in_host`, `host_frame_input`, `activate_in_host(ctx)` and one `raw_input_hook`; mobile uses `has_open_dialogs`. Slides `ui_pass` and Reader app logic already observe native fullscreen; another host observation hook is not required.

## Focused tests available for serial execution

Commands below are proposed test invocations, **not execution evidence**. Parent chooses the host wrapper/environment so the canonical staged graph, catalog variables and existing shared target cache are used. Run one Cargo process with `CARGO_BUILD_JOBS=1`. The Reader integration target is `it`; Slides tests are library tests. Do not run standalone whole-workspace defaults.

| Package/target | Test filter (exact function suffix unless shown as a prefix) | Coverage |
| --- | --- | --- |
| `pdfcraft-ui-egui --test it` | `page_delete_ask` and `pages_delete_ask` (prefix filters) | Captured selection, undo, stale documents/revisions, invalid targets, cancellation, keyboard guarding and deletion entrances. |
| `pdfcraft-ui-egui --test it` | `editing::page_delete_confirmation_theme_capture` | Optional light/dark headless capture; set `PDFCRAFT_DELETE_SNAPSHOTS=/absolute/output/directory`. Produces `delete-pages-light.png` and `delete-pages-dark.png`. Inspect manually; rendering is not a native Mac window check. |
| `pdfcraft-ui-egui --lib` | `preset_restore_keeps_target_header_footer_update_selection` | Local preset overlay preserves target update metadata/range. |
| `pdfcraft-ui-egui --test it` | `bates_files::` | Sequential copies and output-name collision refusal. |
| `pdfcraft-ui-egui --test it` | `embedded_links::`, `show_boxes::`, `reading_colors::` | Embedded attachment destinations, opt-in/rotated boxes, pending-page reading background. |
| `pdfcraft-ui-egui --test it` | `view::escape_leaves_full_screen_entered_over_the_ocr_verify_screen`; `view::escape_leaves_full_screen_mid_transition_and_stops_the_display_time` | Target fullscreen layering, transitions and Escape. |
| `deckcraft-ui-egui --lib` | `app::embedded_host_tests::embedded_constructor_reuses_runtime_and_retains_host_defaults` | Reuses installed runtime; defaults and dialog query. |
| `deckcraft-ui-egui --lib` | `app::embedded_host_tests::embedded_display_query_observes_hotplug_and_native_exit_keeps_documents` | Dynamic display count and native show exit preserve documents. |
| `deckcraft-ui-egui --lib` | `show::tests::slideshow_navigation_advances_once_with_presenter_view`; `show::tests::a_click_during_a_transition_only_finishes_it`; `show::tests::remote_presenter_uses_the_audience_state_and_closes_with_the_show` | Single navigation delivery, transition completion and presenter lifecycle. |
| `deckcraft-ui-egui --lib` | `show::tests::cutting_a_transition_starts_the_deferred_entrance_and_media_clock` | Transition/animation/media-clock ordering. |
| `deckcraft-ui-egui --lib` | `dialogs::theme_colors_tests::save_applies_the_name_and_one_colour`; `canvas::guides_tests::turn_guides_on_drag_one_and_drop_it_off_the_slide` | Representative target dialog and canvas interactions. |

Additional suites exist in Reader engine measurement-group/redaction/organize/edit/OCR/sign tests and Slides `host_save_tests`, `dialogs/closing.rs`, `canvas/find/tests.rs`, engine/PPTX/render/text/media crates. Select cases for the fixtures actually exercised; do not infer the complete formats are accepted from the UI regression subset. Parent must record actual compiled test names/counts and results, particularly if framework adapters change signatures.

## Native acceptance and evidence still required

- Launch a staged candidate using the parent's normal native verification path; do not overwrite the installed app for exploration. Check normal launch has no new server/listener/agent/update activity. Then, separately, verify the explicitly enabled combined bridge.
- At 125% in both light and dark themes, capture Reader bottom controls, plural deletion confirmation, header/footer Update and optimizer; Slides Home/ribbon/panes, a representative form dialog and running slideshow. Use contributor-original or approved fixtures only. Inspect narrow windows, sidebar widths, clipped labels, scroll-to-final-actions, contrast and focus rings.
- Run keyboard and pointer routes, modal Escape/Return, macOS menu actions, full-screen green-button exit, workspace switching and dirty-document close/save/cancel. Repeat with multiple open documents and a delayed operation so identity preservation is exercised.
- Test one display and real second-display connect/disconnect. A simulated count unit test does not verify native window placement, hotplug timing or presenter focus. Confirm narration/media/slide input remains single-delivery.
- Save/reopen applicable format fixtures and inspect semantic results (page content, undo, media, forms, signatures, redaction and accessibility), not only successful notifications. Retained local WebP/interleave/date/page-number/AAC tests belong in this gate.
- Record candidate revision/source hashes, actual test commands/results, screenshot paths and outstanding failures in the parent's final acceptance report. Until these checks run, this document is an applicability and verification plan only.

## Source/API follow-up and current compile evidence

The parent-owned staged combined `cargo check` passed in `_review/check-all-4.log`. This verifies the selected combined dependency graph; the standalone editors, library test targets, native rendering and real display behavior are not certified by that pass. Parent-owned test compilation/execution is ongoing; no test-run result is inferred here.

Later source follow-ups retain file-backed media through the guarded seekable `Source` probe, enable `craft-audio/decode-native` for native Opus streaming, and preserve AAC/Symphonia playback. Slides now carries explicit empty text-effect lists and hidden/deleted chart axis and legend state through its model, inheritance and PPTX rebuild; native render respects hidden category labels and deleted legend entries without shifting their style indices. The compiler adapters also cover dropped-file browser handles, pager automation keys and target hosted close prompts.

Reader non-text adapters now use `pending_pick`, structured collection selection events and `RowPreview::None`; target pager keys; hosted save prompts; ordered multi-input legacy settings migration; stable displayed OCR word keys with a single-word range; an Audit footer button that keeps the optimizer open; and the default Windows vector print route. The parent owns Reader text-editor caret-affinity/replacement/transform API reconciliation. These are concrete source adaptations, not additional native acceptance evidence.

Additional proposed tests (not executed by this agent):

- `deckcraft-media --test it file_source::`: existing >512 MiB sparse file probe/seek, retained-file identity and damaged-table cases, plus new `prefixed_damaged_mp4_is_rejected_before_the_seekable_audio_probe` for junk/ID3 prefixes across file and embedded sources.
- `deckcraft-media --test it decode::aac_m4a_and_adts` and `decode::ogg_opus`: retained codecs.
- `deckcraft-pptx --lib target_format_regressions`: `explicit_empty_run_effects_survive_conversion_and_block_inheritance` and `chart_hidden_axes_and_deleted_legend_survive_edit_and_rebuild`.
- Existing Slides render legend-entry color test now also checks that a deleted entry does not draw its colored label; run it with the parent-selected render package test setup.
- Reader `--test it legacy_settings::` and existing OCR/optimizer/close/print suites cover the migrated non-text workflows. Native application checks remain required for actual menu/focus behavior.

## Updated native QA routes (prepared, not executed)

Staged `polymath/tests/upstream_december_native.py` now calls `full_target_ui_routes.py` after the existing Find/Page Setup checks. The added owned-fixture cases exercise Reader rulers, Cancel-default Enter on deletion, explicit confirmation plus one Undo, Audit, repeated workspace activation, Slides 125% state, Notes/Ruler/Find command routes, and Undo/Redo after parking the edited deck. Light/dark multilingual shell and dialog captures are saved for manual font/layout review. The target hosted-dialog list replaces the removed single `dialog` inspection field. Input is app-injected or a command handler; this is not proof of physical ribbon/menu input.

Staged `tests/slideshow_escape_native.py` retains physical Escape and End Show cases and adds native AX fullscreen exit on the owned foreground audience window. After an exit action, it still performs observation only: no activate/raise/unminimize/capture operation can repair the result. Actual AX window fullscreen/minimized/visibility state and retained deck/source checks establish restoration; the removed `ui.inspect.nativeFullscreen` field is no longer required. Second-display/hotplug acceptance remains a real-hardware gate.

`tests/media_player_native.py` retains synthetic silent playback, sustained frame progress and forward/back seek checks. The December and media runners now explicitly reject installed `/Applications` binaries, matching the slideshow runner. All three use explicitly selected candidate executables, disposable state and owned process cleanup; optional media inputs are cloned and source hashes checked.

Once the parent has built and signed the intended candidate, use its absolute executable path:

```sh
POLYMATH_QA_BINARY=/absolute/candidate/polymath POLYMATH_QA_OCR_HELPER=/absolute/existing/mobile-native-helper python3 tests/upstream_december_native.py
POLYMATH_QA_BINARY=/absolute/candidate/polymath python3 tests/slideshow_escape_native.py
python3 tests/media_player_native.py --binary /absolute/candidate/polymath
```

The slideshow script compiles its native helper unless an exactly matching `POLYMATH_QA_HELPER` is supplied; the media script generates an owned fixture using local FFmpeg. These commands have not been run in this preparation task. Only Python AST parsing and the generated PDF fixture structure were checked; no app launch, helper build, global input, model fetch or native acceptance is claimed.
