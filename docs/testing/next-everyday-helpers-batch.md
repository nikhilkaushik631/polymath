# Next everyday helpers batch

**Registered source candidate, 11 December 2026.** Four inventory IDs are
registered through `crates/local-tools/src/everyday_helpers.rs` and the public
Utilities dispatcher. Source contains 236 Utilities; the accepted 202/548
baseline is unchanged. The fixture file `utilities-everyday-helpers.json`
contains 39 independent full-JSON goldens, now checked through public dispatch.
[Final integrated verification](utilities-236-integration-receipt.json) passed 167 core unit tests, nine integration tests and 67 focused Utilities UI tests. Eight new GPU form cases and 16 scoped visual captures passed, as did quick verification and the Mac debug build. Native/export/package acceptance remains separate.
The earlier [isolated candidate receipt](everyday-helpers-candidate-receipt.json)
records the pre-registration stage, not the current registered state.

## Contracts and placement

Use the existing Utilities → Calculators category and Run/Reset/Copy/Save flow.
All four tools use labelled fields with empty primary input. No new workspace,
network calls, dependencies, automatic current date, live rates or files.

| Inventory ID | Fields and complete supported workflow |
| --- | --- |
| `age-calculator` | Birth date, explicit as-of date and February 28/March 1 policy for leap-day birthdays. Show completed birthday years, anniversary-anchored months and residual days, total days and completed weeks. Gregorian years 0001–9999; birth must not follow as-of. No time-of-day, timezone or legal-age interpretation. |
| `amount-in-words` | Exact amount, International/Indian numbering, INR/USD/GBP/EUR currency labels. Render English major and minor units, including zero, singular/plural, hyphenated tens and trailing “only”. International short scale uses thousand/million/billion; Indian uses thousand/lakh/crore, allowing a multi-word crore group. No currency conversion or bank-specific cheque-format claim. |
| `time-calculator` | Operation, first and second H:MM:SS values, Same day/Next occurrence clock-difference rule. Clock difference returns signed end−start; Next occurrence wraps only when end is earlier (equal means zero). Shift clock takes a clock plus signed duration and reports new clock/day offset. Add/Subtract durations uses signed seconds; subtraction is first−second. No dates, timezones, DST or leap seconds. |
| `vat-calculator` | Amount, supplied tax percentage, Exclusive (net)/Inclusive (gross). Show net, tax and gross. Exact scaled integer arithmetic; calculate tax once and round half up to cents. Always preserve `net + tax = gross`. No inferred jurisdiction, rate, exemption, compound tax or multi-line invoice rounding. |

These are distinct workflows. Existing `number-to-words` supports signed integers
and American/British wording but not cents, currency or Indian grouping.
Existing `duration-calculator` already adds/subtracts durations; this new entry
also supplies clock difference, explicit overnight interpretation and clock
shifting. Existing date difference is elapsed days, not calendar age. Existing
discount/tip calculators do not extract tax from inclusive amounts.

## Bounds and numerical rules

- Options are at most 128 bytes each; only declared keys and choices are accepted.
  At most four fields. Primary input must be whitespace/empty and at most 1 KiB.
  JSON output is capped at 8 KiB; fixed input bounds keep intermediate output small.
- Money: 0–999,999,999,999.99, at most two decimals. Percent: 0–1000, at most four
  decimals. Digits and optional decimal point only: reject signs, grouping,
  exponents, NaN, excess fractional digits and overflow. No silent input rounding.
- Exclusive tax: `round_half_up(net_cents × rate_units / 1_000_000)`.
  Inclusive tax: `round_half_up(gross_cents × rate_units / (1_000_000 + rate_units))`.
  Inclusive net is gross minus rounded tax, not an independently rounded quotient.
  Results can exceed the input cap: maximum gross is 10,999,999,999,999.89 at 1000%.
  Products are below 10²¹ in `u128`; no floating-point arithmetic is used.
