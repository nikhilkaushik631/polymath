# SVG workspaces: development status

Four original Rust workspaces are registered under **Utilities → Design** in the
Mac source. The registry contains 287 Utilities; the accepted release baseline
remains 202/548. These additions are **not in the delivered DMG or APK**.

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

## Production integration

The app routes SVG work to an owned child process before starting its UI or
control server. The four tools share a source/options draft; the automation API
uses separate data-only requests. PNG saves stream into a private staging file
and publish a new file only after completion. Cancellation and edits invalidate
unpublished results; existing destinations are preserved.

The production core/worker tests, combined-app and test-target compile checks, twelve independent
API examples and real-child save test pass. The save test fully decodes PNG pixels,
checks transparency, and checks destination collision and cancellation cleanup.
All 1,298 catalogue cases across 287 Utilities also passed through the actual
application executable, including twelve SVG cases. Cargo was stopped at the
storage reserve after linking; the emitted executable passed signature checks.
That runtime pass is not a successful full build or installer receipt.
The production controller/component suite passes 54 tests, with four ready-state
GPU captures individually reviewed at 125% scale. Shared Utilities pass 357 unit
and 51 integration tests across the 287-tool registry. These tests do not exercise
the native save panel or system clipboard. Current
receipts and remaining gates are in [production validation](testing/svg-workspaces-validation.json).

## Earlier prototype verification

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

External-resource instrumentation, full-app test execution, native selected-file/clipboard/Save/Cancel checks, signed app runtime
and release verification remain required. A macOS restriction
experiment aborted in loader startup before its control program could run; it
does not establish successful resource restrictions. No such check is counted
as passed. See [the scoped validation record](testing/svg-workspaces-prototype-validation.json).

Production sources live in `crates/svg-tools`, `crates/svg-host` and
`src/utilities_svg*`. Earlier prototypes and bounded runners remain under
`artifacts/next-svg-tools/`. Run `cargo test --offline -p polymath-svg-tools
-p polymath-svg-host` for core/process checks and `python3 tests/test_svg_assertions.py`
for the independent output checker. Native acceptance requires the Mac app.
Preserve the shared Cargo cache and use one offline build at a time with the
storage guard.
