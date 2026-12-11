# Tonal Image Effects — Desktop Visual Review

## Final Verdict — `run-vf1zm9cs`

**Pass within the captured desktop component scope.** Compared all 29 final
captures against the fully inspected `run-qsckz2yt` baseline using SHA-256.
Eleven changed images were individually opened again with `view_image`; 18 were
byte-identical, so their prior visual inspection was reused. The exact filenames,
full hashes, and method are recorded below.

The reported visual defects are resolved:

- All three hex inputs now have visible neutral frames, distinguishing editable
  values from static text. Values, labels, swatches, and preview fit remain clear.
- Gamma displays `1.60` under `Gamma`, with no internal hundredths unit shown.
  The original/result states remain distinct and fully framed.
- Both desktop picker captures show a smaller bounded popover with a clear
  `Choose tint color` or `Choose shadow color` title and visible Done action.
  RGB controls, color area, and hue strip fit inside the 1100 × 780 viewport.
  The popover temporarily overlays underlying options/footer while open, but
  its own dismissal remains visible; no popup content is cut off.

No new visible defect was found. The parent reports the final component run
passed 54 checks plus 58 captures across both profiles, including popup geometry,
Done, and Escape. This reviewer performed only the desktop visual/hash review;
no builds, tests, source changes, or native app launch were performed in this pass.

## Initial Scope and Status

Individually opened all **29 desktop-light PNGs** from
`artifacts/image-tools-component/run-qsckz2yt/captures/` with `view_image`:
nine tools in top, Original, and Result states, plus two color-picker popups.
Captures are 1100 × 780 pixels using a synthetic 128 × 96 image with transparency.

The following sections preserve the **initial review**; final verification is
recorded above. The parent
reported 54 focused checks passing before the subsequent popup/Gamma polish,
including 19 card routes, 41 forms in two profiles, hex editing, rejected-option
rollback, and color-picker Escape. This reviewer did not run builds or tests.

## Initial Findings

- **Clear main layout:** Titles, queue, controls, output format, preview tabs, and
  persistent save actions are legible. Practical controls precede expandable
  explanatory text. Natural word spacing is retained.
- **Preview fit:** All nine original/result pairs remain fully framed with their
  aspect ratio preserved. Dimensions sit above the image, clear of the footer.
  Selected tabs and focused tab outlines are distinguishable. The nine effects
  are visibly different from the source; gamma was deliberately captured at 160
  hundredths, rather than its neutral default.
- **Defect — oversized picker:** Both old native pickers fit inside this desktop
  window, but occupy about 360 × 446 physical pixels and obscure the footer's
  actions. They expose RGB/space controls without a title or explicit Done
  action. Parent review also found excessive narrow-view coverage. Replace the
  fixed-size wrapper with a bounded Polymath popover and verify both sizes.
- **Defect — hex edit affordance:** `#28758A`, `#111111`, and `#FFD84D` appear as
  bare text beside their swatches. Their editability is not visually obvious.
  Give the input a visible neutral surface/border and preserve keyboard labels.
- **Defect — gamma unit:** `Gamma (×100)` and value `160` expose the internal
  representation. Display `Gamma` with decimal `1.60`; keep hundredths only in
  the typed configuration/core contract.
- **Scroll boundaries:** Top captures show complete headings. Original/Result
  anchors are slightly scrolled, so the heading is partly outside the upper
  viewport. Duotone and Grain show the start of Effect details at the lower
  scrolling boundary; their primary inputs and output format are visible.
  These are scroll positions, not image or primary-control clipping.

## Coordinated Source Follow-up

After this review, the parent authorized a bounded color popover with a title,
Done button, preserved Escape handling, and recorded geometry for tests. Source
now uses the picker library inside a responsive 220-logical-pixel maximum body,
adds a visible hex-field frame, and displays decimal Gamma through a local f64
slider while retaining validated hundredths storage. Formatting/whitespace checks
passed. These source changes are **not visually accepted by this baseline run**;
updated tests and captures are required.

## Initial Capture Register

Every filename below was opened through `view_image`.

