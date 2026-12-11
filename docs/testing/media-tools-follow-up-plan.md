# Media tools follow-up: audio inspection, conversion and timing

Read-only source audit, 11 December 2026. This is a proposed next batch of eight
inventory IDs, not implementation, acceptance or package-delivery evidence. The
548-tool goal remains open. No runtime, compiler, download or website inspection
was performed for this plan.

## Current source baseline

The live source registry in [media_tools.rs](../../src/media_tools.rs) has seven
IDs: `video-trim`, `mute-video`, `extract-audio`, `audio-trimmer`, `audio-joiner`,
`audio-volume`, and `video-inspector`. None of the eight IDs proposed below is
registered elsewhere in `src`.

The new [core](../../src/media_tools_core.rs) already provides selected-stream
metadata, cancellable probing, waveform peaks, native-size frame previews,
source-relative trims, linear fades, ordered joins/gaps/crossfades, gain, mono or
stereo conversion, WAV PCM16 and M4A output. It preserves the first selected audio
rate, normalizes later join inputs, renders bounded selection previews, and
publishes new copies atomically. The existing inspector accepts audio as well as
video; its ID is narrower than its displayed name, “Inspect media.”

Consequently the old [inventory](../research/jellykit/catalogue.json) entries
calling fades, channel conversion and waveforms absent are stale. Reuse these
capabilities. New named entry points are not new signal-processing engines.

## Recommended next eight IDs

| ID | Existing foundation | Exact source gap / next work |
| --- | --- | --- |
| `audio-fade` | Shared `fade_in`/`fade_out`, linear envelopes, waveform selection, preview and WAV/M4A export | Add a focused fade preset with relevant controls and range/fade validation. Confirm whether additional envelope curves are required before claiming full reference coverage. No second fade renderer. |
| `stereo-to-mono` | Explicit mono duplication to stereo; arithmetic stereo average to mono; disclosed multichannel policy | Add a channel-conversion preset showing input/output layouts and selection. Preserve existing amplitude rules and channel tests. Confirm reference routing options; do not confuse stream selection with channel selection. |
| `audio-inspector` | Existing inspector already reads audio duration, codec, rate, channels and bitrate; JSON export | Add an audio-focused route and useful field ordering. Current probe omits audio bit depth/sample format and ordinary tags such as title/artist. Add bounded, escaped metadata fields if required; missing data stays “unavailable.” |
| `audio-waveform` | `waveform()` measures absolute float-PCM peaks in at most 512 bins; UI draws selectable waveform with playback | Provide a discoverable waveform workspace/preset, time/amplitude axes, keyboard selection and adequate vertical space. Current data is peak envelope, not RMS or a spectrogram. Verify required zoom or image/data export options before scope freeze. |
| `audio-converter` | Decode, source-rate preservation, channel conversion, WAV PCM16 and M4A AAC already work | Add explicit target sample rate and WAV precision/encoding. Existing `AudioFormat::Wav` always selects `pcm_s16le`; no PCM24/PCM32/float choice exists. Inventory lists 16/24/32-bit needs; verify whether “32-bit” means integer or float. Keep “preserve source rate” default. |
| `audio-speed` | Reader playback speed 0.25–4× exists, but writes no changed file | Add pitch-following speed export: rate reinterpretation plus resampling to the selected output rate. Output duration must change by inverse speed. Expose this distinction visibly; it must not be implemented as a Reader playback preference. |
| `audio-tempo` | Shared audio trim/render/publication path | Add speed change while retaining pitch, using a bounded `atempo` chain. For compatibility, factor the requested multiplier into stages within supported ranges rather than assuming a particular installed FFmpeg version accepts extreme factors. Verify output duration and pitch independently. |
| `audio-pitch` | Existing resampling and format pipeline | Add pitch shift with preserved duration: semitone-to-ratio conversion, rate change/resampling and compensating tempo. Probe required runtime capability; do not assume an optional `rubberband` build. Define supported range and quality limitations after inspecting the public controls. |

This batch is coherent because the same source selection, stream controls,
waveform, bounded preview, output settings and publication path serve every row.
The first four primarily expose or refine existing workflows; the last four add
new encoding or timing behavior. Keep all eight in the Audio section with clear
descriptions rather than introducing eight unrelated workspaces.

## Contract decisions before implementation

The local inventory establishes names and earlier gaps, not complete current
reference controls. Inspect these eight public tool forms before freezing their
contracts. Record formats, units, defaults, limits, preview behavior and downloads.
Do not promote an ID solely because a similarly named filter exists.

Specify processing order for range selection, channel conversion, rate/tempo or
pitch, gain, fades and encoding. Fade times should refer explicitly to the final
output timeline; duration-changing operations must not silently reuse an invalid
source-duration fade graph. Update selection preview to apply that full graph
before its 30-second output cap.

Preserve existing defaults and reject inconsistent settings before decoding.
Integer PCM precision and floating PCM need separate clipping/rounding contracts.
Calculate output-size estimates using selected rate, channel count and sample
width; the existing fixed two-byte WAV estimate will otherwise become wrong.
For timing transforms, use predicted output duration for six-hour/2-GiB checks.

## Ownership and verification

- **Core:** extend `media_tools_core.rs` and narrowly scoped audio submodules;
  reuse `media_tools_core/process.rs`, probing, cancellation and publication.
  Add explicit conversion/timing options without changing Video editor sessions.
- **UI:** extend `media_tools.rs`, `media_tools_config.rs` and
  `media_tools_presentation.rs`; reuse waveform, playback and output sections.
  Provide meaningful active controls per task, not duplicate generic forms.
- **QA:** extend `media_tools_component.rs`, `media_tools_smoke.py` and native
  checks with independent tiny PCM/tone fixtures. Keep fixture/output budgets and
  source hashes; run one compiler and one media worker at a time.
- **Root integration:** automation/catalogue exposure, independent review,
  receipts, source-count updates and eventual package checks.

Retain existing fade, gain, channel, source-rate, waveform, cancellation and
collision regressions. Add WAV header/sample-width checks and independent decoded
sample comparisons for new precisions/rates. Use known tones to separate pitch
from duration: speed changes both, tempo changes duration only, pitch changes
frequency only. Exercise identity, minimum/maximum settings, silence, stereo,
44.1/48-kHz sources, clipping and short selections. Metadata cases need absent
fields, bounded tags and multiple streams. Each new preset needs its own dispatch,
preview/export/reopen and narrow-layout checks even when sharing an engine.

Defer reverse audio, silence removal, loudness normalization, spectrograms, media
generation/capture and video transformations to later coherent batches. They
need distinct semantics or memory/permission contracts; for example a naive
whole-file `areverse` would undermine the current memory bounds. Existing Video
quality presets and Reader speed controls are foundations, not proof those saved
output tools are complete.
