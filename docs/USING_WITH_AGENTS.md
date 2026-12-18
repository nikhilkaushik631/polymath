# Use Polymath with Claude or Codex

The combined Polymath app keeps all five editors in one process. Use editor commands to author files, then inspect and render the result. Do not modify the application source for ordinary presentation, document, spreadsheet or image work. `AGENTS.md` is the shared instruction source; `CLAUDE.md` includes it, and [CODEX.md](../CODEX.md) provides the Codex quick start. The [workspace guides](README.md) cover the GUI and file formats.

## Connect to the combined application

The project-local `.mcp.json` (Claude) and `.codex/config.toml` (Codex) use `packaging/agent_bridge.py --launch`. Normal Polymath launches start no server. The configured MCP bridge starts an agent-enabled Polymath window only on its first document-tool call, then reuses it. Open your documents in that window. It does not attach to or close an existing normal Polymath window with your unsaved work. Restart/reload the client to pick up project MCP settings when needed.

The bridge uses Python 3's standard library. It reads a random token from the owner-only `~/Library/Application Support/Polymath/agent-control.json`; never print or paste that token. The app binds only to `127.0.0.1` on a random port. A clean exit removes the endpoint file. If Polymath crashed, check the recorded PID before removing a stale endpoint. The bridge refuses to overwrite it automatically.

To start a dedicated instance yourself:

```sh
/Applications/Polymath.app/Contents/MacOS/Polymath --control /tmp/polymath-session.json
python3 packaging/agent_bridge.py --endpoint /tmp/polymath-session.json --call app.inspect
```

A control file must not already exist. `POLYMATH_NO_PREFS=1` disables preference reads/writes for synthetic QA instances.

## Authoring workflow

Office `app.open` / `app.preview` requests acknowledge before conversion finishes.
Poll `app.inspect.officePreviews` until the requested path is absent, then confirm
it exists in `readerTabs.tabs`. Inspect PDF page state with `ui.state` and
`workspace: "reader"`; `document.inspect` returns the office preview's source mapping.
Do not repeatedly reopen a pending file to wait for it. `app.performance` reports
frame/pass counters and repaint request locations for diagnosing unexpected idle CPU.

1. `polymath_inspect` shows the current workspace and every dirty workspace. Preserve unrelated work.
2. `polymath_open {path}` opens a read-only Reader tab for every supported file type. `edit:true` deliberately opens the appropriate Writer, Sheets, Slides, Images, or Video editor. CSV and TSV appear as tables in Reader; office formats appear as in-memory PDF previews. ZIP, RAR and 7z archives open in Reader for browsing and explicit extraction. Audio and video play locally in Reader. `polymath_switch {workspace:"images"}` activates the editor. Workspaces are `reader`, `tools` (PDF Tools), `writer`, `sheets`, `slides`, `images`, `video`, `compress`, `whiteboard`, `utilities`, `home`. Utilities uses the `app.utilities.*` methods below. Compress currently uses its native batch queue and is not exposed as an agent command.
3. `polymath_commands {workspace}` returns the real command catalog and parameter descriptions. Inspect this before guessing command names or arguments.
4. `polymath_execute {workspace,command,params}` runs a command in that editor. `polymath_document {workspace}` inspects the result.
5. Save to a user-requested path. Reopen or inspect the saved file and render/check it. `polymath_screenshot {path}` captures the whole Polymath window; use a synthetic document for published evidence.

Writer example: `text.insert {text:"Hello from Polymath."}`, then `file.saveAs {path:"/absolute/path/letter.docx"}`. To save Markdown or plain text, use a path ending in `.md` or `.txt`; the interactive Save As dialog offers both formats. Sheets example: `cell.set {cell:"A1",input:"20"}`, `cell.set {cell:"A2",input:"22"}`, `cell.set {cell:"A3",input:"=SUM(A1:A2)"}`; verify with `cell.get`/`sheet.read`. Slides exposes the complete existing presentation command catalog, including slide/shape/text insertion and PPTX/PDF export. Discover its schemas using `polymath_commands`.

`polymath_call {method,params}` exposes the existing editor UI protocols for rendering, pointer/key input, selection, dialogs and views. Include `workspace` in params to address an editor. Reader maps PDF `document.inspect` to `ui.state`, `engine.commands` to `ui.commands`, and `engine.execute {command}` to `ui.command {id}`. While a source file is open, `polymath_document {workspace:"reader"}` returns its path, language, line count and text; source view is read-only. PDF Tools shares the Reader PDF session, so `workspace:"tools"` reaches the same PDF command adapter. Reader's `ui.set {key,value}` and other native `ui.*` methods remain available for PDFs. Deep headless PDF automation remains available through the Reader CLI in the sibling repository; the combined GUI command adapter does not accept arbitrary PDF engine parameters.

