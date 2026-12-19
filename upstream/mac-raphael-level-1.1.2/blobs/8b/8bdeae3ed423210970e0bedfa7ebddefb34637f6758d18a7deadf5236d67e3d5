# December full-target migration: candidate feature guide

**Candidate source: Polymath 1.0.3/build83. Not yet delivered. Installed Polymath
1.0.2 remains unchanged.** The complete host library suite and selected engine
regressions pass, alongside scoped native routes/capture reviews. Final packaged
runtime and signed release acceptance remain pending. These results do not
establish that every workflow below has been exhaustively checked.

This advances the complete frozen editor/framework trees, then adapts them to the
combined native app. The [21,840 incoming commit IDs](incoming.csv) include merges,
reversions, replacements and internal fixes; they are not 21,840 separate features
or individually tested changes. [Full source scope](FULL_TARGET_SCOPE.md) records
exact pins and exclusions. This guide highlights user-visible additions and
changed workflows, rather than presenting every existing command as new.

## Already in the 1.0.2 baseline

The first **17 backport batches** remain the starting point: Reader thumbnail
refresh and dialog closing; Writer bounded document reopening, date-field tokens
and paste routing; Sheets spill-backed validation, header Paste Special and Page
Setup orientation/margins; Slides group dragging, Find highlighting and transition
cut timing; Images toast layering and filmstrip dividers; AAC continuity/frame
bounds; PDF stream clipping; and shortcut-recorder F6 handling. Their prior results
are in [the batch ledger](batches.json). They must keep working through the larger
migration; they are not newly delivered again by this candidate.

Page-deletion confirmation and bulk comment deletion are later candidate work.
Their focused results do not imply delivery or full-target acceptance.

## What the full target adds or changes

Source paths below are relative to the **reconstructed full-source workspace**
(`polymath`, `reader`, `writer`, etc.). In the migration checkout, that candidate
currently lives under `artifacts/full-upstream`; older live sibling sources are
not the implementation being described.

