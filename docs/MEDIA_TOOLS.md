# Media tools

Media tools is an original Polymath library for focused local audio and video
tasks. Open **Utilities → Media tools**, or **Video → Media tools**. The adjacent
**Video timeline** keeps its clips, edits and undo history when you switch modes.
The source library contains 36 desktop tasks. Seven Audio lab candidates add
normalization, spectrograms and five source-free generators. The preceding 30-tool source
passed 66 component tests, 107 new independent output cases and all 178 earlier
Media output cases. It generated 388 visual states and passed quick verification;
review details for that snapshot are in [Audio lab validation](testing/audio-lab-validation.json).
No installed DMG or APK is updated by these source checks.

The compact source rows, fixed actions and comparison previews follow the
[density contract](testing/media-density-contract.md). Exact signal behavior and
bounds are recorded in the [Audio lab contract](testing/audio-lab-contract.md),
[Video contract](testing/video-tools-contract.md) and [tool progress](TOOLS_PROGRESS.md).

Three further source candidates add whole-stream reversal, silence removal and
seeded white/pink/brown noise. See their [original contract](testing/audio-finish-contract.md).
The final component pass has 79 tests and 426 reviewed states across desktop/light
and narrow/dark layouts. All 340 independent output cases passed on the same
engine, including 55 new cases; the final UI-only pass reused those outputs by
exact source/dependency hashes. Quick verification passed. See the
[current receipt](testing/audio-finish-validation.json): the signed Mac debug build
and all 33 authenticated host workflows passed, including decoded exports, Reader
reopening, timeline preservation and silent playback/cancellation. The full native
visual suite stopped on focus loss; four guarded diagnostic captures succeeded.
Full native visual, physical-input/listening and package gates remain pending.

## Choose a task

| Tool | Result |
| --- | --- |
| Extract GIF frames | A selected composited frame as PNG, or all frames and timing metadata as ZIP. |
| Create an animated GIF | Ordered PNG/JPEG/WebP still images with explicit canvas, placement, timing and loop settings. |
| Video to GIF | A sampled video interval as an animation, with original display orientation and aspect ratio. |
| Reverse audio | Reverse the complete selected audio stream while preserving channel order and sample rate. |
| Remove silence | Remove sufficiently quiet pauses with explicit threshold, minimum duration and retained padding. |
| Generate noise | Repeatable white, pink or brown mono WAV recordings with a selectable seed. |
| Normalize audio | A WAV with one shared sample-peak gain, preserving source rate and channel balance. |
| Audio spectrogram | A labeled PNG showing sampled frequency energy over time, with linear or logarithmic spacing. |
| Generate a tone | A 48 kHz mono WAV with sine, square, sawtooth or triangle tone. |
| Binaural tones | A stereo WAV with separately specified base and right-channel offset frequencies. |
| Keypad tones | A DTMF sequence with explicit tone, gap and pause timing. |
| Frequency sweep | A mono WAV with a linear frequency sweep; ascending, descending and equal endpoints work. |
| Metronome | A sample-timed beat with selectable tempo and accented meter. |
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

## Animation

Choose **Animation** in the Media tools library. These are original Polymath
forms; no external site's interface, branding or artwork is copied.

For **Extract GIF frames**, inspect the animation, choose a frame number to save
as PNG, or choose **All frames · ZIP**. Exported frames include the composed
canvas, transparency and disposal. The ZIP contains numbered PNGs and a timing
manifest. Duplicate frames and original zero delays are preserved.

For **Create an animated GIF**, add still PNG, JPEG or WebP images. The displayed
order is the saved order; move controls can reorder it, and repeated images are
preserved. Use the first image's oriented size or set a canvas. **Fit** retains the
whole image; **Fill** crops to the canvas. Transparent pixels are blended onto
the selected background. Choose 20–10,000 ms per frame, Once/Forever playback
and Balanced/Best/Fast palette quality. GIF output is opaque and color-quantized.