Images exposes Lightcraft's `engine.commands`, `engine.execute {command,params}`, `ui.inspect`, `ui.widgets`, and `ui.clickWidget` through the same authenticated Polymath endpoint. `polymath_open {path}` previews an image read-only in Reader; `polymath_open {path,edit:true}` adds it in place to the local Images library and opens the editor. `polymath_document {workspace:"images"}` returns the selected photo's metadata and UI state. Discover valid adjustment and export parameters before running them; verify exported files on disk. The image library is local and does not move originals on ordinary Open.

Full engine/control references remain in the sibling projects:

- [Reader agent guide](../../reader/docs/USING_WITH_AGENTS.md)
- [Writer control protocol](../../writer/docs/control-protocol.md)
- [Sheets control protocol](../../sheets/docs/control-protocol.md)
- [Slides control protocol](../../slides/docs/control-protocol.md)
- [Images control protocol](../../lightcraft/docs/control-protocol.md)

## Shared application methods

| Method | Parameters | Effect |
| --- | --- | --- |
| `app.inspect` | `{}` | Current workspace, theme, dirty workspaces and open counts |
| `app.workspace` | `{workspace}` | Preserve sessions and change visible editor |
| `app.open` | `{path, edit?: bool}` | Open a local file in a Reader tab; `edit:true` enters the appropriate editor |
| `app.preview` | `{path}` | View a local PDF, office, image, media, archive, source or text file read-only in Reader; office conversion stays in memory |
| `app.utilities.list` | `{}` | List implemented tool IDs, names, categories, descriptions, input labels and option keys/defaults |
| `app.utilities.inspect` | `{}` | Inspect selected ID, running status, tool count, complete output, output extension, error and unsaved-work state |
| `app.utilities.reset` | `{id}` | Explicitly discard that open tool’s scratch input, options and result; preserves other drafts and refuses while an operation is running |
| `app.utilities.open` | `{id, input?: string, parameters?: {key:string}}` | Select a tool and optionally replace its input or merge explicit option values; opens Utilities without starting execution |
| `app.utilities.run` | `{id, input?: string, parameters?: {key:string}}` | Select/configure the tool and start asynchronous local execution; poll `app.utilities.inspect` for completion |
| `app.image_tools.list` | `{}` | Desktop source candidate: list the 41 image task IDs, labels, groups and batch support |
| `app.image_tools.browse` | `{}` | Open the Image tools library, preserving the queue and photo-editor session |
| `app.image_tools.open` | `{id}` | Select an image task; no file is decoded or written |
| `app.image_tools.add` | `{paths:[string]}` | Stage up to 64 explicitly supplied image paths; no folder enumeration |
| `app.image_tools.configure` | typed option object | Atomically validate options such as `format`, `quality`, `width`, `height`, `fit`, `percent_mode`, `percent`, crop coordinates, watermark text, `threshold_cutoff`/`solarize_cutoff` (0–255), `posterize_levels` (2–256) and `archive`; unknown keys are rejected |
| `app.image_tools.preview` | `{}` | Start the same bounded worker used by Preview; poll inspect until `busy` is false |
| `app.image_tools.export` | `{path}` | Save a new file, a batch into an existing chosen folder, or a new ZIP when `archive:true`; never overwrite an existing destination |
| `app.image_tools.inspect` | `{}` | Inspect visibility, selected task, queue statuses, saved basenames, preview presence and busy/dirty state |
| `app.image_tools.cancel` | `{}` | Request cancellation; already published folder outputs remain; unpublished ZIP staging is removed |
| `app.image_tools.clear` | `{}` | Explicitly discard the queued draft and preview; leaves source/exported files and options intact; refuses while busy |
| `app.media_tools.list` | `{}` | List the 36 source Media tools and their categories (scoped Mac checks and a development app are recorded; release/DMG acceptance remains pending); separate from the Video timeline |
| `app.media_tools.browse` | `{}` | Open Video → Media tools while preserving the timeline and its undo history |
| `app.media_tools.open` | `{id}` | Select a Media tool; does not render or write a file |
| `app.media_tools.add` | `{paths:[string]}` | Stage explicitly supplied local media paths; up to 32 for joining; no folder enumeration |
| `app.media_tools.configure` | typed option object | Atomically set `start_seconds`, `end_seconds`, `trim_enabled`, absolute `stream_index` (or null), `format` (`wav`/`m4a`), `gain_percent` (0–400), `channels` (1/2), `fade_in`, `fade_out`, `join_gap`, `join_crossfade`, `preview_seconds`, `active_index` or `source_order`; audio extensions include `gain_db`, `speed_factor`, `tempo_factor`, `pitch_semitones`, `output_sample_rate` (null preserves source), `wav_encoding` (`pcm16`/`pcm24`/`float32`), `channel_mode`, `inspector_export` (`json`/`png`), `waveform_width`, `waveform_height`, `waveform_foreground`/`waveform_background` (RGB arrays); video/frame keys are listed below; unknown/invalid options fail |
| `app.media_tools.probe` | `{}` | Start background inspection; poll inspect until `busy` is false |
| `app.media_tools.thumbnail` | `{}` | Render a bounded frame at `preview_seconds`; new video tasks generate Original/Result comparison, while frame tools use `frames_seconds` and the selected Current/Many/Sheet mode |
| `app.media_tools.waveform` | `{}` | Build a bounded waveform for the selected audio stream; poll until complete |
| `app.media_tools.play` | `{}` | On Mac, render and play up to 30 seconds of the current audio selection; poll `playback_busy` and `playback_status`; cancel also stops playback |
| `app.media_tools.play_original` | `{}` | On Mac, audition the selected source/range without processing effects; same bounded playback lifecycle |
| `app.media_tools.export` | `{path}` | Start a local export to a new destination; never overwrite existing files; poll inspect and check its result |
| `app.media_tools.inspect` | `{}` | Return visibility and state, including parameters, selected sources, inspection, job status and errors; new video tasks add `video_preview.original`/`result` booleans and `video_summary` (null for frame tools) |
| `app.media_tools.cancel` | `{}` | Request cancellation of the active probe/export; wait for the worker to stop before another mutation |
| `app.media_tools.clear` | `{}` | Clear the Media tools draft, preserving source/exported files and the separate Video timeline; refuses while busy |
| `app.video.inspect` | `{}` | Inspect the Video editor timeline, audio choice and export state |
| `app.video.add` | `{path}` | Add a local video clip to the editor timeline and enter Video |
| `app.video.trim` | `{index:0,start:0.5,end:8.0}` | Set source-relative in/out seconds for a loaded clip |
| `app.video.move` | `{from:1,to:0}` | Reorder a clip in the timeline |
| `app.video.audio` / `app.video.audio.options` | `{path}` / `{start:0.5,gain:0.8}` | Add one local soundtrack; place it on the output timeline and set its level |
| `app.video.mute` | `{original:true/false}` | Strip or keep the source clips' audio |
| `app.video.quality` | `{preset:"original"|"high"|"balanced"|"small"}` | Choose an MP4 quality and size preset |
| `app.video.output` / `app.video.export` | `{path:"/absolute/output.mp4"}` / `{}` | Choose a new destination, then explicitly start local FFmpeg export; inspect progress with `app.video.inspect` |
| `app.reader.favorites` | `{}` | List local Reader favorites and saved one-based reading pages |
| `app.reader.favorite` | `{value:true/false, path?:"/absolute/file"}` | Pin or unpin a local file; omitted path uses the active Reader file |
| `app.reader.tabs` | `{}` | List Reader tabs with stable IDs, paths, active and dirty state |
| `app.ai.open` / `app.ai.inspect` | `{}` | Open or inspect the on-device Ask Polymath panel |
| `app.ai.generate` | `{model:"system",text:"...",instruction:"..."}` | Explicitly generate text through Apple's on-device Foundation Model; `pcc` is unavailable in this build |
| `app.ai.insert` / `app.ai.close` | `{}` | Insert the reviewed result into Writer, or close the panel |
| `app.reader.split` | `{id?: string, path?: string, enabled?: bool}` | Show a second Reader tab beside the active one; `enabled:false` closes the split |
| `app.reader.select` | `{id?: string, path?: string}` | Activate an existing Reader tab |
| `app.reader.close` | `{id?: string, path?: string}` | Close one Reader tab, defaulting to the active tab; unsaved PDFs ask before closing |
| `app.latex.compile` / `app.latex.inspect` | `{path?:"/absolute/main.tex"}` / `{}` | Explicit local Mac LaTeX build; inspect asynchronous status and preview IDs |
| `app.latex.cancel` | `{}` | Stop the active LaTeX compilation |
| `app.latex.preview` / `app.latex.save` | `{path?:"/absolute/main.tex"}` | Show the latest compiled PDF or open its native Save PDF dialog |
| `app.html.inspect` | `{}` | Inspect active HTML preview/presentation state, zero-based slide, total, errors and native ready/visible status; preview starts only through its explicit Reader action |
| `app.source.goto` | `{line: 75}` | Jump to a one-based line in the active read-only source preview |
| `app.media.inspect` | `{}` | Inspect the active audio/video file, codec, duration, playback state and folder queue summary |
| `app.media.queue` | `{offset?: number, limit?: number}` | List up to 100 local queue entries per call, including real music tags when present |
| `app.media.play` / `app.media.pause` | `{}` | Start or pause local playback in Reader |
| `app.media.seek` | `{seconds: number}` | Seek to a nonnegative time in the active media file |
| `app.media.volume` | `{value: number}` | Set local player volume from 0 (mute) to 1 (full); reflected in `app.media.inspect` |
| `app.media.speed` | `{value: number}` | Set audio or video playback speed from 0.25× to 4×; the UI offers six presets |
| `app.media.previous` / `app.media.next` | `{}` | Play the previous or next file in the opened folder's current order |
| `app.media.sort` | `{by:"name"|"artist"|"album"}` | Reorder the local music queue without changing files |
| `app.media.fullscreen` | `{enabled: bool}` | Enter or leave video or music full screen |
| `app.image.fullscreen` | `{enabled: bool}` | Enter or leave the active read-only image's full-screen view |
| `app.theme` | `{dark:true/false}` | Select the shared light/dark theme |
| `app.settings` | `{page:"appearance"/"voice"/"clipboard"/"shortcuts"/"files"/"info",visible:true/false}` | Open or close the shared Settings window; Shortcuts changes global keys, and Info lists Reader formats and default handlers |
| `app.dictation.global` | `{enabled?: bool}` | Inspect or change the opt-in systemwide hold-to-dictate shortcut; only enabled in an authorized app session |
| `app.folders.choose` | `{}` | Show the native chooser; owner must answer |
| `app.folders.list` | `{}` | Already selected folders and available listings |
| `app.folders.remove` | `{path}` | Stop listing; files are untouched |
| `app.quit` | `{}` | Request a normal quit, guarded across all workspaces |
| `app.window.close` | `{}` | Request main-window close through the unsaved-work check. `background` reports whether the menu-bar helper is set to stay running after the desktop process exits. |
| `app.window.show` | `{}` | Restore and focus the hidden main window |
| `app.quit.cancel` | `{}` | Dismiss the shared quit prompt |
| `ui.screenshot` | `{path}` | PNG of the whole Polymath window |

