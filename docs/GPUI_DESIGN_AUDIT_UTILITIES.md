# Utility Interface Audit

## Scope and direction

Reviewed Media, Video, Compress, Voice/Ask Polymath and Clipboard during the GPUI migration on 11 November 2026. Applied the **Impeccable product register** and native equivalents of **shadcn composition, semantic state and form guidance**. Cross-checked frontend-design, ui-ux-pro-max, taste-design and design-taste-frontend for hierarchy, restrained density, labels, contrast and responsive controls; the UI/UX domain search confirmed visible focus and keyboard reachability as high-priority checks. Marketing-only hero/motion rules, Stitch generation and web framework installation do not apply to this native migration. Repository typography and established branding take precedence over those skills' generic new-site font suggestions. The session's Impeccable context setup had already loaded PRODUCT.md/DESIGN.md; no duplicate setup or web dependencies were introduced.

The latest owner instruction prioritizes **the original egui UI elements, layout, controls and behavior in GPUI first**. Further design improvements are deferred. Existing screenshots and source define the parity target; restoring clipped controls and broken focus remains necessary for that migration. Reference captures: `target/native-qa/{video-viewer-light,audio-viewer-dark,video-studio-empty-light,compress-empty-light,settings-voice-light}.png` and `gpui-app/artifacts/legacy-baseline-20261111-191110/`.

## Findings and changes

| Severity | Finding and impact | Change | Verification |
| --- | --- | --- | --- |
| P1 | Initial Compress picker immediately ran encoders, bypassing the existing queue workflow. | Restored Add files → quality/destination → Compress queued files; per-file status, cancellation and separate output preservation. | Source reviewed against `src/compress_view.rs`; integrated native interaction still required. |
| P1 | Initial media toolbar displaced the stage and omitted usable seeking/volume. | Restored centered stage, fitted frames, audio record art, seek track, orange transport, time/speed/volume row and collapsed queue. Seek and volume accept pointer dragging. | Original light/video and dark/audio screenshots inspected; current native comparison pending. |
| P1 | Borderless transport overrides removed visible keyboard focus. | Explicit accent border on focused transport controls. | Code verified; keyboard screenshot required. |
| P1 | Voice/AI controls could exceed a short settings viewport. | Whole panel scrolls; output has bounded height; Text and Instruction have visible labels. | Code verified; narrow settings capture required. |
| P1 | Clipboard query changes only repainted the input, leaving stale results. | Subscribe parent view to input changes; restore All/Text/Images/Files filtering, previews and distinct empty states. | Event paths reviewed; synthetic native typing/filter checks pending. |
| P1 | Late Video probe results could repopulate a discarded timeline. | Generation identity prevents stale completion insertion. | Code verified; cancellation regression pending. |
| P2 | Video's first migrated empty state exposed unrelated editing controls before import. | Restored Your cut, framed dark preview/import action and Video/Audio lanes. | Original source and baseline screenshot inspected. |
| P2 | Idle media repainted continuously. | Notify only for changing load/playback/frame state. | Code verified; native CPU measurement pending. |
| P2 | A failed AI process could deadlock behind a full stdout pipe. | Concurrent bounded response drain, timeout, cancellation and cleanup. | Code verified; synthetic subprocess test pending. |

## Measured contrast

Calculated WCAG relative luminance from actual RGB values, rather than judging screenshots alone:

| Foreground/background | Ratio |
| --- | ---: |
| Media muted light `#666c73` / `#fafafa` | 5.08:1 |
| Media muted dark `#b2bfc6` / `#16181b` | 9.45:1 |
| Audio metadata `#8badbc` / `#0f1c25` | 7.26:1 |
| Video hint `#8997a4` / `#0d1218` | 6.29:1 |
| Compress primary white / `#36676d` | 6.33:1 |
| Play icon white / `#eb6548` | 3.24:1 |

The orange play control contains a non-text icon; its measured contrast exceeds 3:1. These checks do not certify complete accessibility.

## Remaining release gates

- Native light/dark and narrow-window captures must confirm padding, wrapping, stage fit and visibility of controls. No screenshot parity claim is made for newly edited code before this pass.
- Media has pointer-anchored Control-scroll zoom and pan; native pinch events remain unsupported by GPUI 0.2.2. Keyboard routing and fullscreen chrome behavior still need validation. Queue scanning begins only after a folder is explicitly selected.
- Video's populated timeline still needs drag trim/reorder and preview/inspector layout refinement against the original behavior inventory.
- Clipboard file Copy now invokes an explicit one-shot native restore helper, retaining NSPasteboard file URL types. The compiled helper self-test passed with a synthetic file and missing ID on unique pasteboards. Capture/persistence reuse native exclusion rules and a private preview directory.
- Voice remains local and explicitly started; the stored Raphael Pocket voice/model/rate protocol is retained. Native microphone, stop/HUD and helper packaging checks remain required. No audio starts from visual QA initialization.
- Voice/clipboard inputs need remaining form labels and native accessibility inspection. Do not equate GPUI keyboard focus with a verified accessibility tree.