| Area | Candidate capabilities and workflow changes | Where to inspect |
| --- | --- | --- |
| **Reader / PDF Tools** | Page deletion asks for confirmation across thumbnail menus, Organize controls and keyboard entry points, with Cancel as the safe default and document/revision checks against stale requests. The wider target also brings changes to batch Bates numbering, header/footer updates, rulers and page boxes, measurement groups, optimizer controls, forms and PDF text editing. These include improvements to existing tools, not a claim that each tool is new. | Reader **All tools**, Organize, Bates numbering, Header and footer, Audit space usage, and View rulers. Source: `reader/crates/ui-egui/src/editing.rs`, `dialogs/bates_files_ui.rs`, `dialogs/marks_ui.rs`, `workflows/optimize_ui.rs`, `tools/measure_ui.rs`, `shown_boxes.rs`, `tools/edit_text_ui.rs`. |
| **Writer** | Review can delete all comments or only resolved comments while preserving selection and undo. Further target changes address mixed-direction text and accessibility geometry, Read Mode tables, equation navigation, table insertion/formatting, and retained revision references during Accept/Reject operations. Markdown/plain-text editing and existing document formats remain part of the host. | **Review → Delete**, Review changes, Read Mode, and ordinary table/equation editing. Source: `writer/crates/ui-egui/src/ribbon/review.rs`, `a11y.rs`, `writer/crates/engine/src/cmd/review.rs`, `writer/crates/layout/src`, `writer/crates/doc/src/bidi.rs`. |
| **Sheets** | Pareto charts are available in the chart choices. Validation dropdown search and very large list handling gain bounded work and explicit incomplete-check behavior; this extends the earlier spill-list backport. The target also improves validation during table expansion, advanced filtering, live named/PivotChart references and rotated chart drawing. Existing Page Setup, clipboard and workbook workflows are reconciled with the new controls. | **Insert → Charts → Pareto**, **Data → Data Validation**, filter menus and chart formatting. Source: `sheets/crates/ui-egui/src/ribbon/insert.rs`, `dialogs/charts.rs`, `chartview.rs`, `sheets/crates/engine/src/cmd/data/validation.rs`, `sheets/crates/ui-egui/tests/it/validation_list_search.rs`. |
| **Slides** | The target's native ribbon, dialogs and command catalog are adapted to the combined host. Presentation, notes, Find, comparison/reuse and editing flows are retained through that rewrite. PPTX conversion now preserves target semantics such as explicitly empty run effects, hidden/deleted chart axes and deleted legend entries. Host adaptations preserve one-screen presentation, display changes and native fullscreen exit; mobile theme-color fields stack into readable touch rows. | Design → Colors, View → Notes/Ruler, Home → Find, Review → Compare, Reuse Slides, Slide Show. Source: `slides/crates/ui-egui/src/app/catalog.rs`, `dialogs/theme_colors.rs`, `dialogs/find.rs`, `show.rs`, `slides/crates/pptx/src/convert.rs`, `slides/crates/render/src/chart.rs`. |
| **Images** | Histogram tools gain a vectorscope, luma waveform and pixel-value inspection, with keyboard-accessible scope choices. Crop editing adds an optional fixed-frame interaction in which the photo moves beneath the crop, alongside the existing box-moving behavior. Target RAW changes include preserving as-shot white-balance multipliers for already balanced samples. The incoming Map tracklog menu loads local GPX, draws and fits tracks, chooses the active track/camera offset, and auto-tags selected photos in one undo step; the scoped offline native acceptance route passes with unchanged source/cache checks. These editor capabilities do not re-enable rejected dedicated utility shortcuts. | Histogram scope menu and tabs; Crop controls in the image editor; Map → Tracklog. Source: `lightcraft/crates/ui-egui/src/panels/scopes.rs`, `panels/right/crop.rs`, `panels/detail/crop.rs`, `lightcraft/crates/raw/src/convert.rs`. |
| **Media / playback** | The player adapter now includes source implementations for MJPEG/raw MOV, Matroska MJPEG, Ogg Theora and AVI video/audio, with bounded packets, frames and indexes while retaining large-file streaming. Ordinary Ogg audio stays audio. Display rotation, pixel aspect and crop reach the live preview; paused seeks refresh without starting playback; FFmpeg thumbnails bake the display aspect. Thirty-two focused media tests now pass, including H.264 high-depth/4:2:2 conversion and audio-free Bink 1 f/i. Bink files with audio, unsupported revisions, alpha/grayscale or interlaced scaling are refused explicitly. Codec-wide native playback acceptance is not claimed. Unknown raw layouts, MJPA/MJPB field pairs and unsupported AVI byte-stream audio return explicit errors. Existing autoplay, fullscreen and timeline workflows remain. | Open audio/video in Reader; insert media in Slides; use explicit Edit video. Source: `slides/crates/media/src/video/{extra,ogg,avi,frame,bink}.rs`, `display.rs`, `feed.rs`, `audio.rs`, `polymath/src/{media_view,media_queue,video_preview,video_pipeline}.rs`. |
| **Voice and dictation** | Native voice controls understand optional per-profile model-size preferences, local voice-design starting points and queue/generation timing metadata. Controls follow the selected engine's capabilities, and generation requires downloaded models. The Whisper source is advanced for existing local multilingual dictation; PDF narration still uses macOS voices. These changes require the newly validated packaged runtimes, not just new source beside an old executable. | Settings → voice/profile creation and editing; existing dictation and narration actions. Source: `polymath/src/voicebox.rs`, `polymath/src/settings.rs`, `voicebox/backend`, `speech-engine/src/whisper.cpp`. See [speech acceptance](SPEECH_ACCEPTANCE.md). |
| **Shared native interface** | The complete shared control, font, text-input, dialog, accessibility, catalog and windowing targets replace the mixed old/new dependency surface. Host adapters retain one application window, 125% scaling, narrow sidebars, neutral light/dark themes and document state across workspace changes. New text-replacement and caret-affinity adapters preserve logical selection through the target editing APIs. | Switch among editors, open/cancel dialogs, use keyboard focus and test mixed-script text. Source: `framework/craft-libs/crates/ui-contract`, `ui-patterns`, `text`, `framework/egui`, `framework/winit`, `polymath/src/services.rs`. |

## Current executed evidence

The [verified engine receipt](../testing/full-upstream-engine-acceptance.json) verifies **67 passing groups, 196 executions and
194 distinct tests** against the actual per-case JSON receipts and log names.
These are selected engine/framework regressions, including headless UI tests;
they do not establish native delivery or complete feature coverage.

| Area | Recorded passing evidence | Scope and limits |
| --- | --- | --- |
| Writer | **19 distinct tests** | Comment actions/Undo, bounded reopening, date tokens, clipboard, accessibility and embedded update guard. |
| Reader | **16 distinct tests** | Visible unkeyed deletion confirmation, deletion identity/theme, thumbnails/dialogs, caret/replacement behavior, explicit agent switch and embedded update guard. |
| Sheets | **61 executions, 59 distinct tests** | Validation/page setup/header paste, 7 resource tests, 40 data-compatibility tests, 2 calc budgets, chart rotation and embedded guard. Standalone spill and large-source cases each overlap the 40-test filter. |
| Slides | **47 distinct tests**, including **32 media tests** | Editing/Find/transitions, embedded guards, PPTX, Bink insertion refusal; media covers display 3, feeds 4, retained sources 4, MJPEG/raw 4, common/high-depth conversion 2, Bink 4, Theora 5 and AVI 6. Codec-wide native playback acceptance is not claimed. |
| Images | **18 distinct tests** | GPX UI 5 + GPX engine 5, toast, embedded commands/activation, RAW white balance and 3 fixed-frame crop/ownership/cancellation regressions and font-provider restoration on activation. The GPX engine shadow explicitly leaves SAM unselected. |
| Shared framework | **35 distinct tests** | Audio 7, PDF interpretation 24, canvas paste 2, F6 recorder 1 and scoped synthetic-pointer ownership 1. This does not certify unrelated framework products. |