### Video Media tool options (source candidates)

The eight IDs are `video-resize`, `video-crop`, `video-rotate`, `video-speed`,
`video-converter`, `video-compress`, `video-frames` and `video-thumbnails`.
Their verification is pending; the existing accepted inventory remains 202/548.

| Configure keys | Values |
| --- | --- |
| `video_start`, `video_end` | Source seconds or null; both null retain full source. Explicit range minimum 0.05 seconds. |
| `video_crop` | `original`, `square`, `portrait_9_16`, `portrait_4_5`, `landscape_16_9`, `landscape_4_3` |
| `video_crop_x`, `video_crop_y` | Integer 0–100; centered at 50 |
| `video_rotation` | 0, 90, 180 or 270 |
| `video_flip_horizontal`, `video_flip_vertical`, `video_remove_audio` | Boolean |
| `video_scale_percent` | 20–100, multiples of 5 |
| `video_speed` | 0.25–4, multiples of 0.25; audio pitch preserved |
| `video_quality`, `video_fps`, `video_format` | `high`/`medium`/`small`; 24/30/60; `mp4`/`webm` |
| `frames_mode`, `frames_seconds` | `current`/`many`/`sheet`; source time before the track endpoint |
| `frames_count`, `frames_columns`, `frames_format` | 2–300; 1–10; `jpeg`/`png` |