## Assessment

The initial utility button collections were visually inconsistent with the established product. The current implementation restores its task hierarchy, neutral surfaces and restrained accents while fixing concrete interaction gaps. A numerical design score would imply native validation that has not yet occurred; record it only after the renderer and keyboard pass. Preserve existing artwork, Inter typography, 125% scale and native engine behavior through that pass.

## Native inspection, 11 November 2026

Inspected six synthetic-fixture screens from `gpui-app/artifacts/utilities-native-20261111-192700/pass3/` (binary SHA-256 `b834b2a1718372785c72c131fba16d7668df67bad298b701670e56fdd2133587`): Video Studio and Compress in normal light/narrow dark, video preview in light, and silent audio in dark. Normal Video Studio, Compress and audio retain padded edges and visible controls. At 640×600, utility content scrolls and Compress wraps its quality/destination controls. The video media stage pushed its transport below the window: replaced whole-window estimation with measured panel bounds, alongside the shell's remaining-height wrapper. This correction requires a rebuilt screenshot.

Interaction checks were **not passed**: the native pointer guard refused the audio click when its target was not the foreground test-owned window, and fast OCR split “Add files” as “Add f iles”, preventing the compression locator. Accurate Vision OCR timed out. No microphone, voice cloning, real clipboard or private documents were used. All generated input fixture hashes remained unchanged, and all test-owned processes were stopped.

Further workflow restoration adds Finder reveal for completed compression output, explicit native clipboard popup access, and bounded text/image/file previews with source/type/date/count information. The popup retains existing global-paste and shortcut behavior; opening it does not enable capture. GPUI file Copy uses the bounded one-shot helper protocol. These additions remain subject to the next compiler/native gate.

## Second native pass

Fresh binary `dbc52f6f63cb1af019916de785799be09914105b05d109543944ba767a66a1c8` passed the root's 60-test gate. Captures in `gpui-app/artifacts/utilities-native-20261111-192700/verification/` confirm the corrected video stage leaves seek, transport, time, speed and volume fully visible. Audio clicking changed the play icon to pause and advanced the seek progress; the timer remained below one second at capture, so the strict interaction assertion did not pass. Focus then replaced the orange play background, reducing dark icon contrast; the current source preserves the orange background in hover/focus.

Isolated Clipboard and Voice captures in `.../panels/` used NO_PREFS plus a synthetic clipboard directory. Both themes captured; the narrow Voice text field collapsed and received an explicit full-width wrapper. Shared input placeholder contrast was reported to the editing agent. The Swift one-shot clipboard restore self-test passed on unique synthetic pasteboards. Subsequent native pointer/picker actions still hit Stage Manager's hidden/transformed-window condition despite guarded activation, so no clipboard filtering, compression-picker or keyboard-playback acceptance claim is made. Every test-owned process stopped and synthetic fixture contents remained unchanged.

## Third native pass and original controls

Binary `f3e0130f63109429f946c7b697c3c63e571b69318d3090f837103e4a2489e3ec` passed 63 integrated tests, including selected-audio timing/gain and title range validation. Video now retains the original populated preview, Properties/Transitions/Text inspector, export destination, quality, source trim, clip ordering buttons, exact audio timing/gain, title text/timing/size/placement and labeled timeline lanes. Paused frames decode locally; export keeps the original FFmpeg pipeline. Gesture parity and native exported-title validation remain outstanding.

The corrected native capture/input harness completed real **Add files → queued → Compress queued files** interaction: the new separate PNG was 10,157 bytes versus the original 22,237 bytes. Clipboard Images/Text filters and image/text previews passed against an isolated three-item synthetic history with capture paused. Screenshots and machine-readable results are in `gpui-app/artifacts/utilities-native-20261111-192700/base-controls/`; source fixture hashes remained unchanged and all owned processes stopped.

Video's import button was visible and correctly padded in the saved screenshot, but fast OCR missed its light-on-dark label, so the export workflow is not yet an acceptance pass. Audio opening exposed a real GPUI panic (`hover style already set`): the orange Play override registered a second hover style on the shared button. The fix passes an orange palette to its existing primary-button implementation and registers no duplicate interaction styles; a rebuilt playback check is required. Clipboard still needs the original compact list/detail arrangement, and media needs narrow queue/fullscreen parity.

## Next source checkpoint

The rebuilt 66-test checkpoint includes the audio hover fix. Subsequent source work mounts Video edge trim, clip reorder and horizontal swipe seek while retaining original range validation, transition reset and linked-audio reconciliation. Pointer deltas use the drag's initial source range and scale, with a focused regression for source bounds/minimum clip length. Narrow media now places the queue below the stage as the original does. These gesture/layout changes await their next integrated build and native pass.

