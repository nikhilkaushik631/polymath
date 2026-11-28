# Polymath GPUI

This is the in-progress native GPUI migration of Polymath, built as an independent
Rust package. The current priority is to reproduce the existing egui interface
and working controls. Design improvements follow completion of that base.

## Current implementation

The app integrates the existing Reader/PDF, Writer, Sheets, Slides and Images
engines, plus local media playback, Video, Compress, Whiteboard, clipboard and
voice helpers. Home, retained tabs, native file pickers, light/dark themes,
125% scale and explicit authenticated loopback control are connected.

These integrations are **not yet full UI or workflow parity**. Remaining work
includes original editor ribbons and canvas interactions, PDF layout/tool flows,
utility inspector controls, settings and native dialog verification. The current
regression checkpoint passes 180 tests; native checks cover a smaller subset of
workflows. Source documents and stable application preferences stay separate
from the preview. Native pinch and VoiceOver parity still need work.

Reader now opens local EPUB 2/3 books using the same read-only parser as egui.
It includes independent contents and page scrolling, section navigation, zoom,
fit-to-page illustrations, text size, fullscreen and a bottom screen-page count.
Page counts describe the current reflowed section and change with window/text size.
Native EPUB acceptance and remaining migration gates are recorded in the plan.
EPUB text selection/copy and pinch zoom remain parity gaps.

See [the migration plan](../docs/GPUI_MIGRATION.md) and module audit documents for
specific completion gates. The existing build is installed at
`/Applications/Polymath GPUI.app`, alongside the egui `/Applications/Polymath.app`.
Launch it with `open "/Applications/Polymath GPUI.app"`. The previous development
bundle was moved into Applications, leaving no duplicate preview copy.

## Development commands

Run from this directory, or invoke the script by absolute path:

```sh
./preview.sh fetch                 # Download pinned dependencies on a new machine.
./preview.sh build                 # Build offline with one Cargo job.
./preview.sh check                 # Formatting and offline type check.
./preview.sh test                  # Behavioral regressions.
./preview.sh run                   # Launch the native GPUI window.
./preview.sh run --dark /absolute/path/example.txt
./preview.sh bundle                # Ad-hoc signed dist/Polymath-GPUI.app.
# Normal use of the existing installed build (no rebuild):
open "/Applications/Polymath GPUI.app"
open -a "/Applications/Polymath GPUI.app" /absolute/path/book.epub
```

`bundle` creates a development output at `../dist/Polymath-GPUI.app`; that path
does not exist after the installed-app consolidation. Run it only when a new
candidate is needed, then retire the superseded copy after validation.

The script uses `../../reader/target`, preserving the existing shared cache. Run
only one Cargo build/check/test at a time on this 8 GB Mac. The project's pinned
Rust toolchain is inherited from `../rust-toolchain.toml`. GPUI is pinned to
the official published `0.2.2` release; the preview contains no egui dependency.
The `font-kit` feature is required for GPUI's real macOS text rasterizer; disabling
it silently substitutes a no-op text backend even though shapes still render.

The separate bundle uses `app.polymath.gpui-preview`. Bundling does not install
anything into `/Applications`, alter default file handlers or replace Polymath.
Its signature is local/ad-hoc, not a notarized distribution release.
Open protected-folder documents through Finder, the app’s Open dialog, or
`open -a "/Applications/Polymath GPUI.app" /absolute/path/book.epub` so macOS grants access
to the selected document.

## Keyboard controls

- `⌘O`: native Open dialog.
- `⌘1`: Home; open documents stay in memory.
- `⌘,`: Appearance settings.
- `⌘W`: close the active tab, or close Settings.
- `⌘⇧C`: copy the whole source document.
- `⌘⇧O`: toggle the source outline.
- `Tab` / `Shift-Tab`: focus controls; `Enter` / `Space`: activate.
- EPUB page: arrows and Page Up/Down scroll; Left/Right change section; Home/End jump.
- EPUB: `+` / `−` zoom, `0` fits, `F` fullscreen, `Esc` exits, `C` contents, `F6` switches reading/contents focus.
- EPUB zoom/text-size sliders: arrows adjust; Home/End choose limits.

## Native validation

Run `python3 tests/native_smoke.py` after building. It uses synthetic files,
checks actual screenshots with local OCR and verifies shortcuts when existing
macOS event-posting permission permits it. `POLYMATH_GPUI_NO_PREFS=1` prevents
test runs from reading or saving preview preferences.


`POLYMATH_GPUI_WINDOW_SIZE=640x600` selects a narrow test viewport; the default
is 1280×850. Values are bounded to 640×480 through 2560×1600. The native smoke
harness in `tests/native_smoke.py` captures only the preview's window using its
process ID. Review its screenshots; process startup alone is not visual validation.

## Platform and licenses

The current target is macOS. This Mac has Apple's Command Line Tools but no
full Xcode Metal compiler, so GPUI's supported `runtime_shaders` feature compiles
the bundled shaders through Metal at startup. Startup performance must be measured
before production cutover. No developer-directory or privacy settings are changed.

GPUI's Apache-2.0 notice is preserved in `resources/licenses/GPUI-APACHE.txt`.
Bundled Inter fonts and their SIL OFL-1.1 license are reused from Reader. The
preview bundle carries both notices, Polymath's MIT/Apache licenses and its exact
Cargo lockfile. Existing asset attribution remains in `../ATTRIBUTION.md`.

Official references: [GPUI 0.2.2](https://docs.rs/gpui/0.2.2/gpui/),
[GPUI repository](https://github.com/zed-industries/zed/tree/main/crates/gpui).
