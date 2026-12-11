# Polymath QR decoder patches

Upstream: `quircs` **0.10.3**, https://crates.io/crates/quircs/0.10.3 .
Downloaded crate SHA-256: `d71dee9e56835add6f9c26227e6c690b19eda9414f5affc666c3ec833ba140dc`.
`UPSTREAM.json` records original source hashes and `.cargo_vcs_info.json` retains the upstream revision. Cargo metadata, README, examples and LICENSE retain upstream attribution. This directory is selected by an explicit path dependency, not a silent registry replacement.

Local changes:

- Preserve raw ECI assignments (8/16/24-bit encoded designators), including unknown assignments, instead of attempting enum conversion before reading continuation bytes. Validate prefixes, truncation and assignment range.
- Add decoded segment byte boundaries and each segment's active ECI, alongside the compatible legacy `Data.eci` enum. This permits lossless mixed-encoding interpretation by the caller.
- Treat only mode 0000 as the terminator. Unsupported modes fail explicitly rather than returning a misleading partial payload.
- Validate shortened zero terminators, segment count headers and numeric/alphanumeric tuple ranges before accepting data. Raw-bit unit fixtures cover unknown/multibyte/mixed ECI, truncation, unsupported modes and invalid tuples independently of a QR encoder.
- Replace three unchecked pixel accesses with ordinary bounds-checked indexing. Enable `forbid(unsafe_code)`.
- Use 64-bit weighted Otsu accumulators so bright, large images do not wrap the signed sum. A three-class nine-megapixel regression checks the independently derived threshold in both polarities. Check extracted grid access and grid dimensions before indexing its fixed bitmap.

The upstream recognizer's bounded limits (32 finder capstones and eight grids per polarity pass) are retained. The application reports saturation and recommends cropping. Standard numeric, alphanumeric, byte, Kanji and ECI modes are supported; structured append, FNC1 and Hanzi modes are rejected rather than claimed as supported. Application decoding preserves original bytes and never follows decoded links automatically.

Verification is run by the parent repository with a single compiler. Use `cargo test --manifest-path vendor/quircs/Cargo.toml --lib` for decoder regressions; upstream README doctests reference an image fixture absent from the published crate. Independent scanner image fixtures and application boundary tests live in the parent repository.

The local `Cargo.lock` supports isolated decoder tests with cached dependencies;
the parent repository lockfile governs the shipped application dependency graph.