Voice restores Read aloud/Dictation tabs, direct reading-voice and spoken-language lists, and a keyboard/pointer reading-pace slider. Explicit changes emit preferences events; construction and rendering do not emit, change the selected voice, start audio, load cloned profiles or start a recorder. Raphael Pocket's existing model and fixed 0.85× protocol remain untouched. Voice tab/chooser screenshots are queued; host-dependent Read PDF integration remains pending.

The host now resolves Read PDF through the retained document/page and persists explicit voice preferences separately. Global Dictate anywhere reuses the original native helper, modifier shortcut choices, language updates, status/transcript protocol and shutdown behavior. Its adapter defaults off; the host may resume only saved GPUI opt-in outside NO_PREFS/test runs. The original status/protocol regressions are retained. No system permissions were changed, microphone opened or global shortcut activated during this work.

Clipboard's next source checkpoint restores the original master/detail arrangement: fixed-width list, PINNED/RECENT groups, source/type/count metadata and persistent preview/actions. A virtual list bounds rendering work; narrow windows stack the same panes. Global Paste remains in the existing native popup. Media speed now offers the original six direct choices rather than cycling. These new surfaces require updated native captures; earlier clipboard filter passes apply to the previous card renderer only.

## Verified native checkpoint `abc0e50871`

The 70-test binary passed these real native workflows with synthetic fixtures only:

- Audio Space play/pause advanced the timer to about three seconds; screenshot confirms the orange icon, seek/volume controls and padded bottom edge.
- Voice Read aloud/Dictation tabs and explicit reading-voice chooser worked. Dictate anywhere remained Off; no recorder, speech synthesis, clone generation or global shortcut was started.
- Clipboard master/detail image/text filters displayed the expected preview and metadata. Typing an unmatched search produced the original empty state. Capture remained paused.
- Video import showed a decoded still frame. Adding a second four-second clip, choosing a 0.6-second Dissolve, editing a title and exporting through the native destination picker produced a **7.4-second MP4**. FFmpeg extracted a five-second frame; OCR and visual inspection both confirmed **Native title** in the output.

Evidence: `gpui-app/artifacts/utilities-native-20261111-192700/video-audio-retry/` and `video-export-final/`. All owned processes stopped and fixture hashes remained unchanged. The final Properties-header assertion exposed retained inspector scroll position, so that case is not marked wholly passed despite verified export; the next source uses separate scroll identities per inspector panel. Fullscreen controls/idle behavior, paused queue-load repaint, narrow queue and direct speed choice still require rebuilt native coverage. Images parity is now a separate active port; these utility results do not imply Images completion.

## Images first source checkpoint

The retained Lightcraft engine now backs an empty library, explicit multi-file import, a virtual photo grid, detail view/filmstrip and original inspector commands. The inspector uses the engine's control specifications for ranges, defaults, steps and formatting; slider drags use begin/end interaction commands to preserve one undo action. Crop, presets, versions, metadata, keywords and basic masks have working engine routes. Photo processing stays local and source files retain the existing separate-save/export safeguards.

Original reference: `target/native-qa/images-library-light.png` and `../lightcraft/crates/ui-egui/src/panels/`. The checkpoint compiles after mounting its controls module. Native empty/import/edit/undo/export validation is still pending; the earlier Images adapter regression passes. Full original library organization, docking, numeric-entry controls, curve editing, mask refinements and complete tool-strip behavior remain open. This checkpoint is not a claim of full Images parity.

The next, unbuilt source checkpoint adds guarded Images keyboard commands, numeric adjustment entry, double-click label reset, all registered profiles in a bounded chooser and virtual filmstrip access beyond the first 128 photos. Fit/100% uses the engine's native cropped output size. Explicit file drops reuse the same import worker; import validates the successfully selected source before anchoring saved adjustments. A focused regression exercises imported-photo slider drag coalescing and original-byte preservation. Native evidence for these additions remains pending.

Clipboard now exposes separate GPUI preference events and the original Reader/Clipboard/Read selection shortcut settings. Recorder focus uses its own key context so application commands cannot run while choosing a shortcut. Original key reservations and collision checks are retained. Viewing settings starts no helper; explicit capture consent or shortcut selection controls activation. The host persists only GPUI consent, and NO_PREFS suppresses restored capture. This addition awaits the next integrated compiler/native gate.

## Images native checkpoint `686979af6a`

`gpui-app/artifacts/images-native-20261111/pass-210502/` confirms empty light and narrow dark layouts, native file import and unchanged fixture bytes. Both test-owned processes stopped. The import exposed a real decoder integration error: the new Lightcraft sessions had no filesystem hooks, leaving thumbnail/detail rendering unavailable and preventing export. The first script also used an exact OCR match for “Detail”, which Vision merged with the photo count; this locator is corrected for the retry. No edit/export acceptance pass is claimed.

The next source centralizes every Images session/worker on `Session::new().with_fs().with_system_clock()`, preserving disabled automatic XMP writes and bounded caches. This installs the original native decoders without reading files or launching services during construction. A regression now checks actual decoded pixels and monochrome export, rather than only catalog mutations. Native retry requires a rebuilt binary. Capture also showed empty text children in composed buttons; the shared component owner is fixing the resulting icon-label overlap and blank thumbnail padding.

