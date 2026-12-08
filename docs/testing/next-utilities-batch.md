# Historical contract: developer and IP/random Utilities batch

Originally proposed on 9 December 2026 against [the progress ledger](../TOOLS_PROGRESS.md). **The 17 tools below are now implemented and registered within the current 171-tool catalogue; their shared core fixtures have passed.** This document preserves the initial design contract, not the exact final implementation. Final UI/native/platform acceptance remains pending.

Use the [Utilities guide](../UTILITIES.md), [developer fixtures](utilities-developer.json), [IP/random fixtures](utilities-network-random.json) and [validation receipt](utilities-validation.md) for current options, output contracts and executed checks. The implementation uses `std::net` for IP arithmetic; `ipnet` was not added. See the [structured-data proposal](structured-data-next-batch.md) for a later candidate batch.

## Original recommendation

The original recommendation was to implement **12 developer/text tools**, followed by **five bounded IP/random tools**. These provide distinct parsing, inspection, construction or sampling behavior through the existing text/options/result UI. They require no browser, network requests, document imports or new native windows. Keep IDs aligned with the ledger; do not count an alternate label or a reference page as another completed operation.

Cached source and matching workspace lock entries were found for `url 2.5.8`, `semver 1.0.28`, `unicode-normalization 0.1.26` and `ipnet 2.12.2`. The first three are now direct dependencies of `polymath-local-tools`; `ipnet` was not used. New dependency changes still require an offline lock/build check. Existing `serde_json`, `unicode-segmentation` and `getrandom` cover the remaining needs. Cache presence does not establish Android compilation or runtime acceptance.

## First 12: fields and acceptance contracts

The JSON results below specify complete values unless labeled as fields. Compare JSON structurally, and compare text exactly. All examples are synthetic.

| Inventory ID | Input and UI fields | Expected positive fixture |
| --- | --- | --- |
| `query-string-parser` | Query input; choice `plus`: **Form space / Literal plus**. Preserve ordered duplicate keys in an array of pairs. | Input `?tag=rust&tag=ui&note=hello+world&empty=` with Form space → `[["tag","rust"],["tag","ui"],["note","hello world"],["empty",""]]`. |
| `query-string-builder` | JSON array of string pairs; `space`: **Plus / Percent-20**; `prefix`: **None / ?**. Accept pairs rather than an object so repeated keys survive. | Input `[["tag","rust"],["tag","ui"],["note","hello world"]]`, Plus, None → `tag=rust&tag=ui&note=hello+world`. |
| `url-parser` | Absolute HTTP(S) URL input; no network action. Reject credentials in this first contract. | `https://example.com:8443/a%20b?x=1#part` → `{"scheme":"https","host":"example.com","port":8443,"path":"/a%20b","query":"x=1","fragment":"part"}`. Missing port/query/fragment are JSON null. |
| `utm-builder` | URL input; text fields `source`, `medium`, `campaign`, optional `term`, `content`; existing-value choice **Replace / Error**. | URL `https://example.com/read?lang=en#part`, source `newsletter`, medium `email`, campaign `winter sale` → `https://example.com/read?lang=en&utm_source=newsletter&utm_medium=email&utm_campaign=winter+sale#part`. |
| `utm-cleaner` | URL input; comparison **Exact lowercase / Ignore case**. Remove only decoded `utm_source`, `utm_medium`, `utm_campaign`, `utm_term`, `utm_content`; retain other raw query components and fragment. | `https://example.com/?x=a%20b&utm_source=email&x=2#part` → `https://example.com/?x=a%20b&x=2#part`. This must preserve `%20`, repeated `x`, ordering and unrelated keys. |
| `semver-parser` | Strict version input; no optional leading `v`. | `1.2.3-beta.2+build.7` → `{"major":1,"minor":2,"patch":3,"prerelease":"beta.2","build":"build.7"}`. |
| `semver-calculator` | Version input; operation **Bump major / Bump minor / Bump patch / Compare precedence**; other version field for comparison. Explain that bump clears prerelease/build metadata. | `1.2.3-beta.2+build.7`, Bump patch → `1.2.4`. Compare `1.2.3+one` with `1.2.3+two` → `equal` because build metadata does not affect precedence. |
| `chmod-calculator` | Permission input; format **Octal / Symbolic**. Output interpretation only; never chmod a file. Initially support ordinary nine permission bits, rejecting special bits explicitly. | Octal `754` → `{"octal":"754","symbolic":"rwxr-xr--","owner":"rwx","group":"r-x","other":"r--"}`; Symbolic `rw-r-----` → octal field `640`. |
| `conventional-commit` | Summary input; type choice, optional scope, breaking **No / Yes**, multiline body and footer fields. Generate text only; no Git commands. | Summary `preserve draft input`, type `fix`, scope `utilities`, breaking No, body/footer blank → `fix(utilities): preserve draft input`. Reject line breaks in summary, type or scope. |
| `code-point-converter` | Input; direction **Text to code points / Code points to text**. Tokens use `U+` plus 4–6 hexadecimal digits. | `A🌍` → `U+0041 U+1F30D`; reverse produces `A🌍`. Reject surrogate values, values above U+10FFFF and malformed tokens rather than replacing them. |
| `unicode-inspector` | Text input; no transformation of the original. Show grapheme and scalar counts, UTF-8 byte count, code points and NFC text. | `e` followed by U+0301 → `{"graphemes":1,"scalars":2,"utf8_bytes":3,"code_points":["U+0065","U+0301"],"nfc":"é"}`. Avoid claiming character-name lookup without a maintained name database. |
| `shuffle-lines` | Multiline input; ending policy **Preserve / LF**. Fisher–Yates with unbiased OS-random draws; preserve duplicate lines and empty entries under the documented line model. | `a\nb\na\n` has exactly three permitted outputs: `a\nb\na\n`, `a\na\nb\n`, `b\na\na\n`. Require the same multiset and final newline; a shuffled result may legitimately equal the input. |

