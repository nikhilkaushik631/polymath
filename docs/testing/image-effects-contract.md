# Five image effects: contract and review gates

11 December 2026. Source candidates only; this document does not promote accepted-tool counts or claim native/DMG delivery. Scope is the five effects below, using the existing bounded Images workspace.

## Public reference evidence

Each individual page was read on the date above. All interactive forms still showed **Loading tool**: exact controls, default values, formulas and cutoff equality could not be inspected. The descriptions establish the following requirements; the implementation contracts below are explicit Polymath choices, not claims about undisclosed reference algorithms.

| Inventory ID and reference | Established behavior | Polymath verification requirement |
| --- | --- | --- |
| [grayscale-image](https://jellykit.site/tools/grayscale-image/) | Convert color into monochrome. | Equal RGB channels, defined brightness formula, unchanged alpha. |
| [invert-image](https://jellykit.site/tools/invert-image/) | Produce an image negative. | Each RGB channel becomes its complement; alpha remains unchanged. |
| [threshold-image](https://jellykit.site/tools/threshold-image/) | Binary black/white with an adjustable cutoff. | Expose cutoff and define equality; RGB output must be either all zero or all 255. “1-bit” search wording does not establish a required packed file encoding. |
| [posterize-image](https://jellykit.site/tools/posterize-image/) | Reduce color levels. | Expose a bounded levels control; distinguish levels per channel from total palette size and define quantization rounding. |
| [solarize-image](https://jellykit.site/tools/solarize-image/) | Partially invert colors. | Define threshold, comparison and per-channel versus brightness behavior. |

All five descriptions also advertise local file/drop input, adjusted options with immediate preview, and downloadable image output. The public format FAQ lists JPEG, PNG, WebP, GIF, SVG and AVIF. Polymath currently accepts static PNG/JPEG/WebP/BMP/AVIF: **GIF/SVG input remains a gap**. A manual **Preview changes** action must not be described as automatic live preview. Platform-wide browser support is not proof of Android implementation. No external service, branding, watermark or account belongs in the local workflow.

## Shared safety and pixel contract

Reuse the bounded image pipeline: 32 MiB input, 16 MP canvas, 4 MP AVIF limit, serial processing, bounded previews and private atomic no-clobber outputs. These are explicit product limits. Apply effects after orientation/color normalization and before selected output encoding. Metadata omission and 8-bit sRGB quantization remain disclosed; JPEG composites onto the selected background and can only be checked with lossy tolerance.

Effects alter RGB only, including hidden RGB of transparent pixels; alpha must stay byte-identical before an explicitly opaque encoder. Fully transparent pixels must remain invisible, and partially transparent pixels must not accidentally become opaque. Inspection and Original previews remain effect-free. A stale result must clear or be marked stale after input/options change.

Process pixels in place without adding another full-size image, with cancellation checked at bounded intervals. Cancellation prevents encoding/publication at the established checkpoints; already published files are not rolled back. Existing folder/ZIP publication, collision handling, cancellation state and source hashes remain mandatory and should not be reimplemented for each effect.

## Independent test cases

- Use tiny hand-authored pixels containing pure primaries, black/white, unequal RGB, and alpha 0/1/127/128/254/255. Compare lossless PNG output and alpha exactly; keep an independent expected-value table.
- Grayscale: black, white and primaries; gray input remains unchanged; explicitly distinguish encoded-sRGB weighted brightness from linear-light luminance.
- Invert: 0/127/128/255 channel endpoints and double inversion equals the original RGBA image.
- Threshold: cutoff 0 and 255; pixels immediately below, exactly on and immediately above cutoff. No unsupported claim that threshold 255 makes every pixel black unless equality is defined accordingly.
- Posterize: minimum and maximum levels, zero/one/out-of-range rejection, quantization transitions and fixed endpoints. Maximum 256 levels should be identity if 2–256 is the chosen contract.
- Solarize: mixed channels around cutoff, exact cutoff, 0 and 255. Do not apply an inversion twice or infer identity at 255 if the implementation uses an inclusive comparison.
- Verify EXIF-normalized dimensions, neutral Original/Inspect, cancellation before mutation and during the pixel loop, source preservation and reopened actual encoded output. Tiny fixtures must stay independent of generated app output.
- UI gates: the five exact IDs open the correct mode; parameters retain defaults and remain keyboard reachable at 360×640/125%; Original/Result differ where expected; footer actions remain visible. Core, GPU, native file export and signed-DMG acceptance are separate receipts.

## Reviewed source contract

Reviewed [effects.rs](../../src/image_tools_core/effects.rs), its dispatch in [image_tools_core.rs](../../src/image_tools_core.rs), the eight added [core tests](../../src/image_tools_core/tests.rs), and the five forms in [image_tools.rs](../../src/image_tools.rs). No blocking correctness issue was found in this bounded source review. No build or native app action was performed by this reviewer; written tests are not reported as executed.

| Effect | Exact implementation contract |
| --- | --- |
| Grayscale | On decoded encoded-sRGB bytes, `Y = (2126R + 7152G + 722B + 5000) / 10000`, integer division. RGB becomes Y. This is weighted encoded brightness, not linear-light luminance. |
| Invert | Each RGB channel becomes `255 - channel`. |
| Threshold | RGB becomes 255 when rounded Y is **at least** cutoff, otherwise 0. Cutoff is 0–255, default 128. Cutoff 0 is all white; cutoff 255 retains white only at rounded Y=255. |
| Posterize | Levels L are 2–256, default 4. With `S=L-1`, index is `(channel*S + 127)/255`; output is `(index*255 + S/2)/S`, integer division. These are levels **per channel**, potentially L³ colors. L=256 is identity. |
| Solarize | Independently invert each RGB channel **at least** cutoff; lower channels remain unchanged. Cutoff is 0–255, default 128. Zero inverts all channels; 255 still flips channel value 255 to zero. |

All arithmetic fits `u32`. Invalid posterization levels are rejected before decode/mutation; dimensions and raster length are checked before row iteration. The operation adds no second full-size canvas. Cancellation is checked before mutation, before every bounded row (maximum 16,384 pixels), and at completion; the shared pipeline checks before subsequent stages/publication. A cancellation can leave a partially transformed private raster, which is discarded with the error and never published. In-flight codec calls remain cooperative stage boundaries, not forcibly interruptible execution.

UI labels match inclusive comparisons and per-channel semantics. `prepared()` carries the effect options into `option_key()`, and changes clear the prior Result. Original uses the existing neutral Inspect path. Lossy output can add intermediate colors to a binary threshold or posterized result; use lossless PNG for exact pixel assertions and retain the output warnings.

### Test evidence limits and focused follow-ups

The eight new source tests cover hand-derived RGB/alpha values, double inversion, inclusive cutoffs/endpoints, invalid levels before decode, pre-cancellation, malformed rasters, PNG pipeline integration and the full 256-value grayscale ramp at every posterization level. Source inspection confirms row-level cancellation, but the new tests only exercise cancellation already set before processing; do not claim a tested mid-loop race. PNG integration currently exercises Invert, so final native/export verification should exercise all five IDs with independent expected pixels. Fully transparent hidden RGB and color-conversion rounding are distinct from alpha preservation; the PNG integration deliberately checks visible RGB with tolerance and all alpha values. Source bytes/file-publication checks remain separate from in-memory effect tests.


### Independent golden arithmetic check

The separate [11-case fixture](image-effects-fixtures.json), SHA-256 `2184b4b03a26d831449b8622ef77ade69961d099fcedb312ab3164cfbaabc007`, was checked with Python standard-library `Decimal` and `ROUND_HALF_UP`, using decimal weights and nearest-level fractions independently of the Rust integer expressions. All 88 RGBA pixels / 352 channel values matched. In particular `(10,127,128)` gives weighted brightness 102.1980 → 102, `(127,128,129)` gives 127.8596 → 128, and `(254,1,126)` gives 63.8128 → 64. This verifies the expected-value arithmetic, not the app pipeline or encoder; native byte comparisons remain a separate gate.