Clipboard adds separate `shortcuts_enabled` consent so an explicitly chosen global shortcut can remain available with capture paused. Old GPUI preferences default that bit to false; serialization preserves shortcut consent without enabling capture. Shutdown stops the helper without overwriting either saved consent flag.

The integrated 75-test gate passed, including decoded image-preview/export pixels, imported-photo slider undo and old clipboard preference defaults. Binary `ea6f8cf9cc131c7b4862880ffd621cf15cef1051543b09e65356a0af40f1a6ea` contains these fixes; native Images retry is the next acceptance gate.

The retry in `gpui-app/artifacts/images-native-20261111/pass-211213/` reached import and then crashed while the first thumbnail initialized Lightcraft's GPU pipeline. Diagnostic `/Users/nikhilkaushik/Library/Logs/DiagnosticReports/polymath-gpui-2026-11-11-211240.ips` reports a stack-guard protection fault on `com.apple.root.user-initiated-qos`; the stack passes through recursive Naga validation, `lightcraft_gpu::Gpu::new`, `render_now` and the thumbnail task. A scoped `crash-summary.json` preserves that evidence. Both owned processes stopped, and the source fixture remained unchanged. No edit/export pass is claimed.

The subsequent source replaces GPUI/GCD image-processing tasks with two retained native workers, each with an 8 MiB stack and a shared bounded queue. Wakeable results return to GPUI without blocking its UI thread. This preserves original GPU processing, avoids a new thread for each frame/thumbnail, reports failures and exposes Retry preview instead of repeatedly resubmitting failed thumbnails. A representative 640×480 worker-render regression supplements the smaller pixel test. This fix requires the next compiler and native gates.

## Images worker checkpoint `6666b9e75f`

All 83 integrated tests passed, including the new worker-render case. Native captures in `gpui-app/artifacts/images-native-20261111/pass-212031/` show an imported blue thumbnail and the full decoded detail preview/filmstrip with no crash. Both captures were visually inspected. Attempts in `pass-211928/`, `pass-212031/` and `pass-212204/` stopped at foreground/pointer ownership guards; the middle attempt found another window covering the far-right Edit control despite the test app being foreground. These are incomplete interaction checks, not export passes. All six test-owned processes stopped and fixture hashes stayed unchanged. The retry script now opens Edit with the original E shortcut after focusing the photo canvas.

The detail capture exposed filmstrip/footer clipping. The next source clamps the filmstrip viewport, constrains its vertical overflow and removes empty rating rows. It also exposes separate running-write and cancellation APIs: save/export workers remain tracked until completion, pending picker results are invalidated on cancellation, and only incomplete newly created outputs are removed. Existing destinations are preserved; adjustment saves keep atomic rename. These lifecycle/layout changes await the next integrated gate.

## Images native checkpoint `0ba7715897`

All 86 integrated tests passed, including the write-cancellation regression. Native evidence in `gpui-app/artifacts/images-native-20261111/pass-214300/report.json` now passes the complete synthetic workflow: native Import, decoded thumbnail/detail, E to open Edit, B&W, native PNG export, menu Undo and a second export. The 640×480 monochrome PNG has mean RGB `[93,93,93]`; Undo restores exactly `[48,96,144]`. The original photo hash is unchanged. Light detail and dark narrow screenshots were visually inspected, including the corrected filmstrip/footer. Both owned processes stopped. These passes validate the implemented image editing path, not full original Images feature parity; the absent Versions icon and remaining retouch/history/library controls are still tracked.

The next source checkpoint keeps one retained Images workspace across file opens. It loads only its separate GPUI catalog, queues file opens during load/import/save, preserves edits and engine undo across imports, and preserves the current catalog on failure. Duplicate selection retains redo. Saving writes the whole GPUI workspace atomically; an unreadable saved catalog is preserved rather than overwritten. NO_PREFS starts isolated unless an explicit absolute synthetic catalog directory is supplied. Added regressions cover multi-photo edits/undo, failed imports, duplicate redo and catalog roundtrip/cancellation. This shared-workspace checkpoint still needs integrated compilation and native persistence validation.

## Images retained-library checkpoint `6b62c20ece`

The 91-test integrated gate passed, including shared-library edits/undo and atomic catalog persistence. `gpui-app/artifacts/images-workspace-native-20261111-220049/report.json` passes native first-photo B&W/save, second-photo import without losing the first settings, dark restart with both photos/edits, and opening an existing path without duplication. Assertions inspect the synthetic catalog's actual develop settings; the dark library screenshot also shows the first thumbnail monochrome and the second in color. All three owned processes stopped. Both source hashes are unchanged, and the catalog lives only in the explicit artifact directory.