For **Video to GIF**, select up to 60 seconds and 1–30 frames per second. Automatic
width is capped at 640 px; explicit width preserves display aspect ratio.
GIF has no soundtrack. The final duration rounds to centiseconds; an interval
that produces a zero-length frame is rejected.

Update the preview explicitly, then use **Play**, **Pause** and **Preview frame**.
The preview is limited to 120 frames, 32 MiB of displayed RGBA and a 640 px edge;
large or long animations may show a shorter prefix. Encoding the preview also
has a separate 128 MiB bound. Very short stored delays display for at least
20 ms without changing exported timing. Extraction preview navigation is
separate from the frame chosen for saving. Reader currently shows GIFs as still
images; use the tool's preview to inspect animation.

The [original contract](testing/gif-tools-contract-draft.md) records formats,
limits and unresolved capability research. [Validation](testing/gif-tools-validation.json)
records 90 component tests, 417 independent output cases, 486 reviewed states,
33 codec tests and production/test Clippy checks, plus quick verification.
The current Mac debug build and all 36 authenticated host workflows now pass.
A signed development bundle is available at `dist/Polymath.app`. Foreground native
input/listening and release DMG acceptance remain pending; see the
[large-media validation](testing/media-large-files-validation.json) for exact build
and bundle evidence.

To rerun locally with the current cached dependencies, use
`python3 tests/media_tools_component.py --capture` for all Media checks, or
`--animation-only --capture` for focused GIF debugging. Run
`python3 tests/gif_framework_component.py` for the codec tests and lint checks.
Keep one compiler active and retain the scripts' storage reserves. A component
pass does not replace current-app or installer verification.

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

## Audio analysis and generators

The **Generate** group needs no input file. Choose the signal, set its controls,
then explicitly **Play** a preview or **Save WAV**. Preview is at most 30 seconds
of the same full-length signal; changing a sweep's export duration changes its
slope, while previewing does not. Output is 48 kHz PCM16, mono except stereo
binaural tones. Volume defaults to 30%; playback never starts automatically.
Tone presets retain fractional frequencies such as C4 at 261.63 Hz.

Generators support 1–300 seconds. Keypad tones instead derive length from up to
1024 ASCII characters: 120 ms tone plus 60 ms gap for 0–9, *, # and A–D;
other ASCII characters are 180 ms pauses. Metronome meter is 2–7 beats per bar
at 30–260 BPM. These are explicit Polymath signal choices.

Normalization measures every decoded sample and applies one gain across all
channels, targeting −12 to 0 dBFS. Silence stays silent. WAV precision can be
PCM16, PCM24 or Float32; source sample rate and channels are preserved. This is
sample-peak normalization, not true-peak or loudness normalization.

Spectrograms offer linear/log frequency axes, Fast/Balanced/Fine resolution and
a −140 to −30 dBFS floor. **Update spectrogram** shows the actual image, source
duration/rate and strongest measured frequency. PNG exports are 1536 × 768 with
labeled axes and a color legend. Up to 1424 Hann-window spectra cover the source;
long recordings show a warning because brief events between windows may be
missed. Channel power is averaged so opposite-phase channels remain visible.
See the [numerical contract](testing/audio-lab-contract.md) for exact semantics.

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

## Reverse, remove silence and generate noise

Reverse processes the whole selected audio stream. Choose WAV precision, compare
Original/Result playback, then save a new file. Its 30-second preview begins at
the end of the source, exactly as the complete reversed recording does.

Silence removal measures each frame's loudest channel. Set the threshold in dBFS,
minimum quiet-run length and padding retained beside sound. All-quiet input
returns an error; it does not create an empty recording. No hidden fades or gain
changes are applied, so cuts can click. Both source-based operations preserve
sample rate/channel order and cap their private decoded working file at 256 MiB.

Noise offers White, Pink and Brown. Duration is 1–300 seconds and volume is 1–100%.
Advanced exposes an exact repeatable seed, including zero. Volume sets gain;
instantaneous peaks vary. Playback starts only with Play, and Save WAV creates a
new 48 kHz mono PCM16 recording. Reusing a seed repeats the output; it is not a
cryptographic random source.