- Age: find the last anniversary under the selected leap rule. Add the largest
  number of months from 0 through 11 that does not pass as-of, clamping the
  anniversary day to each destination month's end. The remainder is actual
  elapsed days, not 30-day months; it can be 31 near a leap-day anniversary.
  Calendar dates are date-only and the elapsed interval excludes its ending date.
- Clock hours are 0–23; signed duration hours are 0–999999. Minutes and seconds
  need two digits in 00–59. Leading minus is accepted only on durations; plus is
  rejected. Each duration is at most 3,599,999,999 seconds in magnitude; sums and
  differences fit `i64`. Euclidean division preserves negative clock rollover.

## Verification plan

The eleven focused Rust module tests passed through a test-only path inclusion.
They cover leap birthdays,
century/non-century leap rules, month-end clamping and a 31-day residual interval,
full date bounds, Indian and
international currency phrases, invalid decimals, clock rollover/equality,
negative/multiple-day shifts, maximum signed durations, half-cent tax ties,
and tiny inclusive-tax rounding across the odd-denominator boundary at 0.0001%,
unknown options and bounded valid defaults. The tax test also checks 3,012
net/tax/gross conservation combinations without external resources.

The 39 full-JSON goldens were generated independently using Python
`datetime`/`calendar` (9 age cases), manually reviewed English phrases (10 cheque
cases), integer seconds and `divmod` (10 time cases), and Python `Decimal` at
60-digit precision with `ROUND_HALF_UP` (10 tax cases). They do not use Rust
outputs or a binary under test. The reproducible independent generator is
`tests/generate_everyday_helpers_fixtures.py`; its default compare-only run passed
for all 39 goldens. Isolated Rust-to-golden comparison also passed for all 39 full
JSON values, including output extension and 8 KiB output bound. Fixture metadata records registration as a source candidate; it does not claim
native or packaged acceptance.

```sh
python3 tests/generate_everyday_helpers_fixtures.py
# Deliberate regeneration only:
python3 tests/generate_everyday_helpers_fixtures.py --write
```

The extra two edge regressions are Rust-only, keeping the fixture count at 39.
The leap example is 2000-02-29 through 2024-02-28 under the February 28 policy:
23 years, 11 months and 31 actual days. Inclusive 0.0001% tax on 5000.00 is
0.00; on 5000.01 it is 0.01. These are adjacent sides of a half-cent boundary,
not an approximate comparison.

## Registered verification and remaining acceptance

The earlier isolated run passed 13 tests before registration, as recorded in
[its receipt](everyday-helpers-candidate-receipt.json). The former candidate test
was replaced by `crates/local-tools/tests/everyday_helpers_catalogue.rs` during
registration: it now checks the public dispatcher, exact four-ID membership,
236 total IDs, declared fields, 39 distinct requests and full expected JSON.
The eleven module tests run once in the core unit suite.

```sh
CARGO_BUILD_JOBS=1 cargo test --locked --offline -p polymath-local-tools
```

1. The registered core suite passed 167 unit and nine integration tests, including
   every independent golden. The disk guard requires 6 GiB before a build and
   stops below 4.5 GiB; no guard triggered during this batch.
2. Shared forms use named defaults, operation-specific time labels and a clock
   rule shown only for Clock difference. Hidden values remain drafted. Both layout
   profiles passed eight final captures. Amount in Words displays the phrase prominently and Copy words preserves the full JSON result and unsaved state.
3. Native Mac acceptance is pending: open each card, edit one field, Run, inspect
   output, test an invalid value, Reset, and save/reopen JSON in scratch data.
   Rejected oversized/unknown updates must preserve previous drafts and results.
   Accepted edits invalidate old output; invalid arithmetic must show an error.
4. Package acceptance and Android remain separate future checks; no APK claims
   follow from these Mac source and core tests.

New code uses standard Rust and the existing JSON dependency. No bundled assets,
private documents, external licences or model downloads are added. Builds reuse
the shared cache and run sequentially; source registration does not promote the
202/548 accepted baseline.
