# Local HTML presentation validation

Status: **25 focused HTML tests passed, including the actual End Show button
kittest; full native acceptance remains pending**. The [current receipt](html-219-focused-receipt.json)
records the executable, source and log hashes. Screenshot review is incomplete.
This document does not claim a delivered DMG or visual acceptance.

The [license collection receipt](html-license-collection-receipt.json) now records
its output directory and hashes, including HTML and system-font notices. The
required Mac collection passed after retrieving eleven crates' upstream notices
at five exact source revisions. The notices and their Apple SDK qualification
are preserved verbatim; this does not claim a complete package audit or legal
clearance. Non-Mac `r-efi` remains separately recorded.

The current host source registers 219 Utilities tools; 134 core and seven
integration tests passed. Its [host UI rerun](utilities-219-ui-receipt.json) also
passed 36 tests, including 438 form cases across 219 IDs. Earlier font failures
for bold text, emoji, upside-down text and whitespace output remain recorded as
historical runs; the successful rerun supersedes their pending result. These
Utilities checks do not establish HTML rendering or native acceptance.

## Run the native regression

Use an already-built Mac candidate outside `/Applications`, with existing macOS
input and screen-capture permission. The script does not build Polymath or
helpers, change privacy settings, or open private presentation assets.

```sh
python3 tests/html_presentation_native.py \
  --binary dist/Polymath-verify.app/Contents/MacOS/Polymath \
  --output artifacts/html-presentation-native
```

Existing `artifacts/mobile-shell-native/mobile-native-helper` and `activate-owned`
executables are required; override with `--helper` and `--activation-helper`.
The latter is compiled from `tests/native_activate_owned.swift` and raises/resizes
only the exact test-owned window, recording actual dimensions. The
owned candidate uses authenticated loopback control, isolated application data
and disabled preferences. Cleanup targets its process and verified endpoint only.
Normal application launches remain server-free.

## Fixtures and rendered assertions

Six synthetic HTML inputs and two linked assets cover these cases:

- **Template deck:** three template slides retain DOM order.
- **Reveal deck:** vertical sections flatten into three navigable pages.
- **Packed JSON:** authoritative slide order replaces stale source markup;
  embedded CSS and PNG load without adjacent asset files; saved text and a
  translation matrix appear in the rendered slide.
- **Small 4:3 SVG:** all four corner labels remain visible. Native OCR geometry
  checks that the page fills the reading area and retains its proportions.
- **Global CSS and variables:** imported `body`, `.reveal` and `.slides` rules
  cannot hide or shrink the outer viewer. A `:root` variable produces a visible
  text marker inside the document.
- **Long HTML document:** real wheel events reveal a bottom marker initially
  outside the viewport. After Present, Cmd+Up scrolls back without an extra
  canvas click, verifying native keyboard focus.

Template and Reveal flows exercise explicit **Preview HTML**, Next/Previous,
webview-focused arrow keys, **Present**, Escape, **End Show**, and **Source**.
Both exit actions must restore Reader chrome without quitting. CSS-generated
markers, changed slide text and translated label coordinates supplement state
assertions; passing `app.html.inspect` alone is insufficient.

## Evidence and required review

The initial window is requested at **1100 × 760 macOS points**, retaining the
app's 125% scale. `report.json` records actual window bounds and capture pixel
sizes, fixture counts/bytes, executable/helper/harness hashes, before/after file
hashes, checks, screenshots and artifact bytes. All eight fixture files must
remain unchanged.

The report's `visualReview.status` remains **pending** until a person or agent
inspects the listed screenshots. Review the embedded and linked PNG checker,
full SVG border, centering, aspect ratio, typography, variable styling, document
scrolling and restored chrome. OCR geometry provides evidence but does not
establish complete visual quality. Record actual native results and screenshot
review after running the candidate.

## Bounds and limitations

The harness reuses helper binaries and creates no executable or build tree.
Polling overwrites named screenshots. Checks stop the run above **128 MiB of
screenshots** or **180 MiB total artifacts**; these are checks between actions,
not filesystem quotas. The default wall-time limit is **360 seconds**;
`--timeout` accepts 60–600 seconds.

The adapter bounds source HTML at 16 MiB, prepared output at 64 MiB, slides at
500 and nesting at 128 levels. Local assets are bounded at 64 MiB each, 128 MiB
total and 512 entries; individual byte-range responses are capped at 8 MiB.
Separate Rust tests exercise malformed inputs and resource limits.

Imported JavaScript remains disabled. Packed JSON coverage is declarative;
application-specific behavior, arbitrary HTML/CSS fidelity, media playback,
multiple displays and Android/Windows acceptance remain outside this harness.
Fixtures contain no external URLs. This functional test neither captures network
traffic nor proves OS-level network isolation or security-audit clearance.

## Current candidate evidence (10 December 2026)

The debug candidate `1ef39c2c9c77419966c460617b3456546337113dc944ecc73c5d3c9844ec5af4`
passed the [focused host tests](design-host-regressions-receipt.json). Native run
`artifacts/html-presentation-native/run-ujdi19jm/report.json` passed the synthetic
Folio source-first preview, linked CSS/image checks, previous/next, native arrows
and Escape restoring Reader. Its second presentation did not exit after the
posted End Show click; this remains unverified. Later runs were refused because
Terminal overlapped the owned test window; no input was posted to that other app.
The harness now waits for stable toolbar geometry and records click positions
and refusal reasons. These failed runs do not establish the remaining Reveal,
packed, SVG, isolation or document-scroll checks, nor a usable final installer.

## Latest native investigation

The 212-tool candidate also passed the Folio navigation and Escape sequence in
`artifacts/html-presentation-native/run-9m_vllyk/report.json`, but its End Show
click still failed. The captured fullscreen window has padding; the harness now
requires a unique enabled Accessibility button match for End Show and records
bounded, read-only AX geometry plus pre-click host geometry. It fails explicitly
when a trustworthy match is unavailable; there is no OCR-coordinate fallback
for this action. The opt-in control bridge exposes the host UI-pass counter,
viewport state, pointer and current End Show rectangle for diagnosis. The cached
rectangle is cleared each UI pass so it cannot describe a vanished control.
Neither change establishes a passing exit check.

The newly wired
`html_presentation_ui::end_show_tests::clicking_end_show_restores_prior_fullscreen_and_keeps_the_preview_open`
kittest clicks the actual Present and End Show controls. It checks both a
previously windowed and previously fullscreen state, retained document/preview,
restored controls, and absence of close/minimize commands. **It passed in the
25-test HTML suite**. This isolated egui accessibility action still requires the
native exit rerun with real WindowServer input and WKWebView focus.

The desktop launcher now scopes eframe window state to `POLYMATH_DATA_DIR`
and disables window persistence under `POLYMATH_NO_PREFS`. This prevents a
fresh native test from loading the normal app's saved fullscreen state. These
source changes require a rebuilt candidate and rerun. Normal app launches keep
their existing persistence behavior.

### 11 December owned-window guard stop

The dashboard candidate (`2fa09dc6664cee45cdc81e6c62c8c90fbeb65ad0690e09371a1f78865c38f9c0`) passed source-first opening, local CSS preview, next/previous/arrow navigation and presentation entry. The native harness then refused further input because its activation helper could no longer identify the exact owned Reader window. See `artifacts/html-presentation-native/run-_0bnucxf/report.json`. This run does not establish Escape or End Show acceptance; it did not exercise the new End Show geometry fallback.