The following mounted source restores Remove/Heal/Clone/Content-Aware, Red/Pet Eye, History, the original icon-only tool strip, source/target pins and crop-aware drags. Heavy analysis uses the bounded image workers, and Visualize Spots uses the existing pipeline overlay. A geometry regression covers rotated/flipped crop mapping. Automatic catalog saves use one timer, a 700 ms idle debounce, visible failures and the existing cancellation/quit lifecycle; failed writes leave edits dirty and do not repeatedly retry the same revision. NO_PREFS remains isolated. This new checkpoint requires compilation and native retouch/autosave validation. Full export options, library organization, tone-curve editing, Before/After, complete mask controls and About remain open.

The retouch/autosave source compiled successfully in the next integrated gate: **99 tests passed**, including crop/flip mapping. Native retouch/history/autosave validation is prepared in `gpui-app/tests/images_retouch_native.py` and remains pending; the earlier native export and shared-library results apply to their recorded binaries.

## Images retouch/autosave checkpoint `4663a322eb`

`gpui-app/artifacts/images-retouch-native-20261111-222511/report.json` passes automatic import persistence, B&W persistence without a Save action, native Clone-stroke creation, History restoration, CmdZ restoration of the stroke and dark restart with that stroke retained. Assertions read actual catalog settings/history, and the dark retouch capture was visually inspected. Both test-owned processes stopped; the synthetic source hash is unchanged. The earlier attempt in `...222417/` passed through Clone persistence and History display but stopped at an exact OCR label that included the adjacent clock glyph; the retry changes only that label match.

Red Eye, Visualize Spots and source-pin dragging still need dedicated native checks. Full export preparation is currently unmounted and reuses the original engine's formats, option validation, output placement and original-file guard; current production-visible export remains the previously validated PNG path until that checkpoint is complete.

## Original Images export candidate

The full Export form is now mounted for the next integrated compiler gate. It exposes the original engine's file formats, depths/color spaces, HDR, JPEG XL options, resize/PPI, sharpening, metadata/location, text/graphic watermarks, naming, destination/subfolder, conflict handling and explicit Apple Photos option. The separate GPUI snapshot now preserves user export presets and last choices with backward-compatible defaults. Main Export opens this form; File also retains the verified quick PNG path.

Export prepares the selection once and runs original placement one photo at a time on a retained 8 MiB image worker. This keeps shader compilation off the engine's default-stack batch lanes after the diagnosed Naga crash, while retaining original guards, unique/overwrite/skip behavior and per-file atomic writes. Progress/cancel integrates the existing quit lifecycle. Added regressions check actual resized PNG dimensions, uniqueness, original protection and preset snapshot/discard behavior; they have not run yet. `gpui-app/tests/images_export_native.py` is prepared but not yet executed. The new form still needs visual/input validation; watermark preview and arbitrary color picking remain to port.

The integrated export checkpoint passed in `gpui-app/artifacts/dialog-gallery-tests-3.log`: **106 tests passed**, including actual resized PNG writing, unique output placement/source protection and export preset persistence/discard. Native form validation remains queued for the freshly built binary. The earlier first compile found a GPUI tuple ID conversion error in choice buttons; switching to the supported string/index ID pair resolved it.

## Original Images library and curve candidate

The next mounted source restores catalog-derived album/folder/date/keyword/Local navigation, cached virtual rows, original metadata-aware search and Recently Added filtering, album create/rename/move/delete and membership commands, current-filter Smart Albums, modifier selection/CmdA and explicitly selected folder import through the original bounded walker. It does not scan at startup. Local files stay separate from imported library photos, matching the original engine's album rules. The new regression exercises Local separation and undoable album deletion without touching any disk source.

The original tone-curve canvas now uses Lightcraft's monotone interpolation, parametric equation, histogram, RGB channel points, add/delete/drag, Option fine adjustments, one interaction undo, channel reset and existing presets. Neighbor constraints handle close/unsorted imported points. These new sources still need integrated compilation and native checks. Full Smart Album rule editing, complete Import options, curve preset management/targeted adjustment, remaining masks, Before/After and About remain open.

About Images is also mounted for that next gate. It uses the original contributor/model data embedded from Lightcraft, checks `people_entry` and the explicit `people.toml` settings before showing optional names, and preserves name modes, sorting, grab-bag/table and model counts. Table headers sort as in the original. A consent regression is included. Before/After rendering/layout helpers are still unmounted, so they are not part of this compiler candidate.

## Images Export native checkpoint `0376c52bf7`

`gpui-app/artifacts/images-export-native-20261111-234326/report.json` passes the native full Export form workflow: PNG selection, long-edge 320, explicit naming/destination, actual 320×240 output, a second `resized-2.png` that preserves the first, recalled settings and dark restart. The separate synthetic catalog retains the actual format, resize, naming and destination. Light destination and dark full-form captures were visually inspected: padded content, scrollable settings and fixed footer controls remain visible. Both owned PIDs stopped and the fixture hash is unchanged. This gate does not cover every codec, watermark, HDR, Apple Photos integration or narrow-window export form. Library organization, curve and About sources are newer than this binary and still await the next compiler/native gates.