The four pointer follow-up cases pass in the engine suite. The SDK now tracks
Images synthetic presses through scoped ownership so physical lost-release
recovery does not clear them prematurely. Cancellation preserves unrelated
physical buttons/drag owners, focus loss fails pending input, and leaving Images
retains one crop Undo. Subsequent scoped main3/main4 native runs pass the strict
crop and Undo/Redo assertions; their app-injected input/capture limits are in the
native receipt. Earlier failing binaries remain historical failures.

The Sheets resource rerun passed after fixing formula-marker normalization and
legacy computed-source classification. It verifies the implemented sparse
membership, explicit incomplete checking, dropdown byte cap and generated/
broadcast output accounting. Broader evaluator/text-allocation limits remain;
this is not a completed resource audit.

The latest complete host run12 passes **815 tests, with 0 failures and 38 ignored**
out of 853, with no filtered tests: 620.00 seconds of execution, 701.04 seconds
for the command including its build phase. The
[compact host receipt](../testing/full-upstream-host-acceptance.json) records the
actual log, executable hash/size and explicit test workers. The earlier
803/8/38 and 812/2/38 results and intervening focused fixes remain historical.
Ignored tests are not certified. Scoped native routes and captures are recorded
in the [native receipt](../testing/full-upstream-native-acceptance.json); they do
not replace full feature/security review or final optimized release acceptance.
No candidate has been installed or delivered, and signing/DMG/source-delivery
acceptance remains open.

## Deliberate boundaries

- Shared editing/import/export behavior is retained, but rejected tool-directory
  entries remain hidden and direct entry stays refused. Existing Reader Properties
  tabs, image editing and other shared capabilities are not removed merely because
  a dedicated shortcut was rejected. Pending tool proposals are not implemented
  just because upstream contains related code.
- The target source includes standalone, CLI, web and other-platform work. It does
  not authorize a second standalone interface, automatic updater/installer,
  launcher agents, cloud bootstrap or extra server on normal Polymath launch.
  Combined agent control remains explicitly enabled, authenticated and loopback-only.
- Voicebox's standalone web UI, first-run autoplay, cloud/LLM/STT additions,
  dubbing workflow and experimental engines are outside this lean native profile.
  Explicit local voice actions keep their managed local runtime; source migration
  does not download models or replace personal profiles.
- Images gains native system-font fallback for its interface; the named post-switch CJK filename
  passes scoped light/dark main4 capture review. Its watermark/slideshow raster renderer retains
  the baseline optional embedded-font requirement. The current candidate has no
  craft-fonts input, so readable UI labels do not establish readable CJK exports.
  See [Images font scope and acceptance](IMAGE_FONT_SCOPE.md).
- Motion remains separate and unchanged. Existing host Video/Whiteboard/mobile
  additions are preserved; this Mac candidate does not certify Android, Windows
  or every unrelated application in the shared framework.
- Source delivery now includes the host plus 11 frozen engine/framework targets.
  The [active-source workflow](../../packaging/active-upstream.md) verifies the
  selected source before dispatch and binds release artifacts to it. This tooling
  is prepared; no active selector or completed 1.0.3 delivery is claimed here.

## What to verify before calling it delivered

Exercise the actual native routes above with synthetic documents: cancel and undo,
save/reopen, parked documents, workspace changes, keyboard navigation, fullscreen
exit, and narrow/light/dark layouts at 125%. Check the new image scopes and crop
interaction, large validation lists, Pareto charts, edited theme-color cancellation,
comment/page deletion and local voice controls. Opening a dialog alone does not
validate PDF redaction, signatures, accessibility, format fidelity or audio output.

Additional incoming Images native acceptance (scoped route passed):

| Route | Required result | Existing checks and native route |
| --- | --- | --- |
| **Images → Map → Tracklog** | Load an owned GPX, fit/select the current track, apply its camera offset, Auto-Tag, then restore the photo with one Undo. Keep the map offline, tile URL absent, tile cache and source bytes unchanged. Inspect light/dark captures. | `images-gpx-tracklog-ui` and `images-gpx-tracklog-engine` passed five existing target regressions each. `tests/full_target_images_gpx.py` runs inside `full_target_ui_routes.py` using the owned candidate. Native widget clicks are app-injected; Load supplies an owned path, so OS file-picker interaction remains separate. The scoped combined main3 route passed; its engine tests remain separate evidence. See the native receipt for exact candidate/capture limits. |

The detailed plans are [Reader/Slides](READER_SLIDES_ACCEPTANCE.md),
[Writer/Sheets](WRITER_SHEETS_ACCEPTANCE.md), [Images fonts](IMAGE_FONT_SCOPE.md),
[speech](SPEECH_ACCEPTANCE.md), and
[engine-test isolation](ENGINE_TEST_ISOLATION.md). Actual final test counts,
reviewed captures, runtime hashes and signed artifact receipts belong in the
release acceptance record; this feature guide is not that record.
