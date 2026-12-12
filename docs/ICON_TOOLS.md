# Icon tools: development status

Four Mac source workspaces are being integrated under **Utilities → Images**.
They are not yet in the delivered DMG or APK. The accepted release baseline
remains 202/548; source registration is not release acceptance.

| Tool | What it does |
| --- | --- |
| Favicon Generator | Exports a website ZIP containing PNG icons, a multi-frame ICO, a web manifest and installation HTML. |
| Image to ICO | Builds an ICO with selected 16, 24, 32, 48, 64, 128 and 256-pixel frames. |
| Letter or Emoji Favicon | Uses installed Mac fonts to turn letters or emoji into website icons. |
| App Icon Generator | Exports 19 PNG sizes for iOS and Android in one ZIP. It does not generate ICNS, an Xcode asset catalogue or Android adaptive-icon XML. |

## Workflow

Choose an image or enter one to four letter/emoji grapheme clusters. Adjust
shape, padding, background and text color; text weight ranges from 400 to 900.
Update explicitly to render. Inspect individual package members or ICO frames,
then copy installation HTML or save the appropriate ICO, ZIP or manifest.
Exports use the accepted render snapshot; edits disable stale exports until
updated. Existing destination files are preserved.

The family shares its source/options draft while retaining route-specific
results. Desktop shows controls alongside the preview. Narrow layouts put the
preview above expandable package contents. Cancelling work keeps the draft;
clearing work requires confirmation. No fonts are downloaded or bundled by these
tools. Image decoding and CoreText rendering run in owned local child processes.

Native image input is bounded to 32 MiB, 16 million pixels and a 16,384-pixel
edge. The internal master is at most 1,024 pixels. Preview/export limits are
explicit; this is an icon workflow rather than an unrestricted photo editor.
AVIF support uses the existing Lightcraft decoder, with ten independent orientation, transparency and malformed-file cases passing.

## Verification and remaining work

Production core tests (15), worker tests (13), controller/component tests (27),
32 independent raster-decoder cases and ten AVIF cases, seven independent exports and 33 isolated
API cases passed. The shared Utilities suite passes 358 unit tests and three
catalogue checks. The real-child publication check preserves existing files on
collision and cancellation. Final text-helper checks cover signed execution,
visible output, font-weight differences and invalid input. Eight glyph pairs
were individually compared with an AppKit reference; both paths share installed
macOS fonts and shaping internals.

Four production component captures were reviewed individually in desktop/narrow
light and dark profiles. The color-popup regression passes with the app’s system
font provider; modal/overlay blocking remains in place.

The full catalogue now has 1,308 positive cases across 291 IDs; its schema check
passes, and all **1,308 cases pass through the actual 291-tool Mac app**.
The corrected offline development build and strict signature verification pass;
see the [runtime receipt](testing/icon-tools-receipts/catalogue-runtime.json).
The first run exposed floating-point metadata deserialization under the full
app’s JSON features. Private worker protocol v2 fixes this without changing the
public tool API; regression tests retain duplicate, unknown-field and type rejection.
Five combined-app icon workflow tests and ten dashboard tests also pass. Twenty
integrated dashboard captures were individually reviewed at 125% scale in
desktop light and narrow dark layouts, with no confirmed visual blocker. The
full test-build command stopped at its storage floor after linking; the emitted
executable passed strict signature verification and those focused tests. Its
temporary executable/object files were then retired. Native file/clipboard
interaction and signed release acceptance remain pending. The icon dependency notice audit also records an upstream
`simd_helpers` declaration without a supplied full license text.

Run the independent checker tests with
`python3 -m unittest discover -s tests -p 'test_icon_*checks.py'` and validate
the catalogue with `python3 tests/utilities_catalogue_smoke.py --validate-only`.
Production sources are in `crates/icon-tools`, `crates/icon-host`,
`src/utilities_icons*` and `packaging/PolymathIconText.swift`.

## Native workflow checks

`tests/icon_tools_native.py` is a prepared, unexecuted driver for native Open,
Update, Copy, Save, dialog cancellation and reopening a saved PNG member. It
requires an idle Mac, a current signed executable and the existing native helpers:

```sh
python3 tests/icon_tools_native.py --binary ../../reader/target/debug/polymath --only favicon --ack-idle
```

Use `--only ico`, `text` or `app` for the other routes. It preserves clipboard
contents through the existing guard and aborts if another app takes focus.
AST/import/help checks do not establish native acceptance. Active-worker
cancellation, file paste/drop, replacement/collision dialogs and exhaustive
options remain outside this focused driver.
