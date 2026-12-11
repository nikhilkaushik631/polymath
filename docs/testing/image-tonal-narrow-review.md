# Tonal Image Tools: Narrow Dark Review

Final review, 2026-12-11. Final capture root:
`artifacts/image-tools-component/run-vf1zm9cs/captures/`.
All 29 initial PNGs from `run-qsckz2yt/captures/` were individually opened with
`view_image`. SHA-256 comparison found 24 final captures byte-identical to those
already inspected. Their visual reviews were reused; all five changed final
images were opened again with `view_image`. The hash ledger below records
every final filename, hash and review method.
These are synthetic 360 × 640 GPU component captures, not packaged-app,
native-input, or Android acceptance evidence.

**Final verdict: pass for this limited visual-layout scope, with the
nonblocking polish notes below.** Color-picker bounds and explicit dismissal
are corrected; Gamma now displays its conventional decimal value.
This report applies the repository's six-skill native design workflow,
including the Impeccable product register and UI/UX Pro Max accessibility,
layout, and control-clarity principles. Existing Polymath tokens and component
conventions take priority over framework-specific web recommendations.

## Findings

**Color-picker correction resolved.** Both popups now fit inside the narrow
window with visible side margins, an explicit `Choose tint color` or `Choose
shadow color` title, and a visible Done action. The shadow selection ring is
no longer cut by the viewport. A popup temporarily covers the underlying
Preview/Save actions, which is acceptable with the clear return action.
The small `U8` representation selector remains a nonblocking technical detail
that could be simplified later. Screenshots alone do not establish dismissal
by Escape or outside click.

**Normal views are coherent.** Titles, descriptions, queued file rows, primary
controls, tab labels and image dimensions fit without horizontal overflow.
The light-on-dark labels appear readable. Save uses a distinct amber action;
Preview uses a neutral button. Original and Result selected states are clear.
All nine results show the expected visible class of effect. This is visual
recognition, not numerical or reference-site pixel verification.

**Footer improvement.** The one-line `New copies · originals kept` message
uses less space than the previous two-line message. The fixed footer occupies
about 116 of 640 pixels, keeps both large action targets visible, and does not
overlap the preview. Retain this compact treatment.

**Gamma correction resolved.** The final control reads `Gamma` and `1.60`,
without exposing the previous integer storage units.

**Nonblocking polish.** Strength, the second duotone color, and the grain seed require scrolling from
the initial view. This is normal scroll clipping, not proof they are
inaccessible. Full filenames and their extensions are hidden by end
truncation; retain a way to disclose the complete name. Scrolled previews
lose the tool title, so a compact task-specific preview label would improve
orientation. The dimmed content clipped at the top of scrolled captures is
the viewport boundary, not a broken card.

## Individually Inspected Captures

All filenames below are relative to the capture root above.

