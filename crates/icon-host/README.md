# Owned icon workers

This host owns local icon and CoreText child lifecycles. It accepts typed pixels,
encoded bytes, SVG source or text data, never arbitrary filesystem authority.
Native selection, clipboard and final publication remain in the app controller.

`normalize_owned` performs exactly one source phase and returns a checked immutable
`icon_core::Scene`. Raster decode and normalization run in the icon child; SVG
uses the existing isolated SVG host with a 1,024-edge master and Precision Off;
text uses the sibling signed `PolymathIconText` helper. Children are sequential,
not nested. `prepare_owned`, `preview_owned`, and `export_owned` use that accepted
scene. Recipes bind source pixels, source kind/geometry, route and all options.
No font lookup is repeated for an accepted export.

`Executables` is an explicit host-owned value. The icon executable is the running
app with its exact private dispatch flag; the text executable is its signed sibling.
The development `icon-host` binary also dispatches SVG jobs for isolated tests.
The actual app supplies its bounded AVIF callback to `serve_with_decoder`; the
standalone binary does not pretend an unconnected AVIF decoder works.

All phases share the existing SVG render-child lease. A process stays owned through
kill/wait and both pipe joins; queued calls are cancellable. Raster/prepare deadlines
are20 seconds, export60, native text10, and sampled RSS768MiB. This is a sampled
budget, not an OS-enforced hard-memory sandbox. The worker has no networking API
or user paths; it is not represented as an operating-system sandbox. Cancel and
failure drop returned output capabilities. Callers must supply finite/nonblocking
local staging or memory writers, and publish only after successful receipt checking.

Wire request metadata is64KiB; encoded images32MiB, raw raster16M pixels/64MB,
normalized master4MiB. Replies validate exact tickets, recipes, member metadata,
frame sizes, body length/digest and terminal EOF. Main/member previews are640-edge;
ICO8MiB/ZIP32MiB/manifest64KiB. The checked core ZIP writer needs Seek, so the child
finishes one bounded Cursor archive before streaming it to the parent's stage.

`ComputeRequest::parse` implements the strict data-only source/options/previewEdge/
export schema. It accepts no paths, helper executables or native tokens. Input1MiB,
decoded inline768KiB, artifact2MiB and final JSON4MiB limits are separate from native
file import. It returns actual bytes or an explicit limit error, never a silently
partial export. `ComputeResult` is Serialize; existing `Output::json` callers first
convert it to `serde_json::Value`.

The `icon-api-verify` development binary consumes bounded JSONL wrappers containing
name/route/raw input, and emits the independently frozen success/error envelope.
It requires two explicit runner arguments for owned worker and text-helper paths;
those paths are not part of the public computation API.

Production compilation, independent API/AVIF/cancellation checks, native UI and
signed-package acceptance are tracked separately by the root verification receipts.
Do not infer those passes from source promotion.
