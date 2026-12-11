# Media tools

Media tools is an original Polymath library for focused local audio and video
tasks. Open **Utilities → Media tools**, or **Video → Media tools**. The adjacent
**Video timeline** keeps its clips, edits and undo history when you switch modes.
The source library contains 23 desktop tasks. The current layout pass compacts
source rows and fixed actions, moves transform preview controls beside the
comparison, and preserves larger controls on narrow windows. It passes 53
component tests with 308 rendered states. The unchanged processing engine reuses
178 independent output checks by exact source/dependency hashes; those cases
were not rerun for layout-only changes. Running-app and release status is recorded
in [current validation](testing/media-density-validation.json). These changes do
not update the installed DMG or APK. See the
[density contract](testing/media-density-contract.md),
[video contract](testing/video-tools-contract.md),
[audio contract](testing/audio-tools-contract.md) and [tool progress](TOOLS_PROGRESS.md).

## Choose a task

| Tool | Result |
| --- | --- |
| Trim video | A new MP4 containing the selected interval, with audio when present. |
| Remove video audio | A new MP4 with no audio stream. Video is copied without re-encoding when compatible with MP4. |
| Extract audio | A selected soundtrack as WAV or M4A, with optional trimming, fades, level and channel changes. |
| Trim audio | A selected interval as WAV or M4A, with fades, level and mono/stereo controls. |
| Join audio | An ordered sequence of clips, optionally separated by silence or joined with crossfades. |
| Adjust audio volume | A quieter or louder new audio copy, with optional trimming and fades. |
| Inspect media | Container, size, duration, codecs, tracks and display dimensions, plus a frame preview and separate JSON report. |
| Fade audio | Linear entry/exit fades, selected range, level in dB and optional mono output. |
| Convert audio channels | Mix to mono, duplicate mono to stereo, swap stereo channels or extract left/right. |
| Inspect audio | Audio metadata, peak/RMS levels, waveform, source playback and JSON or waveform PNG export. |
| View audio waveform | A measured peak envelope with configurable image colors and PNG export. |
| Convert audio | PCM16, PCM24 or Float32 output with preserved or selected sample rate. |
| Change audio speed | A new file with faster/slower timing and pitch following the speed. |
| Change audio tempo | Faster/slower timing with pitch retained. |
| Shift audio pitch | Change semitones while retaining the duration. |
| Resize video | Scale a video to 20–100% of its normalized display size. |
| Crop video | Choose an aspect ratio and horizontal/vertical crop position. |
| Rotate video | Quarter-turn rotation and horizontal/vertical flips. |
| Change video speed | Change timing while preserving the soundtrack's pitch. |
| Convert video | Encode a new MP4 or WebM with selected quality and frame rate. |
| Compress video | Combine smaller dimensions and encoding quality; size reduction depends on the source. |
| Extract video frames | Save the current frame, an ordered ZIP of frames or a thumbnail sheet. |
| Create video thumbnails | Build a sheet, with optional current-frame or ZIP output. |

## Work with a file

Choose a tool, add local files, then inspect them. Source files remain unchanged.
Audio joining uses the displayed queue order; use its named move controls to
reorder clips. Other tools use the selected file. No folder is scanned automatically.

For audio selections, load the waveform and drag its in/out handles, or enter
start/end as seconds or `mm:ss`. The minimum selection is 0.25 seconds. **Play
selection** and Space audition up to the first 30 seconds on Mac; **Stop** cancels
preparation or playback. Editing a text field retains normal Space behavior.
Long previews retain the full selection's fade timing rather than moving its
ending fade to the preview boundary. Temporary playback files are removed after
the worker exits. Open a saved result in Reader to hear or watch the full output.

Audio gain ranges from 0% (silence) to 400%. Boosted peaks can clip; listen to a
preview before saving. Choose mono or stereo explicitly. WAV defaults to 16-bit PCM at
the first selected stream's sample rate; later joined inputs are resampled to
that rate by default. Audio conversion offers 24-bit PCM and 32-bit float WAV,
plus explicit output-rate choices. M4A uses lossy AAC. Gaps and crossfades are mutually exclusive; a
crossfade must be shorter than every participating clip.

Speed and tempo range from 0.25× to 4×. Pitch ranges from −12 to +12 semitones.
Use **Original** and **Result** previews to compare changes; selection previews
remain bounded to 30 seconds. Fades use result time after a speed/tempo change.
Open the source or saved result in Reader for full-length playback.