URL helpers should use the cached parser for authority/scheme validation, while the cleaner retains untouched raw query slices. Never treat parsing as permission to resolve hosts or request URLs. Strictly validate percent escapes and decoded UTF-8 before form parsing: the convenience form decoder's lossy behavior is unsuitable for a fidelity-preserving tool. Document any intentional host/IDNA normalization separately from raw query preservation.

Use `semver::Version::cmp_precedence` for precedence comparisons: the crate's total ordering also compares build metadata. Checked arithmetic must reject overflow when bumping numeric components.

## Following five: additional useful operations

| Inventory ID | Input and UI fields | Expected positive fixture |
| --- | --- | --- |
| `ip-converter` | Input; direction **IPv4 to unsigned decimal / Unsigned decimal to IPv4**. Use `std::net`, no DNS. | `192.0.2.1` → `3221225985`; reverse produces `192.0.2.1`. Reject overflow and IPv6 in this IPv4-specific mode. |
| `subnet-calculator` | IPv4/IPv6 CIDR input; output summary only. Initial proposal: use cached `ipnet`; final implementation instead uses `std::net` arithmetic and does not enumerate addresses. | `192.0.2.129/25` → `{"family":"IPv4","network":"192.0.2.128/25","netmask":"255.255.255.128","first":"192.0.2.128","last":"192.0.2.255","address_count":"128"}`. First/last mean the entire range, not universally usable hosts. Counts are decimal strings so IPv6 /0 remains exact. |
| `random-picker` | Lines input; integer `count`; replacement **No / Yes**; duplicate policy **Distinct entries / Distinct values**. | `alpha\nbeta\ngamma`, count 3, no replacement → exactly these three entries in any order. Duplicate-entry policy must be tested with `a\na\nb`; never silently deduplicate. |
| `random-number` | No primary input; integer `minimum`, `maximum`, `count`; inclusive bounds. Limit signed values to i64 and use unbiased sampling with checked range arithmetic. | Minimum 7, maximum 7, count 3 → exactly `7\n7\n7`. Also test a non-degenerate range with an injected entropy fixture at the algorithm boundary. |
| `dice-roller` | No primary input; mode **Dice / Coin**, sides/count fields. Bound count and sum; use OS randomness. | Two six-sided dice → JSON with exactly two integer rolls in 1–6 and `total` equal to their sum. Deterministic algorithm fixture supplying accepted zero-valued samples → `{"rolls":[1,1],"total":2}`. The live UI must not promise fixed random rolls. |

Random acceptance uses exact structure, multiplicity and permitted outcomes, not a statistically fragile claim that every run differs. Do not expose a deterministic seed as an apparent secure-random mode. Reuse a small testable rejection-sampling primitive, not modulo reduction.

## Defer until the right integration exists

- **Remaining Security tools:** file hashing and file encryption require bounded file streaming, source preservation, cancellation and Android providers. RSA/SSH/key-pair tools need explicit export formats and secret lifecycle tests; cached `rsa` alone is insufficient. Passphrases need a licensed, versioned wordlist with demonstrated entropy. EXIF inspection/removal belongs with the image pipeline and exported-file verification.
- **Markdown/HTML:** Writer already depends on the local `craft-markdown` crate. Inspect that parser and fidelity first. Do not ship tag-stripping regexes or count Markdown viewers as complete editors. HTML preview needs a content-safety policy rather than arbitrary script execution.
- **JavaScript/CSS/SQL formatters and playgrounds:** require real parsers or isolated execution/rendering, not whitespace substitutions. Endpoint clients, browser information and keyboard testers need dedicated interaction contracts beyond this text form.
- **Alias-like/reference candidates:** postpone `fancy-text-generator`, `diff-checker`, generic command/reference cards and additional styled alphabets until their distinct behavior and accessible presentation are specified. Financial, health and calculator tools need their own formula/unit/rounding review.

## Completion gate for each addition

Add the registry entry, option defaults, limits, manual fixture and public-API assertions together. Existing input/output ceilings remain 1 MiB and 4 MiB; additionally cap decoded pairs, Unicode output rows and generated item counts before allocation. Require invalid-input and overflow tests, preserve exact integers, and reuse the reserved-JSON-key rejection where generic JSON values are necessary. Review 320×640/412×850 controls, reset/import preservation and copy/save behavior. Record executed receipts in the ledger only after tests pass; keep Mac previews, packaged builds and physical Android checks distinct.
