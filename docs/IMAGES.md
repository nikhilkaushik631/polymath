# Images

Images is Polymath's local Lightcraft photo workspace. Opening a supported image first shows a read-only viewer in Reader. The top-bar **Edit in Images** action adds the original in place to the Polymath Images library under Application Support; it does not move the file. The editor's adjustments are non-destructive until you export to a path you choose.

Use Home's **Images** card to enter the editor directly, or open an image and choose **Edit in Images** from the viewer. The viewer offers Fit, zoom and drag-to-pan without changing the file. Make adjustments in the image editor and export a new file. Check the exported dimensions, appearance and format before replacing or sharing an original. Supported formats depend on Lightcraft's import/export engines; common inputs include PNG, JPEG, TIFF, WebP and supported camera RAW files.

For agents, `polymath_commands {workspace:"images"}` exposes available engine commands. Inspect the selected image with `polymath_document {workspace:"images"}`, discover adjustment/export parameters, then verify the output file on disk. The [Images control protocol](../../lightcraft/docs/control-protocol.md) has detailed command schemas and limitations.

## Image tools candidate

The Mac source now adds an **Image tools** mode alongside **Photo editor**, with
41 task presets grouped into Convert, Transform, Effects and Inspect. The latest
effects are source candidates; signed package delivery remains pending. See the
[contract and verification gates](testing/image-tools-contract.md).

Choose a task, add images, adjust its labeled options, then **Preview changes**
before saving a new copy. Batch tasks process one image at a time and can export
to a chosen folder or ZIP. Originals and existing destination files are never
replaced. Cancellation keeps completed folder exports; an unfinished ZIP is
discarded. The queue accepts up to 64 paths, with a 32 MiB input-file limit and
16 MP general image limit; AVIF has a lower 4 MP limit and a separate decoder
buffer budget.

PNG and WebP preserve transparency; JPEG composites onto your chosen background.
Generated copies use 8-bit sRGB, bake orientation into the pixels and omit source
EXIF/XMP/ICC metadata. They are not lossless high-bit-depth or metadata edits.
The inspector reads local dimensions and metadata without exporting an image.
The text watermark currently supports the bundled font's ASCII text repertoire.

Switching modes keeps the photo editor and tool queue in memory. Opening an
image from Reader with **Edit in Images** selects the photo editor. Entering
Images from Utilities selects the tools library. Android document-provider
integration and signed installer acceptance remain separate work.

## Validation and remaining coverage

The current 41-task source passes **54 focused tests**, 82 form/profile cases,
and 58 reviewed GPU captures. The actual linked Mac candidate passes **181
running-app cases**, including all 41 task routes and 106 independent spatial/
tonal PNG exports checked with Pillow. Both actual light/dark dashboard captures
were reviewed. Typed colors, invalid-option rollback, popup Done/Escape/bounds,
keyboard sliders, source preservation and destination refusal are covered.
See the [current receipt](testing/image-tonal-validation.json).

Cargo stopped at the storage reserve after linking. The signature-valid linked
executable was tested directly; this is not a successful uninterrupted Cargo
build or signed installer delivery. The current debug path hardlinks that tested
candidate, and the older debug executable was retired. Native OS input and
file-picker acceptance remain separate.

The earlier 32-task source passed 42 focused tests, 64 form/profile cases,
52 independent pixel/export cases and 30 reviewed GPU captures. Its
[spatial receipt](testing/image-spatial-validation.json) remains snapshot-specific.

The earlier 27-task image batch passed 37 focused tests, including all 27 forms in
desktop-light and narrow-dark profiles (54 form cases). The effects capture test
produced 30 reviewed images. Running-app checks passed 61 cases, including all
27 tasks, 11 independent RGBA goldens and four invalid-setting rollback cases.
The [historical validation record](testing/image-effects-validation.json) identifies
the signed linked executable and the storage-stopped Cargo build. Earlier
22-tool receipts remain historical evidence, including 26 earlier form captures.

These checks do not establish every option combination, native file-picker or
keyboard workflow, Android provider behavior, or complete reference parity.
GIF/SVG input and non-ASCII watermark text are not supported by these presets.
The AVIF 512 MiB decoder-buffer budget is not a total process-memory limit.

## Image effects

**Effects** contains Grayscale, Invert, Threshold, Posterize, Solarize, Blur,
Edge detection, Emboss, Pixelate, Sharpen, Sepia, Duotone, Colorize, Gamma,
Hue shift, Vignette, Film grain, Pencil sketch and Halftone. All 19 expose
**Strength (%)**: 0
keeps decoded input pixels, 100 applies the full effect. Intermediate values
blend through premultiplied alpha. Saving still re-encodes the image.

Blur uses a Gaussian radius of 1–40 pixels (default 6). Pixelate uses square
blocks of 2–80 pixels (default 12), including partial blocks at image edges.
Edges uses Sobel outlines, Emboss creates gray relief, and Sharpen emphasizes
local contrast. Blur and pixelation also filter alpha; the other three retain
center alpha. Maximum-radius blur can be slow on large images; Cancel remains
available. See the [spatial effect contract](testing/image-spatial-contract.md)
and [current verification](testing/image-spatial-validation.json).

Grayscale uses weighted encoded-sRGB brightness. Threshold turns that brightness
into black/white at an inclusive cutoff (0–255). Solarize inverts individual
channels at or above its cutoff. Posterize uses 2–256 levels per channel; 256
preserves the original colors. These effects preserve alpha. Use PNG or lossless
WebP when exact output color levels matter; JPEG/AVIF can introduce intermediate
colors through lossy encoding.

Adjust labeled controls, then choose **Preview changes** to update Result.
Original stays available for comparison. Edits do not automatically run or save.
See the [effect contracts and formulas](testing/image-effects-contract.md).

## Color and artistic effects

Duotone maps dark/light pixels to your two colors. Colorize maps brightness
from black to one tint. Enter `#RRGGBB` or `RRGGBB`, or open the color swatch;
Done and Escape close the picker. Incomplete or invalid hex leaves the applied
color and preview unchanged. Effect details explains the chosen operation.

Gamma runs from 0.20 to 3.00; 1.00 is neutral and higher values brighten midtones.
Hue shift rotates colors by −180° to 180°. Vignette darkens edges; size 100%
is neutral. Film grain uses a repeatable integer seed, so the same source and
settings produce the same noise. Pencil sketch draws dark brightness edges on
white. Halftone averages alpha-weighted brightness in square cells and draws
black dots; partial edge cells are handled explicitly.

These effects retain per-pixel alpha. They use encoded 8-bit sRGB, not
linear-light processing. See the [formulas and bounds](testing/image-tonal-contract.md).
