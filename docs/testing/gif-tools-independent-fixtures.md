# GIF tools: independent verification plan

## Scope and execution

`tests/media_gif_oracle.py` uses original synthetic data and independent stdlib GIF/LZW/PNG parsing. It does not call the production decoder to calculate expected pixels, copy reference fixtures or infer parity from matching tool names. FFmpeg is used only to encode original video/JPEG fixtures and inspect their actual source timestamps. The public capability inventory and unresolved maker alias are recorded separately in `gif-tools-reference-options.json`.

Parent-controlled command: `python3 tests/media_gif_oracle.py --binary <component-test-binary> --output <new-directory> --reserve-gib 3`. No audible playback or app launch occurs. Default disk reserve is 3 GiB (an explicit bounded lane may request 2); retained evidence is capped at 32 MiB, with a 240-second exchange deadline. The matrix contains 72 cases (36 successes and 36 expected errors on this Unix host). This source-ready plan is not a run receipt.

## Original indexed GIF fixtures

A handcrafted 4×4, seven-frame animation uses a deliberately simple fixed-width literal LZW writer, separate from the variable-width decoder. Its full RGBA canvases are manually specified, and those canvases first validate the independent parser. Frames exercise global and local palettes; nonzero descriptor offsets; transparency; Keep, Background and Previous disposal; interlaced row order; duplicate frames; raw zero delays; finite repeat count; and an empty Plain Text extension consuming the preceding graphic-control block. The final image must therefore receive default timing/transparency/disposal rather than the consumed control settings.

Extraction checks every selected PNG pixel and every ZIP member. The manifest must have version 1, filename and byte length without absolute source paths, logical dimensions, original loop metadata, zero-based indices, safe generated PNG names, raw centisecond delays/cumulative timestamps, descriptor rectangles and disposal. ZIP CRCs and complete membership are independently checked. Full composited canvases are required, not palette patches.

Invalid cases include missing trailer, truncated stream, too-short decoded LZW image, empty animation, reserved disposal, an out-of-canvas descriptor, excessive canvas/frame count and an out-of-range selected frame. They must not publish an archive or PNG.

## Still-image creation

Original red, blue, partially transparent, fully transparent and asymmetric band PNGs check explicit list order, duplicate preservation, opaque alpha flattening against a known RGB background, centered Fit and Fill, and output dimensions. An original JPEG with a manually added EXIF orientation-6 tag checks that orientation is baked once. Simple palette colors are exact; partial-alpha rounding allows one byte and JPEG corner colors use bounded channel thresholds.

Two original hand-built ICC v4 matrix/TRC profiles check sRGB identity and linear-sRGB-to-sRGB conversion. Expected channels use the standard sRGB transfer function, with two-byte tolerance for fixed-point profile/matrix rounding; no OS or vendor profile is copied.

The output is independently decoded, including its actual palettes, full-frame rectangles, Keep disposal, frame count, minimum/maximum exact delays, Once/Forever loop metadata and all three palette-quality settings. Current small previews are saved as lossless PNGs by the exchange and compared pixel-for-pixel to decoded full-export GIF frames. A 121-frame source also checks the exact 120-frame prefix, full summary and explicit truncation flag; the test does not assume that pre-quantization source pixels equal preview pixels.

## Video timing and geometry

Small original videos contain distinct timed color fields plus asymmetric corner markers. Variants encode constant/variable frame rate, nonzero stream origin, non-square sample aspect ratio, and a quarter-turn display matrix. Input frame timestamps are probed independently and checked against the intended fixture timeline. A held final frame exercises requests after the last packet but within its display duration.

The oracle calculates sample count `ceil(duration × fps)`, first-frame-at-or-after source selection with final-frame fallback, aspect-normalized dimensions and cumulative centisecond boundaries using rational arithmetic. Checks cover odd output width, explicit trim endpoints, fractional frame intervals, total delay, duplicate-frame preservation, orientation-sensitive corner geometry and pixel colors. No command-string or FFmpeg-success-only check substitutes for decoded output assertions.

## Publication and bounded failure

All three routes check pre-cancellation, destination collision and source alias rejection. A creation case requests cancellation during work. A private owned FIFO must reject as a non-regular input without reading it; source hash collection deliberately skips the FIFO. Selected-frame extraction must also reject an invalid trailing animation rather than publish the early frame.

Invalid dimensions, pixel budgets, delay steps, empty/animated image input, FPS, negative/inverted/past-end video intervals, nonfinite values and zero quantized delay fail without partial output. Source hashes and existing destination sentinels must remain unchanged; private staging must be removed.

Routine fixtures intentionally do not attempt a 512 MiB output or a one-billion-pixel workload. Full supported maximum-path CPU/resource acceptance requires a separate parent-authorized benchmark; validation-only rejection does not prove those large paths meet a hard deadline. Native file pickers, full-app integration, visual review and packaging remain separate evidence lanes.

## Focused UI evidence

`src/media_tools_animation_tests.rs` supplies four behavioral regressions: explicit Play/Pause and scrub, correct typed dispatch/atomic settings, duplicate-preserving queue reorder with busy guards, and bounded Escape-dismissable menus. It seeds original synthetic frame textures via the actual receive-preview path; no decoder, file picker or subprocess runs inside these UI tests.

The ignored `media_tools::animation_tests::media_animation_layout_captures` test produces 52 images (26 per desktop-light/narrow-dark profile): three forms in top/controls/preview/result/error/busy states, six menus, empty image queue and All frames ZIP mode. It uses `MEDIA_ANIMATION_CAPTURE_DIR` and `MEDIA_TOOL_CAPTURE_PROFILE`, recording `animation-manifest-{profile}.json`. Captures require actual visual review; passing rendering alone is not design acceptance.
