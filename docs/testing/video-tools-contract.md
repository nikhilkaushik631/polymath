# Local video transforms and frame exports

## Scope and interface

Eight original Polymath forms extend **Video → Media tools**: resize, crop,
rotate, speed, converter, compress, frames and thumbnails. Their capability
inventory is [recorded separately](video-tools-reference-options.json); public
controls inform coverage, not the appearance, implementation or output goldens.
The existing Video timeline and the fifteen earlier media tasks remain intact.

The six transform forms share processing controls, with their defining control
first. Additional settings use native disclosures, readable input labels and a
persistent new-copy action. Original/Result frame previews carry a source and
settings snapshot; changing either invalidates the processed preview. The frame
forms expose Current frame, Many frames and Thumbnail sheet, a named timestamp,
JPEG/PNG, count and columns when applicable. A preview representing only a subset
must say so. Preserve keyboard access, scrolling, light/dark surfaces and narrow
layouts under the six-skill design contract in DESIGN.md.

## Transform behavior

Use the first video stream and first audio stream when present. Normalize source
sample aspect ratio and orientation once, before the requested operations:

1. Select the source-relative time interval. Explicit trim ranges retain at least
   0.05 seconds; a complete shorter source can remain valid.
2. Crop Original, square, 9:16, 4:5, 16:9 or 4:3 inside the displayed source bounds.
   Horizontal/vertical position runs from 0–100%, centered by default.
3. Rotate clockwise by 0/90/180/270 degrees, then apply horizontal/vertical flips.
4. Scale by 20–100% in 5% increments, with codec-compatible even dimensions.
5. Change time by 0.25–4× in 0.25 steps. Audio follows the timing while retaining
   pitch. Preserve its offset relative to the video, including silence where
   needed, rather than independently shifting each stream to zero.
6. Encode at 24/30/60 fps to MP4 (H.264/AAC) or WebM (VP9/Opus), or omit audio.

High/Medium/Small are explicit quality presets, not promised output sizes. H.264
uses CRF 20/26/32; VP9 uses CRF 30/36/42. The Compress preset starts at 50% scale
and Medium quality; Resize also starts at 50%. Crop starts square, Rotate at 90°,
Speed at 2×. Other transforms start at original geometry, 1×, High and 30 fps.
WebM is the default format. Changing tools resets those video presets without
rewriting audio drafts or timeline clips.

Derived dimensions and duration must be validated before encoding. Report the
actual exported format, dimensions, bytes and tracks. Lossy frame-rate conversion
and codec delay permit bounded timing tolerances; no exact reference-encoder or
perceptual quality equivalence is claimed. Compression may produce a larger file.

## Frame exports

Current exports one full-resolution displayed frame as PNG/JPEG at the chosen
source-relative time. Many accepts 2–300 requested evenly spaced positions
`t_i = duration × i / count`; it writes an atomic ZIP of numbered images and a
manifest. Keep full source display resolution, processing one frame at a time.
The manifest records source name/size/duration and each image's requested time,
effective seek, dimensions and archive filename. It must not mislabel a seek time
as the actual decoded frame timestamp or disclose an unnecessary absolute path.
Frame selection near end-of-file must handle variable-rate video and a held last
frame; estimated frame rate alone is insufficient proof of the last timestamp.
Missing video-stream duration is measured from decoded packet timing, including
zero/nonzero stream origins and soundtracks that continue after the video ends.
At most two timestamp probes share a 30-second deadline, each capped at 2 MiB;
a bounded fallback scan either finds the end or returns an explicit error.
Frame extraction seeks directly to source-relative times rather than repeatedly
decoding the clip from its beginning.

Sheet accepts 2–300 frames and 1–10 columns. Use row-major order, 8-pixel outer and
inter-tile spacing, a neutral RGB(24,24,24) background and aspect-preserving tiles.
Tiles never upscale the source and fit within a 320-pixel long edge; adapt further
to keep the sheet within 4096 pixels per side and 16 million pixels. Current and
Many images retain source resolution; this adaptive sizing is specific to sheets.

## Safety and verification

Reuse local FFmpeg, private staging, one worker, cancellation, bounded diagnostics,
input/duration/output limits and atomic no-clobber publication. Do not download
runtimes, change originals or overwrite existing outputs. Limit decoded frame
memory and archive entries; clean unpublished staging after every failure.

Independent fixtures must inspect decoded geometry and marked corners, crop
position, source SAR/rotation, frame timing and audio pitch/synchronization,
actual MP4/WebM codecs, mute, every archive entry, contact-sheet ordering and
preview/export agreement. Check invalid settings, malformed sources, collisions,
source aliases and cancellation. Core tests, component forms, authenticated app
workflows, native input, listening and signed installer delivery are separate
gates. These candidates do not change the 202/548 accepted baseline by declaration.
