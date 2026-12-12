# Generated images and CSS grain

The Mac source adds three workspaces under Utilities → Design. These are source
candidates; the installed app and delivered DMG have not been replaced.

| Tool | Controls and output |
| --- | --- |
| CSS grain | Background color, grain scale, detail and strength; repeatable preview and Copy CSS. |
| Backgrounds & textures | Fourteen styles, six palettes, two to six colors, dimensions and applicable angle/scale/weight controls. Save PNG/JPG; eight styles also provide CSS. Shuffle changes the seed only when pressed. |
| Placeholder image | Nine size presets, custom dimensions, multiline text, colors and three patterns. Save PNG/JPG/WebP/SVG, copy SVG or its data URI. Text uses bundled Inter outlines. |

The styles are Solid, Linear gradient, Radial gradient, Mesh gradient, Noise,
Dots, Grid, Stripes, Diagonal lines, Checkerboard, Waves, Zigzag, Triangles and
Circles. Seeded textures use Polymath's own renderer; matching another product's
random pixels is not promised. Triangles uses all selected colors. Weight is
retained but inactive for Checkerboard and Triangles.

Each tool retains its own in-memory settings. Preview work runs outside the UI
thread. Editing invalidates old Copy/Save actions immediately; an earlier result
can remain visible while its replacement is prepared. PNG preserves alpha. JPG
composites alpha onto black, and its preview shows that same matte. Backgrounds
provide a view-only PNG/JPG switch. Placeholder image previews follow the selected
format. WebP exports use quality 90; synchronous codec work finishes its current
call before cancellation can discard the output.

Save opens a native destination picker and writes a private stage. Publication
never replaces an existing destination. Cancel keeps the settings and prior
result. Closing waits for owned worker/picker completion. Clipboard writes occur
only after an explicit Copy action; drafts and source text are not saved in app
preferences or sent over the network.

## Limits and verification

Background dimensions are 16–8,000 per edge; placeholder dimensions are 1–8,000,
with a 64-million-pixel maximum. Previews are at most 1,024 pixels per edge.
Placeholder text is limited to 8 KiB and 64 lines; each copied source is at most
4 MiB. CSS grain uses a 240×240 SVG tile. Encoded exports are limited to 300 MB.
These allocation bounds do not establish a whole-app memory ceiling.

Before integration, independent decoding covered 55 tiny exports; the WebP
ownership fix preserved all their bytes. A 25-case resource probe passed with
full-size WebP peaking at 689.48 MiB against a 768 MiB sampled limit. CSS grain
passed 15 preview/export comparisons and the frozen browser statistical checks.
The production core passes 20 tests. The shared tool suite passes 355 unit tests,
four asset-catalogue tests and the coverage check. The actual production host and
components pass 26 tests; a subsequent four-profile regression verifies the source
pane's minimum height. Review covers 128 component states across desktop/narrow,
light/dark profiles, with four corrected source-pane captures.

The combined app compiles and its library test target type-checks. Executing the
full-app integration test, native Save/Copy, signed runtime and DMG verification
remain pending: the full-app test link stopped at the storage guard before any
test ran. The superseded development bundle was retired and generated libraries
were losslessly compressed to recover space. Repository-wide checks separately encounter existing sibling
vendor formatting differences and three standalone test harnesses that require
their own runners. See the [validation record](testing/generated-assets-validation.json)
for exact scope, source hashes and receipts.

## Agent/API previews

`app.utilities.run` accepts the normal tool ID and an `input` JSON string. Use
`{"options":{},"previewEdge":128}` for defaults; `parameters` must be empty.
Unknown or duplicate keys are rejected. The input budget is 64 KiB and
`previewEdge` accepts 1–1,024 without upscaling a smaller image.

| ID | Available `options` keys |
| --- | --- |
| `css-noise-generator` | `color`, `grain`, `detail`, `strength` |
| `noise-texture-generator` | `mode`, `width`, `height`, `colors`, `scale`, `weight`, `angle`, `seed` |
| `placeholder-image` | `width`, `height`, `text`, `background`, `foreground`, `pattern`, `format` |

Results contain a real PNG preview in Base64, its dimensions and RGBA SHA-256,
normalized options, notes and supported CSS/SVG/data URI. `requestedFormat`
records the placeholder format; the API preview always preserves alpha as PNG
and explicitly reports `jpegMatteApplied: false`. It is not a full-size exported
file. Serialized output, including Base64 and escaped source, must fit 4 MiB;
choose a smaller `previewEdge` or shorter text if it exceeds that budget.

API execution does not schedule native previews, open a picker, copy text,
obtain random seeds or accept paths. To use the native image workspace after an
API run, choose **Open image preview**; its retained settings remain separate.

## Later whole-app runtime check

The [287-tool SVG integration receipt](testing/svg-workspaces-validation.json)
records all 1,298 catalogue cases passing on the actual Mac executable, including
the 26 generated-asset cases. Cargo stopped at its storage reserve after linking;
the emitted executable was signature-verified. Native clipboard/save panels and
package acceptance remain pending; earlier component receipts remain unchanged.
