# Spatial image effects: implementation contract

11 December 2026. This specifies the desktop source candidate; it is not a test
receipt, accepted-tool count, performance benchmark, or DMG/APK delivery claim.
Formulas are original Polymath choices. See [spatial.rs](../../src/image_tools_core/spatial.rs),
[shared blending](../../src/image_tools_core/effects.rs), and
[the bounded pipeline](../../src/image_tools_core.rs).

## Controls and scope

| Task ID | Additional control | Range | Initial default |
| --- | --- | --- | --- |
| `blur-image` | Radius / `blur_radius` | Integer 1–40 pixels | 6 |
| `edge-detection` | None | — | — |
| `emboss-image` | None | — | — |
| `pixel-art-maker` | Block size / `pixel_block_size` | Integer 2–80 pixels | 12 |
| `sharpen-image` | None | — | — |

All five expose **Strength** / `effect_strength`, integer 0–100%, initially 100%.
The same control applies to Grayscale, Invert, Threshold, Posterize and Solarize.
Valid strength has no effect on transforms, conversion or inspection. Values
above 100 are rejected even for these operations. Existing point-effect formulas
remain as specified in the [point-effects contract](image-effects-contract.md)
at 100%; intermediate strength uses the blending contract below.

The native UI uses explicit **Preview changes**. Slider changes invalidate the
previous result; they do not promise an immediate recomputation. Original remains
an effect-free preview. Export uses the selected output format and full-resolution
effect, with preview images bounded separately to a 320-pixel longest edge.

## Pixel interpretation and rounding

Effects operate after orientation normalization on decoded **8-bit encoded sRGB**
RGBA. They do not operate in linear light. Let `R`, `G`, `B`, and `A` be byte values
from 0 to 255. All neighborhood coordinates clamp to the nearest image edge.
Floating-point calculations use `f64`; final channel values clamp to [0,255] and
round to nearest, with positive half ties upward. No intermediate blur or
convolution sample is rounded. Integer formulas below use truncating division.

### Gaussian blur

For radius `r`, use `sigma = max(r/3, 0.5)`. For integer offsets `d` in `[-r,r]`:

```text
raw(d) = exp(-d² / (2 sigma²))
w(d)   = raw(d) / sum(raw(-r)..raw(r))
```

Apply the normalized kernel horizontally, then vertically, to floating-point
premultiplied samples `[R*A, G*A, B*A, A]`. Clamped border taps retain their kernel
weights. From the final sums, round alpha; if it rounds to zero, return `[0,0,0,0]`.
Otherwise round each `sum(C*A)/sum(A)` for RGB and retain the rounded alpha.
Divide by the unrounded alpha sum. This softens coverage as well as color and
prevents hidden RGB in transparent source pixels from tinting the blur. Strength
mixing follows after this full-effect pixel is formed.

### Convolution neighbor and alpha rule

Sobel, Emboss and Sharpen preserve the center pixel's alpha. For each neighbor
channel, composite its color over the center color before applying the kernel:

```text
effectiveC = (neighborC * neighborA + centerC * (255-neighborA)) / 255.0
Y = (2126*effectiveR + 7152*effectiveG + 722*effectiveB) / 10000.0
```

`Y` remains unrounded. A fully transparent neighbor contributes the center color,
not its hidden RGB. Constant color therefore remains constant across differing
alpha coverage. A fully transparent center's full-effect pixel is its original
RGBA, including hidden RGB; it still passes through shared strength mixing.

### Sobel edge detection

Apply the following kernels to `Y`:

```text
Gx = [-1  0  1; -2  0  2; -1  0  1]
Gy = [-1 -2 -1;  0  0  0;  1  2  1]
gray = round(clamp(hypot(sum(Gx*Y), sum(Gy*Y)) / 4, 0, 255))
```

Return `[gray,gray,gray,centerA]`. Division by four maps the maximum single-axis
8-bit Sobel response, 1020, to 255; diagonal responses can saturate. Full strength
produces light outlines on a dark background, with no adjustable threshold.

### Emboss and Sharpen

Emboss applies `[-2,-1,0; -1,0,1; 0,1,2]` to unrounded `Y`, adds 128, then clamps
and rounds to grayscale RGB. Uniform opaque input becomes gray 128 at full
strength. Center alpha is retained.

Sharpen applies `[0,-1,0; -1,5,-1; 0,-1,0]` independently to each effective RGB
channel, then clamps and rounds. Center alpha is retained. This is a fixed
convolution kernel, not an adaptive or radius-based unsharp mask.

### Pixelate