| Filename | Observation |
| --- | --- |
| `narrow-dark-sepia-filter-top.png` | Strength control is visible; no text overflow. |
| `narrow-dark-sepia-filter-original.png` | Source dimensions, Original tab and image fit. |
| `narrow-dark-sepia-filter-result.png` | Warm sepia result; fixed actions clear. |
| `narrow-dark-duotone-generator-top.png` | First hex color and swatch fit; second color below fold. |
| `narrow-dark-duotone-generator-original.png` | Original image and dimensions fit. |
| `narrow-dark-duotone-generator-result.png` | Two-tone result and selected Result tab are clear. |
| `narrow-dark-duotone-generator-color-picker.png` | Final bounded picker, visible title and Done; ring fits viewport. |
| `narrow-dark-colorize-image-top.png` | Tint hex and swatch are aligned and readable. |
| `narrow-dark-colorize-image-original.png` | Original image and dimensions fit. |
| `narrow-dark-colorize-image-result.png` | Dark teal tonal result remains inside preview bounds. |
| `narrow-dark-colorize-image-color-picker.png` | Final bounded picker, visible title and Done; controls fit viewport. |
| `narrow-dark-gamma-correction-top.png` | Final Gamma slider uses conventional 1.60 decimal display. |
| `narrow-dark-gamma-correction-original.png` | Original preview and footer fit. |
| `narrow-dark-gamma-correction-result.png` | Brighter midtones visible without layout shift. |
| `narrow-dark-hue-shift-top.png` | Degree label and 90 value fit. |
| `narrow-dark-hue-shift-original.png` | Original image, tabs and footer fit. |
| `narrow-dark-hue-shift-result.png` | Changed hue visible; image remains inside preview frame. |
| `narrow-dark-vignette-effect-top.png` | Vignette size control fits; Strength below fold. |
| `narrow-dark-vignette-effect-original.png` | Original dimensions and image fit. |
| `narrow-dark-vignette-effect-result.png` | Edge darkening visible; action bar remains clear. |
| `narrow-dark-film-grain-top.png` | Grain amount fits; seed begins below viewport. |
| `narrow-dark-film-grain-original.png` | Original image and dimensions fit. |
| `narrow-dark-film-grain-result.png` | Grain visible without preview overflow. |
| `narrow-dark-photo-to-sketch-top.png` | Pencil line-strength control and value fit. |
| `narrow-dark-photo-to-sketch-original.png` | Original image, tabs and actions fit. |
| `narrow-dark-photo-to-sketch-result.png` | Dark outline on light field visible; no layout movement. |
| `narrow-dark-halftone-generator-top.png` | Dot-size control fits; Strength below fold. |
| `narrow-dark-halftone-generator-original.png` | Original dimensions and preview fit. |
| `narrow-dark-halftone-generator-result.png` | Black-dot halftone visible; footer unobstructed. |

## Evidence Boundaries

Mouse/trackpad scrolling, focus order, keyboard slider adjustment, color-picker
dismissal, Compare behavior, native file dialogs, export and cancellation
cannot be validated from static images. Nor do these images establish a
complete measured accessibility audit. This final screenshot verdict does
not substitute for component interaction tests or native packaged-app checks.

The independent golden corpus now uses exact `Fraction` comparisons for
halftone dot boundaries and includes the 8 × 15, brightness-60 equality case.
All previous 53 expected vectors remain unchanged. This arithmetic correction
does not change production rendering or invalidate the visible fixture.

Cancellation distinction from the source review: tonal point operations may
leave their supplied in-memory working raster partially changed when cancelled
after progress. The file-processing pipeline discards that raster on error
and does not publish it; source files are preserved. Sketch and halftone
construct a separate result and assign it only after successful completion.
Do not describe all in-memory effect calls as transactional.

## Final Capture Hash Ledger

Reused rows have the same complete SHA-256 in both runs. Changed rows were
visually re-inspected; no visual conclusion was inferred from a hash change.