Inspection levels measure peak amplitude and RMS, not perceptual loudness.
Silence displays negative infinity. Waveform PNG export uses your selected colors;
its image settings do not alter audio. Metadata fields that the file does not
provide remain unavailable.

**Save a copy…** opens a destination picker. Existing files and source paths
are refused. Export stages beside the destination, validates the result, then
publishes the new file. Cancel removes unpublished staging. Inspection JSON
contains the local source path; review it before sharing.

## Video settings and frame previews

The six video processing forms put their main setting first. **More video
settings** contains the shared options: optional source-time trim, crop ratio and
position, 0°/90°/180°/270° rotation, flips, 20–100% scale in 5% steps, 0.25–4×
speed in 0.25× steps, High/Medium/Small quality, 24/30/60 fps, audio removal and
MP4/WebM. Speed changes preserve audio pitch. Read the predicted dimensions and
duration before saving. Explicit video trims require at least 0.05 seconds;
leaving trim off retains the full source, including shorter clips.

| Task | Initial settings |
| --- | --- |
| Resize / Compress | 50% scale, Medium quality |
| Crop | Square crop, centered |
| Rotate | 90° clockwise |
| Speed | 2× |
| Convert | Original geometry, 1× |
| Extract frames | Current frame at 0 seconds, JPEG |
| Thumbnails | Sheet of 12 frames in 4 columns, JPEG |

Unless overridden above, video defaults are full source, original ratio,
centered crop, no rotation/flips, 100% scale, 1× speed, High quality, 30 fps,
audio retained and WebM. Choosing another video task loads that task's defaults.

**Update preview** compares the Original frame with the Result at a chosen
source time. A preview belongs to its source and settings: changing options
invalidates the processed side, and changing sources hides mismatched previews.
Saving is separate from preview generation.

Frame tools offer **Current frame**, **Many frames · ZIP**, and **Thumbnail
sheet**, with JPEG/PNG output, 2–300 frames and 1–10 sheet columns. Current and
Many preserve full normalized source-frame resolution. Sheets use bounded tiles
and gaps. Contact previews sample at most 12 requested frames, including the
first and last; the export contains the complete requested count. Preview images
are bounded to 640 pixels on their longest edge and do not establish export
resolution. Saved frame outputs report image or ZIP properties; inspection and
waveform exports explicitly identify their source-media metadata.

These eight additions are source candidates awaiting component, media-engine,
visual and running-app verification. The Utilities registry remains 242 and the
accepted inventory baseline remains 202/548; this section is not release acceptance.

## Runtime and bounds

FFmpeg and ffprobe must already be installed locally; Polymath checks standard
locations and PATH. There is no upload, service, account or automatic runtime
download. Inline audio selection playback currently uses the Mac output device.

Jobs accept at most 32 sources, 8 GiB per source and 16 GiB combined, with a
six-hour duration limit and a 2 GiB output cap. Video dimensions are bounded.
Probes, diagnostic output, waveform/frame previews and encoding processes have
separate limits and support cancellation. Very large WAV exports may exceed the
output cap even when the compressed source fits. Choose a shorter range or M4A.

The [independent contract](testing/media-tools-contract.md) and verification
receipts distinguish engine tests, rendered forms, running-app checks, native
input and release acceptance. A component test does not establish phone audio,
native file-picker behavior or packaged delivery.

## Development checks

Run one compiler at a time from the app checkout:

- `python3 tests/media_tools_component.py --capture`: compile the actual Media
  sources, run focused tests and independent output checks, then capture light
  and narrow dark forms in separate processes. Review the generated images.
- For layout-only changes, add `--ui-only`: this requires exact engine, fixture,
  dependency and Cargo hashes matching the previous successful output receipt.
  It reruns component tests and requested captures while explicitly inheriting
  prior output checks. Changed processing sources require the full command.
- `./packaging/verify.sh quick`: repository formatting, whitespace and offline
  incremental checks.
- `python3 tests/media_tools_native.py --binary /absolute/path/to/polymath`:
  exercise all 23 tools through an owned, authenticated local app, validate
  exported files and capture the running interface. This uses synthetic files;
  native file pickers, physical listening and signed installers are separate checks.

Runners enforce storage reserves and evidence limits. A stopped run remains a
failure in its receipt; inspect the cause before retrying.