## Images library/curve/About compiler checkpoint `1ae5cad3`

The integrated gate passed **110 tests** and built the library organization, tone curve and About candidate. The first compile exposed wildcard-imported `gpui::test` in the curve test module; importing only the tested helper resolved it without raising recursion limits. Native library/album/undo/restart/About and curve-point/undo checks are prepared in `tests/images_library_native.py` and `tests/images_curve_native.py`; they remain queued on this binary.

## Next Before/After and Masking source checkpoint

Before/After now renders the original import/session baseline with the current crop/orientation, on the retained bounded workers. Original Y, Shift-Y, Option-Y, Option-Shift-Y and backslash select the corresponding side-by-side, split, stacked and Original views. Splits drag; copy/swap/reset use the existing engine commands. Slash restores Filmstrip toggling except when refreshing a selected Remove spot. History remains on the original tool strip and Window menu. Geometry and actual before/after pixel regressions await the next integrated gate.

Masking now exposes all 17 original local adjustment ranges, Amount/Refine Edges, brush size/feather/flow/erase/Auto Mask, component selection and Add/Subtract/Intersect, mask/component names and duplicate/invert/delete, mask reordering, and original overlay modes/colors/opacity with O/Shift-O. Brush/gradient/color gestures retain crop mapping and original commands. Changing away from Masking removes the rendered overlay. Object/Describe use bounded background commands and display model errors; the existing combined-app engine lacks its optional SAM feature, so this work does not enable models, downloads or remote inference. No masking native pass is claimed. Remaining work includes gradient handles, range-specific controls, full model-install workflow, Import options, Smart Album rules, curve preset management/targeted adjustment and export watermark preview.

## Images organization/About and curve native checkpoint `1ae5cad3ab`

`gpui-app/artifacts/images-library-native-20261112-001822/report.json` passes 15 checks: explicit native folder import, two-photo album membership, undo/redo without losing photos, sidebar/date/keyword groups, original About/contributor/model tabs and dark restart with album contents. The first scoped run passed import/album/undo but expected By Date below an expanded folder tree; the retry collapses Folders before inspecting the following groups. All owned PIDs stopped and synthetic originals stayed unchanged.

`gpui-app/artifacts/images-curve-native-20261112-002039/report.json` passes native RGB point creation, actual catalog autosave, a single CmdZ returning the curve to its empty identity representation, and redo restoring the point. The earlier run stopped at ambiguous OCR substrings (Light inside Highlights, Color profile); the corrected locator restricts itself to the inspector's section labels. The final curve, dark album, contributor and model captures were visually inspected. Curve presets/drag/delete, narrow About tables and every organization command are not claimed by these scoped passes. Before/After and expanded Masking remain newer source pending the next compiler/native gates.

## Before/After and Masking compiler checkpoint `acd4a50675`

The integrated gate passed **122 tests**, including real before/after render pixels with a shared crop and original-source preservation. A Masking child was initially appended inside a button-variant expression; moving it after that button fixed the ownership error. Native before/after pixel/layout and brush/exposure/undo checks are prepared in `tests/images_compare_native.py` and `tests/images_mask_native.py`, queued on this binary.

The next source restores original luminance-range handles, Smoothness and map, color-range Pick/Refine and object/prompt edge controls. The adapter-only 32 MP and 256 MiB import rejection is removed; original engine probes, decoder limits, proxies and memory work gates remain responsible for media bounds. A real 48 MP compressed fixture tests open and library import without rendering a full-size export. These changes await compilation. Full Import review selection/options and a private journal-before-Move recovery adapter are mounted only under tests; production Import still uses the validated add-in-place flow until journal recovery, cancellation and review UI are integrated.

## Images comparison and scoped mask native checkpoint `acd4a50675`

`gpui-app/artifacts/images-compare-native-20261112-005734/report.json` passes eight checks: decoded photo, monochrome edit, original Y/Shift-Y/Option-Y/Option-Shift-Y layouts, backslash Original and return to the edited view. Actual blue and monochrome pixel regions verify every mode, while the catalog retains B&W and the source hash stays unchanged. Side-by-side and split-stacked captures were visually inspected; the stage, filmstrip and inspector remain padded. PID 8786 stopped.

`gpui-app/artifacts/images-mask-native-20261112-005837/report.json` passes native brush-mask creation, an actual multi-point stroke, automatic catalog persistence, one-step undo and redo. The overlay capture was inspected. The next numeric check stopped because Vision read the visible `0.00` Exposure value as `o.00`; the test now accepts either spelling within the same row. Subsequent retries stopped at a foreground refusal (`...010014`, no Brush event posted) and ScreenCaptureKit stream failure (`...132105`, before any checks). All owned PIDs stopped and sources remained unchanged. Exact numeric entry, its immediate undo, and dark restart remain unverified by this scoped gate; the queued source explicitly restores the Images focus handle after numeric submission.

