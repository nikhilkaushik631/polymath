# Everyday and network utility batch

Status: implemented and core-tested, 9 December 2026. All eight IDs are registered
in the 198-tool source checkpoint. The combined run passed 106 unit tests and
seven integration tests across 223 shared cases. This batch contributes eight
[arithmetic examples](utilities-everyday-numbers.json) and nine
[IP/branch examples](utilities-network-extra.json). All eight forms passed
[scoped macOS native checks](utilities-198-native-receipt.json), alongside the XML
pair. Android/Windows interaction and package acceptance remain pending.

## Selection and implementation boundaries

All eight operations fit the existing input/options/worker/result workflow in
[`Utilities`](../UTILITIES.md). They need no new dependencies: standard-library
integer arithmetic and IP parsing, plus existing JSON serialization, suffice.
No operation resolves hosts, reads a repository, requests network resources,
executes generated text or infers tariffs, exchange rates or health guidance.

Existing [`network_random.rs`](../../crates/local-tools/src/network_random.rs)
provides bounded IP parsing and subnet arithmetic; the new network operations
have different outputs rather than another label for the existing subnet tool.
[`business.rs`](../../crates/local-tools/src/business.rs) demonstrates exact
fixed-decimal arithmetic and output rounding. Keep each new module self-contained
initially; share helpers only when the behavior and error contracts agree.

## Implemented contracts

| Inventory ID | Input and options | Result and positive example |
| --- | --- | --- |
| `ip-range-to-cidr` | No primary input. `start`, `end`: inclusive IPv4 or IPv6 addresses of the same family; start ≤ end. Reject scoped addresses and ports. | JSON family, decimal-string address count and smallest ascending disjoint CIDR cover. `192.0.2.1`–`192.0.2.6` → `192.0.2.1/32`, `192.0.2.2/31`, `192.0.2.4/31`, `192.0.2.6/32`. Do not enumerate addresses. |
| `cidr-splitter` | CIDR primary input; `prefix`: desired child prefix. Require canonical network input rather than silently discarding host bits; child prefix ≥ parent prefix. | JSON array of equal-sized child networks in address order. `192.0.2.0/24`, prefix `26` → four `/26` networks starting at `.0`, `.64`, `.128`, `.192`. Same prefix returns the original single network. |
| `ipv6-calculator` | One IPv6 address; no options. IPv4-mapped IPv6 stays IPv6; bare IPv4 and zone IDs are rejected. | JSON compressed and fully expanded forms, unsigned decimal and 32-digit hexadecimal values, reverse-DNS name and optional mapped IPv4. `::1` → expanded `0000:0000:0000:0000:0000:0000:0000:0001`, decimal `1`, hex `00000000000000000000000000000001`; reverse DNS is the 32 hex nibbles reversed with dots plus `.ip6.arpa`. This inspects address representation, not address ownership or routing. |
| `number-to-words` | Signed i64 decimal integer primary input. `style`: American / British; default American. ASCII digits with optional leading minus; no plus, separators, fractions or exponents. | Lowercase English short-scale words, hyphens for 21–99 nonmultiples of ten. `1001` → `one thousand one` (American), `one thousand and one` (British). British inserts “and” within hundreds and before a final sub-100 group when higher groups exist. Zero and negative zero produce `zero`; negative values begin `minus`. |
| `electricity-cost-calculator` | No primary input. `watts` (up to 3 decimals), `hours` per day (up to 4 decimals, 0–24), `days` integer, `price` per kWh (up to 4 decimals). | JSON energy in kWh to 6 decimals and total currency cost to 2 decimals. Watts `1500`, hours `2.5`, days `30`, price `0.20` → energy `112.500000`, cost `22.50`. Formula: watts × hours/day × days / 1000, then multiply by supplied price. Constant load/tariff only; excludes fixed charges. |
| `fuel-cost-calculator` | No primary input. `distance` in km (up to 3 decimals), `efficiency` (up to 3 decimals), `basis`: Litres per 100 km / Kilometres per litre, `price` per litre (up to 4 decimals). | JSON fuel litres to 6 decimals and total cost to 2 decimals. Distance `350`, efficiency `6.8` L/100 km, price `1.75` → fuel `23.800000`, cost `41.65`. Reciprocal basis divides km by km/L; do not confuse US/UK gallons or infer fuel economy. |
| `pace-calculator` | No primary input. `duration`: H:MM:SS with whole seconds; `distance`: positive decimal up to 3 places; `unit`: Kilometres / Miles. | JSON pace as H:MM:SS rounded to a whole second and speed per selected hour/unit to 4 decimals. `0:25:00`, distance `5`, Kilometres → pace `0:05:00`, speed `12.0000`. Computes descriptive arithmetic only; no training or health advice. |
| `git-branch-name` | ASCII title primary input; `prefix`: feature / fix / chore / docs / refactor / test / None, default feature. | Lowercase ASCII slug with runs of nonalphanumeric characters replaced by one hyphen, trimmed; optional prefix plus `/`. `Fix reader zoom!`, prefix fix → `fix/fix-reader-zoom`. Reject non-ASCII rather than silently transliterating, empty slug and names longer than 128 bytes. Confirm generated result obeys Git branch-name constraints; never create or rename a branch. |

