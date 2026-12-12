# SVG workspaces: development status

Four original Rust workspaces are being developed together. They are **not yet
registered in the application or included in the delivered DMG/APK**. The source
registry remains 283 Utilities and the accepted release baseline remains 202/548.

| Tool | Purpose |
| --- | --- |
| SVG Viewer | Edit local SVG source and inspect its rendered result. |
| SVG Inspector | Examine element counts, source/result sizes and processing notes. |
| SVG Optimizer | Apply seven explicit cleanup options and selectable numeric precision. |
| SVG to PNG | Export transparent PNGs at preset scales or a custom width, preserving aspect ratio. |

The native interface shares one source/options draft. Desktop uses source and
result columns; narrow windows show the result before expandable source/options.
Copy SVG and Save SVG use the complete current result. Preview background colors
do not change exported transparency. Edits retain the previous preview but disable
exports until updated. Clear confirms inline; cancellation retains the draft.

## Verification

The core passes 30 unit tests and 84 independent semantic/pixel cases. The
workspace passes 14 lifecycle, export-data, layout and contrast tests. Initial
visual review found and corrected an overly strong checkerboard and offscreen
source/custom-width editors. Sixty corrected GPU component states were rendered and reviewed; unchanged
images reuse prior individual reviews only after exact byte comparison.

A separate worker prototype passes ten protocol/lifecycle tests and two actual
child-process tests, plus four verification-CLI tests. It checks result identity, streams bounded PNG data and
terminates/reaps its child on cancellation, deadline or a sampled memory breach.
Sampled monitoring is not a hard memory cap or an OS filesystem/network sandbox.

Nineteen independent resource cases pass across 23 child-process phases: 14
explicit rejections, five valid previews and four PNG exports decoded separately.
Every exported pixel is checked, including a 4000 × 4000 image; every child was
reaped. This uncovered and fixed stylesheet-applied pattern cycles while keeping
valid CSS overrides and inherited `<use>` paints. Conflicting `href` attributes
now follow the pinned renderer, and ignored clip-geometry paint no longer causes
false cycles; the three retained failing examples now pass. These are scoped synthetic
checks, not proof of unrestricted SVG compatibility.

## Remaining gates

External-resource instrumentation, production
controller integration, selected-file and clipboard handling, native Save/Cancel,
signed app runtime and release verification remain required. A macOS restriction
experiment aborted in loader startup before its control program could run; it
does not establish successful resource restrictions. No such check is counted
as passed. See [the scoped validation record](testing/svg-workspaces-prototype-validation.json).

Current development sources and bounded test commands live under
`artifacts/next-svg-tools/{core-prototype,ui-prototype,worker-prototype}`. These
local prototypes are not application entry points. Preserve the shared Cargo
cache and use one offline build at a time with the storage guard.
