# Tonal and artistic image effects: implementation contract

11 December 2026. This describes desktop source behavior, not an executed test
receipt, reference pixel-equivalence claim, accepted-tool count or packaged app
delivery. Algorithms are independent Polymath implementations in
[tonal.rs](../../src/image_tools_core/tonal.rs), dispatched through the
[shared effects pipeline](../../src/image_tools_core/effects.rs).

## Controls

All nine effects share Strength, integer 0–100%, initially 100%. Changes require
**Preview changes**; Original stays effect-free. The controls below are in
addition to Strength. Color components are integers from 0 to 255.

| Effect | Core parameter | Range | Initial UI default |
| --- | --- | --- | --- |
| Sepia | None | — | — |
| Duotone | `shadows`, `highlights` | RGB colors | `#111111`, `#FFD84D` |
| Colorize | `color` | RGB color | `#28758A` |
| Gamma | `hundredths: u16` | 20–300, representing 0.20–3.00 | 100 / 1.00 |
| Hue Shift | `degrees: i16` | −180–180 degrees | 90 |
| Vignette | `size: u8` | 10–100% | 60 |
| Film Grain | `amount: u8`, `seed: u32` | 1–100; 0–4,294,967,295 | 25; 1 |
| Pencil Sketch | `line_strength: u8` | 1–10 | 5 |
| Halftone | `dot_size: u8` | 4–40 pixels | 10 |

## Common pixel contract

Effects operate on decoded, orientation-normalized **8-bit encoded sRGB**, not
linear-light RGB. Each effect preserves the original per-pixel alpha. A fully
transparent pixel's full-effect RGBA is the original RGBA, including hidden color;
hidden color cannot influence visible neighbors. Floating-point calculations use
`f64`. Final channels clamp to [0,255] and round to nearest, positive half ties up.
Integer divisions truncate unless an explicit rounding offset is shown.

For point brightness, use integer:

```text
Y = (2126R + 7152G + 722B + 5000) / 10000
```