The next compiler candidate also includes component blend-mode controls and a recovery boundary regression rejecting import destinations that resolve through symlinks into the temporary journal. Original Import state/field views are prepared but unmounted; transaction/selection tests run before the production review and cancellation/recovery lifecycle are enabled.

## High-resolution/range/recovery compiler checkpoint `9cade34ae5`

The integrated gate passed **133 tests** and built successfully. This includes the original engine's 48 MP open/import path, interrupted Move recovery, preservation of damaged recovery evidence, rejection of a destination resolving inside the temporary journal, and original review selection rules. Native masking/range validation remains queued on this binary.

The next mounted checkpoint restores the original Import review: virtual candidate thumbnails and check/type/range selection, Add in place/Copy/Move, destination/folder organization/rename/DNG, existing or new album, presets/metadata/keywords and Recently Deleted choices. Scanning uses original engine probes with explicit cancellation; previews use at most two existing image workers. Move uses the tested private journal and finishes the atomic workspace handoff before the job leaves quit tracking. Startup attempts pending recovery before loading the workspace; failures preserve the last catalog and show Retry Recovery while mutations remain blocked. Successful imports append their undo to the retained history. A new actual Copy/album/keyword/undo/source-preservation regression is awaiting compilation. No native pass for this newly mounted review is claimed yet.

The same upcoming checkpoint also ports original geometric mask handles: linear endpoints, radial center/radii/rotation, source-coordinate component drags grouped into one undo, Show Pins, brush cursor rings and Option to reverse Add/Erase. Geometry remains independent of GPUI and has focused aspect-ratio/handle regressions. Before/After labels are restored. These additions are source candidates, not yet compiler or native passes; the current `9cade34ae5` QA binary contains the earlier range-controls checkpoint only.

## Original Import/mask geometry compiler checkpoint `35961375d7`

The integrated gate passed **140 tests** and the debug build completed. The new reviewed Copy test verifies actual output bytes, album/keywords, preservation of prior edits/history, one import undo step and catalog persistence. Original radial aspect-ratio/Option sizing and linear endpoint/center semantics pass their regressions. Full native Import and the remaining mask/range workflows are queued on this binary; no new native pass is implied by the compiler result.

A later source-only recovery fix handles interruption immediately after creating an empty transaction reservation, before publishing any manifest or touching a source. Only an empty directory is removed; unknown files and the saved catalog are preserved. Its regression awaits the next compiler gate and is newer than `35961375d7`.

## Slides embedded media host candidate

The original Slides playback host now prepares probes and video decoders through one retained 8 MiB worker with eight queued jobs. Initialization preserves later pause/seek requests; stopped or replaced requests cancel their token and drop their result receiver. Paused initialization does not open audio. A dormant factory reuses the existing CpalOut, and the original Player/VideoFeed retain playback, mixing, seeking and bounded decoded frame queues. Editor and Show can share the host through `tick_status` without constructing another engine Session. Failed initialization remains visible and retryable; paused video arrival polling is bounded.

Focused tests cover a real WAV probe, seek/pause during loading without starting output, stale initialization rejection and owner-specific cleanup. These are formatted source candidates awaiting the coordinated compiler gate. GIF decoding remains the original render cache path; no new native playback pass is claimed. The fast Raphael voice selection and models are unchanged.

## Images native mask/range checkpoint `35961375d7`

`gpui-app/artifacts/images-mask-native-20261112-142454/report.json` passes all ten checks: decoded photo, original Masking controls, actual multi-point brush stroke and autosave, one-step undo/redo, Exposure 1.25 entry, immediate numeric undo retaining the stroke, and dark restart. Both owned processes stopped; the synthetic source hash stayed unchanged. The local-adjustment capture was visually inspected.

`gpui-app/artifacts/images-mask-ranges-native-20261112-142706/report.json` passes ten checks: luminance creation, Smoothness updating both feathers, one-step undo, color-range sampling, exact Refine entry/undo retaining the sample, and dark restart. The first run (`...142554`) exposed a wrapped Luminance tile label. The scoped retry locates the visible substring; source now restores the original measured-label grid policy and single-line text. The color-range capture was inspected; all owned processes stopped.

Import review (`images-import-native-20261112-142936/report.json`) passes native folder scanning, two candidates, check/uncheck, Copy selection and native destination choice. It stops before committing because later Folders choices are below the modal viewport; the test must scroll the options before selection. The earlier run (`...142817`) stopped only because Vision read zero as O; the locator now accepts that ambiguity solely in the explicit selection count. Both Import processes stopped and both synthetic Copy sources and the Move source remain intact. Full native Copy/Move, import undo and dark duplicate review remain pending; compiler transaction regressions are separate evidence. The failure capture was inspected.

The coordinated `contextual-controls-tests-3.log` gate passes **148 tests**, including both Slides asynchronous-host regressions and the interrupted empty import-reservation regression. Actual masking label measurement uses the same Window text system as the existing photo comparison labels; the inspector receives that Window from its render caller. The upcoming binary/native gate is separate from this test pass.

