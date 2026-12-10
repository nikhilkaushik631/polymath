# Next Design utilities batch

**Core candidate validated — 10 December 2026.** The eight Rust engines passed
12 focused tests including 27 shared positive fixtures; see the [core receipt](design-generators-core-focused-receipt.json). They are now registered as source candidates. All 118 local-tools core tests pass with those registrations. The debug host passed 250 catalogue cases across 206 IDs and 54 focused host regressions, including preview construction. Native interaction, visual review and package acceptance remain pending. No completed-tool count changes. Mac app/DMG delivery comes first; APK/Windows acceptance is separate.

## Source evidence and counting

The [548-row inventory](../research/jellykit/tools.csv) has 33 primary Design IDs.
The current [198-tool catalogue](../UTILITIES.md) and its twelve shared fixture
catalogues cover 14 of them, leaving 19 outside the registry. The CSV's original
`not-found` labels are historical findings; the current Rust registry and
fixtures take precedence. These eight exact IDs occur in that inventory and do
not occur among the 198 implemented IDs:

1. `palette-generator`
2. `css-blob-generator`
3. `css-pattern-generator`
4. `mesh-gradient-generator`
5. `css-button-generator`
6. `glassmorphism-generator`
7. `neumorphism-generator`
8. `neo-brutalism-generator`

Do not count their modes, presets, shared rendering helpers or search aliases as
additional tools. Existing `color-tools`, `contrast-checker`, `border-radius`,
`gradient-generator`, `css-shadow` and `text-shadow-generator` already exist;
extending their previews does not add inventory IDs. After all eight contracts
and gates pass, the Utilities registry would be 206, not 548. Keep the overall
validated baseline at 202 until the coordinator promotes individually completed
work; interleave and HTML work have independent acceptance records.

## Common Rust contract

Add a focused `design` module to `crates/local-tools`; reuse/extract the validated
HEX/numeric helpers from `numbers.rs` without changing existing outputs. Keep
`run(id, input, parameters)` pure: no file, browser, clipboard, font download or
network access. Unknown options, NaN/infinity, CSS expressions, units embedded in
numeric fields and invalid enums must fail explicitly. Accept opaque `#RGB` or
`#RRGGBB` colors and emit canonical lowercase six-digit HEX. Alpha is a separate
finite numeric option. Do not accept arbitrary selectors, CSS declarations,
markup, URLs or font-family strings.

Retain the shared 1 MiB combined input/options and 4 MiB output ceilings; these
small generators additionally cap input at 4 KiB, each scalar at 64 bytes and
output at 64 KiB. Numeric output is locale-independent, at most six fractional
digits, with trailing zeros and negative zero removed. CSS uses fixed
`.polymath-*` selectors, deterministic property order and a final newline.
Palette JSON has a documented stable schema; CSS tools return extension `css`.
Errors preserve the user's input and last valid result. A parameter change marks
the old preview/result stale until **Run tool** succeeds.

## Proposed contracts and fixtures

### 1. Palette — `palette-generator`

Input: one base HEX color. Modes: **Complementary** (base/+180°), **Triadic**
(base/+120°/+240°), **Analogous** (−60/−30/0/+30/+60°) and **Monochrome** (same
HSL hue/saturation at 10/30/50/70/90% lightness). Hue wraps modulo 360; achromatic
input uses hue zero. Generate in HSL, convert to rounded 8-bit sRGB, and preserve
mode order. Output JSON `{mode, base, colors:[{hex,rgb,hsl}]}`; no claims of
perceptual uniformity or automatic accessibility compliance.

**Positive:** red Triadic yields `#ff0000`, `#00ff00`, `#0000ff` in order.
**Invalid:** `red`, alpha HEX, unknown mode, empty input. **Boundary:** black,
white, `#000`, hue wrap around red and monochrome lightness endpoints; assert
channel bounds, declared counts and deterministic rounding.

**Preview required:** labeled swatches with selectable HEX, never color alone.
JSON remains selectable/copyable/saveable. Offer the existing contrast checker
as a follow-up, preserving this result; it is not a ninth tool.

### 2. Organic rounded shape — `css-blob-generator`

Input: exactly eight comma-separated percentages, first four horizontal corner
radii then four vertical radii, each 0–100. Options: width/height 32–1024 px and
fill HEX. Output a fixed-size `.polymath-blob` with elliptical `border-radius`
using the slash syntax. CSS corner normalization is retained: overfull adjoining
radii are proportionally scaled during rendering, not silently rewritten in the
saved declaration. This provides the missing asymmetric elliptical shape
workflow; the existing four-pixel-corner radius tool remains intact.

**Positive:** `40,60,70,30,30,40,60,70` yields
`border-radius: 40% 60% 70% 30% / 30% 40% 60% 70%;`.
**Invalid:** seven/nine values, −1, 101, expressions, zero dimensions.
**Boundary:** all zero, all 100, rectangle vs square and 32/1024 px dimensions.

