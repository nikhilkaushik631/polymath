# Utilities validation receipt

## Scope

Recorded 9 December 2026 for the current egui source: **188 registered native
utilities**, with **200 shared positive cases covering 188 unique IDs**.
This receipt describes core, UI regression and scoped macOS native checks. It
does not establish a new DMG, Windows
installer, Android APK, physical-device acceptance or full inventory parity.

## Completed core run

From the Polymath checkout, with the existing shared Cargo cache and one Cargo
process at a time, reproduce the core run with:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked -p polymath-local-tools
```

The recorded run completed successfully: **90 unit tests and seven integration
tests passed; zero failed**. No doctests were defined. The local execution log is
`/tmp/polymath-utilities-188-confirmed.log` reconfirms the completed run after
final source adjustments. These temporary local logs are not archived CI
artifacts. The final quick check passed in
`/tmp/polymath-utilities-188-quick.log`; scoped `polymath-local-tools` Clippy with
`-D warnings` passed in `/tmp/polymath-utilities-188-clippy.log`. Existing app and
upstream warnings remain; this is not a warning-free whole-workspace claim.

| Suite | Tests passed | Scope |
| --- | ---: | --- |
| `src/lib.rs` unit suite | 90 | Module behavior, bounds, malformed input and new-batch fixtures |
| `catalogue_coverage` | 1 | Every registered ID has a shared fixture; no extra IDs |
| `data_catalogue` | 2 | Coverage and public-API behavior for 30 examples |
| `numbers_catalogue` | 2 | Coverage and public-API behavior for 48 examples |
| `text_security_catalogue` | 2 | Coverage and public-API behavior for 73 examples |

The shared case catalogues comprise [Text/Security](utilities-text-security.json)
(73), [Data](utilities-data.json) (30), [Calculators/Design](utilities-numbers.json)
(48), [Developer](utilities-developer.json) (12), [IP/random](utilities-network-random.json)
(8), [Statistics](utilities-statistics.json) (5), [Business](utilities-business.json)
(10), [Unicode presentation](utilities-text-extra.json) (9) and
[Mock data](utilities-mock-data.json) (5): nine catalogues in total. Some tools have
multiple cases. Random output uses structural/range assertions instead of fixed values.
The fixture status metadata is `core_passed`; this status does not include UI
or platform acceptance. Updating status metadata did not change test inputs,
parameters, expected values or nested expected status fields.

## Completed shared-UI regression run at 171 tools

At the earlier 171-tool milestone, the filtered egui suite passed: **14 tests passed, zero failed, 166 filtered
out**. The log is `/tmp/polymath-utilities-ui-retry.log`, a temporary local
receipt. The original run stopped nine tests at an unnamed category dropdown;
the retry passed after associating the visible **Category** label with the
control. Accessibility checks remained enabled.

The retry used the release dependency cache with a **QA-only package override
of `opt-level = 0` for Polymath**. It was an app-library test binary, not a
packaged release or a performance benchmark. Reproduce the filtered suite with
one Cargo process at a time:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked --release --lib utilities:: \
  --config 'profile.release.package.polymath.opt-level=0'
```

The 14 tests cover search and actual transformation output, accessible selectable
results, favorites, draft/session preservation, reset/import confirmation,
stale worker-result rejection, bounded Unicode previews, option/input limits,
rejected pastes and sensitive-copy routing. Layout regressions exercise light
and dark themes at 320×568, 360×640, 412×850 and 320×320, plus catalogue filtering
and scrolling at 320×200. They check controls remain reachable and phone actions
have 48-point targets. These are simulated egui viewport sizes, not Android
rendering or physical touch/trackpad tests.

Sensitive clipboard tests bypass the OS clipboard under `cfg(test)` and inspect
routing/completion state. Save completion is injected; no real picker, file
provider or native export is exercised. The lightweight fixture hosts Utilities
without opening document engines or checking the full application shell. These
tests sample representative forms; they do not manually inspect all 171 tool
layouts. Core acceptance separately exercises every registered tool's documented
example. The 17 subsequently registered forms were not all exercised in this
older harness run; representative native checks on the 188-tool build follow.

## Completed native checks on the 188-tool macOS build

The [tracked native receipt](utilities-native-receipt.json) records a passing
run of `tests/utilities_native.py` against the QA candidate. The original local
report is `artifacts/utilities-native/run-ozbi9j1l/report.json`; the receipt
records the binary hash and reproduction command. The build used cached release
dependencies with the QA-only Polymath `opt-level = 0` override; it was not a
new packaged release or performance benchmark.

Checks covered catalogue count, actual uppercase output, exact large JSON
integers, preserving a draft during parameter-only updates, raw UTM query
preservation, nearest-rank percentile boundaries, exact-cent bill splitting,
mock-data sequences and Unicode script exceptions. Eight top/result captures
at 320×640 and 412×850 in both themes, plus the percentile form, were visually
reviewed. These are macOS mobile-preview windows, not Android rendering, and
representative forms rather than all 188 layouts.

A real native copy returned the exact synthetic UUID and installed
`org.nspasteboard.ConcealedType` on the macOS pasteboard. This verifies the
sensitive-copy route and metadata, not whether every third-party clipboard
manager honors exclusion. The harness cleaned its owned synthetic clipboard
values while preserving unrelated clipboard content.

Whole-host `tests/native_smoke.py` also passed, covering routing among Reader,
Writer, Sheets and Slides, light/dark rendering, repeated workspace switches,
document editing/save/reopen and document/Utilities close guards. Its local log
is `/tmp/polymath-utilities-188-host-native.log`. These document flows are separate
from Utilities' system file-picker acceptance.

## Remaining platform checks

The Utilities native file-dialog check passed a real **Cancel** interaction.
Successful import and export remain pending: the automation's Go to Folder
interaction is being corrected, so no picker-path success is claimed yet.
Inspect every remaining tool form and test Android lifecycle/providers, IME,
TalkBack and physical touch scrolling before phone acceptance. Windows-specific
interaction and packaged DMG/Windows/APK acceptance remain pending. Follow the
[tracker](../TOOLS_PROGRESS.md) and [Utilities guide](../UTILITIES.md) for manual
steps, bounds and tool-specific options; record platform receipts separately
before claiming delivery.

## Earlier core milestones

The 171-tool run passed 74 unit tests and seven integration tests in
`/tmp/polymath-utilities-171-tests.log`, reconfirmed in
`/tmp/polymath-utilities-171-confirmed.log`. After registering ten business
calculators, the 181-tool run passed 79 unit tests and seven integration tests in
`/tmp/polymath-utilities-181-tests.log`. The current 188-tool core receipt above
supersedes those counts without extending the shared-UI or platform receipts.
