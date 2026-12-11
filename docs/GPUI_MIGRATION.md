# GPUI Migration Plan

## Current installation — 2026-11-17

Use `open "/Applications/Polymath GPUI.app"` for GPUI and
`open /Applications/Polymath.app` for egui. The existing builds were moved into
Applications and named **Polymath GPUI** and **Polymath**; duplicate preview
bundles were removed. This did not complete migration parity or rebuild the DMG.
See [installation validation](VALIDATION.md#two-installed-applications--2026-11-17).
Dated checkpoints below retain their original paths, hashes and process IDs as
historical evidence; they are not current launch instructions.

## Objective and release boundary

Replace Polymath's egui frontend with a native GPUI frontend while retaining its local document engines, supported file formats, editing behavior, native helpers, and saved work. **Current priority: reproduce the existing egui UI elements, layouts, controls, and behavior in GPUI first. Design improvements come after this base is complete.** This supersedes the earlier permission to improve layouts during migration. Use original source and matched screenshots as the baseline. Apply the six design skills to identify omissions, clipping, focus and spacing regressions; do not introduce a new visual direction or replace original controls with simplified substitutes.

The migration starts in the independent `gpui-app/` package. The existing executable, installed application, installer, sibling checkouts, and uncommitted changes remain available throughout the work. A launcher tile or a placeholder screen is not feature parity. An unsupported action must explain its availability honestly and must not claim to have edited, saved, played, or exported anything.

This plan records the inspected source on 11 November 2026. Existing documentation sometimes describes an earlier release; executable source and behavior on fixtures decide parity. In particular, there are ten `Workspace` variants in `src/workspace.rs`; Music and Archives route through Reader rather than being additional independent engines.

## First implementation and responsibilities

Parallel work starts with four bounded owners:

| Owner | Files and responsibility | Completion evidence |
| --- | --- | --- |
| GPUI foundation | `gpui-app/Cargo.toml`, lockfile, startup/bootstrap | Pinned dependency, native window builds and runs on this Mac |
| Host integration | `gpui-app/src/shell.rs`, application composition and launch tooling | Real Open flow, native window, tab navigation and visible errors |
| Design components | Shared GPUI theme and component modules | Light/dark, 125% scale, narrow layouts, keyboard/focus review |
| Migration inventory | This plan and `gpui-app/src/documents.rs` | Renderer-free bounded loading and tab lifecycle with focused tests |

Only one agent runs Cargo at a time, with `CARGO_BUILD_JOBS=1`, using the shared `../reader/target` cache. Agents exchange ownership before running builds. They do not independently edit shared manifests, the same UI module, or the installed bundle.

The first useful vertical slice is **Home → native Open → read-only text or raster image → switch/close retained tabs**. Text and raster loading run outside the UI thread. UTF-8, UTF-8 BOM and UTF-16 BOM decoding and the existing 16 MiB text limit are retained. Markdown/CSV/SVG initially shown as source are explicitly partial previews, not their completed formatted views. Raster pixels are decoded from a bounded snapshot without importing them into the Images catalog. PDF follows through the existing engine façade.

### Initial foundation evidence (historical)

- `gpui-app/src/documents.rs` implements off-thread-compatible `PreparedDocument::load`, shared text storage, bounded reads, file-family classification, stable tab identifiers, canonical-path deduplication, failure-preserving insertion, and a dirty-close gate.
- Raster preview decodes PNG, JPEG, WebP, GIF and BMP once on the worker, applies EXIF orientation, and returns renderer-independent RGBA pixels with original dimensions. Actual encoded reads are capped at 256 MiB; accepted images are capped at 32 megapixels, 32,768 pixels per side, and 128 MiB of declared decoder output. The decoder receives a best-effort 128 MiB allocation limit; this is not a whole-process RSS guarantee. Previews are reduced to a 2,400-pixel longest edge before orientation. GIF previews show the first frame; animation, RAW/TIFF support and full color-profile parity remain pending.
- Twelve focused tests pass: ten document regressions cover BOM decoding, malformed/binary rejection, oversized input, failed-open state preservation, tab identity/lifecycle, inactive dirty-tab protection, a real JPEG EXIF rotation, transparent PNG downsampling with source preservation, and oversized/corrupt image rejection; two bootstrap tests cover bounded window sizing.
- The GPUI shell builds and runs with actual native file opening, retained tabs/scroll positions, virtualized source lines and outline, decoded image upload, whole-document copy, Home and isolated appearance preferences. Shared components preserve light/dark colors and 125% scale. The dependency graph contains no egui or eframe.
- Native screenshot checks caught a missing font backend despite successful compilation. GPUI now explicitly enables both `font-kit` and `runtime_shaders`; local OCR checks visible application text. Image clipping was corrected by painting into the canvas's actual allocated bounds, with a pixel-based fit regression.
- **Native-verified on 11 November:** ten screenshot/OCR cases pass for Home, Appearance, source and images in light/dark, plus narrow Home/source. Four real keyboard transitions pass: Settings, return to Reader, close active tab and Home. Source fixtures remain byte-identical and all test-owned processes exit. Screenshots were visually inspected. Evidence: `gpui-app/artifacts/native-qa-20261111-182435/report.json`; binary SHA-256 `50f2e07ca48b1ac3893a6d878d3460f4eb7fd2b2676cbb438e96b40ed21b7ca2`. This verifies the initial read-only slice, not whole-app parity.
- A separate ad-hoc signed preview bundle is produced by `gpui-app/preview.sh bundle`. Signature verification and a packaged-app Home screenshot/OCR smoke check pass. The existing application’s `./packaging/verify.sh quick` also passes, with its pre-existing optional CJK-font warning. Receipt: `gpui-app/artifacts/validation-20261111.json`. This is development packaging, not the full application release gate.
- The editing engines, full Reader parity, native service integration, production packaging, and cutover remain pending until their gates below pass.

## Architecture and dependency boundaries

The current `src/main.rs::Polymath` owns `PdfCraftApp`, `WordApp`, `SheetApp`, `SlideApp`, and `LightcraftApp`. Those are egui frontends, not suitable backend dependencies for GPUI. Replace them with retained engine sessions and GPUI view adapters. Keep application state independent of which screen is visible; use stable document IDs rather than view lifetime or list position as identity.

| Existing backend | Reusable entry points | GPUI adapter work |
| --- | --- | --- |
| `../reader/crates/engine` | `Session::new/open/get`, `Document.info`, `Document.renderer`, edit/save APIs | Viewport/page virtualization, RGBA upload, PDF input/hit testing, selection and tool UI |
| `../writer/crates/engine` | `Session::new/run`, command registry, `io::open_path/save_bytes`, reexported layout/render | Text composition/IME, caret/selection, canvas and ribbon; one retained session per Writer tab |
| `../sheets/crates/engine` | `Session::new/execute`, document collection and formula model | Virtualized grid, formula editor, selection, cell editing and charts |
| `../slides/crates/engine` | `Session::new/execute`, `cmd::file::open_presentation/save_bytes` | Slide canvas, shape handles, text editing, thumbnails, notes and presentation window |
| `../lightcraft/crates/engine` | `Session::new/execute`, command catalog, interaction/undo APIs | Catalog, image viewport, adjustment inspectors, masks and gestures |

Useful renderer-free host modules already exist: `src/office_preview.rs`, `src/video_pipeline.rs`, `src/compress_engine.rs`, `src/audio.rs`, and `src/media_queue.rs`. Audit dependencies and service requirements before moving them into a shared host-services crate. `office_preview::pdf_bytes` opens isolated Writer/Sheets/Slides sessions and returns a PDF without changing the original file. Reuse that behavior.

Other apparent data modules are coupled to egui: `src/storage.rs` serializes several `*_ui_egui::UiState` types; `src/reader_memory.rs` takes `PdfCraftApp`; `src/local_folders.rs` uses `egui::Context` notifications. Extract serializable preferences and callbacks rather than pulling egui into the GPUI graph. Likewise `src/workspace.rs` mixes routing with egui colors/icons. Keep routing and semantic theme values independent of either framework.

Document parsers, renders, file scans, exports, speech generation, and other blocking work run on bounded workers. Deliver results with request/document generation IDs so closed tabs and superseded requests cannot receive stale data. Repaint notification belongs to the frontend adapter. GPU texture resources belong to a view/cache; undo history belongs to the engine session. Closing a view must not implicitly destroy another workspace's document.

## Feature parity inventory

All rows require implementation and validation in GPUI. Existing engine reuse reduces backend work but does not establish frontend parity.

| Surface | Current implementation and capability | GPUI completion gate |
| --- | --- | --- |
| Home/library | `src/home.rs`, `home_view.rs`, `local_folders.rs`: actual recents, chosen folders, search/type filters, responsive launchers | Open/drop real files, bounded nonrecursive scans, no invented content, keyboard navigation, empty/error/loading states |
| Shell/navigation | `src/main.rs`, `workspace.rs`, `theme_button.rs`, `ui_kit.rs`: global bar, workspace actions, 125% scale, theme | Shared components, resize without clipped actions, retained workspace state, light/dark screenshots |
| Reader sessions | `src/reader_tabs.rs`, `reader_memory.rs`: mixed-format tabs, lazy restored previews, favorites and reading position | Open/switch/close each kind, restore saved paths/positions, clear missing-file states, no source mutations |
| PDFs | `../reader/crates/ui-egui`, `../reader/crates/engine`: pages, selection/find/copy, links, outlines, forms, password handling | Virtualized rendering and correct coordinates at zoom/rotation; password/error flow; page/text/links parity |
| PDF Tools | Reader UI tool catalog plus shared engine session | Catalog-driven controls, command availability, edit/undo/save/reopen, forms, signatures, redaction, OCR, organization and export |
| Office previews | `src/office_preview.rs`: isolated DOC/Word, workbook and presentation to in-memory PDF | Preview all currently supported families; file hashes unchanged; Edit opens original; presentation start/current-slide handoff |
| Source/Markdown/table/SVG | `src/source_view.rs`: bounded decode, syntax, line numbers, find/copy, outline, formatted Markdown, CSV/TSV tables, SVG | Initial source view is partial; complete formatted/structured modes, selection, search, scrolling and read-aloud extraction |
| Image preview | `src/image_view.rs`, Lightcraft codecs: EXIF orientation, RAW embedded previews, 2400-pixel preview edge | Worker decode, size bounds, orientation, fit/pointer-anchored zoom/pan/full screen; viewing never imports |
| Audio/video Reader | `src/media_view.rs`, `audio.rs`, `media_queue.rs`, `deckcraft-media`: playback, transport, sorting, metadata, queue, full screen | Frame upload and audio clock, seek/volume/keys, next-track, pause when leaving Reader, file-backed media streaming without the former 512 MiB opening cap |
| Archives | `src/archive_view.rs`: ZIP/RAR/7z list/extract via local bsdtar | Worker list, selected extraction, native destination picker, traversal/link/glob/duplicate exclusions, no original mutation |
| Writer | `../writer/crates/ui-egui`; `src/editor_tabs.rs`: canvas, selection, commands, formats, multiple retained sessions | IME/typing/navigation/formatting, layout fidelity, undo across tabs, Save/Save As/export/reopen |
| Sheets | `../sheets/crates/ui-egui`: grid/formula bar, multiple workbooks, commands | Formula/cell edit, scrolling/freeze/selection, formats/charts/print/export; macro/template originals still require Save As |
| Slides | `../slides/crates/ui-egui`: canvas, rail, notes, shape/text editing, slideshow | Manipulation and text input, inherited text style fidelity, F5/Shift-F5/Esc, save/PDF/PPTX reopen |
| Images editor | `../lightcraft/crates/ui-egui`: catalog, nondestructive adjustments, export | Preserve original paths/library, adjustment/undo/mask controls, color fidelity, output checks |
| Video Studio | `src/video_editor.rs`, `video_pipeline.rs`, `video_preview.rs`: clips/audio lanes, trim/split/order, transitions, text, preview/export | Extract timeline state from egui, frame/time hit testing, cancellation/progress, inspect resulting MP4/M4A |
| Whiteboard | `src/whiteboard.rs`: board library, ink/shapes, multi-select/transforms, embedded images, autosave and PNG/SVG | Separate model/history/geometry from egui, reproduce gestures and export, reopen existing boards without data loss |
| Compress | `src/compress_view.rs`, `compress_engine.rs`: batch presets, cancellation, smaller-copy publication | Real progress/errors, no overwrites, only publish smaller successful result, preserve signed-file refusal |
| Settings | `src/settings.rs`, `storage.rs`: Appearance, Voice, Shortcuts, Files/privacy | Persistent settings, reduced motion, selected-folder removal, bounded responsive forms and accessible controls |
| Dictation | `src/voice.rs`, `global_dictation.rs`, bundled recorder/Whisper/Swift helper | Native prompts, focus-aware insertion, language settings, temporary-file removal, hold/release/cancel and shutdown |
| Read aloud/cloned voices | `src/voice.rs`, `voicebox.rs`, `packaging/PolymathReadAloud.swift`, `PolymathPocketSpeech.swift`, `PolymathVoicebox.swift` | Preserve voice/model selection and offline caches, local streaming, Stop, PDF/source selection, helper supervision and global HUD |
| Clipboard history | `src/clipboard_history.rs`, `packaging/PolymathClipboard.swift`, global helper | Saved settings, capture/pin/image persistence, synthetic-pasteboard tests, shortcut and process cleanup |
| Ask Polymath | `src/ai.rs`, `packaging/PolymathAI.swift` | User-triggered bounded stdin request, local response/cancel/errors, no server or prompt persistence |
| Native host | `src/macos_window.rs`, `file_dialogs.rs`, `print.rs`, `services.rs`, `crates/macos-reopen` | Finder/Open events, native menus/dialogs/print, hide/reopen/Spaces, global shortcuts and explicit Quit |
| Agent control | `src/control.rs`, `automation.rs`, `packaging/agent_bridge.py` | Opt-in authenticated loopback only, UI-thread mutation routing, same discover/inspect/action semantics, lifecycle and endpoint cleanup |
| Distribution | `packaging/{bundle.sh,build-dmg.sh,plist.py,verify.sh}`, `ATTRIBUTION.md` | Isolated signed GPUI candidate, helper/resources/licenses intact, verified installer and full acceptance before cutover |

## Rollout sequence and exit gates

### 1. Native foundation and design system

Pin GPUI, isolate its package/lockfile, build a native window, and implement typography, spacing, semantic colors, buttons, fields, tabs, toolbar groups, dialogs, menus, tooltips, scroll areas, and empty/error states. Use existing Inter/icon resources and attribution. Reuse interaction principles from the six repository design skills; web-specific code is not a GPUI dependency.

Gate: run and inspect light/dark at 125% and narrow/normal/wide windows; keyboard focus and native Open work. Demonstrate one actual dense screen—Reader tabs and contextual controls or Settings—not only a welcome window. Record component/layout changes needed to iterate that screen. The migration should reduce per-screen bespoke code.

### 2. Read-only Reader vertical slices

Ship bounded text/raster previews first, followed by PDF engine rendering, office-to-PDF previews, Markdown/tables/SVG, media and archives. Add actual recents, chosen-folder discovery, restoration, favorites and reading positions as their underlying viewers land. Keep unsupported formats/actions visibly unavailable.

Gate: each existing Reader format has fixture coverage, error cases and source-file hash checks; large lists/pages are virtualized; tab switch and close do not leak textures/workers. Verify the implemented image decoded-pixel caps and add a PDF render-pool budget before admitting arbitrary PDFs. The view consumes prepared image pixels rather than reopening the path and bypassing those limits.

### 3. Engine sessions and editing workspaces

Implement a common command adapter and retained session registry. Then port Writer, Sheets, Slides and Images as independent workstreams after the input, canvas and component contracts stabilize. PDF Tools reuses the same PDF session as Reader. Each engine retains its native undo/redo and format logic; do not create a second competing editor model in GPUI.

Gate per workspace: open fixture → edit → undo/redo → switch away/back → save a separate copy → reopen → compare structure/render. Cover multiple dirty tabs, clipboard and IME, failed saves, cancellation, and inactive-workspace dirty protection. Screenshots alone do not establish editing parity.

### 4. Custom canvases and utilities

Extract Whiteboard's model, geometry, persistence and history from `src/whiteboard.rs`; implement GPUI painting and hit testing against that shared model. Port Video timeline interactions while retaining FFmpeg jobs, then Compress, archive extraction, and utility panels. The Video preview/export timeline must use identical time semantics.

Gate: real pointer/keyboard gestures, transform/undo, existing board reopen, output image/video inspection, export cancellation, collision-safe output naming and unchanged sources. Whiteboard retains its documented object/stroke/image limits and must not overwrite unreadable saved boards.

### 5. Native services, persistence and automation

Connect the existing Swift/native helper protocols through GPUI-independent service adapters. Port focus-aware dictation and keyboard shortcuts only when the new editor input targets exist. Keep background processes owned by one application instance. Version any preference migration; read old settings without destructively rewriting the stable app's state during preview testing.

Gate: native prompts, menu shortcuts, Finder open, hide/Dock reopen, unsaved-close/cancel/quit, print, helper exit during startup/playback/export, and loopback-authentication tests. A normal launch opens no control listener. Speech/documents remain local; no privacy settings are modified.

### 6. Full acceptance and cutover

Run parity fixtures and native interactions across every row above, record screenshots and timing/memory results against the existing build on the same Mac, and resolve regressions. Produce a separately named signed candidate and verified DMG. Keep the installed egui app until the GPUI candidate passes the complete gate. Only then change the default executable/package; preserve a known-good installer for rollback.

## Validation and data protection

- Build one Cargo job at a time and retain the shared cache. Legacy `./packaging/verify.sh quick` validates existing app changes; the independent GPUI manifest requires its own formatting/check/test/build invocation. GPUI launch success cannot be inferred from an egui smoke test.
- Use fixture copies and synthetic clipboard/audio inputs. Do not mutate private documents, scan unselected folders, upload speech, or replace existing voice models during the UI migration.
- Add focused tests at the boundary that can fail: decoding/limits, routing, dirty-tab lifecycle, stale worker response handling, command dispatch, persistence compatibility, safe extraction, and output publication. Reuse engine tests for engine behavior rather than duplicating them as UI mocks.
- Add native GPUI interaction coverage and screenshots for Home, Settings, every Reader kind, each editor, full-screen modes and modal/error states. Verify scrolling, keyboard focus, text selection, accessibility/IME, reduced motion and 125% scale. Existing browser automation cannot certify a native GPUI renderer.
- Preserve unsaved sessions and undo history through workspace switches. Close/Quit checks all engines and incomplete editors, not only the visible tab. Save failure keeps the dirty session; Cancel keeps the app open. Explicit discard is the only bypass.
- Never mark a feature complete because it has a navigation entry. Track **planned**, **implemented**, **build-tested**, and **native-verified** separately, with artifacts and known limitations.

## Rollback

During development, save work and quit Polymath GPUI, then run `open /Applications/Polymath.app` to return to egui. No installer replacement or state-format overwrite is required. Before eventual cutover, retain the prior signed app/DMG and a local copy of the preferences schema being migrated. A failed candidate does not delete old models, documents, images libraries, boards, or caches. Rollback restores the previous executable and compatible preferences; user-created documents remain in place.

## Feature and design reference gate

The existing native UI is the visual, feature and workflow source of truth. Match its UI elements and layout before beginning design improvements. Reference captures are in `gpui-app/artifacts/legacy-baseline-20261111-191110/` (synthetic files, private preferences disabled), with existing wider coverage in `target/native-qa/`. Each replacement requires matched viewport/theme/scale, inspection of original and GPUI screenshots, working original controls, keyboard and document workflows, and recorded remaining differences. Successful engine tests do not establish visual parity.

The earlier original-parity checkpoint on 11 November contains **99 passing tests** (`gpui-app/artifacts/original-parity-tests-2.log`) and a successful build (`original-parity-build.log`, binary SHA-256 `4663a322eb9051af809487ef61186b065b3cc57d4d7749ea3a76aa1e3e105b4f`). It includes PDF field placement/properties/all tabs and form data import/export, a post-save PDF sizing fix, original Images retouch/history and catalog autosave, Whiteboard popup input containment, Writer equation/header/ribbon fixes and tab stops, and Slides Presenter/Review/comments/links and original playback shortcuts. A shared TextInput focus-handle correction registers fields as Tab stops. Presenter initial snapshot reading and closing are deferred; native testing below found that creation also needs full deferral outside the SlideShow update. That source fix awaits the next gate. These new controls require their native acceptance; passing engine tests alone does not establish UI parity.

Native evidence is scoped to each recorded binary:

- `slides-presenter-native-20261111-221235/report.json`: 99-test binary aborts on starting Presenter because native window creation immediately renders the child while SlideShow is borrowed for update. Owned process stopped; full window creation is deferred in later source. Presenter is not native-accepted; do not enable cutover with this defect.

- `slides-dialog-native-20261111-221053/report.json`: 99-test binary passes original setup options, custom-show native Tab traversal, retained invalid input, corrected Create, saved PPTX settings/custom-show data, and browsed playback. Both PIDs stopped; dialog captures inspected. Inspection of the narrow dark capture exposed overlapping Home ribbon groups; an intrinsic-width scrolling fix is in later source, and narrow ribbon acceptance remains open.

- `images-workspace-native-20261111-220049/report.json`: 91-test binary passes first-photo B&W/save, second import preserving prior edits, private catalog restart retaining both photos, and explicit opening of an existing photo without duplication. All three owned PIDs stopped, dark library capture inspected by module owner, source images unchanged. Retouch/autosave is built in the 99-test binary and awaits native acceptance.

- `writer-pages-native-20261111-215820/report.json`: 91-test binary passes native Page Down/Up across three pages, One Page/Multiple Pages/Page Width state, ruler toggles, gridlines, unchanged source, and dark narrow layout. Captures inspected by module owner; earlier OCR failures are historical.
- `whiteboard-native-20261111-215330/report.json`: retained-state inspection disproves the earlier focus hypothesis. Export's popup click also reached the drawing canvas, increasing object count from one to two; CmdZ correctly removed the extra object, and toolbar Undo removed the original. Popup input containment is built in the 99-test binary; native acceptance must verify export preserves IDs/history and CmdZ removes the original.

- `pdf-optimize-native-20261111-215205/report.json`: 91-test binary passes 17 checks covering Reduce/Advanced saved copies with two pages and text, default metadata preservation and selected removal, unchanged original PDF, space audit/four tabs, and dark 640px dialog. Captures inspected by module owner. A separate underlying PDF canvas defect (blank page/0% after saving) remains open; the successful copy-only output checks do not establish canvas acceptance.

- `combine-native-20261111-213625/report.json`: 86-test binary passes no-document Tools, native Add Files, generated dirty PDF tab, three-page Save Copy with expected page order/text, unchanged sources, and narrow dark landing. Captures inspected. Sidebar/card spacing adjustments await rebuild.
- `source-preview-native-20261111-213813/report.json`: 86-test binary passes SVG source plus raster preview (including colored pixels) and CSV headers/content at wide light and narrow dark sizes. Captures inspected; all source hashes unchanged. This does not establish scroll-interaction acceptance.
- `images-native-20261111/pass-214300/report.json`: 86-test binary passes original import picker, decoded thumbnail/detail, inspector keyboard entry, B&W PNG export (640×480, mean RGB 93/93/93), menu Undo, and a second export restoring source RGB 48/96/144. Original source hash unchanged; light and narrow dark captures inspected by module owner; filmstrip/footer bounds verified. The later 220049 native catalog run above verifies retained catalog behavior.

- `editor-native-20261111-210341/report.json`: binary recorded in that report passes Writer native typing, undo/redo, Save As, DOCX contents, AutoSave after an explicitly saved session, reopened-file preservation until CmdS, current-path Save, dark reopen and narrow reopen.
- `slides-native-20261111-203613/report.json`: native Slides canvas typing, undo/redo, Draw/Design/palette controls, Save As, PPTX content checks, dark reopen and narrow reopen pass.
- `slides-native-20261111-210030/report.json`: the binary recorded in that report passes native canvas editing and undo/redo, Draw/Design controls, two-line Notes entry with Return and commit on blur, saved PPTX notes/content, dark reopen and narrow reopen.
- `parity-native-20261111-210924/report.json`: binary recorded in that report passes password input visibility, wrong-password error, masked native entry, and correct-password unlock. Visually inspected; a field wrapper to preserve the card's bottom padding is included in the 86-test binary.
- `slides-show-native-20261111-211007/report.json`: reading mode and full-screen playback pass native next/previous, end screen, black-screen toggle, Escape/return to editor, hidden placeholder prompts, and unchanged authored document checks. Full-screen capture inspected. Presenter window, transition compositing and embedded media remain open; rehearsal is built in the 86-test binary but lacks native acceptance.
- `parity-native-20261111-205847/report.json`: PDF Organize controls, native insert/undo/redo and Save Copy produce 3/2/3-page PDFs; thumbnail and narrow dark Tools checks pass. The following password case failed because its single-line field was visually clipped. The later 210924 run above verifies the shared minimum-height fix and password workflow. A separate test-only app bundle stabilized window activation for this run.
- `foundation-native-20261111-202210/report.json`: source preview, Reader recent-files landing, narrow dark Reader landing and narrow Home pass.
- `sheets-native-20261111-203208/report.json`: 17 native/model assertions pass for cell input, undo/redo, formulas, bold, freeze, Save As, reopen and current-path Save. Final narrow screenshot assertion failed because OCR read “100%” as “100/.”; the screenshot is within bounds. The test now checks engine zoom. The recorded top-level binary hash is the launch checkpoint; a concurrent build may have changed the executable before later launches. Future process entries record individual executable hashes, and builds are serialized with full native suites.
- `whiteboard-native-20261111-210156/report.json`: rectangle drawing and SVG geometry/export pass; CmdZ after the Save panel still fails. A later native diagnostic (`whiteboard-keys-20261111-211503`) confirms canvas CmdZ, CmdShiftZ and toolbar Undo work before any picker. Later retained-state inspection in the 215330 run identifies popup click-through instead of focus loss; the containment fix awaits rebuild.
- `sheets-objects-native-20261111-210631/report.json`: 13 native assertions pass for chart insertion, pen drawing, undo/redo for both objects, Save As, dark reopen and narrow reopen. Screenshots show chart/ink within the grid above the tabs/footer.
- `images-native-20261111/pass-212031`: the dedicated-worker binary survives native import and renders the decoded blue thumbnail/detail preview; captures inspected by the module owner. That attempt stopped because foreground/pointer guards refused subsequent input. Six owned retry processes stopped and sources remained unchanged; the later 214300 run above completes export acceptance.
- `writer-pages-native-20261111-212532`: the new multi-page canvas launches with the first of three pages and rulers visible. The next pointer input was safely refused after foreground loss, so interaction acceptance remains open.
- An earlier Images native import exposed a missing media decoder in retained/worker sessions. All session constructors subsequently adopted the original native file loader; preview/export pixel regressions now pass. The shared button helper also omitted an empty label child that caused extra blank space in icon controls. The subsequent native retry crashed inside Naga shader validation on a GCD worker's small stack (`images-native-20261111/pass-211213/crash-summary.json`). A retained two-thread pool with explicit stacks was subsequently built and the 214300 native export/undo gate above passes.
- Utility artifacts under `utilities-native-20261111-192700/{video-audio-retry,video-export-final}` verify audio play/pause, Voice controls, Clipboard list/detail filtering and preview, and a 7.4-second video export with a 0.6-second dissolve and visible title. Inspector tab scroll restoration is fixed in source and awaits native confirmation.

Home, PDF chrome, editor ribbons, media controls and utilities are being checked against the original references. Native acceptance now covers Images adjustment/export/undo, Sheets chart/ink persistence, and fixed CSV/SVG rendering. The retained Images catalog and retouch/autosave workflows now have scoped native acceptance; CSV scroll interactions remain unverified. Slides multiline Notes passed the latest native gate. Whiteboard still needs its remaining native controls checked. Slides presentation modes and several ribbons, advanced PDF workflows, and complete visual parity remain unfinished. No installer cutover has occurred.

### Original-control checkpoint (11 November, 22:30)

The user priority is original egui controls, layout and behavior before improvements. The installed/default app is unchanged.

- `whiteboard-native-20261111-221921/report.json` (99-test binary `4663a322`): export preserves object IDs/history; native undo/redo produces zero/one SVG object; pointer resize, rotation, library return and dark/narrow checks pass. The remaining narrow-title/hint correction is source-only.
- `writer-parts-native-20261111-222122/saved-content-verification.json`: native equation editing and header insertion persist as structured DOCX equation and separate header content. The first report's standalone text-node assertion was too strict; actual text is combined into one math text run. Writer ruler Tabs remains unverified after a double-click did not open its dialog.
- `images-retouch-native-20261111-222511/report.json` (`4663a322`): native import/B&W autosave, Clone stroke, History restoration, undo, and dark restart pass. Private catalog settings/history match the gestures and the source image is unchanged. Captures inspected by module owner; no real photo library modified.
- Original Slides insertion dialogs (Table, hyperlink, header/footer, SmartArt, equation, symbols) and additional Insert controls are source-only pending the next build/native gate. Remaining galleries and contextual controls are still tracked as gaps. Presenter creation deferral and ribbon intrinsic-width correction also await rebuild.
- PDF post-save blank canvas remains unresolved. Authenticated read-only PDF geometry inspection is mounted for the next diagnostic build. Original Print and Images Export are under implementation and are not counted as accepted.

### Insert checkpoint (binary `34613dc4`)

`insert-parity-tests.log`: 99 tests passed. `insert-parity-build.log`: debug build passed in 21.95 seconds. Exact SHA256: `34613dc4f1c919786fa2ef6a834577cda62de0b439a0a84fd691f77cb17d882a`.

- `slides-table-native-20261111-222914/report.json`: native original table popup/dialog, 4-column/3-row insertion, undo/redo, saved PPTX dimensions and dark narrow reopen pass. Root inspected narrow capture: ribbon groups no longer overlap. Hover-grid click itself still needs its own native check.
- `slides-presenter-native-20261111-222727/report.json`: opening Presenter no longer crashes, and next-slide/notes render. Current-slide preview remains “Preparing slide…” and elapsed time stays at zero. No navigation acceptance claimed; read-only timer/render-state diagnostics added for next build.
- `slides-review-native-20261111-231032/report.json`: native multiline comment posts correctly. Reply field is visually collapsed, preventing continuation. Explicit comment-card/input width correction is source-only; reply/resolve/PPTX gate remains open. The earlier 230949 attempt was a wrapped-label OCR locator failure.
- Original shape/icon galleries and New Slide/Layout preview gallery with Reset/Section/Slides from Outline are source-only. They reuse the original preset geometry, catalog, layout renderer and commands; no new design direction is being introduced.

### Dialog/gallery checkpoint (binary `0376c52b`)

`dialog-gallery-tests-3.log`: 106 tests passed; `dialog-gallery-build.log`: debug build passed in 25.57 seconds. Exact SHA256: `0376c52bf774700016310dbeeb7384e0bb402531969b14061f252904c4262700`.

- PDF optimizer `pdf-optimize-native-20261111-233443/report.json`: 19 checks pass. Raw canvas stays 620×802.5 after both Save workflows, zoom stays 0.81046, page text remains visible, copied content/metadata choices are correct and source hash is unchanged. The direct Canvas height fix resolves the measured zero-height regression.
- PDF forms `pdf-forms-native-20261111-233731/report.json`: 18 checks pass for creation/properties/exact rectangle, undo/redo, deletion followed by Save, unchanged source and dark narrow properties. Field deletion restores Reader shortcut focus.
- PDF data `pdf-form-data-native-20261111-234003/report.json`: 13 checks pass for saved Number/CHF/range actions and multiline OnFocus JavaScript, XFDF value42 import/save, CSV value42 export, source preservation and visible page after export. Explicit advanced-field host width fixes script clipping.
- Print `pdf-print-native-20261111-233614/report.json` remains unaccepted. Preview and destination discovery render; settings scrolling clips and the Paper locator requires correction. Cross-axis alignment, original header sizing and destination/discovery race fixes are source-only. No physical print job was submitted.
- Slides Insert `slides-insert-native-20261111-233021/report.json`: native SmartArt multiline items, original equation conversion, hyperlink address/tooltip, PPTX contents and dark narrow reopen pass. Root inspected the final capture.
- Slides Review `slides-review-native-20261111-233129/report.json`: native comments/replies/resolve/reopen/checkers, PPTX text output and narrow tab scrolling pass. Final assertion incorrectly required a threaded reply in PPTX. Original `slides/crates/pptx/src/write/mod.rs::comments_xml` deliberately flattens replies as classic separate comments. The updated gate verifies that existing format behavior and separately checks `.deckcraft` thread preservation; rerun remains pending.
- Presenter `slides-presenter-native-20261111-232505/report.json`: read-only inspection proves playback ticks18→878, image present, rendered state current; visible Presenter frame remains at00:00. Active-window focus is restored in source to match the original, and test capture metadata will report whether the window is on screen. This is not yet accepted.
- Source-only next checkpoint: original Slides View modes, Images organization/curve/About, Slides Export dialog, and write-lifecycle guards. Closing an editor now refuses while saving; Quit waits for editor/PDF writes as well as existing media jobs. All require the next shared compiler/native gates.

### Base-controls checkpoint (binary `1ae5cad3`)

`base-controls-tests-2.log`: 110 tests passed. `base-controls-build.log`: debug build passed in 27.65 seconds. Exact SHA256: `1ae5cad3ab612c82c28e7d2e4e57704f08d885409aaa8d0126f8579b2ab026bd`. This builds original Slides View/Export, Images organization/curve/About, Writer Tabs bounds, Print scrolling, and editor/PDF write-lifecycle guards. Full acceptance remains open.

- Previous binary Whiteboard `whiteboard-native-20261111-234812/report.json` passes native library/rename, custom hex/fill/stroke size, post-export undo/redo, resize/rotation handles and slider, and dark narrow reopen. The remaining footer overlap has a source-only fix.
- Previous binary Images Export `images-export-native-20261111-234326/report.json` passes 320×240 PNG output, unique second filename, retained export settings after dark restart, and unchanged source.
- Presenter `slides-presenter-native-20261111-235645/report.json`: all six checks pass. Current/next slide and notes render, native Next/Previous work, End Show closes the secondary window, authored slides and undo history remain unchanged. Root inspected the capture; the window is on screen. Restoring active secondary-window focus resolves the stale visible frame; the prior same-build attempt only failed to locate OCR's missing triangle glyph.
- Review `slides-review-native-20261111-235746/report.json`: comments/replies/resolve/reopen work; Accessibility result rows collapse horizontally in the newly bounded modal. Explicit full-width wrapper/content/result rows are source-only. The format round-trip gate is still pending.
- Source-only follow-up: original Slides Home Clipboard/Paragraph and five-field Paragraph dialog, Animation Pane/Preview/Trigger/Painter, PDF comments/properties/filtering, Images before/after and expanded masking. These are not covered by the 110-test binary.

- Writer Tabs `writer-tabs-native-20261112-000404/report.json` passes native ruler double-click, complete modal, Right/Set/OK, and DOCX verification of 720/right and 1440/left stops. Original fixture remains unchanged.
- Slides Views `slides-views-native-20261112-000827` reaches Sorter with two thumbnails and native selection/navigation. Outline's title field collapses horizontally; the explicit row width correction is source-only, and remaining view acceptance stays open.
- Export `slides-export-native-20261112-000113/report.json`: native two-up PDF contains both original slide texts on one sheet. Both numbered 1920×1080 PNG outputs were written, but the second Save panel became ready after the test's folder-navigation keys, leaving outputs in the default directory. Verified test-owned PNGs were moved into the artifact directory with `output-verification.json`. Native panel-readiness polling is corrected for the next run; destination acceptance is not yet claimed.
- Source-only player work also adds bounded textured-quad transition compositing with pixel regressions. It is mounted for compilation/tests but **not yet integrated into playback**; transition playback remains a separate pending gate.
- Print combined acceptance `pdf-print-native-20261112-001155/output-validation.json` passes 11 output/source/process checks: A4 landscape pages (841.89×595.28), two-up one-sheet/text/page borders, booklet two-side/text output, unchanged deterministic source and consistent binary hashes. Focused `pdf-print-native-20261112-001448/report.json` passes the remaining five Poster/scroll/dark-640 checks. The earlier full report retains its pre-scroll OCR locator failure. No physical printer job was submitted; captures were inspected by the module owner.
- Images library/About `images-library-native-20261112-001822/report.json` passes 15 checks on `1ae5cad3`: selected folder import, album contents, undo/redo, original sidebar groups, credits/model tabs and dark restart. Tone curve `images-curve-native-20261112-002039/report.json` passes native RGB point autosave, one-step undo and redo. Source images remain unchanged; owner inspected captures and stopped all PIDs before the next Cargo gate.

### Original-dialog checkpoint (binary `acd4a506`)

`original-dialogs-tests-2.log`: 122 tests passed. `original-dialogs-build.log`: debug build passed in 27.28 seconds. Exact SHA256: `acd4a50675ebab7f6408fec8099a84cc797ca2085c4c0320859d58b59d80702a`. This includes Writer Paragraph, Slides Home/Animation Pane and dialog bounds, PDF Comments/filtering, Images Before/After/Masking, and transition compositor pixel tests. Full app parity remains unfinished; no default/installer cutover.

- `slides-animation-native-20261112-002456/report.json`: native Fade insertion, Animation Pane, Play All returning without document/history changes, context-menu start mode, Remove/Undo, and saved PPTX timing pass. Capture inspected and owned PID stopped.
- `slides-review-native-20261112-003142/report.json`: native comments/replies/resolve/reopen, Spelling, Accessibility, narrow dark tab scrolling, PPTX classic-comment output and native `.deckcraft` threaded round-trip pass. Captures inspected. Earlier extension failure was the test selecting only the filename stem; whole-filename selection is verified by `save-extension-probe-20261112-003054/report.json`.
- `slides-export-native-20261112-004019/report.json`: native two-up PDF contains both slide texts on one page; all-slide PNG writes both numbered 1920×1080 images into the selected destination. Authored slides and undo history remain unchanged. Capture inspected and owned PID stopped. Earlier retries clicked the footer's “Exported” text because phrase OCR returns substrings; exact full-text matching resolves the locator issue.
- Next source is unbuilt: Writer Font/render options, PDF Hide All/Summary, Images high-resolution/range refinements, Slides original `.deckcraft` Save As suggestion, footer truncation and transition playback integration. These require a new compiler and native gate after the current native queue finishes.
- Writer Paragraph `writer-paragraph-native-20261112-004346/report.json`: native launcher/all three tabs, retained invalid numbers, RTL indents/spacing/pagination saved to DOCX, unchanged source, and dark 640px reopen pass. Captures inspected by the owner. Clearing validation feedback as fields are corrected is a subsequent source change.
- Slides Views `slides-views-native-20261112-004541/report.json`: Sorter selection/navigation, full-width Outline editing, Notes Page multiline text/PPTX output, Master enter/exit, ruler/grid/guides/grayscale and dark 640px reopen pass. Full Master contextual controls and editing/save are still separate gaps. Changed-only deferred zoom notification fixes the stale 100% status in later source.
- Lifecycle `lifecycle-native-20261112-004140/report.json` stops at Cmd-W during Slides text editing: no dirty-close prompt. The raw engine shortcut maps Cmd-W to immediate `file.close`; later source routes file shortcuts through host actions. Native Keep editing/Discard/retained-first-document acceptance remains pending. The failed PID is stopped; this is a cutover blocker.
- Next Slides source also mounts the original Selection pane (Show/Hide All, object visibility, modifier selection, Rename, ordering and shared resize). `slides_selection_native.py` prepares actual output/history checks. The Master ribbon draft is unmounted until its Background dependency is complete.
- PDF Comments combined acceptance: `pdf-comments-native-20261112-004951/report.json` passes 18 checks through real reply linkage, review status/checkmark, multiline saved edit and saved Undo. After removing a redundant OCR click in an already-focused search field, `pdf-comments-native-20261112-005223/report.json` passes 25 remaining/resumed checks for reply search, author sorting, status filter/reset, author/subject/lock Properties, atomic saved Undo, new note, source hash and dark 640px reopen. Owner inspected captures; all PIDs stopped. The earlier report retains its locator failure.
- Images Before/After `images-compare-native-20261112-005734/report.json` passes all original shortcut layouts using actual blue/monochrome pixels: side-by-side, split, stacked, split-stacked, Original and restoration. Catalog edits and source hash are preserved; captures inspected.
- Images Mask `images-mask-native-20261112-005837` verifies actual brush creation/stroke/autosave and one-step Undo/Redo. Remaining exposure/restart checks are open: OCR read the visible 0.00 value as o.00; subsequent retries were safely refused on foreground loss or failed ScreenCaptureKit startup before interactions. No exposure/restart acceptance is claimed. All owned PIDs stopped before the next compiler.

## Retained-controls checkpoint — 12 November, 13:32

`retained-controls-tests-2.log`: 133 tests pass; debug build passes in 26.21 seconds. Binary SHA256 `9cade34ae5a12bc468bbca06b10ccb65d9f507c6fea2f1327edfe84c95e4e840`. The native QA bundle contains identical bytes. No installed-app or installer replacement.

- `slides-transition-native-20261112-133853/report.json`: Reading View Fade produces actual mixed intermediate pixels, reaches the next slide, then returns with authored slides/history unchanged. Embedded display ICC profiles are converted to sRGB before exact pixel measurements. Only Fade has this native evidence; other transitions remain separate checks.
- `lifecycle-native-20261112-133245/report.json`: Cmd-W still produces no prompt. `close-route-probe-20261112-133521/report.json` verifies the document remains intact and native File → Close opens the correct unsaved prompt. The raw engine file-shortcut path was a latent guard bypass, not a proven cause of the observed failure. An explicit Slides-context binding is pending validation. Dirty-close/quit remains a release blocker.
- `slides-selection-native-20261112-134135/report.json`: Selection pane, Hide/Show All and Undo pass. Double-click Rename opens its dialog but the typed name does not reach the field. Focus/propagation fixes are pending; rename/order/save acceptance is not claimed.
- `writer-borders-native-20261112-134949/report.json`: original page/paragraph borders, custom shading, grouped Undo, current Save, DOCX and dark 640px reopen pass.
- `writer-font-native-20261112-134617/report.json`: validation retention, selected-text font properties, DOCX save/reopen, Enter → canvas editing → Undo and dark 640px checks pass. Escape with a focused input remains the report's failure; a dialog-specific key-context fix is pending validation.

The next source checkpoint mounts Writer Find/Replace and View refinements, PDF annotation gestures/shared comment defaults, Images import/recovery and mask handles, plus the original Slides Master ribbon and Background/Shape panes. These additions are not accepted until compiled and exercised. Full original UI parity, packaging, lifecycle, voice and performance acceptance remain unfinished; visual improvements stay deferred.

## Original-formatting checkpoint — 12 November, 14:03

`original-formatting-tests-3.log`: 140 tests passed, including original high-resolution/import recovery, rotated PDF annotation geometry/preferences and Slides gradient/master/native-roundtrip checks. `original-formatting-build.log`: debug build passed in 31.03 seconds. SHA256 `35961375d7c80f5741b88888f68a8a3488ad4b1a634f5f14405aff0d5a14b3a1`; QA bundle copied from this exact binary. The two preceding compile logs retain root integration fixes; no default/installed-app change.

- `slides-selection-native-20261112-140705/report.json`: actual Show/Hide All, Undo, double-click Rename, Send Backward, Undo and saved PPTX name pass. Restoring initial input focus after mounting the dialog fixes rename. The preceding report passed the name assertion but could not locate the intentionally shortened row text; the retry uses its visible prefix and still asserts the full saved name. Capture inspected; PID stopped.
- `lifecycle-native-20261112-140351/report.json`: Cmd-W still fails to display the dirty prompt. `close-route-probe-20261112-140534/report.json` confirms it also fails after Escape and after canvas blur, while File → Close opens the correct prompt. All documents stay intact. An explicit local close/quit-only event diagnostic is queued; no root cause or lifecycle acceptance is claimed.
- Earlier PDF `pdf-comments-native-20261112-135826/report.json` passes 15 checks through real Hide/Show raster changes, summary generation, author sorting, parsed output text, save and source preservation. Its final narrow screenshot fails only on OCR's `fi` → `ii` reading; immediate generated-tab keyboard focus was separately missing and is corrected in this binary, awaiting its native test. The full report remains failed rather than being relabeled.

### Native continuation on `35961375`

- `writer-find-native-20261112-141503/report.json`: seven native checks pass, including actual reading highlights, replacements saved to DOCX and dark 640px layout. `writer-font-native-20261112-141419/report.json` still fails Escape with Size focused; no formatting mutation occurred. Scoped key-routing diagnostics are prepared for the next binary.
- `pdf-comments-native-20261112-142046/report.json`: 17 scoped summary checks pass, including immediate generated-tab Save Copy without a page click, author ordering, parsed PDF text, source hash and dark narrow reopen. `pdf-comment-canvas-native-20261112-142148/report.json`: 28 checks pass for cropped/rotated annotation movement, resizing, saved coordinates and Undo/Redo. Shared-default native acceptance remains pending; exact labels and clipped author text have separate retained failure evidence.
- `images-mask-native-20261112-142454/report.json`: brush, autosave, Exposure entry, one-step Undo/Redo and dark restart pass; original bytes unchanged. Range and full Import native checks are still in progress.
- `slides-format-native-20261112-140915/report.json`: original fill choices, custom solid color and Apply to All passed before the gradient check stopped on controls below the pane viewport. The next harness scrolls the actual pane; gradient/master acceptance is still pending.

The next source checkpoint restores Writer Page Setup/Columns/Table Properties/Symbol, Slides Shape/Picture/Table/Chart/Playback contextual ribbons and Alt Text/Chart Data/Custom Slide Size/Trim dialogs. Slides media host initialization is bounded and asynchronous; editor/show integration is newly mounted. These changes are unbuilt and unaccepted at this entry. Original controls and behavior remain the target; redesign stays deferred.

## Contextual-controls checkpoint — 12 November

`contextual-controls-tests-3.log`: 148 tests passed in 2.60 seconds (compile 19.90 seconds). `contextual-controls-build.log`: debug build passed in 31.51 seconds. SHA256 `9885ca8927fb777d029704797f682b219602c248b1177e52f2538eb7df78e5b0`; QA app contains the same bytes. Earlier two compile logs retain corrected Writer assertion/event types and Images Window text-measurement API errors.

This binary includes the newly restored contextual controls/dialogs, asynchronous media host and editor/show integration, original Writer dialogs/Symbol, PDF overlay geometry refinements, and Images import recovery/tile corrections. Only the compiled regression gate is complete for those additions; their native acceptance is pending. The immediate native gate investigates retained Cmd-W and focused-input Escape failures with opt-in diagnostics. No installed/default app or installer has been replaced.

### Keyboard routing follow-up

`key-routing-tests.log`: all 148 tests pass. `key-routing-build.log`: debug build passes in 13.72 seconds, SHA256 `5b6d20bb10beb413fe27077053f408c1d33d6499f31a204c381fac3f942b4c4f`.

- `writer-font-native-20261112-143508/process-1.log` proves focused-field Escape resolved to the global `polymath::Escape` instead of the Writer dialog action. Shell Escape is now anchored to an explicit Shell context, allowing the deeper modal context to win. `writer-font-native-20261112-143828/report.json` passes all six strict Font checks, including Escape cancellation, validation retention, Enter/canvas/Undo, exact DOCX properties, source hash and dark narrow reopening. Captures inspected; owned PIDs stopped.
- Cmd-W reports `lifecycle-native-20261112-143407` and `143720` remain failed and have no GPUI event trace. Read-only process inspection identifies an already-running **installed original** Polymath clipboard helper registered globally to `cmd+w`. Neither that app nor its settings were changed. The QA helper now offers an explicit foreground-owned `CGEvent.postToPid` route; directed close tests record that route rather than claiming global-HID acceptance. Actual global shortcut coexistence remains an environment/configuration limitation.
- Native menus now initialize after bindings so AppKit can derive their key equivalents. The small next source follow-up retains Shell context when Reader media/Video contexts replace it.


### Shell context and original-control acceptance

`shell-context-tests.log`: 148 tests pass; `shell-context-build.log`: incremental debug build passes in 11.72 seconds. Current QA SHA256 `87935d82939b81d61b8a19faf418eb73f580a98a4a47b1d26bf80ea0cf8162e3` retains Shell context in Reader media and Video.

- `lifecycle-native-20261112-144311/report.json`: seven checks pass for Keep editing, discarding a second tab while retaining the first document/Undo, verified PPTX save then close, native window-close cancellation, and Cmd-Q discard/exit. Cmd-W uses the explicitly reported foreground-PID route because the installed original clipboard helper intercepts global Cmd-W; global coexistence is not claimed. Captures inspected; both owned PIDs stopped.
- `slides-format-native-20261112-144556/report.json`: original background choices, custom `#276FAB`, Apply to All, gradient type/lower controls, native Undo, inserted/renamed Master layout and Picture placeholder all pass, including actual PPTX verification. Final dark 640px control discovery fails because the harness scrolled the tab strip instead of the ribbon. The test coordinates are corrected; narrow acceptance remains pending.
- `slides-contextual-native-20261112-144856/report.json`: native Alt Text, Table Design options/row insert/Undo, Chart Type and Edit Data all pass actual engine assertions. Picture transparency succeeds; Crop gallery opens visibly, but OCR cannot locate the exact percentage label. Captures inspected; crop/save/narrow acceptance remains pending.

Source-only follow-up restores the original on-device Design Ideas pane and Page Setup label, and corrects the blank Close Master icon to the existing original `close` icon. These additions are not part of the current QA binary.

- Follow-up `slides-format-native-20261112-145120/report.json` passes the complete original formatting/Master gate, including saved PPTX values and reachable Format Background controls in dark 640px. Captures inspected; owned processes stopped.

- Follow-up `slides-contextual-native-20261112-145249/report.json` passes all nine checks, including exact picture opacity `0.5`, Crop/Undo, custom 12-inch slide width, actual saved chart/description/size data, and dark narrow reopening. The only preceding crop failure was OCR inserting a space before `%`; normalization preserves the strict engine/output assertions. Captures inspected and owned PIDs stopped.

- `slides-media-native-20261112-145429/report.json`: native Playback labels, advancing Play clock, stable Pause clock, unchanged Undo, all four Trim fields, atomic Trim Undo, autoplay/loop changes, and original WAV bytes inside PPTX pass. The final whole-slide-summary equality check fails across PPTX reopening. Follow-up `slides-media-reopen-20261112-145619/report.json` identifies a shared original-format limitation: PPTX resets autoplay, loop and volume, while trim/fade are supported. Original sibling `slides/crates/pptx/src/{read,write}/shapes.rs` confirms those playback options are not serialized/read. No sibling engine behavior was changed. Native playback-option round-trip will use the supported `.deckcraft` format; PPTX acceptance is scoped to actual WAV preservation and supported fields. Both reports retain their failures; owned PIDs are stopped.

Next root source includes original Home Font character-spacing choices, highlight and font-color split palettes, active formatting toggles, theme-font labels and 88-point size; the old six-color replacement menu is removed. Media hover now invalidates only on entering/leaving a media hit region so the original hover controls can appear without unrelated redraws. These source-only controls await the next integrated/native gate.

Root source additionally restores the original Home Picture button and canvas right-click menus (selected-object Edit Text/arrange/group/link/Alt Text/default/Format, or empty-slide Layout/Reset/Background/Comment), including bounded nested popups and Escape dismissal. Native acceptance is pending. GIF clock/button files are prepared separately and remain unmounted for this gate.


### Fixed-binary continuation before the next gate

- `writer-layout-native-20261112-145843/report.json`: six checks pass for invalid-margin retention, landscape/custom margin DOCX output, unequal columns with separator and spacing, unchanged fixture, and dark 640px reopening.
- `writer-table-native-20261112-150216/report.json`: five checks pass for 5×2 insertion, original Table/Row/Column/Cell properties, exact saved dimensions/flags/alignment, and one Undo restoring the original table XML.
- `writer-symbol-native-20261112-150357/report.json`: wide Symbol/Unicode validation/special characters/recent history and saved DOCX pass; dark 640px exposes an unbounded anchored gallery. Source now bounds menus to the remaining editor height and gives dialogs separate scroll identities. Narrow acceptance awaits the next binary.
- `pdf-comments-native-20261112-150739/report.json`: 14 default-style checks pass, including actual new-note colour/opacity, unchanged original, and atomic creation Undo retaining the previous style edit. The default action is reached through its unique visible prefix; the earlier full-label wrap failure remains recorded. Source now uses bounded wrapping text children, awaiting the next narrow check.

- `images-import-native-20261112-150905/report.json`: all 14 checks pass on `87935d82` for review selection, actual Copy bytes/metadata/album, import Undo/Redo, explicit Move with durable catalog and journal cleanup, dark 760×680 restart, and duplicate review unchecked by default. Both owned PIDs stopped; final padded footer inspected.


## Original-controls checkpoint — 12 November, 15:14

`base-controls-tests-2.log`: 154 tests pass in 2.43 seconds after 22.77 seconds compilation. `base-controls-build.log`: debug build passes in 32.07 seconds. Fixed QA and debug SHA256 `2618ea972cb11ba3ef72bc8a4451d14952d3753f6f6ad2d7b7a816de5382daae`. First compile log retains the corrected PDF outside-mouse-handler API mismatch.

This checkpoint contains Writer Field and bounded Symbol/menu scrolling, PDF Draw/default-label wrapping, Images Smart Albums/calendar, and the restored Slides Font, Picture, Design Ideas and right-click controls. It does not include the next GIF/Styles/Sheets/Presets slices.

- `slides-context-menu-native-20261112-151440/report.json`: all 6 checks pass, including actual nested Bring to Front/Undo, Alt Text saved to PPTX, original empty-slide menu and padded edge placement at dark 640px. Owned PIDs stopped; narrow capture inspected.
- `slides-font-native-20261112-151558/report.json`: all 4 checks pass for original character-spacing choices and both color palettes; actual PPTX has bold+italic, 3pt character spacing, custom #276FAB font color and cleared highlight. Dark narrow reopening inspected; owned PIDs stopped.

Source-only follow-up mounts original GIF timing and pause buttons into editor/show rendering, retains paused clocks across audio output resets and explicitly resets them on document replacement. It also fixes a discovered normal slideshow-close omission: closing now resets the shared audio/video output, as the already-existing preview-close path did. These changes await their next compile/native gate; current fixed-binary acceptance remains separate.

- `slides-media-native-20261112-151654/report.json`: all 6 checks pass for original playback/Trim/Undo, embedded WAV bytes in PPTX and exact playback options/shape count after native `.deckcraft` save/reopen. Dark capture inspected; both owned PIDs stopped.
- `slides-design-ideas-native-20261112-151855/report.json` fails on opening previews: the process aborts because the shared button already installs a hover style and the preview added a second one. Source now constructs a focusable preview element with one hover style. This is a concrete runtime defect; Design Ideas remains unaccepted until rebuilt and rerun.

- `writer-symbol-native-20261112-152106/report.json`: all 7 checks pass, including native Unicode/special-character insertion, saved DOCX, unchanged source, and dark 640px scrolling to More Symbols. This closes the previously observed narrow gallery defect.
- `writer-field-native-20261112-152604/report.json`: all 5 checks pass for original category/options controls, Roman PAGE output, raw NUMWORDS instruction through current-path Save, unchanged source, and dark 640px reopening. Owned processes stopped and captures inspected for both suites.

The next integrated source checkpoint includes original Writer Styles/Inspector/management, Sheets formula reference entry and range gestures, Images Presets management, and Slides GIF/close teardown. They remain unaccepted until compilation and focused native checks. A normal Slides thumbnail-pane draft is deliberately unmounted until that checkpoint; it is not counted as implemented parity.

- `pdf-comments-native-20261112-153239/report.json`: 15 checks pass on `2618ea97`, including both complete wrapped default-style label lines inside the sidebar, actual saved Blue/45% note, unchanged source and one creation Undo. All owned processes stopped and captures inspected.
- `pdf-comment-drawing-native-20261112-152954/report.json` remains failed: the popup retained focus/open state and consumed the subsequent first drawing gesture; no Square annotation was saved. Scoped popup Escape and Tab/Shift-Tab actions are mounted for the next build and strict native retry.
- Images Smart Album attempts `153422` and `153508` reached the populated library, original rules window and live count, but stopped at OCR locators (ellipsis, then a visibly present numeric value). No complete Smart Album acceptance is claimed; actual output assertions remain required on retry.

## Original widgets checkpoint — 12 November, 15:40

`original-widgets-tests-3.log`: all 170 tests pass (12.92s compilation, 2.53s tests). `original-widgets-build.log`: debug build passes in 33.07s. QA/debug SHA256: `cb9335ed571eec751a4e02360f03683f2f8bc060258e26f58f62be5cbd7ac8d0`. The first compile log preserves six corrected type/API diagnostics. The second test run found the preset fixture incorrectly expecting an unchanged built-in to import as new; the corrected synthetic user preset now tests successful round trip and duplicate skipping.

This binary includes the mounted Styles, formula/reference and range gestures, Presets management, GIF rendering/paused clock lifecycle, scoped PDF drawing popup keys, Design Ideas hover correction and slideshow-close cleanup. Focused native acceptance remains in progress on this immutable copy; no Cargo rebuilds occur during the queue.

The next source-only slice mounts the original normal Slides thumbnail rail: variable section rows, retained width and resize bounds, Command/Shift selection, original slide/section context menus, reorder insertion line, hidden/animation markers, double-click show and New Slide tail. It reuses retained commands and original Undo behavior. This later slice is not included in `cb9335ed` and still awaits compilation/native checks.

### Native results on `cb9335ed`

- `slides-design-ideas-native-20261112-154149/report.json`: all 5 checks pass, including real preview theme application, one Undo restoring Harbor, native save and dark 640px pane. The earlier `154018` retry retained its OCR failure despite the caption being visibly present; the locator now anchors to the observed pane heading when Vision omits the small caption. The original double-hover abort is closed.
- `slides-gif-native-20261112-154501/report.json`: actual synthetic GIF pixels alternate red/blue, hold after native Pause and resume after Play without changing Undo; native `.deckcraft` save and dark 640px reopen are captured. Earlier runs sampled the asynchronous raster before its first frame or while the frame already in flight completed after Pause. The final strict hold checks allow that renderer to settle first; this is behavioral acceptance, not a playback-latency benchmark.
- `slides-show-media-native-20261112-154544/report.json`: all 3 checks pass for silent audio autoplay in Reading View, immediate Escape cleanup with unchanged Undo, and immediate reentry/close without a delayed playback owner.

All root-owned processes stopped and corresponding native captures were inspected before handing GUI ownership to Writer. The immutable native queue continues through Styles, PDF Draw/Sheets and Images Smart/Presets. The next Slides rail script and guarded modifier-click helper extension are prepared but not yet run.

- `writer-styles-native-20261112-154833/report.json` remains failed: creating a style updates the selected description/preview, but its row is not revealed in the freshly laid-out manager list. Source now schedules the original selection reveal after scroll geometry exists. Modify/Save acceptance remains pending.
- `pdf-comment-drawing-native-20261112-155046/report.json` passes 26 checks through saved Rectangle/45% opacity, geometry, pin/unpin, single Undo, Polygon vertices, unfinished-polyline cancellation, unchanged source and dark reopen. Its final narrow tool menu clips Eraser; source now includes all inter-row gaps/borders in the bounded height. Overall report remains failed until narrow acceptance.
- `sheets-formula-native-20261112-155506/report.json` passes five checks including real function completion, point-drag reference insertion and SUM(B2:C3)=30. F4 leaves `=B2` unchanged with both guarded event routes. Next binary includes F4 in existing opt-in key diagnostics (contexts/action only; no typed text); no unproven fix or full formula acceptance is claimed.

The next source checkpoint additionally restores original Mailings dialogs and its Save/Don’t Save/Cancel replacement guard, current-document tab titles, Sheets filter/validation dropdowns and Images Versions/thumbnail previews. The small shared Sheets engine `data.filterBy` correction initializes table filtering and criteria atomically, preserving protection and one Undo; two focused engine tests must run at the next gate. The bounded storage limit for very large preset libraries remains unchanged and documented as a compatibility gap.

## User-requested storage cleanup — 12 November

Migration testing was stopped at the owner's request before cleanup. Removed 19 obsolete GPUI executables, 23 superseded GPUI incremental directories, the duplicate native QA app, and older redundant test payloads. Free disk space increased by 8.11 GiB to 29.20 GiB at measurement time. Source changes, voice recordings/models, installers, current debug/test binaries, current GPUI incremental caches and all shared dependency caches remain intact. The current debug executable still hashes to `cb9335ed571eec751a4e02360f03683f2f8bc060258e26f58f62be5cbd7ac8d0`.

Reports/logs and each workflow's latest run/latest successful run remain; some older screenshots and synthetic outputs referenced above were intentionally removed. Exact selection and deletion receipts are `gpui-app/artifacts/storage-cleanup-{plan,receipt}-20261112.json`. The QA app copy must be recreated from the retained binary before native testing resumes. No new build/native acceptance was performed during cleanup; the mounted source after the 170-test checkpoint remains uncompiled. All agents are held.

## Migration resumed — 14 November

Resumed the paused source checkpoint with one shared-cache Cargo job and isolated,
immutable native QA bundles. The baseline build (`2b0b495f`) passed all 178 app
regressions. The EPUB adapter adds the existing parser's two behavioral tests;
the expanded suite passes 180. No installed app, file association, or user document
was replaced.

- Sheets formula acceptance passes 18 checks (`sheets-formula-native-20261114-162109`),
  including native F4, reference picking, fill, Undo/redo and saved XLSX contents.
- Sheets filter/validation dropdown acceptance passes 15 checks
  (`sheets-dropdowns-native-20261114-162843`), including native checkbox selection,
  exact saved filtering, one-step Undo and dark/narrow controls. Both focused
  `gridcraft-engine` atomic-filter/protection tests also pass. The harness now
  calibrates checkbox geometry where local OCR omits small labels; content and
  saved-output assertions remain exact.
- Writer's deferred selected-style reveal passes the 9-check baseline Styles
  suite (`writer-styles-native-20261114-161552`). Focused style rows now also
  accept Enter/Space; acceptance on the new binary remains in the native queue.
- EPUB uses `src/epub_document.rs` from both frontends: renderer-independent
  local archive parsing and image decoding, background GPUI chapter loading,
  contents/reading focus, independent scrolling, zoom, text-size controls,
  illustration fit, fullscreen restoration and bottom screen-page progress.
  The egui `packaging/verify.sh quick` gate passes after extraction. Native EPUB,
  remaining Writer/Images and earlier Slides/PDF narrow gates are still in progress.

The overall migration is still incomplete. These checks establish individual
workflows, not full feature or accessibility parity. Keep the installed egui app
available until the remaining module acceptance gates are closed.

Images Smart Albums passes 16 native checks
(`images-smart-native-20261114-163204`); Presets passes 14
(`images-presets-native-20261114-163619`). These verify persisted settings,
actual native dialog actions, source preservation and dark restarts on the
unchanged baseline binary. The Presets harness now waits for the owned Save/Go
To Folder sheets instead of relying on fixed short sleeps.

EPUB review also corrected explicit Tab stops, horizontal extent for enlarged
covers, footer refresh after reflow, and overlapping chapter loads. Selection/
copy of EPUB prose and native pinch remain explicit parity gaps.

Writer's rebuilt candidate (`dfdaeada`) passes 4 focused Styles keyboard checks
(`writer-styles-native-20261114-164724`): Space/Enter select while retaining
focus and leaving the document Saved; selected hidden styles remain readable.
The canvas key predicate now excludes `WriterDialog`, preventing Enter from
editing the document behind a dialog.

Mailings passes its 8 initial UI/field-DOCX checks in
`writer-mailings-native-20261114-164416` (overall report retains its subsequent
OCR failure), followed by 7 focused continuation checks in
`writer-mailings-native-20261114-165007`: Cancel retains the draft, Save persists
it before replacement, merged DOCX contains Ada/Alan with no remaining merge
fields, and the recipient dialog fits a dark 640×600 window. The continuation
explicitly disables AutoSave before testing an unsaved-change guard.

EPUB native acceptance passes all **29 checks** in
`epub-native-20261114-170223/report.json` on the padding-preserving candidate
`a46d59c0`. Captures were reviewed for the actual Vol 13 cover and narrow dark
prose. Checks cover color-correct image rendering, zoom/fit, both ordinary and
Fn Page Down, Home/End, independent contents scrolling and anchors, wheel input,
Tab-reachable text-size controls, refreshed page totals, fullscreen/Escape,
horizontal panning of enlarged covers and unchanged synthetic/user EPUB bytes.
Chapter positioning and footer invalidation now finish on the next frame rather
than leaving an anchor update pending until the reader's first scroll.

The PDF Draw narrow-only follow-up passes 3 checks in
`pdf-comment-drawing-native-20261114-170059/report.json`; Rectangle through Eraser
fit the visible flyout and the canvas remains visible. This closes the prior
narrow-layout failure after the earlier 26 saved-annotation checks.

Slides' rail run passes 13 checks for native selection, original menus, sections,
drag/reorder with Undo, width changes, save and dark/narrow reopen. The harness
was corrected against the shared engine: Command-click makes the added slide
active and Shift selection anchors there. Its remaining show-only follow-up
caught missing Escape handling in the focused Presenter window; a scoped action
now calls the existing End Show path. Final acceptance follows below.

### Completed resumed checkpoint

Images' three scoped Escape checks pass in the retained
`images-versions-native-20261114-165128` run. That run exposed lost editor focus
after a Versions context action; restoring focus closes the issue. The focused
continuation `images-versions-native-20261114-170452/report.json` passes 18 checks
on `838cb520`, including immediate keyboard Undo, Before settings, Delete/Undo,
Named/Auto tabs, thumbnails and dark restart. Synthetic originals remain intact.

The final Presenter follow-up passes 5 checks on the signed final candidate:
`slides-thumbnails-native-20261114-170620/report.json` explicitly focuses Presenter
View, sends Escape, verifies the show ends and returns to the editor.

Final local bundle: `dist/Polymath-GPUI.app`. Executable SHA-256:
`b64e9ece4c5837d0a61042e718dadb6db5fabf20e9750c359d7fa7d67bd57763`.
The 180-test checkpoint, formatting/offline check, shared-parser egui quick gate,
two focused Sheets engine tests, and strict/deep bundle signing verification pass.
All QA-owned processes are stopped. The installed application and file defaults
are unchanged. Full migration acceptance, including EPUB selection/copy, pinch,
VoiceOver and the documented remaining module gaps, is still outstanding.

The normal preview is open with Vol 13 (PID 61812), its visible cover/page footer
verified, with no TCP listener. Receipt: `gpui-app/artifacts/gpui-normal-launch.json`.
The first `open --args <Desktop file>` launch waited inside macOS file access;
reopening via normal `open -a <bundle> <file>` document delivery succeeded without
changing privacy settings. Use Finder/Open or that document-open command for
protected-folder files. That first owned loading process was stopped; the normal
preview remains running for the user.