**Preview required:** bounded shape plus dimensions; test normalization against
the same exported CSS rather than substituting an approximate generic pill.

### 3. Repeating pattern — `css-pattern-generator`

Input: foreground HEX. Options: background HEX, **Stripes / Dots / Checkerboard**,
cell size 4–128 px, stripe/dot thickness 1–half-cell px, angle −360–360° (Stripes
only). Reject thickness exceeding half-cell. Output deterministic layered CSS
background declarations and explicit tile size; no embedded images or remote
resources. Preserve the selected origin and seamless tiling.

**Positive:** 16 px checker alternates the two supplied colors in four 8 px
quadrants; horizontal stripes at 0° repeat at the declared pitch.
**Invalid:** impossible thickness, missing color, bad mode, NaN angle.
**Boundary:** 4/128 px cells, minimum and half-cell thickness, ±360°; inspect
adjacent tile seams and test active mode's options only.

**Preview required:** a repeated field large enough to show several tiles;
label pixel scale. The separate raster `pattern-generator` remains deferred.

### 4. Layered mesh background — `mesh-gradient-generator`

Input: 2–6 lines of `HEX x y`, with x/y percentages 0–100. Options: opaque base
HEX and elliptical spread 10–150%. Output a stack of radial gradients fading
each supplied color to transparent, plus base background. First line is the
frontmost layer; preserve order and duplicate positions. Name the UI description
“Layered radial mesh background”; do not claim a mathematical mesh interpolation
or replace the existing two-color linear-gradient tool.

**Positive:** red at `0 0` and blue at `100 100` preserve layer order, endpoints,
spread and base in exact CSS. **Invalid:** one/seven stops, missing coordinate,
nonfinite value, 101%, malformed color. **Boundary:** coincident centers,
0/100% corners, spread 10/150%, six stops; sample visible blend and ensure the
base remains opaque.

**Preview required:** the generated layered result. CSS remains the export.
A swatch list alone is not sufficient acceptance for this tool.

### 5. Button states — `css-button-generator`

Input: background HEX. Options: foreground/hover/focus-ring HEX, horizontal
padding 0–64 px, vertical padding 0–32 px, radius 0–64 px and font size 10–48 px.
Emit `.polymath-button` base, `:hover`, `:focus-visible` and `:disabled` rules.
Use inherited font family, a visible focus outline with offset and a fixed
non-interactive disabled treatment. No arbitrary label enters CSS; the preview
uses a synthetic “Button” label. Do not turn poor user-selected contrast into a
claim of accessibility; show the computed ratio using the existing checker.

**Positive:** a fixed parameter set has exact golden CSS for all four states.
**Invalid:** malformed/injected colors and out-of-range sizes.
**Boundary:** zero padding/radius, max dimensions, identical text/background
colors; show contrast feedback without corrupting the chosen output.

**Preview required:** explicit Default/Hover/Focus/Disabled samples, keyboard
reachable controls, no fake application actions when clicking the sample.

### 6. Translucent panel — `glassmorphism-generator`

Input: tint HEX. Options: opacity 0–1, blur 0–40 px, border opacity 0–1, radius
0–64 px and opaque fallback HEX. Emit a readable fallback first, with the
translucent background/backdrop filter inside a support condition. This is a
panel composition with fallback behavior, not an alias for a color converter.

**Positive:** opacity .25 and blur 12 produce exact alpha/filter declarations;
fallback is present and ordered before the enhanced rules.
**Invalid:** alpha outside 0–1, negative blur, invalid fallback.
**Boundary:** opacity 0/1, blur 0/40 and border opacity 0/1. Verify fallback
independently; do not silently show transparent text against no background.

**Preview required:** a fixed local sample backdrop and a labeled fallback view.
Keep this effect inside the generated sample; app chrome stays neutral.

### 7. Paired lighting — `neumorphism-generator`

Input: surface HEX. Options: **Raised / Inset**, light direction **NW / NE / SW /
SE**, distance 0–32 px, blur 0–64 px, intensity 0–.5 and radius 0–64 px. Derive
light/dark colors by linear interpolation of encoded sRGB channels toward white
and black with round-to-nearest. Emit the background and a paired opposing shadow;
light direction changes both offsets. Document that this is a deterministic
styling recipe, not a physically based lighting model.

**Positive:** surface `#808080`, intensity .25 yields light `#a0a0a0` and dark
`#606060`; NW uses light offsets −d/−d and dark +d/+d. Inset adds `inset` to both.
**Invalid:** bad mode/direction, excessive intensity, negative blur.
**Boundary:** black/white surfaces, zero depth/intensity, maximal blur and all
four directions; exact paired-order/golden output assertions.

**Preview required:** raised/inset surface with surrounding surface visible so
lighting can be judged. Existing single-shadow generator is unchanged.

### 8. Hard-edge panel — `neo-brutalism-generator`

