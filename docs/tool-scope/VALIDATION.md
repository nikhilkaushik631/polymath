# Tool scope verification

The 13 December 2026 choices remove **266 existing dedicated entries** and exclude
all **341 rejected inventory IDs** from future implementation. The ten Keep
choices are preserved; 197 pending choices do not authorize new development.

## Passed checks

- The production Rust predicate matches all 548 exported decisions and their SHA-256.
- The emitted Mac candidate passes **273 cases across 71 retained Utilities**.
- **440 Utilities open/run attempts** and **29 Image/Media opens** correctly reject
  removed IDs without replacing the current draft or selection.
- **12 component regressions** verify PDF, business, Image and Media scope,
  search, card availability and preservation of current work.
- **14 browser checks** cover all548 descriptions, imports/exports, persistence,
  the207 non-rejected cards, undo and narrow-screen layouts.
- Six harness tests, the offline app check, scoped formatting and whitespace checks pass.

See the [machine-readable validation](../testing/tool-scope-validation.json) and
[recorded runtime](../testing/tool-scope-receipts/runtime.json).

## Build and visual limits

The initial build stopped at the storage reserve. After old-cache cleanup, the
**0.9.5/build 73 development build completed** and the signed app/DMG were delivered.
The final binary repeats all 273 retained cases and 469 rejection checks. Document
save/reopen, LaTeX, window lifecycle and helper checks also pass. See the
[delivery receipt](../validation/macos-0.9.5.json). The APK is unchanged; optimized
release, complete UI acceptance and full security audit remain pending.

Native Utilities light/dark and Images/Media light views were inspected. The
capture sequence stopped on a screenshot timeout; the PDF image showed the
shared Reader landing page rather than the filtered task directory. Complete
visual/theme/keyboard acceptance remains pending. Historical UI suites that
assume rejected tools are available also need fixture updates; no full-suite pass
is claimed. Shared engines and existing document access are intentionally retained.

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