Configure rejects invalid values atomically. Selecting a video task initializes
its documented preset; see [Media tools](MEDIA_TOOLS.md). `thumbnail` does not
export: Current/Many exports preserve full source resolution, whereas contact
previews sample at most 12 requested frames. Only a matching source/settings
snapshot makes `video_preview.result` true. Poll `busy` until false, then check
errors and preview flags before treating the preview as current. `video_summary`
contains source range, source/output duration, output width/height and audio
presence. Many exports require a new `.zip` destination; Current/Sheet use
`.jpg` or `.png` matching `frames_format`.

### Audio lab automation

`app.media_tools.list` declares `required_sources`: six generators use zero,
join requires two, and other tools use one. Select a generator directly; do not
fabricate or add an input file. Configure, then explicitly play or export.

| Keys | Values |
| --- | --- |
| `normalize_target_dbfs`, `wav_encoding` | −12..0 in 0.5 dB steps; `pcm16`, `pcm24`, `float32` |
| `spectrogram_axis`, `spectrogram_quality` | `logarithmic`/`linear`; `fast`/`balanced`/`fine` |
| `spectrogram_noise_floor_db` | Integer −140..−30 |
| `generator_frequency_hz`, `generator_waveform` | Fractional 1..22000; `sine`/`square`/`sawtooth`/`triangle` |
| `generator_beat_hz` | 1..40 in 0.5 Hz steps |
| `generator_sweep_start_hz`, `generator_sweep_end_hz` | Fractional 1..22000 |
| `generator_bpm`, `generator_beats_per_bar` | Integer 30..260; integer 2..7 |
| `generator_digits` | 1–1024 ASCII characters; non-keypad characters are pauses |
| `generator_duration_seconds`, `generator_volume_percent` | 1..300 seconds; integer 1..100 percent |
| `generator_noise_color`, `generator_noise_seed` | `white`/`pink`/`brown`; exact JSON unsigned 64-bit integer |
| `silence_threshold_dbfs` | Whole dB, −80..−10 |
| `silence_minimum_ms`, `silence_padding_ms` | Integer 10..10000 ms; integer 0..1000 ms |