Input: panel fill HEX. Options: border/text/shadow HEX, border width 1–12 px,
shadow offsets −32–32 px, radius 0–24 px and padding 0–48 px. Output a coherent
`.polymath-panel` plus `.polymath-panel-action` focus and pressed-state treatment:
solid border, unblurred offset shadow and intentional pressed translation/shadow
reduction. The independent behavior contract and two component states distinguish
this from another name for `css-shadow`.

**Positive:** border 3 px and shadow 6/6 produce exact hard-edge rules, and the
pressed sample reduces shadow while moving by the same supplied vector.
**Invalid:** invalid colors, zero/13 px border, offsets outside range.
**Boundary:** signed and zero offsets, maximal border/padding; ensure focus
outline is retained and pressed motion honors reduced-motion preference.

**Preview required:** panel with normal/focused/pressed sample states. The app
itself does not adopt this visual theme.

## Host placement and design guidance

Use **Utilities → Design**, the existing search/favorites/recent-session model,
268-point sidebar, neutral light/dark surfaces and 125% scale. Do not add another
workspace or eight full-screen settings dialogs. Reuse `ui_kit` and native
`egui-shadcn` field/control conventions. Fixed labels, units beside numeric
controls, keyboard focus, inline errors and 48-point targets at phone widths
matter more than decorative chrome. Empty-input generators omit the unused text
editor. Group options into Geometry, Colors and States only where needed.

The result area needs **Preview / Code** (palette: **Preview / JSON**) views;
Copy/Save always refer to the complete generated output. The preview uses the
last successful result, never partly typed options. It must not steal scroll,
cover tool controls, navigate externally or execute user-supplied content.
Keep a 160-point minimum useful result area and one form scroll surface on
narrow windows. Preview dimensions are bounded independently of exported CSS.

A rendering decision is an explicit first gate: native painted swatches and
simple geometry are straightforward, but mesh blending, elliptical radius
normalization and backdrop blur must match their CSS contracts. Reuse the new
Mac HTML snapshot viewer only through an owned, generated-content preview
adapter with consistent overlay/focus lifecycle; do not secretly open Reader
tabs or execute imported HTML. Its current `SourceFile` coupling is not a ready
Utilities component. If a preview is approximate, label it and retain separate
exact generated-CSS rendering acceptance; do not count a text-only form as
finishing these eight visual workflows. Android preview capability remains a
separate follow-up, not inferred from Mac WKWebView behavior.

This plan follows the repository's six design skills: existing component reuse,
product-register restraint, accessible field hierarchy and purposeful states.
Project `DESIGN.md` takes precedence over landing-page typography/motion rules;
no new fonts, React dependency, perpetual animation or global style change.

## Test and rollout gates

1. Write shared `utilities-design.json` positive fixtures with exact CSS/JSON
   expectations. Minimum one golden per tool plus every mode/state; add Rust
   invalid/boundary tests described above. Verify original 198 outputs unchanged.
2. Extend registry-coverage tests: each new ID exists once, maps to one inventory
   row and has fixtures; unknown options fail. Verify deterministic reruns,
   rounded colors, escaped output and aggregate size limits before allocation.
3. Add preview lifecycle tests: stale result, failed run, tool switch, session
   eviction/reset, narrow scrolling and overlay hide/show. A preview must never
   be mistaken for a live app button or trap Tab/Escape.
4. Run all new core tests once with the coordinator's serial Cargo profile, then
   host run/inspect acceptance on the exact Mac candidate. Update the full shared
   catalogue harness's list/count expectations deliberately; no skipped fixtures.
5. Exercise every new form in light/dark at desktop and 320-point width. Inspect
   preview/code agreement, keyboard fields, validation, synthetic copy, native
   Save As, cancellation and reopened CSS/JSON. Render generated CSS against its
   local fixture for mesh, patterns and effects; retain small before/after shots.
6. Record exact source/candidate hashes, results and limitations before marking
   any inventory row complete. Deliver the signed candidate/verified DMG under
   the existing Mac release gates; do not claim APK delivery or a security audit.

Budget: no model downloads, new runtime bundle or background server. Aim for
less than 64 KiB result and one active preview raster no larger than 1024×576
(~2.25 MiB RGBA); release old textures on replacement. Keep synthetic fixtures
under 1 MiB and native evidence under 100 MiB for this batch. Reuse the shared
build cache and existing executable; measure actual growth before packaging.

## Deliberately deferred

`background-generator`, `pattern-generator`, `css-noise-generator` and
`noise-texture-generator` need distinct raster/download contracts before counting;
do not pad this batch with aliases of gradients/patterns. SVG viewer/inspector/
optimizer/PNG conversion should be one later source/asset workflow with explicit
sanitization and file limits. Font preview/pairing requires local-font enumeration
and licensing-aware sample behavior. Color-blindness simulation needs a named,
validated transformation and image/color tests, not invented matrices. None of
these deferred IDs is enabled or counted by this plan.
