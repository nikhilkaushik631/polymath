# Identifier, pattern and time tools: behavior contract

Prepared 12 December 2026 for `nanoid-generator`, `regex-library` and
`timestamp-converter`. The starting registry remains **256 Utilities**, with
**202/548 accepted**. This document defines scope; it is not implementation,
platform, installer or acceptance evidence.

## Evidence and independence

The [source manifest](developer-ids-time-sources.json) records the frozen
inventory, all 16 pattern entries and observed controls. Three fresh isolated
background pages were exercised with synthetic input. Copy writes and download
anchors were intercepted inside those pages; no real clipboard or download was
used. Browser source, visual design and explanatory prose were not copied.
Static marketing descriptions understate these tools' actual hydrated scope.

The native design must use Polymath components and original explanations.
Reference bugs are documented below rather than treated as requirements.
Original fixtures must precede comparison with Rust output.

## Nano ID and UUID workspace

The [reference](https://jellykit.site/tools/nanoid-generator/) contains three
generator modes, not just Nano ID:

| Control | Observed default and scope |
| --- | --- |
| Mode | Nano ID; UUID v4 random; UUID v7 timestamp-based |
| Nano length | 21; number field declares 4–64, integer step |
| Count | 10; number field declares 1–10,000 |
| UUID formatting | Uppercase off; hyphens on; braces off |
| Generate | Initial generation, option changes and Regenerate |
| Results | Readonly newline-separated IDs; Copy all; text export |
| Inspector | Independent UUID input, visible in every generator mode |

Copy all has no trailing newline; all observed text exports add one. Names are
`nanoids.txt`, `uuids-v4.txt` and `uuids-v7.txt`. Keep Copy and Save explicit. Native Generate
may replace automatic regeneration to avoid surprising changes to copied IDs;
clear or mark stale output when generation options change. Inspection must not
consume entropy or regenerate unrelated IDs.

The default Nano alphabet has 64 URL-safe symbols: ASCII letters, digits, `_`
and `-`. Use operating-system entropy with uniform sampling and report entropy
failure. Shorter identifiers increase collision probability; do not promise
uniqueness. The [Nano ID documentation](https://github.com/ai/nanoid) describes
the security and alphabet expectations. Marketing mentions custom alphabets,
but the hydrated reference exposes no custom-alphabet field. Track that
advertised-but-unobserved capability explicitly; do not claim it was verified.

Use strict native integer bounds of length 4–64 and count 1–10,000. Reference
length 3 and 65 work despite the declared range, fractional values truncate,
and out-of-range counts clamp; native errors should explain bounds instead.
No silent truncation or partial generation. Enforce the shared output budget.

UUID generation and inspection follow [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562.html).
Generate valid v4/v7 version and variant bits; v7 uses a captured Unix-millisecond
reference and fresh random remaining bits. Do not imply a strict order among IDs
generated within the same millisecond without a monotonic scheme.

Inspector accepts canonical hyphenated hex, outer whitespace, case variation
and braces around a canonical UUID. The reference rejects compact 32-digit hex.
Display validity, version, variant and canonical form; show timestamps for v1
and v7. v6 timestamp decoding is a useful native extension. Preserve distinctions
between NCS, RFC, Microsoft and reserved variants. Recognize all-zero Nil and
all-one Max correctly: the reference calls Max v15 and incorrectly calls any
version-zero value Nil. Invalid input is an inspector result, not an RNG failure.

Proposed core parameters: `action=Generate|Inspect`, `mode=Nano ID|UUID v4|UUID v7`,
`length`, `count`, `uppercase`, `hyphens`, `braces`, and explicit `reference` for
v7. Input supplies the inspected UUID only for Inspect. The host captures a
reference on Generate and keeps inspector and generator drafts separate.

## Regex library and tester

The [reference](https://jellykit.site/tools/regex-library/) is a full ECMAScript
tester with a library. A static list or Rust-only regex subset is insufficient.
All **16 entries** in the manifest must remain available: email, URL, international
phone, ISO date, 24-hour time, IPv4, hex color, UUID, slug, strong password,
hashtag, duplicate words, trailing whitespace, HTML tag, semantic version and
credit-card-shaped digits. These are matching patterns, not semantic validators:
date matching does not establish a real calendar date, card matching does not
establish a checksum/payment card, and HTML matching does not parse HTML.

Pattern input defaults to `([\w.]+)@([\w.]+\.\w+)`, with only `g` selected.
Expose `g`, `i`, `m`, `s`, `u`, `y` controls, a test-text editor, explicit Test,
Copy regex literal, Open text file and Clear. Clear affects the test text, not
the pattern. The reference file input has no MIME filter; a synthetic UTF-8
`.bin` imports successfully. Native import must bound input and report invalid
UTF-8 rather than silently changing bytes.

Replace is initially off. Enabling it reveals a replacement input (reference
default `<$1 at $2>`), readonly result and Copy result. Empty replacement means
deletion and must be distinguishable from replacement disabled. Use ECMAScript
replacement semantics, including numbered/named groups, `$$`, `$&`, prefix and
suffix substitutions. Avoid silently applying Rust replacement syntax.

Display complete matches with zero-based, end-exclusive **UTF-16** offsets,
numbered/named captures and empty matches. Unicode mode changes surrogate-pair
matching; do not label byte offsets as reference offsets. The reference enables
capture indices internally and shows at most **5,000 matches**, with an explicit
`5000+` indication. Native limits must likewise report truncation. Empty patterns
show an empty-input state; malformed patterns show a syntax error. Zero-length
global iteration must advance correctly, including Unicode mode.

Library selection in the reference replaces pattern, flags and example text,
and turns Replace off. Polymath should use original examples, with a clear action
before replacing user text and preserved drafts. Search/filtering is a native
extension: no library search/category control was observed. Provide an original
cheatsheet for classes, quantifiers, anchors, boundaries, groups, lookarounds and
replacement references. Do not remove lookbehind/backreference entries to fit
an implementation library.

The chosen implementation foundation is cached Boa's actual JavaScript regex
engine in an isolated, bounded worker with a three-second timeout, coordinated
by Rust. User pattern/text/replacement must be passed as data, never interpolated
as executable code; no host bindings, file/network access or arbitrary scripts.
Confirm Boa covers every recorded pattern and flag before claiming parity.
The [language reference](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/RegExp)
defines flags and matching semantics. Copy a syntactically valid regex literal:
the reference incorrectly copies pattern `a/b` as `/a/b/gi` without escaping.

Proposed core actions are Browse and Test. Browse returns original metadata from
the static catalogue without launching a worker. Test takes text input plus
pattern, flags, replacement-enabled and replacement options. Native per-result
Copy should copy the intended value rather than raw internal JSON. No download
button was observed, but native Save result is a useful explicit extension.

## Timestamp conversion

The [reference](https://jellykit.site/tools/timestamp-converter/) contains forward
and reverse conversion, a live current Unix clock, per-field Copy and ordered
timezone cards. Preserve the full workflow.

Forward input accepts a timestamp, ISO date/time or case-insensitive `now`.
Unit choices are Auto, seconds, milliseconds, microseconds and nanoseconds.
Auto uses absolute magnitude: below `10^11` seconds; from `10^11` milliseconds;
from `10^14` microseconds; from `10^17` nanoseconds. Show the interpreted unit and
allow explicit override. Initial input is current seconds; the separate clock
ticks without continually replacing that input. Now explicitly refreshes input.

Expose seconds, milliseconds, ISO UTC, local time, RFC 2822, relative time, and
local day-of-year/ISO week, each with Copy. Native exact microsecond/nanosecond
outputs and ISO week-year are useful extensions. Use integer/decimal arithmetic,
never floating-point epoch conversion. Negative whole-unit outputs floor:
`-0.5` seconds gives whole seconds `-1`, milliseconds `-500`.

Reference precision stops at milliseconds; native parsing and output should
retain up to nine fractional digits. Reject greater precision unless it is
exactly representable without discarded nonzero digits. Date-only ISO is UTC;
unzoned datetime uses the chosen local IANA zone. Explicit offsets define an
instant. Reject impossible calendar dates and ambiguous legacy strings:
the reference normalizes February 30 and interprets `+1` as a date in 2001.
[Date.parse documentation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Date/parse)
explains why nonstandard date parsing is unsuitable for a deterministic tool.

Timezone rows default to local zone, UTC, Los Angeles, New York, London and
Berlin. Users can add/remove IANA zones; duplicate selections do not add a row,
and order is preserved. The observed browser offered 418 named zones; native
support comes from the bundled IANA 2026f database, not a hardcoded browser list.
Rows show local time and offset. Core default UTC must not silently replace a
resolved host-local zone; display a fallback notice if local resolution fails.

Reverse conversion has editable local date/time (seconds supported) and its own
zone. Return seconds, milliseconds and ISO UTC at minimum. Add explicit Reject,
Earlier and Later DST disambiguation, with Reject default. Reference spring-gap
behavior silently maps New York 2026-03-08 02:30 to 01:30; do not reproduce it.
Its autumn fold chooses the earlier instant without asking. Native behavior
must explain nonexistent/repeated times and the selected resolution.

Relative output uses a captured reference: choose seconds/minutes/hours/days/
weeks/months/years by absolute thresholds 60/3600/86400/604800/2592000/31536000,
then round the selected unit. Reference examples include 90 seconds → 2 minutes,
3599 seconds → 60 minutes, tomorrow, next week/month/year and now. Native wording
must be deterministic and documented, including negative half-unit rounding.
Do not update an already copied result silently when a clock tick occurs.

Proposed core parameters: `action=Convert|Reverse`, unit, `timezone`, ordered
comma-separated `zones`, explicit RFC3339 `reference`, and
`disambiguation=Reject|Earlier|Later`. Input supplies timestamp/date text or reverse
wall time. Core returns exact string epoch units, UTC/local timestamps, calendar
fields, relative value and ordered zone rows. Use cached Jiff with its bundled
timezone data; preserve dependency notices.

## Final bounds and independent fixtures

The fixture catalogue contains **125 positive and 46 rejection cases**, including
58 independent ECMAScript oracle cases. Twelve additional literal-serialization
cases cover slashes, character classes, backslash parity and line terminators;
they were added after the first independent URL case exposed a Boa serialization
defect. Existing expected values were not changed to match implementation output.

Native regex text is bounded to 64 KiB, pattern and replacement to 4 KiB each,
and retained match/replacement data to 1 MiB before the shared 4 MiB serialized
output limit. Display unpaired UTF-16 surrogates with replacement characters,
mark that text as lossy, and expose original code units for exact copying.
Timestamp input is bounded to 512 bytes, reference/zone names to 128 bytes,
and the comparison list to 4 KiB and 32 distinct zones including the local zone.
Strict numeric syntax accepts an optional minus, digits and optional fraction;
leading plus and scientific notation are rejected. Relative half-unit ties round
toward positive infinity. RFC 2822 output is UTC, matching the observed reference.

## Verification and unresolved limits

Independent fixtures must cover every regex entry with positive/negative input;
all flags, captures, UTF-16 offsets, lookarounds/backreferences, replacement and
empty-match progression; bounded worker timeout/cancellation and failures.
Use independent browser JavaScript execution for exact language goldens, not
Rust output. Nano tests inject entropy to verify construction/rejection/failure,
and separately check generated shape/count without asserting random values.
Use independent Python integer/calendar calculations for timestamp precision,
negative epochs, leap dates, ISO weeks, timezone gaps/folds and frozen references.

Native checks must edit controls and exercise actual Copy/Save/import, preserving
unrelated clipboard/file state. Document API-seeded fields separately from native
edits. Test readonly result updates, stale output, cancelled operations and narrow
layouts. The reference's absolute date limits, arbitrary regex execution limit,
maximal zone count and all legacy date strings remain unverified. Native bounds
and intentional differences must be finalized before fixture acceptance.

Date parser boundaries are explicit: local Reverse input has no offset or zone
annotation. Instant/reference inputs require an explicit UTC or numeric offset.
Bracket annotations and leap-second `:60` values are rejected rather than
silently discarded or clamped. Civil dates accept four-digit or signed six-digit
years; time accepts `T`, `t`, or a space, hours/minutes, optional seconds, and
up to nine fraction digits. Date-only forward conversion remains UTC.
