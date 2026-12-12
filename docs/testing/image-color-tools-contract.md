# Image palettes and vision simulations: capability contract

Research date: 12 December 2026. **Research and proposed implementation only; none of these four routes is claimed implemented or accepted by this document.** The original inventory remains 548 tools. These are four inventory entries backed by two related capabilities, not four independent algorithms. Current icon verification and release work is separate.

## Scope and verified reference controls

| Inventory ID | Reference name/category | Observed workspace |
|---|---|---|
| `color-extractor` | Color Extractor / Images | Image palette and pixel sampling; default requested colors **8** |
| `image-palette` | Palette from Image / Images | Same controls; default requested colors **6** |
| `image-color-blindness` | Color Blindness Check (Image) / Images | Editable color palette and optional image, five vision views |
| `color-blindness-simulator` | Color Blindness Simulator / Design | Same palette and optional-image controls, five vision views |

Primary pages: [Color Extractor](https://jellykit.site/tools/color-extractor/), [Palette from Image](https://jellykit.site/tools/image-palette/), [Color Blindness Check (Image)](https://jellykit.site/tools/image-color-blindness/), [Color Blindness Simulator](https://jellykit.site/tools/color-blindness-simulator/).

Observed in hydrated pages using an owned, isolated browser context, synthetic PNG inputs, DOM control inspection, and synthetic click/input events. Clipboard writes and download-anchor clicks were intercepted in that context; no real clipboard, native picker, or downloaded image was used. The context was disposed without changing other browser pages. Public source-page prose is not treated as proof of controls, codec coverage, unlimited resources, or absence of network I/O.

### Image palette routes

- Initial image drop area, **Choose file**, advertised paste shortcut; file input accepts `image/*`. After load: **Close**, **Copy CSS**, **Local**.
- **Colors** slider: integer **2–16**, step 1. Defaults differ as above. This requests an upper palette size; a uniform image returns one color and a two-color image returns two, not duplicated filler entries.
- **HEX**, **RGB**, **HSL** format buttons; HEX initially selected. Each palette entry shows an integer percentage and formatted value. Clicking a swatch copies that value. Clicking the image samples a pixel and copies it; sampled HEX red was exactly `#ff0000`.
- **Copy CSS** copies the displayed custom-property block, with `--color-1` onward, two-space indentation, and **no final LF**. No image download/save control appeared in either loaded workspace. Generic marketing instructions saying “download” do not establish an additional export.
- Eight-by-four opaque PNG, left half red/right half blue, produced blue then red, both 50%, on both routes. RGB syntax was `rgb(0 0 255)`; HSL was `hsl(240 100% 50%)`.
- Transparent red / opaque blue / half-alpha green produced blue and green at 50% each; fully transparent red alone produced zero entries. This establishes those examples only, **not** the exact alpha threshold or general alpha weighting policy.
- Close returns to the chooser. A previously sampled color remained visible after loading a different image: observed stale-state defect, not desired native behavior.
- Local is an informational popover, not a selectable processing backend. It says processing occurs in-browser and mentions browser-local recent/project storage. No cloud/local switch was found.

Exact independently interpretable two-color CSS example:

```css
:root {
  --color-1: #0000ff;
  --color-2: #ff0000;
}
```

### Both vision routes

- Palette textarea labeled **Palette (hex colors)**, with spaces/commas as separators. Default:
  `#FF6B5E #5CE1A3 #4D6FFF #FFD84D #111111 #E35BFF`.
- Always displays **Typical vision**, **Deuteranopia**, **Protanopia**, **Tritanopia**, **Achromatopsia** rows. Each has color swatches and lowercase six-digit hex labels. No severity slider, condition selector, contrast score, accessibility certification, or correction/daltonization action was observed.
- Accepts three/six hex digits, optional `#`, case-insensitive; e.g. `abc,123456` becomes `#aabbcc`, `#123456`. Preserves duplicates and order. Forty valid colors displayed the first **16** per row. Invalid tokens, four/eight-digit alpha hex, named colors, `rgb(...)`, and semicolon-separated colors disappeared silently. Empty/all-invalid input displayed empty rows without an error.
- Both routes support images as well as palettes: chooser/drop/paste prompt, `image/*`; **Remove image** returns to chooser while retaining edited palette text. Loading an image does not replace the independent palette with extracted colors.
- Loaded image displays five canvases, one per view. Four simulation cards have **PNG** buttons; Typical vision has no export button. The synthetic 8×4 input produced 8×4 canvases. Captured suggested filenames: `synthetic-colors-deuteranopia.png`, `synthetic-colors-protanopia.png`, `synthetic-colors-tritanopia.png`, `synthetic-colors-achromatopsia.png`.
- Image footer explicitly labels simulations approximations. No palette CSS/copy action appeared among native buttons on these routes; copying individual simulated swatches would be a native enhancement, not verified reference parity.
- Invalid `broken.png` bytes did not produce a result or an observed alert in the bounded 350 ms observation. This does not establish eventual timeout/error behavior; native errors must be explicit.

Observed red/green/blue palette diagnostics (not replacement goldens derived from future Rust output):

| View | Red | Green | Blue |
|---|---|---|---|
| Typical | `#ff0000` | `#00ff00` | `#0000ff` |
| Deuteranopia | `#a39000` | `#efd63a` | `#003dfb` |
| Protanopia | `#6d5f00` | `#ffe500` | `#0059ff` |
| Tritanopia | `#ff000f` | `#00f7d9` | `#006b96` |
| Achromatopsia | `#7f7f7f` | `#dcdcdc` | `#4c4c4c` |

The red/blue image canvas pixels matched those palette values with alpha 255.

## Original Polymath implementation proposal

These decisions are proposed native contracts, not claims that the reference uses these algorithms or limits. Freeze any refinements before implementation-output comparisons.

### Shared decoding and execution

Reuse bounded image/icon decoding, orientation handling, isolated SVG rasterization, and actual AVIF adapter rather than add unrelated image engines. Explicitly test PNG/JPEG/WebP/GIF/BMP/TIFF/AVIF/SVG; `image/*` alone does not guarantee all codecs. First composited frame only for animated inputs, disclosed in the UI. Apply orientation before coordinates, quantization, and simulation. Define normalized sRGB as the working space and disclose unsupported embedded color profiles rather than silently claim color-managed equivalence.

Native picker/drop/paste authorizes local input. Worker jobs carry revision IDs and cancellation; painting only consumes bounded previews. Retain full-resolution oriented pixels or a bounded re-decode source for exact sampling/export; never sample a scaled thumbnail as though it were the source pixel. Image replacement clears sampled-color state. Draft edits invalidate export until the current result exists. Canceled native Save retains the draft/result; new destinations use existing staged, non-overwriting publication. No network, telemetry of file contents, or remote processing is part of this proposal.

Suggested initial bounds, requiring the normal resource gate: 16 million decoded pixels, edge ≤16,384, preview edge ≤1,024, palette text ≤4 KiB and ≤16 valid tokens, 4 MiB serialized automation results, explicit cancellation during pixel loops. Reuse stricter existing decoder byte/expansion limits where applicable. Full image size support must be stated separately from preview/API bounds. No new blanket 512 MiB media-file limit is proposed.

### Deterministic palette proposal

Maintain both named routes/defaults but share one engine. Ignore pixels with alpha zero; count each remaining pixel once using its straight RGB, with a visible note that percentages describe included pixels rather than alpha-weighted visual coverage. This agrees with the tested alpha examples; the reference's exact cutoff remains unknown. All-transparent input should show “No visible colors” and no copyable stale palette.

For ≤16 distinct included RGB values, preserve exact colors and counts. For larger inputs, propose original deterministic weighted median-cut over a bounded RGB histogram: choose the splittable box with greatest population × widest channel range, break ties deterministically; choose the widest channel with R/G/B tie order; split at weighted median between distinct values; output rounded weighted centroids. Final assignment counts come from nearest RGB centroid, with deterministic ties. Sort by population descending then RGB lexicographic ascending (giving blue before red on equal counts). Exact histogram quantization resolution, sampling stride, tie rules, and rounding must be frozen before mixed-color fixtures; do not label approximate histogram results “exact dominant colors.” No photo-specific golden should be inferred from the reference's unknown clustering implementation.

Match the three format actions and CSS bytes above. Integer displayed percentages may not sum to exactly 100 after rounding; keep exact counts internally. Pixel sampling reports source `(x,y)`, straight RGBA, and selected color format. Supporting copied alpha syntax or CSS-file Save is an explicit enhancement requiring its own contract, not assumed parity.

### Vision math proposal

Use Machado–Oliveira–Fernandes (2009) severity **1.0** matrices for the three dichromacy simulations, operating in **linear-light sRGB**, then clip and encode sRGB. Use linear relative luminance for the grayscale approximation, clearly labeled an approximation rather than an individual diagnosis. Preserve alpha; do not premultiply RGB into the matrix or composite on black. Typical vision must preserve normalized source pixels.

Author's published row-major matrices, available on the [author resource page](https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html):

```text
Protanopia:
 0.152286  1.052583 -0.204868
 0.114503  0.786281  0.099216
-0.003882 -0.048116  1.051998
Deuteranopia:
 0.367322  0.860646 -0.227968
 0.280085  0.672501  0.047413
-0.011820  0.042940  0.968881
Tritanopia:
 1.255528 -0.076749 -0.178779
-0.078411  0.930809  0.147602
 0.004733  0.691367  0.303900
```

For byte component `v`, `c=v/255`; linearize with `c/12.92` at `c≤0.04045`, otherwise `((c+0.055)/1.055)^2.4`. Transform the linear vector; clip each component to [0,1]; encode with `12.92c` at `c≤0.0031308`, otherwise `1.055c^(1/2.4)-0.055`; round nonnegative output bytes to nearest (`floor(255c+0.5)`). Grayscale uses `Y=0.2126R+0.7152G+0.0722B` in linear light then the same encoding for all three channels. Native matrix tests should use independently calculated arithmetic, not the reference UI as their only oracle.

Palette input should retain the reference's 3/6-digit grammar, separators, duplicates, and order, but report invalid tokens and overflow instead of silently discarding them. Empty palette can be a valid empty state while an image is loaded. Offer all five previews and the four explicit PNG saves. Native per-swatch Copy is useful but additive. Do not carry over unverified population percentages or imply a contrast/WCAG pass from simulation alone.

## Independent acceptance matrix

| Area | Original inputs / independent expectations |
|---|---|
| Palette defaults | Route defaults8/6; bounds2/16; zero/1/17/fraction reject at API boundary. Uniform color returns one entry, not requested-count duplicates. |
| Exact colors/counts | Hand-authored RGBA red/blue half image; blue/red50%; 3:1 populations75/25%; opaque primary/secondary colors; equal-count ordering; alpha0 ignored; alpha128 included once; all-transparent empty state. |
| Quantization | Freeze histogram/split/centroid details first. Hand-computable >16-value ramps, duplicated populations, tied channel ranges, nearest-color ties, deterministic repeated runs. Do not regenerate expected values from Rust. |
| Formats/CSS | Literal HEX/RGB/HSL values for primaries, gray, black, white; hue wrapping/achromatic hue; exact CSS property order, spaces and LF policy. Copy actual native value and full CSS; Save only if deliberately added. |
| Pixel sampling | Asymmetric 3×2 image, corners/edges/EXIF1–8; letterbox coordinates outside image do not sample; scaled preview samples original pixel; replacement clears old selection. |
| Palette parsing | Optional hash/short hex/case/commas/whitespace; duplicate retained; exactly16 versus17; malformed tokens/alpha hex/semicolon/function rejected with visible explanation; empty state. |
| Matrix arithmetic | Independent Python arithmetic from published matrices: RGB primaries, secondaries, black/white, neutral ramp, bytes10/11 near transfer breakpoint, out-of-gamut clipping, all four views, alpha0/64/128/255. Exact alpha and palette/image consistency. |
| PNG exports | Fully decode all four exported PNGs with independent Pillow; verify original oriented dimensions, every pixel for tiny fixtures, alpha, suggested condition filename, CRC/decode success, no ancillary source metadata leak. Canvas observations alone do not verify downloaded PNG bytes. |
| Decode errors | Tiny fixtures for supported formats, first-frame GIF composite, invalid/truncated inputs, giant-header/resource rejection, SVG external-resource rejection, cancellation without partial success. Reuse existing icon decoder32 and AVIF10 corpus where appropriate. |
| Native workflows | Real picker, drop/paste separately scoped, controls and default changes, Copy with RAM clipboard restoration, Save/cancel/collision/readback, narrow125% light/dark review, keyboard-accessible sampling or coordinate controls, no stale-result export. |
| Resource/locality | Sequential large valid/hostile inputs, bounded sampled RSS/deadlines and child cleanup, cancel during decode/quantization/simulation, bounded preview and result framing. Explicitly distinguish callback/network-disabled design from process-wide no-I/O evidence. |

## Evidence and unresolved points

Local bounded observations: `artifacts/next-color-tools/*-initial.json`, `*-loaded.json`, `palette-actions.json`, `image-color-blindness-actions.json`, `vision-edge.json`, `extractor-edge.json`, `cleanup.json`. Synthetic images were generated in the isolated page. Source snapshots are research evidence, not copied application implementation or visual design. The author matrix page was fetched read-only (46,839 bytes) after the web tool could not open it; retained as `machado-author-page.html`. No large assets or source bundles were downloaded.

Unresolved reference details: exact quantizer/histogram/sampling/tie rules; alpha threshold; large-image resizing/export cap; color-profile treatment; all codec/EXIF/animation behavior; delayed malformed-file errors; complete output PNG alpha/metadata; paste OS behavior. None is silently claimed verified. Native resource caps and original quantization choices require review and fixture freeze before implementation.

Algorithm sources:

- Machado, Oliveira, Fernandes, [2009 paper DOI](https://doi.org/10.1109/TVCG.2009.113), [author matrices](https://www.inf.ufrgs.br/~oliveira/pubs_files/CVD_Simulation/CVD_Simulation.html), [author-hosted corrected paper](https://profs.ic.uff.br/~laffernandes/content/publications/journal/2009_tvcg_15%286%29/machado_oliveira_fernandes-tvcg-15%286%29-2009-corrected.pdf). Matrices are mathematical data; write original arithmetic and retain attribution. No claim the reference site's unpublished implementation is this model solely because sampled outputs match.
- [W3C CSS Color4, pinned7December2026 draft](https://www.w3.org/TR/2026/CRD-css-color-4-20261207/): sRGB transfer functions, HSL conversions, linear-light color/luminance foundation. Use the specification as mathematical reference rather than copying implementation code.
- Heckbert, [Color Image Quantization for Frame Buffer Display,1982](https://publications.ri.cmu.edu/color-image-quantization-for-frame-buffer-display): sampling, palette selection and nearest-color mapping foundation. Deterministic choices above remain Polymath's proposal, not an asserted exact replication of the paper or website.
