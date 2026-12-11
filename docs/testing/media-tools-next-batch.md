# Next Media tools integration

Source audit: 11 December 2026. This is an implementation plan, not a delivery
or verification receipt. Recheck source and each inventory contract before edits.

The next group is `video-trim`, `mute-video`, `extract-audio`, `audio-trimmer`,
`audio-joiner`, `audio-volume` and `video-inspector`. Reuse the existing Video
pipeline and Reader playback, preserving editor sessions. A focused Media tools
library should offer labeled forms, preview/status and new-copy export, with the
same original native Polymath design as Images and Utilities.

## Current foundations and actual gaps

| Tool | Existing foundation | Missing workflow or behavior |
| --- | --- | --- |
| Video trim | Timeline in/out, split, reorder and MP4 output | Direct single-file range form; choose one minimum-duration contract (UI currently 0.25 s, pipeline 0.1 s). |
| Mute video | Original audio can be muted | Export currently retains silent AAC from `anullsrc`; true removal must produce **no audio stream**, not merely low RMS. |
| Extract audio | Audio-only AAC/M4A output | Direct source/stream extraction without deleting the video timeline; reject sources without audio. |
| Audio trim | Audio segment in/out and M4A output | Focused range form, indexed audio-track configuration and explicit output format support. |
| Audio join | Multiple placed/mixed tracks | Ordered concatenation with cumulative offsets; new tracks currently overlap at time zero. Avoid unintended `amix` gain reduction. |
| Audio volume | Pipeline gain supports 0–200% | UI/bridge currently stop at 100%; selected-track controls and amplification/clipping behavior need explicit handling. |
| Video inspector | Basic duration, dimensions, FPS and first codecs | Bounded metadata view/export with container, size, bitrate, audio properties, streams and rotation/display dimensions. |

Relevant code: [pipeline](../../src/video_pipeline.rs),
[editor](../../src/video_editor.rs), [automation](../../src/automation.rs),
[Reader media](../../src/media_view.rs), and
[existing end-to-end checks](../../tests/video_editor_e2e.py).
Avoid Reader's full media-buffer load just to inspect metadata.

## Implementation and verification

1. Extend typed pipeline operations and outputs; use process argument arrays,
   protocol restrictions, regular-file validation and atomic no-clobber publication.
   Bound probe output, staging/log growth and elapsed time. Probing must cancel;
   preserve or tighten current 100-segment and 24-hour limits for utility jobs.
2. Add the dedicated Media tool forms and authenticated configuration routes.
   Keep ordinary launches server-free. Reuse the user's installed local runtime;
   absence must produce an actionable unavailable state.
3. Generate tiny color-bar/tone fixtures and independently reopen exports.
   Check trim duration/order, absent audio streams, extracted channels, join
   continuity, gain RMS/clipping behavior and source hashes. Existing silence
   tests do not establish audio-stream removal or standalone tool completeness.
4. Check every form, cancellation/error state, popup and export action in light
   and narrow dark layouts. Follow with one owned running-app session per group,
   then native input/picker and signed-package gates. Keep one compiler running
   at a time and bounded evidence directories.

These seven IDs remain outside the accepted baseline. WAV/other formats,
Android support and reference-specific options require explicit implementation
and tests; playback or the existence of FFmpeg does not establish support.
