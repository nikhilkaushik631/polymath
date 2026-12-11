# GIF tools: original implementation proposal

Status: design draft, 11 December 2026. These workflows are **not implemented or accepted** by this document. No inventory counts change. This proposal is separate from the Audio finish delivery and requires a frozen API and independent fixtures before implementation.

## Inventory and duplicate ambiguity

The local `docs/research/jellykit/catalogue.json` lists four distinct IDs:

| ID | Catalogue title | Proposed Polymath workflow |
|---|---|---|
| `gif-frames` | GIF Frame Extractor | Inspect animation and export composited frames |
| `gif-maker-media` | Images to GIF | Arrange still images, set timing, create animation |
| `video-to-gif` | Video to GIF | Select a video interval and encode an animation |
| `gif-maker` | GIF Maker | Unresolved possible alias of Images to GIF |

`gif-maker` belongs to both Images and Media; `gif-maker-media` belongs to Media. Different IDs/titles do not prove different functionality. The first three Media rows remain planned in `docs/TOOLS_PROGRESS.md`, and none of these IDs appears in current application source registration. The catalogue's older source audits establish gaps, not current reference controls.

Build three engines and expose one Images-to-GIF destination from relevant workspaces. Keep `gif-maker` explicitly unresolved until capability inspection establishes whether it is an alias or needs extra controls. Do not count two accepted workflows merely because two search entries open the same form.

## Existing foundations and integration gaps

- `src/media_tools_core/video.rs` already provides display orientation/SAR normalization, bounded seeking with final-frame fallback, frame previews, incremental ZIP export and metadata. Reuse those semantics for video input; do not rescan from the beginning for each requested frame.
- `src/media_tools_core.rs` provides installed FFmpeg discovery, argument-vector process execution, private work directories and hard-link publication that refuses to overwrite. Keep one decoder thread and the existing local protocol restrictions.
- `src/image_tools_core.rs` already has still-image decoding/color normalization and limits of 32 MiB per input, 16 million pixels and 16,384 pixels per edge. Its published operations are static and cannot stand in for animation export.
- `../framework/craft-libs/crates/gif` has `scan`, GIF timing/loop/disposal metadata, bounded composited decoding and incremental `write::AnimationWriter`. `craft-gif` and `gif` are already present in `Cargo.lock`; a direct local dependency may still be required. This is shared project code, not reference-site code.
- `frames::read_frames` retains all accepted RGBA frames in a vector and has no cancellation callback. Its defaults (1 GiB retained frames, 512 MiB canvas) are unsuitable here. Prefer a narrowly added iterator/callback decoder preserving its plain-text-control corrections and disposal semantics. Coordinate that engine change separately; do not copy the decoder internals into the app or silently weaken limits.
- The GIF writer accepts an empty streaming animation and exposes only infinite/play-once loop options. The app must require at least one successfully written frame. Custom repeat counts would require an explicit extension, not a misleading existing option.

## Proposed original controls and outputs

All values below are proposed product decisions, **not observed reference defaults**.

### Extract GIF frames

Inspect logical canvas, stored frame count, raw centisecond delays, raw loop metadata and completeness. Allow a selected frame (default first) as PNG, or every frame as one ZIP. A frame means the full composited canvas after applying that image descriptor, including prior-frame disposal and transparency; it does not mean its raw cropped palette patch. Preserve duplicate frames and zero delays.

ZIP entries are `frames/frame-000001.png` onward plus `manifest.json`. Manifest version 1 includes source filename/byte length, canvas dimensions, original loop metadata and each frame's index, PNG filename, raw `delay_cs`, cumulative raw `timestamp_cs`, descriptor rectangle and disposal value. No absolute source path or copied private metadata. Timestamps are stored GIF timing, not a claim about browser playback delays. Invalid/truncated animations fail without publishing a partial archive. Preview may hold zero/one-centisecond frames for at least 20 ms, but must disclose that display-only clamp and preserve raw export timing.

### Images to GIF

