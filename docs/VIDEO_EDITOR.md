# Video Studio

Video Studio is Polymath's local video and audio assembly workspace. It uses the macOS file picker to add source clips and audio, keeps those source files untouched, and runs the installed FFmpeg CLI when you play a cut or export it.

## Edit a video

1. Open **Video** from Home, or choose **Edit video** while viewing a video in Reader.
2. Choose **Add videos**. You can select several files at once. Polymath reads their durations and builds frame thumbnails in the background.
3. Drag a clip on the bottom timeline to reorder it. Drag either coral edge to trim its beginning or end. **Properties** offers a named clip selector, precise in/out seconds and Move left/right controls, so the same edits are available from the keyboard. The ruler and the preview seek bar show the selected time. Press **Play** under the preview, or Space, to hear and watch the cut. Press **Pause** or Space to stop. Playback includes the cut's source sound, added audio, titles and transitions.
4. Imported video sound appears as selectable segments in **Source audio**. Choose **Add audio** to place another recording in **Added audio**. Each lane shares the red playhead. Select a segment, move the playhead inside it, then choose **Split at playhead** to create two independent segments. Select either part and choose **Delete segment** to remove it from the cut. **Properties** sets audio in/out points, timeline start and level. **Mute source audio** excludes source segments from export.
5. Choose **Transitions** and select a boundary between two clips. Pick Cut, Dissolve, Fade through black, Wipe, or Slide, then set the duration. Transitions overlap the neighboring clips and shorten the cut by that duration. Click a boundary marker in the timeline to edit it.
6. Choose **Text** to add a timed title at the playhead. Edit its words, start/end times, position, and size. Click its bar in the text lane to edit it again. Titles appear in the frame preview and exported MP4.
7. Choose **Export video** to select an output `.mp4` path the first time. Export options are also in **Properties**. After choosing the destination, choose **Export video** again to begin encoding. The progress row shows encoding, joining, audio and publishing; **Cancel** stops the job.

The timeline has **Fit**, **+**, and **−** zoom controls. Fit shows the whole assembly. Swipe horizontally with two fingers over the timeline to move the playhead and update the frame and timestamp; click or drag the ruler's seek bar to jump to a time. Scrubbing pauses playback so it does not start a new render for every pointer movement. Press Play to resume. Left/Right arrows seek 10 seconds while no text field is focused. A horizontal scroll bar appears when clips extend beyond the visible width. Selected segments have a coral outline; the coral vertical line is the current position. **Close video** clears the open cut, including its audio and destination, without deleting source files. **Delete segment** removes only the selected timeline segment; if all video is removed and audio remains, **Export audio** saves an `.m4a`.

On smaller windows, the workspace scrolls vertically and the heading actions wrap to another row. The Properties pane starts closed and can be opened when you need precise clip, audio or export settings.

## What the presets mean

**Original** preserves source dimensions when practical. **High** favors clarity, **Balanced** balances quality and file size, and **Small** favors a smaller MP4. Video Studio creates a new file at the output path you selected. It never saves over a source video or audio file.

## Local behavior and current limits

The December source candidate adds `.ogv`, `.ogg`, `.avi` and `.bik` to **Add videos**. Input support still depends on the container and codec; see [Media](MEDIA.md#december-source-candidate-additional-formats). Bink is limited to audio-free revisions f/i and the supported display modes. Video Studio rejects unsupported Bink files before invoking FFmpeg, including renamed files, so it cannot silently drop their sound. These additions still require native candidate playback/export and release acceptance.

- Import and frame preview read files locally. Export runs FFmpeg locally; there is no account, upload, or cloud service.
- FFmpeg and ffprobe must be installed locally. Polymath checks standard Homebrew locations and the process PATH when you inspect or export media; neither executable is added to the app bundle.
- Playback renders short 30-second local preview sections at reduced resolution and plays them inside Video Studio. The next section prepares before the current one ends. Cuts with crossfades prepare a complete preview so transition timing matches the export; long cuts with crossfades can take longer to start. Preview files are temporary and are removed when the cut is closed or the workspace is left. They do not appear in Recent files.
- Video clips are arranged in one lane with basic boundary transitions and one text overlay lane. There is no multi-layer video compositing. Multiple source and added audio segments can be independently split, trimmed, selected, and removed.
- Source audio overlaps during video transitions and is mixed by FFmpeg. Added soundtrack segments retain their timeline start.
- Keep source files in place until export completes. Polymath reads them from their original paths.
- Video exports target MP4; audio-only exports target M4A. The renderer normalizes clips as needed before joining them; a video with mixed input dimensions may be resized according to the selected quality preset.

The timeline interaction follows the [official Clipchamp timeline guide](https://support.microsoft.com/en-us/clipchamp/how-to-work-with-the-timeline-in-clipchamp) and [official editing guide](https://support.microsoft.com/en-us/topic/how-to-edit-a-video-in-clipchamp-fedb7b6c-4d31-496b-837f-474bc9aa2367): select a clip, drag edge handles to trim, drag clips to reorder, use a separate audio track, and explicitly export. Polymath uses its own native egui layout and visual identity.

## Agent integration

`VideoEditor` is a native Rust module. Agents should operate through Polymath's authenticated loopback control bridge when the owner enables it; the ordinary app starts no server. The editor exposes ordered clips, transitions, titles and export status through `inspect()`, with narrow methods for editing them. Paths must refer to local files the owner has chosen or explicitly supplied. Wait until probes report each clip ready before setting trims, transitions or exporting. An export is always a separate explicit action. OpenShot's interaction patterns informed the boundary and title controls; no OpenShot runtime or source code is bundled.
