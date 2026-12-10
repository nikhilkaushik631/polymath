# Next Business batch: rates, revenue and pay

**Source integrated; host/native acceptance pending, 10 December 2026.** Seven
independent Rust calculators in `crates/local-tools/src/business_metrics.rs`.
Eight focused core tests and 25 golden fixtures passed; see the
[core receipt](business-metrics-core-receipt.json). This adds no completed or
delivered tools. The exact IDs
below occur in the 548-row source inventory and are absent from the preceding
212-tool registry. These are explicit Polymath contracts, not verified parity
with every upstream option.

## Contracts

All inputs use named fields; no primary text is needed. Results are JSON with
explicit formulas, rounding and assumptions. One supplied currency/measurement
period applies throughout; no tax, exchange-rate, investment-return or market-rate
lookup occurs.

| Inventory ID | Inputs and result |
| --- | --- |
| `conversion-rate` | `converted` unique converted visitors / `visitors` unique visitors. Return ratio and percent; count each converted visitor once, require converted ≤ visitors and visitors > 0. |
| `ctr-calculator` | Counted `clicks` / `impressions`; return clicks per impression and CTR percent. Impressions must be positive. Repeated clicks can yield more than 100%; explicitly distinguish this from a unique-user probability. |
| `revenue-calculator` | `price` × whole `units` gives gross revenue. Zero units are valid; profit, discounts, returns and taxes are outside this calculation. |
| `roas-calculator` | Attributed `revenue` / positive ad `spend`; return a revenue multiple and percent. This does not subtract costs. Zero revenue gives zero ROAS. |
| `roi-calculator` | (`value` including returned principal − positive initial `cost`) / cost. Return net gain and signed ratio/percent. Zero final value gives −100%; no annualization or unentered cash flows. |
| `salary-calculator` | `amount`, `basis` Hourly/Annual, paid `hours` per week and `weeks` per year. Derive hourly, weekly, monthly and annual gross pay independently from the exact original fraction. Weekly divides by supplied paid weeks; monthly divides annual by 12. No overtime premium or deductions. |
| `freelance-rate-calculator` | Annual before-tax `income` target + `costs`, divided by working `hours` × `weeks` × `billable` percent / 100. Round the required hourly rate upward to a cent so the supplied target is covered. Also show exact-capacity billable hours and annual revenue at that rounded rate. This is a scenario, not a market-rate recommendation. |

## Bounds and validation

Follow existing Business exact-decimal conventions: checked `i128` arithmetic,
ASCII digits, no signs/separators/exponents, surrounding whitespace allowed.
Money accepts two decimal places up to 1,000,000,000,000 per input. Whole counts
are 0–1,000,000,000,000. Weekly hours are positive, at most 168, with two decimals;
yearly weeks are whole 1–52. Billable percentage is positive through 100 with two
decimals. Reject unknown options/modes and any field over 64 bytes; primary input
must be empty/whitespace and at most 64 bytes. There are at most five fields.

Amounts display two decimals, percentages four, ratios and annual billable hours
six. Use half-away-from-zero display rounding; freelance hourly rates instead
round upward to cents. Do not derive one result from another rounded result.
Explicitly reject zero denominators. The smallest supported billable capacity is
0.000001 hour/year and remains visible. Results are bounded to 16 KiB. No new
libraries, processes, files or network access are used by the core.

## Tests and native acceptance plan

`utilities-business-metrics.json` contains **25 complete JSON golden cases** for
all seven IDs, generated with an independent exact rational reference. Examples
include conversion 1/3, CTR 150%, 1 trillion × 1 trillion revenue, ROAS 1/3,
negative ROI rounding ties, fractional-hour salary and freelance cent ceilings.
Eight focused Rust tests cover those fixtures, invalid/nonfinite forms, input
limits, zero denominators, maximum schedules, unrounded salary derivation and the
invariant that a freelance rate covers its target while one lower cent does not.

Production source now registers all seven under **Utilities → Business** with
numeric fields and units, the labeled Hourly/Annual choice, selectable JSON
results, and existing Run/Reset/Copy/Save actions. Formula and assumptions remain
in each result. Host option fields are bounded to 64 bytes; unexpected primary
text or oversized replacements are rejected before changing a draft. Two focused
host regressions cover transactional bounds, defaults and independent drafts;
these host tests have not yet run.

The shared catalogue loader and Rust coverage check now expect **219 registered
IDs / 300 cases / 15 catalogues**. Python schema-only validation passes; this is
source coverage, not a passed 219-tool candidate run. The prior 212-tool receipt
remains scoped to its own binary.

Native acceptance
must exercise real numeric editing, changing salary basis, invalid input/error
recovery, result scrolling and copy/save without replacing other drafts. Check
light/dark and narrow Mac layouts; API-filled Run checks alone do not establish
field editing. Keep Android/Windows and final DMG acceptance separate. Count
seven calculators, not ratio/percent outputs or conversion modes as extra tools.