For `audio-spectrogram`, `thumbnail` starts actual spectral analysis rather than
a video thumbnail. Poll `busy`, check errors and `spectrogram_preview`. Previews
are tied to source and settings. `generator_summary` describes duration, frames,
rate, channels and expected WAV bytes without creating a file. Export generators,
normalization, reverse and silence removal to a new `.wav`, spectrograms to a new `.png`. Playback is
explicit, Mac-only, bounded to 30 seconds, and cancelled through the same endpoint.
No reference signal algorithm or physical listening acceptance is implied.

### Native utility automation

Generated-image tools have a [bounded JSON preview contract](GENERATED_ASSETS.md#agentapi-previews). Their real PNG/vector results and native image workspace are separate; automation never grants clipboard or save authority.

These four methods describe the current egui source; discover support in the
connected binary before relying on them. Use `app.utilities.list` to obtain real
IDs and option keys; the [catalogue](UTILITIES.md) documents option types and
allowed choices. All parameter values are strings, including numeric values.
For example, call `app.utilities.run` with:

```json
{"id":"json-formatter","input":"{\"count\":2}","parameters":{"indent":"2 spaces"}}
```

The immediate reply is a state snapshot, not a promise that execution completed.
Poll `app.utilities.inspect` until `running` is false, then check `error` before
using `output` and `extension`. Inspection returns the complete output, not the
16 KiB UI preview. Avoid publishing inspection payloads containing private text
or credentials. Only one utility operation can run at a time; `open` and `run`
are rejected while another is active.

Omitting `input` preserves the selected tool's existing input. Supplied option
keys merge into that session's options; omitted keys retain their current values
or initial defaults. Supplying input deliberately replaces existing session work,
so inspect the active session and preserve the owner's work first. API input plus
option values is limited to 1 MiB of UTF-8; text/number/secret options are limited
to 4 KiB each, multiline options to 16 KiB, and results to 4 MiB. Unknown option
keys and invalid values are rejected. Eight in-memory tool sessions share the
same unsaved-work guard as the UI. No utility method implicitly saves a file or
copies its result to the clipboard.

Home library scans read metadata only inside folders selected by the owner, without recursion or symlink traversal. Opening a media file also reads supported sibling files in that file's folder for its temporary playback queue; it does not recurse or follow symlinks. Cancel changes nothing. Do not choose folders or bypass permissions on the owner's behalf. Local agent control is not a filesystem sandbox; stay within the user's task and save scope. Document web links require an explicit destination confirmation and then use the macOS default browser.

Keep Polymath visible for screenshots. After a theme/workspace change allow rendering to finish; if a first native capture omits cached document pixels, take another and verify the document through the engine as well. A screenshot alone is not evidence that saved content is correct.

The agent bridge exposes `polymath_*` tools for egui. When launching, it looks for `dist/Polymath.app`, then `/Applications/Polymath.app`, then the shared release binary in `../reader/target/release/polymath`. The installed app is currently used because the duplicate dist bundle was removed. The separate `/Applications/Polymath GPUI.app` is not selected by this bridge. The source repository is `polymath`.
