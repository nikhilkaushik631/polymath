# Next arithmetic batch: supplied-rate scenarios

**Registered source candidate, 11 December 2026.** Seven exact IDs from the
548-tool inventory are now wired into the source registry alongside the separate
request-tools batch (232 Utilities total). This batch adds no completed tools or
delivered installer features. Its core is `crates/local-tools/src/financial_math.rs`;
examples are in `utilities-financial-math.json`. All 11 focused financial tests
passed within the coordinator's 156-unit-test and seven-integration-test core
run. Host UI, native and package acceptance remain pending; the completed
202/548 baseline is unchanged.

## Contracts and placement

Use **Utilities → Calculators**, with named numeric fields, explicit timing and
frequency choices, selectable JSON results, and existing Run/Reset/Copy/Save
controls. Do not introduce an extra workspace or infer live financial data.

| Exact inventory ID | Distinct operation and supported contract |
| --- | --- |
| `simple-interest` | Noncompounding interest `principal × rate / 100 × years`; show interest and final balance. Fractional years allowed. |
| `compound-interest` | Initial principal compounded over whole years at Annual, Semiannual, Quarterly, Monthly, or Daily (365) frequency. Rate is nominal annual; no added cash flows. |
| `cagr-calculator` | Equivalent annual compound rate between two positive values, including declining values and fractional years. No intermediate cash flows. |
| `inflation-calculator` | Constant supplied annual inflation: show future equivalent cost and the future purchasing power of the original amount. Negative rates model deflation. |
| `rule-of-72` | Approximate doubling years `72 / percent`, the annual-compounding logarithmic result, and their signed difference. Explicitly label the approximation. |
| `savings-goal` | Solve monthly contribution for a target and term, accounting for current savings and start/end payment timing. Report projected balance and shortfall using the rounded contribution; zero contribution when existing funds suffice. |
| `sip-calculator` | Accumulate equal monthly contributions, no initial lump sum; show contributions, growth/loss and final balance. Explicit start/end timing. |

The seven operations have separate inputs and useful outputs; loan/EMI/mortgage
names are not counted as additional versions of the same calculation.

## Bounds and numerical behavior

Each option is at most 64 bytes; reject unknown keys/choices. Primary input must
be empty/whitespace and at most 64 bytes. Plain ASCII decimal notation only: no
exponents, separators, NaN or infinity. At most five named fields per tool.

- Money: 0–1 trillion currency units, at most two decimal places. CAGR starting
  and ending values must be at least 0.01.
- Rates: up to six decimals. Simple interest accepts 0–1000%; Rule of 72 accepts
  0.000001–1000%; compounding, inflation and monthly scenarios accept −99–1000%.
- Terms: whole months 1–1200; whole years 0–100 for compound/inflation; simple
  years 0–100 with two decimals; CAGR years 0.01–100 with two decimals.
- Computed displayed magnitudes must be finite and at most 1 trillion. Output
  is bounded to 16 KiB. Nonzero monthly scenarios also require finite intermediate
  growth/payment factors; reject such extremes explicitly. All-zero capital and
  contribution scenarios return zero even when the unused multiplier overflows.

Use IEEE-754 arithmetic, `ln_1p`/`exp_m1` near zero rates, and an explicit zero-rate
annuity limit. Round display only: currency two decimals, rates/years six.
Savings payment rounds to the nearest cent and can leave the explicitly reported
shortfall. The target-reached flag uses projected existing savings before
rounding; a zero payment estimate alone does not establish that the target is met.
The target-status flag uses exact integer comparison of supplied cents and rate
millionths across the whole monthly term, with no tolerance: compare
`current_cents × (1_200_000_000 + rate_millionths)^months` against
`target_cents × 1_200_000_000^months`. Two bounded radix-2^32 vectors need at most
1202 limbs each (under 10 KiB combined) at the 1200-month limit. This preserves
large exact equalities and distinguishes a one-cent or neighboring-rate shortfall.
It does not alter floating-point contribution or balance estimates.
Display formatting rounds the represented binary value to nearest, ties to even.
A decimal half-cent can round differently from exact Decimal arithmetic: principal
1.00, rate 0.5%, one year gives binary interest displayed as 0.01, whereas exact
Decimal half-even would give 0.00. The fixtures establish Decimal agreement only
for their specified inputs; they do not promise decimal-ledger rounding.
Tiny displayed results can round to zero. This is not bank-grade
ledger arithmetic or a prediction of actual returns. Formulas, assumptions and
rounding are included in every JSON result. No new dependency, I/O, rate lookup,
network request or process execution occurs in the core.