| Final filename | Review method | SHA-256 |
| --- | --- | --- |
| `narrow-dark-colorize-image-color-picker.png` | Reopened final image | `df5c8019092cb678064ea3c166d8d833353000dde796401b64bba520c3ff8692` |
| `narrow-dark-colorize-image-original.png` | Reused, identical SHA-256 | `9f05cc616c28a0057b1365edd0fb8d6bfbf3afd4504a546ca5c0c3ccf53f7adc` |
| `narrow-dark-colorize-image-result.png` | Reused, identical SHA-256 | `8bd1714442e8d4896c70b11318dbb67817962ce58b894ceb7331d33c5c4a6553` |
| `narrow-dark-colorize-image-top.png` | Reopened final image | `207de78237e8ac613b2c0aa20aaeb4600b14e20d2326b10caaee042e6241730f` |
| `narrow-dark-duotone-generator-color-picker.png` | Reopened final image | `7885323f797ec211e933f777292db4894c7efdfdd587cfd1446b94e818a2e9a7` |
| `narrow-dark-duotone-generator-original.png` | Reused, identical SHA-256 | `5a0e6eb80edbc730a9e49dad3f92b258dc5883a8058d97d8c4b1528ca3b2b927` |
| `narrow-dark-duotone-generator-result.png` | Reused, identical SHA-256 | `70f8e7fdae6789dcef995ad2a5f2f688e0a4687835a05362204ca8dde49644ca` |
| `narrow-dark-duotone-generator-top.png` | Reopened final image | `7731f4bfb66d06158c5a69582fda51292744984df04caf5f77f528e97c3dce47` |
| `narrow-dark-film-grain-original.png` | Reused, identical SHA-256 | `5a0e6eb80edbc730a9e49dad3f92b258dc5883a8058d97d8c4b1528ca3b2b927` |
| `narrow-dark-film-grain-result.png` | Reused, identical SHA-256 | `a0f97e44b3cb5398e0371638914fe7910e7a9fad9c896521e73077d554ff97b9` |
| `narrow-dark-film-grain-top.png` | Reused, identical SHA-256 | `f545a9d0bb717e4821e4ac9dd39926f32af44d8551ce857d64b27a090ddb671d` |
| `narrow-dark-gamma-correction-original.png` | Reused, identical SHA-256 | `9f05cc616c28a0057b1365edd0fb8d6bfbf3afd4504a546ca5c0c3ccf53f7adc` |
| `narrow-dark-gamma-correction-result.png` | Reused, identical SHA-256 | `abb98819d487af11d283f214e90e6d1497f12319b5a8975519fa212d3d4a9659` |
| `narrow-dark-gamma-correction-top.png` | Reopened final image | `399f99a196ce7ac45be3a7c46fad03d354fb9810a5ff21f6930414988799f19c` |
| `narrow-dark-halftone-generator-original.png` | Reused, identical SHA-256 | `47e2bf7479d6d2d5d9b4e48406516de576408ac614bcad272196976ad9b97abe` |
| `narrow-dark-halftone-generator-result.png` | Reused, identical SHA-256 | `0f232be1aecf90ef51cba444f7828dd9dbf498f4b23ed0d3950ee231ad32355f` |
| `narrow-dark-halftone-generator-top.png` | Reused, identical SHA-256 | `593e0c07a3b7aa987c09ca4a632f8928f28cc0a2b627bcdb34f609caf1ce02ba` |
| `narrow-dark-hue-shift-original.png` | Reused, identical SHA-256 | `47e2bf7479d6d2d5d9b4e48406516de576408ac614bcad272196976ad9b97abe` |
| `narrow-dark-hue-shift-result.png` | Reused, identical SHA-256 | `402cf03d9456ffc85e3e129f409fd48224d4dfb513d7fd78e273f17f08adcf8e` |
| `narrow-dark-hue-shift-top.png` | Reused, identical SHA-256 | `7faa5718606fe9d3ff849fa5be3086b0d060b5921598595ffad1c2d27b2a82fb` |
| `narrow-dark-photo-to-sketch-original.png` | Reused, identical SHA-256 | `9f05cc616c28a0057b1365edd0fb8d6bfbf3afd4504a546ca5c0c3ccf53f7adc` |
| `narrow-dark-photo-to-sketch-result.png` | Reused, identical SHA-256 | `393e0a29be43b126ec5529fd9cda5483f12ae5a4128560d93ecac5914797008b` |
| `narrow-dark-photo-to-sketch-top.png` | Reused, identical SHA-256 | `d73d45bca242f487aa4b806da450f2a9db5d77b35b786307bcda4032c9501524` |
| `narrow-dark-sepia-filter-original.png` | Reused, identical SHA-256 | `0361c828b071074b4a65629f62c7545c6cb42fb75eecd3fbab97feb5c1091f49` |
| `narrow-dark-sepia-filter-result.png` | Reused, identical SHA-256 | `48168ae56e5ec37552d92318580743c500f6485f357e761069329bb424b7d744` |
| `narrow-dark-sepia-filter-top.png` | Reused, identical SHA-256 | `e72a1a81fb9ba179793cf052e951dfaefaad57840e3c4c9c19da11315fbdf6d7` |
| `narrow-dark-vignette-effect-original.png` | Reused, identical SHA-256 | `47e2bf7479d6d2d5d9b4e48406516de576408ac614bcad272196976ad9b97abe` |
| `narrow-dark-vignette-effect-result.png` | Reused, identical SHA-256 | `26563d0d08abf27f00a7fb08bc7bb975b7b6c07fbd8ea6a1012b3d9a217d0a62` |
| `narrow-dark-vignette-effect-top.png` | Reused, identical SHA-256 | `00e12a586ef47b9fff2fb71df77f07039788c111ff221c3c4443cd8f320c3b62` |