Square blocks start at the top-left corner. Right/bottom partial blocks use only
their actual pixels; no padding is averaged. For each block of `n` pixels,
accumulate `sumA` and each `sumCA = sum(C*A)` in `u64`:

```text
blockA = (sumA + n/2) / n
blockC = (sumCA + sumA/2) / sumA
```

If `blockA` is zero, the block effect pixel is `[0,0,0,0]` without division.
Otherwise use the three averaged channels and `blockA`. Every pixel receives that
same block effect pixel before its individual strength blend. Alpha becomes the
average coverage; transparent hidden colors cannot pollute visible block colors.

## Shared strength blending

At 0%, return the original decoded RGBA exactly, including hidden RGB. At 100%,
return the full-effect RGBA exactly. For integer strength `s` strictly between
these endpoints, use premultiplied integer weights:

```text
wa = (100-s) * originalA
wb = s * effectA
den = wa + wb
outA = (den + 50) / 100
outC = (originalC*wa + effectC*wb + den/2) / den
```

If `outA` is zero, return `[0,0,0,0]` without division. Thus intermediate strength
canonicalizes fully transparent pixels, while endpoint identity remains exact.
The largest weighted channel numerator fits `u32`. Alpha preservation refers to
the effect raster; JPEG flattening and lossy encoding are subsequent operations.

## Resource bounds and cancellation

Let `P` be pixel count and `W` width. Gaussian work is `O(P*r)`, with two separable
passes and each real horizontal source row computed once. Its floating-point
ring stores at most `min(2r+1,height) * W` samples of 32 bytes each: at the allowed
radius/width maxima, **40.5 MiB**. It also allocates one output RGBA raster, at most
64,000,000 bytes. The source RGBA remains alive during rendering. This is an
algorithm-buffer bound, not aggregate process RSS; decoder, encoder, metadata,
source bytes and UI buffers are additional.

Sobel, Emboss, Sharpen and Pixelate use `O(P)` work and one output RGBA raster,
without another full floating-point image. Point effects remain in-place. There
is no silent downsampling or Gaussian approximation to reduce work. Maximum
radius on a 16 MP input can be expensive; no wall-clock guarantee is asserted.

Operation parameters, strength, dimensions and raster length are checked before
effect mutation/allocation; invalid controls are rejected before decoding.
Dimension conversions/products are checked. Large buffers use fallible allocation.
Spatial effects render a private output and replace the input only on success.
Cancellation is checked before work, between rows, and at completion; Gaussian
and convolution also check every 256 horizontal pixels. Pixelate checks each
source/output block row. Canceled spatial output is discarded. Codec calls use
cooperative stage boundaries and are not forcibly interrupted. Publication uses
the existing no-clobber path; already published batch files are not rolled back.

## Formats and file policy

The shared pipeline accepts static PNG, JPEG, WebP, BMP and AVIF. Animation is
rejected. Each input is limited to 32 MiB, each edge to 16,384 pixels, and each
canvas to 16 million pixels; AVIF decode/export is limited to 4 million pixels.
AVIF decode receives a 512 MiB decoder budget, not a total-process memory promise.
The queue holds at most 64 explicitly selected files and processes serially.

Exports support PNG, JPEG, WebP and AVIF, capped at 128 MiB per encoded output.
PNG is the initial format; JPEG quality starts at 90, white is the initial JPEG
background, and WebP initially uses lossless encoding. JPEG composites transparent
pixels onto the chosen background. Output is quantized to 8-bit sRGB; AVIF stores
those quantized values in its 10-bit container. Orientation is baked in, source
EXIF/XMP/ICC and other metadata are omitted, and HDR/wide-gamut colors are clipped.
Exports create new files without replacing source files or existing destinations.

## Comparison boundaries and validation references

[Recorded public controls](image-spatial-reference-options.json) establish ranges,
defaults and a capability target. No reference implementation or artwork is used.
The formulas, sigma, borders, alpha handling and rounding above are Polymath's
defined behavior; pixel equivalence to the reference is not asserted.

The public reference advertises immediate preview and additional browser input
formats including GIF and SVG. Polymath uses explicit Preview changes and the
bounded static formats listed above; GIF/SVG remain gaps. Its native cards,
controls and output workflow are independently designed. This contract makes no
Android or packaged-app availability claim.

[Independent vectors](image-spatial-fixtures.json) and
[spatial tests](../../src/image_tools_core/spatial_tests.rs) describe numerical
checks; additional defensive regressions live in `spatial.rs`. Gaussian oracle
comparison permits one byte for floating-point summation order; other direct
pixel vectors require exact equality. Pipeline color/codec round trips are a
separate comparison. Executed test results, native UI inspection, export checks
and package delivery must be recorded separately from this specification.
