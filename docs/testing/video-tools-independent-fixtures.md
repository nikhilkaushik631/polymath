# Video tool independent fixture plan

`tests/media_video_oracle.py` supplies source-only verification for Video Resize,
Crop, Rotate, Speed, Converter, Compress, Frames and Thumbnails. The parent runner
must execute it against the compiled component exchange before acceptance. This
document does not claim that tests have run or that outputs match another product.

## Original fixtures

Python creates two-second 30 fps clips at 192×128 and 32×24. Their red and green
gradients encode horizontal and vertical position; four blue plateaus encode time;
a moving top-edge marker makes successive frames distinct. A generated 440 Hz mono
tone accompanies both. Lossless source video minimizes baseline color error.
Additional copies contain a positive 90-degree display matrix, 2:1 sample aspect
ratio, or no audio. Their metadata is verified before testing. No personal media,
reference code, artwork or downloaded expected outputs are used.
A 2048×64 two-frame source verifies that ZIP exports retain full resolution rather
than silently adopting a preview-size cap.

Timing fixtures include MOV clips with video at 5 seconds and PCM audio at either
4.5 or 5.5 seconds; a delayed WebM with no stream duration and a seven-second
container end; three VFR frames at 0, 0.2 and 0.8 seconds with a final one-second
hold; and a tiny 120-second clip for a late seek. Fixture assertions confirm these
actual encoded timestamps and durations before any application call. Rotation
uses FFmpeg's input `-display_rotation 90`, because its older metadata-only option
did not write a display matrix in the installed version.
A further WebM has zero video origin, two seconds of video and three seconds of
audio, with no video stream duration. It distinguishes video duration from the
longer container even when subtracting an origin would not fix the result.

## Independent acceptance checks

- Inverse coordinate math checks nine interior locations after every crop ratio,
  position endpoints, clockwise quarter-turn, both flips, combined operations,
  20%/55% scale, display-matrix normalization and anamorphic pixels. Expected
  dimensions use the documented even-pixel floor rule. Pixel tolerance is 19
  encoded-sRGB levels, allowing color conversion and lossy export; dimensions are
  exact. The moving top strip is excluded from static coordinate comparisons.
- Stream metadata independently verifies H.264/AAC MP4 and VP9/Opus WebM,
  square pixels, 24/30/60 fps and retained/absent audio. Trim and 0.25×/4× speed
  must produce expected duration within 120 ms. Decoded PCM zero crossings and
  a 440 Hz projection verify preserved pitch and non-silent audio amplitude.
  Quality modes must export correctly; no file-size ordering is asserted.
- Delayed/early audio is checked as actual silence and tone windows after full
  export, trimming and speed change. Nonzero container origin must not extend the
  result. VFR held-last-frame and 120-second late seeks must return the correct
  final pixels within 15 seconds; the tiny long fixture tests seek behavior,
  not performance on large real-world files.
- A zero-origin WebM with longer audio must report a two-second video stream,
  preserve two-second export/PCM/summary and Current/Many sampling, and reject
  frame or trim times beyond the video even though the container continues.
- Current PNG/JPEG uses the requested source time. ZIP checks every member, CRC,
  manifest index/filename/dimensions/timestamps and decoded image; its source
  metadata must not disclose an absolute path. Sheet checks all
  tile time colors, row-major order, exact dimensions, 8-pixel margins/gaps,
  dark background, incomplete final row, one column and the 300-frame boundary.
  The 300 case uses a tiny source. Preview and shared summary are checked too.
- Invalid ranges, steps, fps, geometry, frame counts/columns and audio-only
  sources must fail. Existing destinations and source aliases remain byte-exact.
  Pre-cancellation must return within two seconds without publication. All source
  hashes remain unchanged and private staging directories must be removed.

## Sampling contract and limits

Many/Sheet request `duration × index / count`, excluding EOF. Current requests
the selected source time. The export contract chooses the first frame at or after
that timestamp; requests later than the final frame PTS require an explicit last
frame fallback, because valid high counts can exceed the source frame count.
The manifest records requested and effective seek timestamps separately. The
oracle tests this boundary with all 61 entries of a tiny-source ZIP, plus ordinary
unchanged seeks and the VFR held-frame case.

The oracle uses installed FFmpeg/ffprobe only to create and decode files. It never
compares filter strings. Expected coordinates, timings, ordering and color values
come from independent arithmetic. Codec verification is local functional evidence,
not Windows/Android packaging, browser parity or subjective playback assessment.
The PNG/JPEG tests exercise the actual export path; UI interaction has a separate
native/capture lane. Pre-cancellation does not substitute for mid-render UI tests.

Execution requires 3 GiB free plus a 96 MiB evidence budget. The exchange timeout
is 240 seconds and total target is under 300 seconds. Raw fixture buffers are
removed immediately after encoding; source media and bounded receipts are kept.
No build, app launch, download or installation occurs when preparing this source.

## Preparation receipt

The current plan contains 81 jobs: 58 expected successes and 23 expected errors.
AST validation and isolated fixture encoding/probing passed on 2026-12-11; the
14 fixture files occupy 2,018,434 bytes under
`artifacts/video-tools-component/fixture-zero-duration-20261211/sources/`.
This fixture-only run did not invoke the Rust component, app or compiler. Full
acceptance still requires the parent-controlled component execution and visual
review; this preparation receipt is not a feature-pass claim.