## Validation gates

The **37 full-result JSON goldens** cover all seven IDs with positive, zero,
negative-rate, fractional-term, maximum-input and payment-timing examples.
Expected numbers were generated independently using Python Decimal at 70-digit
precision; the monthly reference sums each cash flow individually. Eleven focused
Rust tests cover goldens, malformed/nonfinite/unknown input, domains and choices,
calculated overflow, independent cash-flow recurrence, savings rounding, defaults
and maximum terms. All-zero principal/payment scenarios remain zero even when
an unused multiplier would overflow. Additional cases cover zero estimates that
still miss a target and negative returns that erode an already reached target.
All 11 financial tests passed on 11 December 2026. The complete local-tools run
passed **156 unit tests and seven integration tests**, with no failures, using:

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline -p polymath-local-tools -- --test-threads=1
```

The coordinator's pipeline recorded exit 0 in 20.03 seconds; its current log is
`/tmp/polymath-232-check-1.log` and command results are in
`/tmp/polymath-232-results.json`. The coordinator owns the permanent archive and
receipt. These results do not establish host UI or native/package acceptance.

An independent read-only Python integer cross-check compared 137 bounded cases
(seed 232), including maximum terms/rates and 128 sampled cases, against Python's
arbitrary-precision powers. All 274 power products and 137 comparison results
matched. The largest observed vector had 1166 limbs, below the proved 1202-limb
bound; every multiply-plus-carry stayed below `u64::MAX`. This supplements the
executed Rust regressions and does not replace them.

The reference generator is checked in at
`tests/generate_financial_math_fixtures.py`. It uses Python standard-library
Decimal (70-digit precision, half-even output rounding), independent power/log
calculations and sums of individual payments. Only descriptive formulas and
assumption strings are copied from the Rust file; no Rust function is executed.

```sh
python3 tests/generate_financial_math_fixtures.py         # compare, no writes
python3 tests/generate_financial_math_fixtures.py --write # intentionally regenerate
```

The compare command reproduces all 37 complete goldens. This validates fixture
provenance, not Rust or host execution.

The coordinator has registered the module; run serially with the shared target cache:

```sh
CARGO_BUILD_JOBS=1 cargo test --offline --locked -p polymath-local-tools --lib financial_math::tests
```

Core validation has passed; registration remains source progress rather than
complete acceptance. Finish host bounds/forms and native workflow checks before
promoting the tools. Before
promotion, verify actual numeric editing, frequency/timing choices, negative
and zero rates, invalid-input recovery, overflow errors, independent draft
retention and complete selectable results. Check narrow/light/dark layouts and
native copy/save/reopen using synthetic examples. A host API catalogue pass does
not establish field editing, native interaction, security clearance or packaged
Mac/Android/Windows delivery.

### Combined Mac candidate checks — 11 December

The registered 232-tool candidate passed [45 UI tests / 464 form cases](utilities-232-ui-receipt.json), [364 host cases across all 232 tools](utilities-232-host-catalogue-receipt.json), and [quick verification plus the Mac debug build](utilities-232-host-build-receipt.json). These supersede earlier pending host-check notes above. Native button checks are in progress; no new installer or platform acceptance is claimed.
