# Polymath asset core

Pure, bounded generation for CSS grain, fourteen background modes, and placeholder
images. It reads no files, performs no network requests, and acquires no entropy.
The font is compiled from the existing sibling Reader asset; exported text becomes
vector outlines. Host code owns worker scheduling, cancellation, current revisions,
clipboard, and staged file publication.

`Request::parse(id, &serde_json::Value)` validates typed options and defaults.
`prepare(&Request, &dyn Control)` produces a reusable `Prepared` scene.
`Prepared::preview(edge, control)` returns bounded straight RGBA pixels.
`Prepared::encode(format, control, writer, webp)` writes a requested export to the
host's private stage; discard the stage on every error or cancellation.
`webp_bridge::NativeWebp` requires feature `native-webp`. Its internal trait consumes
the raster buffer, avoiding a full RGBA clone. Public prepared exports retain their
original API. WebP is synchronous: cancellation prevents publication but cannot
interrupt the codec's current encode call.

Bounds: source model64KiB, placeholder text8KiB/64lines, edge8000,64million pixels,
preview edge1024, each vector/copy field4MiB, encoded output300million bytes.
Background modes are Solid, Linear, Radial, Mesh, Noise, Dots, Grid, Stripes,
Diagonal, Checker, Waves, Zigzag, Triangles and Circles. Background downloads are
PNG/JPG; eight vector modes expose CSS. CSS grain exposes copied CSS only.
Placeholders support PNG/JPG/WebP/SVG and SVG data URI. JPEG composites onto black
using nearest rounding. Uncovered placeholder background pixels retain exact RGBA.

Tests preserve independent fixtures byte-for-byte under `tests/fixtures`.
The example `asset-verification` exports only explicit tiny synthetic fixtures into
new directories; Python verifiers use Pillow to independently decode them.
With `native-webp`,20 focused tests passed in the prototype before promotion.
All55 small export files stayed byte-identical after the allocation fix; independent
PNG/JPEG/WebP color/alpha and CSS/SVG parity checks passed. CSS grain passed5settings
across3backgrounds, with exact native/copiedCSS parity and frozen browser statistical
tolerances. The25-case resource run covered1024/4096/8000, a768MiB sampled RSS limit,
180second per-child deadline and3GiB disk reserve. Full8000 WebP peaked689.48MiB;
large active raster cancellation passed. Historical failures are retained.

These are prototype/core acceptance scopes, not native UI, combined app memory,
signed bundle or release acceptance. Production paths need their own build/test
integration. `PROMOTION.json` identifies exact source and fixture provenance.