## Smart Album source candidate

New Smart Album now opens the original rules workflow, while New Smart Album from Filter retains the existing filter-snapshot command. The retained editor supports all/any/none, nested groups, original field/operator catalogs, typed text/number/date/ranges, relative-date units, choices/booleans/album references, per-rule validation and a match count cached by rules/catalog revision. Invalid typed numbers remain visible for validation; shutter fractions and date precision are retained. Self/cyclic album references are blocked. Existing smart albums expose Edit Smart Album; submission uses the original atomic name-and-rules command, preserving one undo step and folder constraints.

This source slice is mounted for the next coordinated compiler gate. The same candidate now includes the original year/month/day calendar choices, precision-preserving dates, range bounds and a leap-day/boundary regression. Native Smart Album acceptance and the richer album-tree picker remain pending; no complete rule-editor parity is claimed yet. The 9885 checkpoint does not contain this source.

## Full Import native checkpoint `87935d8293`

`gpui-app/artifacts/images-import-native-20261112-150905/report.json` passes all **14 checks** with guarded scrolling: native folder review/check-uncheck, actual Copy with verified file hashes and album/keywords, one-step import undo/redo, explicit Move with durable catalog record and completed journal cleanup, dark 760×680 restart with all three photos, and duplicate review defaulting unchecked. Both Copy sources remained unchanged; the explicitly moved synthetic source has a verified destination. Owned PIDs 28234 and 28441 stopped.

Copy options, Move confirmation choice and dark narrow duplicate-review captures were visually inspected. Padding remains visible and the fixed footer stays reachable while the options scroll. This closes the prior scoped Copy/Move acceptance gap; uncommon codecs, DNG conversion, every naming template and interrupted native-process recovery are not implied by this workflow (the journal interruption cases have separate compiler regressions).

## Smart Album compiler checkpoint and Presets candidate

The coordinated `base-controls-tests-2.log` gate passes **154 tests** and the QA binary is `2618ea972cb11ba3ef72bc8a4451d14952d3753f6f6ad2d7b7a816de5382daae`. It includes the Smart Album rule editor and original date calendar. Smart native acceptance is queued; this compiler pass does not imply that native workflow has passed.

The next source checkpoint restores the separate Presets column, grouped virtual rows, original create/settings checklist, favorites, update/rename/move/delete, guarded last-preset Amount adjustment, and native preset/profile import and preset export. User presets, built-in favorites and imported profile metadata persist in the separate GPUI snapshot; autosave observes preset generations without comparing all preset data on every frame. Imported LUT files use a private GPUI store. The original source photo/profile paths are protected during export, and worker cancellation remains part of quit tracking. Focused persistence/discard/late-save and export/reimport/source-preservation tests await the next compiler gate. Original preset thumbnails/hover preview and the full profile browser remain pending.

This candidate also restores the disabled zero-photo Import action and preserves GIF clocks when only the Slides audio output is reset, while exposing explicit GIF reset on document replacement. Native tests continue against the fixed 2618 binary until the full GUI queue releases.

## Smart native scoped checkpoint `2618ea972c`

`images-smart-native-20261112-153508/report.json` passes five scoped checks: empty library, explicit one-photo Import review, actual library membership, loaded library, and original Smart rules dialog. Name typing and the initial live count are visible. The run stops because Vision omitted the clearly visible numeric `3`; the prior run `...153422` had only a three-dot/Unicode-ellipsis locator mismatch. Both failure captures were inspected. No application defect is established by either locator failure. The next test uses the inspected operator/value-field geometry when the isolated digit is omitted. Smart create/edit/undo and dark restart remain pending. Owned PIDs 33498 and 33714 stopped; both synthetic source hashes stayed unchanged.

## Presets compiler checkpoint `cb9335ed57`

The coordinated `original-widgets-tests-3.log` gate passes **170 tests** and the debug build completed. The new persistence tests cover preset-only dirty tracking, private snapshot restore/discard and edits arriving after a save snapshot. The export test verifies protected originals/cancelled destinations, actual `.lcpreset` reimport and original duplicate skipping. Its first fixture used an identical built-in, correctly producing zero imports; the corrected fixture uses a distinct synthetic user preset and explicitly tests duplicate behavior. Native Presets acceptance remains queued on `cb9335ed571eec751a4e02360f03683f2f8bc060258e26f58f62be5cbd7ac8d0`.

The following source candidate restores original Versions Named/Auto tabs, newest-first rows, look thumbnails/dates/current indicators, rename, update, Set as Before and context deletion. A shared bounded variant cache uses the two retained image workers. Original temporary hover previews render alternate settings without committing them; Presets gains Show Thumbnails and those hover previews. A real-pixel regression checks that temporary monochrome preview preserves current edits, crop, undo and source bytes. This newer slice is formatted but awaits compilation/native verification. Crop handles and full profile-browser parity remain open.
