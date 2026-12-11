# Spatial Image Tools: Narrow Dark Review

Final review on 2026-12-11 opened each of the 15 PNGs below with `view_image`.
Capture root: `artifacts/image-tools-component/run-uo3w94dk/captures/`.
This supersedes the initial visual review of `run-gudh6qkp`; all 15 final
captures were inspected again after the source corrections.
Each image is 360 × 640 pixels. These are synthetic GPU component captures,
not screenshots of a packaged app or Android acceptance evidence.

The review applied the repository's frontend-design, ui-ux-pro-max,
taste-design, design-taste-frontend, impeccable product-register, and shadcn
component principles to native egui. Existing restrained colors, ordinary
controls, and the project's scale take precedence over web-specific styling.
No UI source, build, installer, or capture was changed during this review.

**Final verdict: pass for this limited visual-layout scope, with the
nonblocking polish items below.** The final original/result views now show
`128 × 96 pixels` above the preview; original views also identify PNG.
The new information fits without colliding with tabs, the image, or fixed
actions. The desktop column-alignment change is outside this narrow review.

## Findings

No blocking horizontal overflow, overlapping action buttons, or unreadable
primary labels is visible in these captures. Titles, descriptions and queue
controls fit the narrow width. The action footer remains visible at both the
top and preview scroll positions. `Preview changes` and `Save a copy…` have
distinct visual weight and large targets. Original/Result selection is clear.

**Medium: initial control visibility.** Edge detection, emboss and sharpen
repeat their introductory description inside Options. Their `Strength (%)`
label is partly cut at the scroll viewport's lower edge, with its control
below the initial view. This is scroll clipping, not evidence of a covered or
unreachable control. Shorten the repeated explanation and place Strength
before optional help so the first useful adjustment appears sooner.

**Low: fixed-footer density.** The footer begins around y=508 and occupies
roughly 132 of 640 pixels, including bottom space. Its safety message uses two
lines. Keep the fixed actions, but shorten the message to `Saves a new copy;
originals stay unchanged` and reduce excess lower padding at narrow heights.
Do not shrink the button hit areas to recover space.

**Low: preview orientation after scrolling.** All original/result captures
scroll the tool title out of view and retain `Original preview` or
`Result preview` plus the dimensions line. A compact context label such as
`Blur · Result` would retain
the task identity without adding another large header.

**Low: filename identification.** The selected synthetic filename truncates
to `synthetic-spatial-alp…`, hiding the extension. Truncation prevents overflow,
but distinguish similar filenames through middle truncation or accessible
full-name disclosure. These screenshots do not prove hover or keyboard
disclosure behavior.

Contrast appears readable: light text on dark neutral surfaces, white selected
text on teal, and dark Save text on amber. Screenshot sampling confirmed the
main background `(22,22,22)`, panel `(35,35,35)`, and button `(50,50,50)` colors.
This is a visual review, not a complete measured accessibility certification.

## Exact Capture Review

| Filename | Observed result |
| --- | --- |
| `narrow-dark-blur-image-top.png` | Radius label, slider and numeric value fit; Strength requires scrolling. |
| `narrow-dark-blur-image-original.png` | Original image and selected tab visible; footer clear. |
| `narrow-dark-blur-image-result.png` | Visibly softened result, intact preview bounds and footer. |
| `narrow-dark-edge-detection-top.png` | Repeated explanation pushes Strength below initial view. |
| `narrow-dark-edge-detection-original.png` | Original image fits the preview region; tabs remain aligned. |
| `narrow-dark-edge-detection-result.png` | Light outlines on dark image are visible; this darkness is the effect output. |
| `narrow-dark-emboss-image-top.png` | Repeated explanation pushes Strength below initial view. |
| `narrow-dark-emboss-image-original.png` | Original image, tabs and actions remain legible. |
| `narrow-dark-emboss-image-result.png` | Gray relief and edge shading visible without surrounding layout movement. |
| `narrow-dark-pixel-art-maker-top.png` | Block-size slider and numeric value fit; Strength requires scrolling. |
| `narrow-dark-pixel-art-maker-original.png` | Original image, tabs and footer fit. |
| `narrow-dark-pixel-art-maker-result.png` | Block effect is visible; preview and actions remain aligned. |
| `narrow-dark-sharpen-image-top.png` | Repeated explanation pushes Strength below initial view. |
| `narrow-dark-sharpen-image-original.png` | Original image, tabs and footer fit. |
| `narrow-dark-sharpen-image-result.png` | Increased edge contrast visible; no new layout defect. |

## Scope and Remaining Checks

The final capture run follows the transparent-hidden-RGB strength correction.
Fully transparent pixel RGB cannot be assessed visually, so its correctness
belongs to the independent pixel regressions rather than this screenshot
verdict. Recapture if visible output or layout subsequently changes.

Static images cannot verify mouse-wheel/trackpad scrolling, keyboard focus
order, slider keyboard operation, accessible labels, Compare behavior,
native file pickers, cancellation, export, or packaged-app behavior. The
scrollbar and changing capture positions are visual evidence only. Validate
those interactions separately before claiming native acceptance. No claim
of reference-site pixel parity is made.