| Filename | Observed state |
|---|---|
| `desktop-light-colorize-image-color-picker.png` | Popup fully within desktop bounds, but oversized and covering footer actions; replacement required. |
| `desktop-light-colorize-image-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-colorize-image-result.png` | Tint #28758A and Strength visible; teal result differs clearly from source. |
| `desktop-light-colorize-image-top.png` | Tint #28758A and Strength visible; teal result differs clearly from source. |
| `desktop-light-duotone-generator-color-picker.png` | Popup fully within desktop bounds, but oversized and covering footer actions; replacement required. |
| `desktop-light-duotone-generator-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-duotone-generator-result.png` | Shadow #111111 and highlight #FFD84D visible; yellow/gray result differs from source. |
| `desktop-light-duotone-generator-top.png` | Shadow #111111 and highlight #FFD84D visible; yellow/gray result differs from source. |
| `desktop-light-film-grain-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-film-grain-result.png` | Amount 25, seed 1, and Strength visible; repeated grain visually distinct. |
| `desktop-light-film-grain-top.png` | Amount 25, seed 1, and Strength visible; repeated grain visually distinct. |
| `desktop-light-gamma-correction-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-gamma-correction-result.png` | Gamma raw display 160 visible; result brighter than source. Decimal display requested. |
| `desktop-light-gamma-correction-top.png` | Gamma raw display 160 visible; result brighter than source. Decimal display requested. |
| `desktop-light-halftone-generator-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-halftone-generator-result.png` | Dot size 10 visible; black dot grid fits the preview. |
| `desktop-light-halftone-generator-top.png` | Dot size 10 visible; black dot grid fits the preview. |
| `desktop-light-hue-shift-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-hue-shift-result.png` | Hue 90 degrees visible; purple/green result fits the preview. |
| `desktop-light-hue-shift-top.png` | Hue 90 degrees visible; purple/green result fits the preview. |
| `desktop-light-photo-to-sketch-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-photo-to-sketch-result.png` | Line strength 5 visible; dark outlines on white fit the preview. |
| `desktop-light-photo-to-sketch-top.png` | Line strength 5 visible; dark outlines on white fit the preview. |
| `desktop-light-sepia-filter-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-sepia-filter-result.png` | Strength and output format visible; warm brown result fits the preview. |
| `desktop-light-sepia-filter-top.png` | Strength and output format visible; warm brown result fits the preview. |
| `desktop-light-vignette-effect-original.png` | Original tab selected; complete source image and metadata visible. |
| `desktop-light-vignette-effect-result.png` | Size 60 visible; corners darken while center stays clear. |
| `desktop-light-vignette-effect-top.png` | Size 60 visible; corners darken while center stays clear. |

## Final Capture Verification Register

Directory: `artifacts/image-tools-component/run-vf1zm9cs/captures/`.
`Reused` means SHA-256 exactly matches the same filename in the fully viewed
`run-qsckz2yt/captures/`; `Viewed` means changed and opened through `view_image`
in this final pass. Thus all 29 final captures are covered without claiming a
second visual opening for the 18 unchanged files.

