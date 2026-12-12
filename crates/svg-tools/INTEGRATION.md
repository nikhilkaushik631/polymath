# Production SVG core integration

Promoted from the verified original prototype without changing SVG semantics.
The prototype passed 30 core tests, 84 independent semantic cases and the
19-case / 23-phase hostile corpus. Those receipts remain under
`docs/testing/svg-workspaces-prototype-validation.json` and the original artifact
folders. This production source still requires root-owned build and integration
checks; it does not itself register tools or establish native acceptance.

## API

Crate polymath-svg-tools; library polymath_svg_tools.
All four routes (`svg-tools`, `svg-inspector`, `svg-optimizer`, `svg-to-png`) share
`prepare(route, source, &Options, &dyn Control) -> Result<Prepared>`.
`initial_view` returns Code only for Optimizer, Preview for the other routes.
All seven optimizer switches remain independent camelCase booleans with observed
defaults; precision is Off/1/2/3/5 (default3), scale1/2/3/4/8 (default2), optional
integer customWidth, previewBackground Transparent/Light/Dark.

Prepared owns optimized_svg, Inspection, Dimensions, diagnostics, Options and
an immutable usvg tree. Move it into the host worker/cache; do not rebuild in
paint or clone large trees. preview(edge<=1024) returns straightRGBA; full_raster
and encode_png(writer,control) use the same sanitized scene at requested size.
Copy/Save SVG must use optimized_svg exactly. Preview background is a UI-only
matte; it never changes exported alpha or SVG. filename suggests original.min.svg
or original@scale.png without deciding a path. Errors expose class/message plus
optional XML line/column; no input source or private path is echoed.

The verification-only `verify` JSONL runner reads {name,route,input,options,
renderPng?}. It writes {name,ok,svg,dimensions,inspection,diagnostics,pngBase64?}
or {name,ok:false,error}. It accepts no input/output filesystem paths. Request
lines<=2MiB; source<=1MiB. It is not an application agent-control API.

## Original policies and departures

- XML preflight rejects DTD/custom entities before expansion; namespaces use
  expanded names. Missing root namespace is repaired with a notice; explicit
  empty/wrong root namespaces reject. Prefixes, XML attributes and meaningful
  text/tspan/tail whitespace are retained. Foreign/active elements are removed
  with a notice. Duplicate IDs reject rather than resolve ambiguously.
- Source-span edits preserve original spelling outside targeted changes.
  Whitespace-only structural text and plain empty groups are optimized only
  where no stylesheet or xml:space could make them meaningful. Comments Off
  actually retains comments. Metadata/title/editor switches are targeted.
- Decimal rounding is exact base ten, nearest with ties away from zero. Off
  retains numeric spellings. Validated path grammar distinguishes compact arc
  flags; precision never edits IDs, text, CSS values or data attributes. Root
  and geometry length units remain attached. Numeric tokens<=128bytes,
  exponent-300..300, finite coordinate magnitude<=1e9.
- Physical lengths use96dpi; viewBox ratio supplies one missing dimension,
  otherwise defaults300/150. Fractional dimensions scale before final positive
  nearest-pixel rounding. Root dimension removal adds a viewBox if absent to
  preserve the viewport. Requested output has edge<=16,384 and area<=16Mpx;
  skinny16,384x1 remains supported. Invalid custom entries reject explicitly.
- CSS is parsed as tokens, including escaped identifiers and URL strings.
  Resource-bearing @import/@font-face and external URL declarations are removed
  with diagnostics, preserving safe ordinary declarations. Unsupported safe
  at-rules (media/supports/keyframes/namespace) and nested CSS reject with an
  actionable error instead of successful altered artwork. The renderer's SVG/
  CSS supported subset still needs independent fidelity checks; this is not a
  full browser implementation. Both inline and presentation URLs are checked.
- Internal fragment references are retained. External href/src, xml:base,
  processing instructions, events, scripts, SMIL and foreignObject are removed.
  Data images accept explicit Base64PNG/JPEG/WebP, bounded bytes/header/pixels
  and full bounded decode; nestedSVG/GIF/other MIME resources are removed.
  Resolve-string callback always returnsNone. Resolve-data only admits these
  validated raster formats. No filesystem/network loader is installed.
