# Media tools

Media tools is an original Polymath library for focused local audio and video
tasks. Open **Utilities → Media tools**, or **Video → Media tools**. The adjacent
**Video timeline** keeps its clips, edits and undo history when you switch modes.
All 15 desktop tasks have passing component and scoped Mac workflow checks.
The audio follow-up passed 33 tests, 97 media jobs and all 15 running-app exports,
with reviewed desktop/narrow forms and light/dark dashboards. These are not yet a
new DMG or Android delivery. See the [current validation](testing/audio-tools-validation.json),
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