| Exact filename | Method | SHA-256 |
|---|---|---|
| `desktop-light-colorize-image-color-picker.png` | Viewed | `13a7499e5f889924b3443de65a3c3a6ab1096bc35f250b1763349ec93f341b70` |
| `desktop-light-colorize-image-original.png` | Viewed | `03a90826816e36ae2176e54819df296c10baecce2c4465986ab26fb8ee8962e6` |
| `desktop-light-colorize-image-result.png` | Viewed | `0b0fee8ab9ebe1f72f85f1f637bd42f9c9e633f7247dc4fbb0b3318c0bbfbc73` |
| `desktop-light-colorize-image-top.png` | Viewed | `a2cbce7058b179d183af7b9f2f20c774b1312f662906d1d6ce7346cfa1116629` |
| `desktop-light-duotone-generator-color-picker.png` | Viewed | `376f8b3a7d82567d3755c9419ab7f3984f3f0d8e26116d865aee18853e3496ec` |
| `desktop-light-duotone-generator-original.png` | Viewed | `4e43dd626a6a2d25bfa32d71bf4811cba78d03149fa31610b99243a771e1cbf7` |
| `desktop-light-duotone-generator-result.png` | Viewed | `efd15693312c04471fff8a1781711480e71990b5f205ae59c260168eaab7f261` |
| `desktop-light-duotone-generator-top.png` | Viewed | `363e132bd9e85e74f93b2295995e4a80ccf6624b5838823f3000a5e6df9c0856` |
| `desktop-light-film-grain-original.png` | Reused | `ba91ae9abeffaae2b7b672e48eb83416f10e5ed78ff66b724771c06315db9a3f` |
| `desktop-light-film-grain-result.png` | Reused | `e98d59aa81349f1a2eeefc9a4ee9f39c5a41ed84c9a37180e024ef34a4f0b684` |
| `desktop-light-film-grain-top.png` | Reused | `a73aaf32bbd0566561d06c281a094f4b3190220502a6374a78a7ada8999c92c0` |
| `desktop-light-gamma-correction-original.png` | Viewed | `26a1303b56cf144892df5b54501a2c73e6b863d3c70724edb28bbb80fe1f93e6` |
| `desktop-light-gamma-correction-result.png` | Viewed | `6e67456d5695810acc76cc25ad1a7aa95464f9da814f96c5fc304f8516bdce3b` |
| `desktop-light-gamma-correction-top.png` | Viewed | `eb09cccc85e30584fd2620baf37a943832c0503cf8e1cb5bbd2d9f92eebee487` |
| `desktop-light-halftone-generator-original.png` | Reused | `3d2b2c9e854ac08c7606b783e17b3e9bb919888e6b9450b0684d0dec2c46fe17` |
| `desktop-light-halftone-generator-result.png` | Reused | `c50bdba869c88ebd924719f123a7a9e2cd91e34ee01290dd9851c4ef01a81172` |
| `desktop-light-halftone-generator-top.png` | Reused | `277e4cf46226bea2a627fb4b1d21ce6586cc40c7645b9e018001a38e05aa1fef` |
| `desktop-light-hue-shift-original.png` | Reused | `3247efdd7bc6bddf5947fee93cd25cb6e40c29448cabb5b39f635b530167922c` |
| `desktop-light-hue-shift-result.png` | Reused | `89ca261e9b1ef5a494a24299131d64a1605fd70068ab2be3bfb95e3820ec11cc` |
| `desktop-light-hue-shift-top.png` | Reused | `0df009fa048121ff4f55487cc28802ece5da5e29d0fd556dc3943e59c307153e` |
| `desktop-light-photo-to-sketch-original.png` | Reused | `a510bef2f1ed3718415b1c53412f2163fc237382d3edee8c9833af333ac8edce` |
| `desktop-light-photo-to-sketch-result.png` | Reused | `88cd9e00c19da7d6dc98c537570e9f2a15a017fad900dd24bf0927a146cd9d15` |
| `desktop-light-photo-to-sketch-top.png` | Reused | `56ded41b05f248644535e01a288c7989d1aae7ab2dc5f8fd1ff5db95e1cff63c` |
| `desktop-light-sepia-filter-original.png` | Reused | `0c6a2481a9cce5307f9eaac0b86ff3794828558429da9f729880e80758f500e0` |
| `desktop-light-sepia-filter-result.png` | Reused | `436121dc9f151ab5642fc429da00ff083f916da371d745f83ab11995c325550b` |
| `desktop-light-sepia-filter-top.png` | Reused | `ab84109979b49f73c02cb604fecbc5de7846c4918abc7795869b86597bbcb302` |
| `desktop-light-vignette-effect-original.png` | Reused | `cd2c61f91ba413d542f4a59fa72e8cbb40009d9ec63c8a33564180a5ed3f33dd` |
| `desktop-light-vignette-effect-result.png` | Reused | `af94e5be4d2d11c5e4c0c31ba4d1ec1710bd9870b79e7a819789cf40531c894d` |
| `desktop-light-vignette-effect-top.png` | Reused | `17aaba9c4bce259ac3b99a6b35c29c96ce532599a6cc429c69153a3c98e5d3ec` |

## Limits

These are synthetic GPU component captures, not a native app or packaged DMG
acceptance pass. The review does not establish pixel-level correctness, alpha
math, deterministic noise, export integrity, cancellation, picker keyboard
operation, full scroll reachability, or Compare split behavior. Those need the
separate behavioral/engine tests. No acceptance totals or capture manifests were
changed by this review.