Explicit ordered input list with add/remove and keyboard-accessible move-up/down; filenames never determine order implicitly. Proposed controls: canvas width/height (default first image's oriented dimensions, capped with a visible suggested size), Fit or Fill (default Fit), background RGB (white), uniform delay 20–10,000 ms in 10 ms steps (default 100 ms), loop Forever or Once (default Forever), and palette quality Balanced/Best/Fast (encoder speeds 10/1/30).

Normalize stills to 8-bit sRGB, bake EXIF orientation once, then resize preserving aspect ratio. Fit centers on the canvas; Fill center-crops. Explicitly flatten partial transparency onto the chosen background before quantization; generated GIFs are opaque. This avoids silently pretending GIF supports continuous alpha and avoids previous-frame pixels leaking through transparent areas. The first implementation accepts PNG/JPEG/WebP stills; animated sources must be rejected or selected through a separately explicit frame workflow. Encoding uses full-canvas frames, per-frame palettes and Keep disposal. Output delays are exactly `delay_ms/10`; do not merge identical input frames or reorder them.

### Video to GIF

Reuse selected video track timing/orientation/SAR conventions. Proposed controls: start/end (default first up to 5 seconds), output width (default min(display width, 640), height derived), frame rate 1–30 (default 10), loop Forever/Once, and the same palette quality. Preserve aspect ratio with nearest integer height at least one pixel; GIF dimensions do not need H.264's even rounding. Audio is absent by format and must be explained once.

For interval duration D and requested rate F, use N = ceil(D×F) frames at requested source times `start + k/F`, k=0..N−1. Seek the first decoded frame at/after each request, falling back to the final real frame near EOF using the existing bounded video rules. These are sampling positions, not exact source PTS claims. Use cumulative centisecond boundaries `round(100×min(k/F,D))`; frame delay is the difference between successive boundaries, with the final boundary `round(100×D)`. Reject any zero interval delay rather than silently changing duration. The saved duration equals round(D×100)/100 seconds; display that quantization before export. A preview uses the same full-export sampling/rounding decisions and only caps displayed duration/resolution.

## Proposed resource and publication contract

- Extraction input: at most 128 MiB; at most 1,000 descriptors; canvas at most 16 million pixels and 16,384 pixels on either side. Decoder working allocation at most 192 MiB; keep only the compositing state and current PNG frame, not all frames.
- Creation: at most 1,000 still inputs with the existing per-file still limits; output canvas at most 4 million pixels/4,096 pixels per edge. Process one still at a time. GIF video: at most 60 seconds, 30 fps and 1,800 output frames. These are visible proposed limits, subject to full-path benchmark evidence.
- For every route, checked cumulative pixel work at most one billion pixels, output at most 512 MiB, and a shared 120-second wall-clock processing deadline. Validate products/counts before allocation or decoding. Output-limit wrappers must count bytes before writing, including ZIP central directory/manifest and GIF trailer.
- Extraction uses full source resolution within limits. Creation/downscaling is explicit in controls and summary; no silent frame dropping, truncated success or smaller-file guarantee. Reject a budget excess with actionable dimensions/frame-count details.
- Poll cancellation/deadline between descriptors, decoder chunks, resize rows, quantization boundaries and output chunks; a checked `Read`/`Write` adapter also guards codec I/O. Quantizer CPU work itself needs a measured per-frame bound or cancellation-aware extension: a surrounding timeout check alone is not preemption. Do not advertise a strict hard deadline until this is addressed.
- Stage beside the destination using existing private directory/file permissions, finalize and validate a complete file, then atomically publish a new path. On error/cancellation/collision, remove only owned staging and leave every source and existing destination unchanged. Archive names are generated safe relative names. Report actual output dimensions/frame count/duration/bytes, not source-video metadata.

## UI and independent acceptance plan

Use one Media animation section with three distinct cards and concise descriptions; Images may link to the same maker. Preserve compact desktop controls, 44-point narrow touch targets, source order, settings identity for previews, busy guards and keyboard dismissal. Provide a real animation preview with Play/Pause and frame scrubber; exports never autoplay audio or open another application. Advanced codec terminology belongs in optional help rather than the main action labels.

Independent fixtures must include:

1. Tiny handcrafted indexed GIFs with local/global palettes, offsets, transparent indices, interlacing, duplicate/zero-delay frames, Keep/Background/Previous disposal and controls consumed by plain-text extensions. Expected full canvases and raw manifest timing are hand specified; validate all PNG pixels using an independent decoder.
2. Truncated sub-blocks/LZW, missing trailer, unknown disposal, invalid rectangles, oversized canvases/frame counts, exact byte-budget edges, cancellation during decode/encode, occupied destinations, and unchanged source/destination hashes. Unsupported disposal values must fail clearly rather than guess.
3. Ordered RGB stills, mixed aspect ratios, EXIF rotation, partial alpha over known backgrounds, duplicate images, exact delays and loop-once/forever metadata. Check decoded colors exactly for simple palettes and with a declared quantization error for gradients. Verify no repeated-image optimization changes frame count.
4. CFR/VFR video, held final frames, nonzero stream origin, SAR and rotation, odd dimensions, trim endpoints and fractional centisecond timing. Independently inspect GIF frame count, delays, duration, geometry and representative pixels; do not only trust FFmpeg success.
5. Full supported maximum-path measurements under disk reserve, not summary-only validation. Keep tiny routine evidence bounded (target 32 MiB); run only one explicitly authorized larger resource benchmark and retire its owned artifacts afterward.

Reference capabilities still unknown: exact accepted formats, export modes, per-frame timing, loop-count control, transparency/dither policy, reverse/ping-pong, resize/crop behavior, advertised limits and maker-ID equivalence. Local inventory alone cannot establish those. Resolve capability uncertainty before claiming complete reference coverage; this draft does not authorize a parity claim or substitute for native/package verification.