Shared premultiplied strength mixing is specified in the
[spatial contract](image-spatial-contract.md#shared-strength-blending). At zero,
decoded input is unchanged exactly. At 100%, the full-effect pixel is returned
exactly. Intermediate strength canonicalizes zero-alpha pixels to `[0,0,0,0]`.
Since all nine preserve alpha, visible-pixel alpha remains exact at every strength.
Output encoding can subsequently flatten transparency or alter RGB.

## Point and coordinate effects

### Sepia

For each RGB row of the matrix below, compute the integer weighted channel sum,
then output `min(255, (sum+500)/1000)`:

```text
[393 769 189]
[349 686 168]
[272 534 131]
```

Using integer thousandths fixes decimal-half rounding. Alpha is unchanged.

### Duotone and Colorize

Duotone maps rounded brightness `Y` between the selected endpoint colors:

```text
C = (shadowC*(255-Y) + highlightC*Y + 127) / 255
```

Black and white map exactly to the selected shadows and highlights. Colorize maps
brightness from black to one selected tint:

```text
C = (Y*tintC + 127) / 255
```

Colorize is a grayscale tint, not exact luminance preservation or a hue-only
adjustment. A dark tint reduces brightness. White tint produces weighted grayscale.

### Gamma

Build a 256-byte lookup table once per operation:

```text
gamma = hundredths / 100
table[C] = round(255 * (C/255)^(1/gamma))
```

Apply the table independently to RGB. `hundredths=100` uses an explicit identity
table. Values greater than 100 brighten intermediate channels; smaller values
darken them. Black and white remain endpoints.

### Hue Shift

Convert RGB to [0,1]. Let `M=max(R,G,B)`, `m=min(R,G,B)`, `d=M-m`, and
`L=(M+m)/2`. Achromatic `d=0` pixels are returned unchanged. Otherwise:

```text
S = d / (1-abs(2L-1))
H/60 = ((G-B)/d) mod 6   when M=R
       (B-R)/d + 2       when M=G
       (R-G)/d + 4       otherwise
```

Ties prefer R, then G. Add the requested degrees and take nonnegative modulo 360.
Reconstruct with standard HSL chroma `C=(1-abs(2L-1))*S`, sector position
`h=H/60`, second component `X=C*(1-abs((h mod 2)-1))`, and offset `L-C/2`.
The six RGB sectors are `(C,X,0)`, `(X,C,0)`, `(0,C,X)`, `(0,X,C)`, `(X,0,C)`,
`(C,0,X)`. Add offset, multiply by 255, clamp and round. Shift zero explicitly
returns the original, avoiding a neutral round trip. Saturation/lightness are
preserved in floating-point HSL before final byte rounding.

### Vignette

For pixel `(x,y)` in a `W×H` image, use pixel centers and normalized coordinates:

```text
dx = (2x+1-W)/W
dy = (2y+1-H)/H
rho = hypot(dx,dy)/sqrt(2)
inner = size/100
t = clamp((rho-inner)/(1-inner), 0, 1)
factor = 1-t²
outC = round(originalC*factor)
```

Size 100 bypasses the formula as identity. Larger sizes preserve a wider clear
center. Pixel-center sampling means corners need not become fully black. Scaling
each axis separately makes the same relative shape apply to different aspect
ratios. The effect darkens RGB without changing alpha.

### Film Grain

Grain depends only on coordinates and the explicit seed. All hash operations use
unsigned 32-bit arithmetic; multiplication wraps modulo 2³²:

```text
h = seed XOR (x*0x9E3779B9) XOR (y*0x85EBCA6B)
h = h XOR (h >> 16)
h = h * 0x7FEB352D
h = h XOR (h >> 15)
h = h * 0x846CA68B
h = h XOR (h >> 16)
noise = (h mod 201) - 100
delta = (noise*amount)/100       signed division toward zero
outC = clamp(originalC+delta, 0, 255)
```

The same signed delta is added to all three channels. Identical input, parameters
and dimensions reproduce identical grain; there is no time-dependent randomness.
Clipping can change relative channel differences at black/white boundaries.

## Neighborhood effects

### Pencil Sketch

First obtain the existing full-strength Sobel edge byte `E`, using the clamped
border, encoded luma, alpha-safe effective neighbors and magnitude normalization
in the [spatial contract](image-spatial-contract.md#sobel-edge-detection). Then:

```text
gray = 255 - min(255, (E*line_strength+2)/5)
```

Output grayscale RGB with original center alpha, then apply shared strength.
This deliberately uses the already rounded/clamped Sobel byte, not an unbounded
gradient. Uniform visible regions become white; edges become dark. Strength 5
is the direct inverse of the base Sobel result. This is an outline sketch, not
texture synthesis or a learned drawing model.

### Halftone

Partition top-left anchored square blocks of `dot_size`; partial right/bottom
blocks use actual dimensions. Compute alpha-weighted integer brightness:

```text
sumA = sum(A)
averageY = (sum(Y*A)+sumA/2)/sumA
```

An all-transparent block uses `averageY=255`. For a block of actual width `w`,
height `h`, and local pixel index `(u,v)`, define doubled center distances
`dx=2u+1-w`, `dy=2v+1-h`. A visible pixel is black exactly when:

```text
averageY < 255 AND
255*(dx²+dy²) <= (255-averageY)*(w²+h²)
```

Otherwise it is white. This exact integer comparison is equivalent to a centered
dot whose radius is half the block diagonal times `sqrt((255-averageY)/255)`.
Uniform black/white have exact black/white endpoints. Dot area is not claimed to
be linear with average darkness. Source alpha is preserved at each pixel rather
than averaged across the block. Fully transparent source pixels retain their
original full-effect RGBA before strength mixing.

## Resource, cancellation and file policy

All new effects are `O(pixel count)`. Point/coordinate effects use constant
scratch, including the 256-byte gamma table. Halftone and Sketch allocate one
output RGBA raster, at most 64,000,000 bytes for 16 MP; the source stays alive
until success. Sketch reuses the existing Sobel renderer. There is no additional
full-size floating-point canvas. These are algorithm buffers, not total app RSS.

Parameters and strength are rejected before decoding; checked dimensions and
raster length precede effect allocation/mutation. Row boundaries check
cancellation; point/coordinate processing and Sobel additionally check every 256
horizontal pixels. Halftone checks each input and output block row. Sketch checks
each inversion row. Spatial output replaces input only after successful final
cancellation check. Point processing may leave a partially changed private raster
on cancellation; the pipeline discards it without encoding or publication.
In-flight codec calls remain cooperative stage boundaries.

Existing limits remain: 32 MiB source files, 16 MP canvases, 16,384 pixels per edge,
4 MP AVIF decode/export, 64 serially processed queue entries and 128 MiB encoded
outputs. Static PNG/JPEG/WebP/BMP/AVIF input and PNG/JPEG/WebP/AVIF output remain the
supported formats. Orientation is baked in; output is quantized to 8-bit sRGB
with source metadata omitted. New outputs do not overwrite sources or existing
destinations. See the [shared format policy](image-spatial-contract.md#formats-and-file-policy).

The independent numerical fixtures, executed component checks, native visual
review, reopened exports and signed package delivery are separate evidence. This
contract does not imply identical algorithms to another product, automatic live
preview, additional browser formats, or availability in Android.