## Bounds and fidelity

- Apply the shared 1 MiB combined input/options limit and 4 MiB output limit.
  Reject unknown options and malformed values before allocating results.
- Network ranges use checked `u128` arithmetic. IPv6 `/0` has exactly
  `340282366920938463463374607431768211456` addresses, which needs a decimal-string
  special case rather than an overflowing `u128`. The range cover needs at most
  256 blocks. Splitter output is capped at 4096 child networks; compute the
  count before allocation and handle shift-by-128 explicitly.
- Numeric inputs use integer fixed-decimal parsing. Do not convert currency
  amounts through floating point. Round half away from zero only at the final
  requested precision; calculate total cost from the exact unrounded energy or
  fuel fraction. Output amounts are decimal strings, not JSON floating numbers.
- Electricity: watts 0–1 billion, days 1–3660, tariff 0–1 million currency units
  per kWh. Fuel: distance 0–1 billion km, positive efficiency ≤1000 in either
  basis, tariff 0–1 million per litre. Pace: duration >0 and ≤9999:59:59;
  distance >0 and ≤1000000 selected units. Intermediate products fit checked
  `i128` under these caps; still reject arithmetic overflow explicitly.
- Number words use scales through quintillion and unsigned magnitude for
  `i64::MIN`; bound input to 64 bytes and output to 512 bytes. Preserve the
  original numeric input in the UI; words are a new result.
- Field labels must expose units. Keep tool descriptions to one or two product
  sentences. Parameter-only tools must not display an unused text editor.

## Acceptance plan

Each tool now has shared public-API fixtures plus negative and boundary unit
regressions. The core run passed; the platform checks below remain rollout gates. Run only one Cargo process at a time.

| Area | Required focused regressions |
| --- | --- |
| Range cover | Single address; full IPv4/IPv6 domain; upper endpoint at maximum; mixed families; reversed range; no gaps/overlap; reconstructed cardinality equals original range. Compare selected results with Python `ipaddress.summarize_address_range`. |
| CIDR splitter | `/0` with unchanged prefix; IPv4 `/32` and IPv6 `/128`; prefix beyond family width; host bits; exactly 4096 children versus 8192 rejection; first/last endpoints and count. |
| IPv6 representations | `::`, `::1`, maximum address, compressed equivalent spellings, embedded IPv4; exact reverse-nibble count and decimal value. No DNS resolution in tests. |
| Words | 0, −0, ±1, 19/20/21/99/100/101/1000/1001, grouped zeros, signed i64 extremes; British “and” placement; malformed/overflow inputs. |
| Electricity/fuel | Supplied examples; zero use/zero tariff; hours >24; zero efficiency; exact half-cent ties; calculation from unrounded physical quantity; maximum inputs; signs, commas, exponents and extra fractional digits rejected. Independent Python `Fraction`/`Decimal` oracle. |
| Pace | Whole-second rounding with carry into minutes/hours; equivalent kilometre/mile basis behavior; no inference/conversion hidden in the unit switch; malformed MM/SS and zero duration/distance; maximum values. |
| Branch name | Punctuation-only and empty titles; newlines collapse into hyphens; ASCII capitalization; Unicode rejected explicitly; leading/trailing punctuation; no `..`, `@{`, `.lock`, spaces or backslash in generated output; 128-byte boundary. |

After core passes, exercise representative forms at 320×640 and 412×850 in both
themes: search, option labels, Run/Reset, errors, selectable result and Copy/Save.
Keep the existing unsaved-work and import-cancellation guards. Validate Windows
and Android separately; a macOS preview is not physical-device acceptance.
Update counts, per-tool ledger rows and receipts only after root integration
and actual test execution. This receipt records source progress, not a new delivered installer or APK.
