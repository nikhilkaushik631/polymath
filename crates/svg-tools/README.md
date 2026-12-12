# Polymath SVG tools

Bounded original SVG sanitizing, optimization, inspection and transparent PNG
rendering. All four SVG routes share the typed `Options`, `prepare`, `Prepared`
and `Control` API; see [INTEGRATION.md](INTEGRATION.md).

**In the application, prepare and render untrusted SVG only inside the owned
`polymath-svg-host` child.** Source/node limits alone do not replace its deadline
and sampled memory monitoring. The parent retains source/options and accepted
metadata, never a renderer tree. Normal app launches must not enter worker mode.

The development binary `polymath-svg-core-verify` is for bounded synthetic
semantic fixtures only; it is not an in-process application API.

Source provenance and prototype hashes are in [PROVENANCE.json](PROVENANCE.json).
This package has no filesystem/network loader, downloaded runtime or system font
lookup. Bundled Inter and upstream dependency notices must be retained at release.
