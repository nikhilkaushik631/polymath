# Tool scope verification

The 13 December 2026 choices remove **266 existing dedicated entries** and exclude
all **341 rejected inventory IDs** from future implementation. The ten Keep
choices are preserved; 197 pending choices do not authorize new development.

## Current Utilities verification

Four additional duplicate shortcuts are consolidated separately from manual
choices, leaving **67 Utilities**. Their algorithms remain in the shared core;
old entry points refuse execution, search aliases find the canonical tools and
saved favorites/recent entries migrate without duplicates. The original-module
audit found no further complete equivalent among retained Utilities.

The final signed **0.9.6/build74** app and DMG were delivered on
**14 December 2026**. Verification passed:

- **273 runtime cases across 67 retained Utilities**.
- **477 rejected-route checks**: 440 manually rejected Utilities open/run attempts,
  eight consolidated shortcut attempts and 29 Image/Media opens.
- Six redesign Rust tests, three scope tests and nine Python harness tests.
- 18 native captures, including 11 independently reviewed images, covering the
  library/workbench, bounded sidebar/menu widths, Escape and the JSON workflow.
  Category scrolling is independent, workspace links remain fixed and
  short-window menus stay bounded. Native document checks also passed.
- Installed-app signature and normal-launch verification, with no TCP listener.

The app is installed and running at `/Applications/Polymath.app`; the canonical
`../../installers/Polymath.dmg` was replaced after verification. All **1,353 mounted
files match**. The [delivery receipt](../validation/macos-0.9.6.json) records hashes
and a 2.25 MB evidence folder. Old app/DMG copies, test binaries and loose
executables were removed; 7.645 GB was free at delivery.

Development-profile builds are unoptimized. Optimized release, comprehensive UI
acceptance and full security audit remain pending; existing upstream license
coverage gaps are unchanged. The Android APK is unchanged. Functional checks do
not provide security clearance.

## Historical manual-selection verification

The following evidence belongs to the earlier 0.9.5 snapshot, before the four
Utilities consolidations:

- The production Rust predicate matched all 548 exported decisions and their SHA-256.
- The emitted candidate passed 273 cases across 71 retained Utilities.
- 440 Utilities open/run attempts and 29 Image/Media opens correctly rejected
  removed IDs without replacing the current draft or selection: 469 checks total.
- 12 component regressions verified PDF, business, Image and Media scope,
  search, card availability and preservation of current work.
- 14 browser checks covered all 548 descriptions, imports/exports, persistence,
  the 207 non-rejected cards, undo and narrow-screen layouts.
- Six harness tests, the offline app check, scoped formatting and whitespace checks passed.

See the [historical machine-readable validation](../testing/tool-scope-validation.json),
[recorded runtime](../testing/tool-scope-receipts/runtime.json) and
[0.9.5 delivery receipt](../validation/macos-0.9.5.json).

The initial build stopped at the storage reserve. After old-cache cleanup, the
0.9.5/build73 development build completed and its signed app/DMG were delivered.
Document save/reopen, LaTeX, window lifecycle and helper checks also passed.
That native capture sequence stopped on a screenshot timeout; its PDF capture
showed the shared Reader landing page rather than the filtered task directory.
Those limitations belong to that recorded sequence, not a full-suite pass.
Historical UI suites that assume rejected tools are available still need fixture
updates. Shared engines and existing document access are intentionally retained.

Temporary test binaries, interrupted strip output and superseded candidate/runtime
artifacts were retired. The verified candidate was moved into Applications without an extra bundle
copy. Obsolete cached libraries were pruned while preserving the current dependency
graph and user documents. Native QA now cleans its private data after helpers exit.

## Repeat checks

Run one compiler at a time and keep the storage reserve:

```sh
cargo test --locked --offline -p polymath-local-tools --lib tool_scope::
python3 tests/tool_scope_component.py --with-pdf
python3 tests/utilities_scope_harness_test.py
python3 tests/utilities_catalogue_smoke.py --validate-only
python3 tests/utilities_catalogue_smoke.py --binary /absolute/path/to/candidate
node web/tool-review/verify-browser.mjs LOCAL_CHROME_DEBUG_PORT artifacts/tool-review
```

The component runner uses exact cached dependency fingerprints, guards free space,
and deletes its own test executables. Browser checks use an isolated context and
do not alter the user's saved decisions.