- SVG export retains text and requested font declarations. Rasterization uses
  only bundled Inter SemiBold; fallback and missing glyph diagnostics are
  explicit. No system font enumeration or font download is performed. The
  cached resvg system-fonts feature is retained only for dependency hash reuse.
- RGBA is demultiplied from the renderer; transparent zero pixels have zeroRGB.
  PNG export never applies the selected preview background. Exact appearance
  of antialiased translucent edges follows the pinned renderer, not browser
  bit-for-bit guarantees.

## Resource and host boundaries

Input1MiB, outputSVG4MiB; XML20,000elements/depth128/128attrs per element;
path100,000operations; CSS100,000tokens/nesting64; embedded raster768KiB aggregate
and4Mdecodedpixels (32MiBdecoder allocation budget). References use a bounded
DAG checks for structural tree/href expansion and effective resource dependencies,
rejecting cycles and expansion over 100,000 nodes. The verified source uses
the pinned renderer's simplecss selector matching and cascade order, then evaluates
use-instance inherited paint in its actual parent context. Losing declarations
and paint on unrendered definitions do not create unconditional resource edges.
CSS matching allows at most 4,096 rules, 1,000,000 rule/element pairs and 100,000
matched resource declarations. Instance evaluation allows 100,000 visits and
128 nesting levels; resource references allow 100,000 edges and 32 MiB of copied
identifiers. These guards and positive override controls passed the prototype gate; their
production integration requires the next root-owned validation. The known failing
stylesheet-cycle executable/receipt remains preserved under css-cycle-before.

Filters<=128; convolution order integer1..25axis, kernel<=625values;
turbulence0..8octaves; morphology radius0..128. Before rendering, conservative
surface accounting covers groups, pattern tiles and filter intermediates:
64Mestimated surface pixels,128Mestimated filter-work units. These are estimates,
not a hard processRSS or deadline guarantee; subgroup transforms, filters and
renderer internals require adversarial child-process validation before release.
PNG writer bounds output80MiB. A failed/cancelled encode may have written partial
bytes to the caller's staging writer; host must discard staging and publish only
on successful completion. No function publishes a file itself.

Cancellation is checked during XML/source traversal, before/after synchronous
usvg/resvg stages, per output row and each PNG writer call. It cannot interrupt
inside renderer or codec calls. Host must retain one owned worker, use tickets
for stale publication, isolate/deadline hostile render jobs, and avoid clearing
busy until worker termination. No claim of immediate in-render cancellation.

## Dependencies and validation plan

All versions are already cached: quick-xml0.38.4,roxmltree0.20.0,cssparser0.38.0,
simplecss0.2.2 (already transitive through usvg),svgtypes0.15.3,resvg0.45.1,ttf-parser0.25.1,image0.25.10,base640.22.1,
serde1.0.229/serde_json1.0.151. No fork or new runtime. Preserve upstream MIT/
Apache/MPL notices on eventual promotion. Font path is compile-time sibling
reader/assets/fonts/Inter-SemiBold.ttf, SHA256
78a843fade9d4612a5567302fb595b56976eb5fcebf4fea5a5912d638bafcde3 (OFL).

Use the root workspace Cargo.lock to preserve locked versions; there is no
nested workspace or crate-local lock. Root owns the sole compiler. First gate is
`cargo test --offline -p polymath-svg-tools --lib`
with shared target, jobs1/incremental0 and fixed3GiBreserve. Then focused unit
checks and84 independent semantic/PNG cases, followed by separate bounded
hostile children for references/filters/patterns/CSS/decode/cancel. Preserve every
failure receipt; no expected-value regeneration from prototype output.

### Verified href and clipping behavior

Use resolution follows pinned usvg's xlink:href-before-href behavior, including
no fallback to the ignored attribute when the winning ID does not exist. The
structural expansion graph selects that same target. Clip geometry does not
consume fill/stroke resource references, including reused geometry evaluated
inside a clipPath; actual clip-path dependencies remain checked. Four focused
regressions cover both href directions, ignored cyclic links, direct/reused
clipping paint, and a genuine nested clipping cycle. Historical failure receipts
under href-before and clip-paint-before remain unchanged.
