# Identifiers, regex and timestamps

Three source candidates live in **Utilities → Code & web**. They use original
Polymath workspaces, keep drafts while switching tools and process data locally.
Installed apps, the existing DMG and the APK do not yet contain this batch.
The [behavior contract](testing/developer-ids-time-contract.md) records scope and
intentional differences from the capability reference.

The signed Mac development candidate passed 820 runtime fixtures, 266 core unit
tests, nine focused UI tests and scoped review of 52 visual states. The actual
regex worker timeout, cleanup and recovery passed. Five native Nano ID generation,
copy, Save Cancel, exact Save and reopen checks passed. Regex and timestamp native
checks remain incomplete; see the [validation record](testing/developer-ids-time-validation.json).

## Generate and inspect identifiers

Choose **Nano ID**, **UUID v4** or **UUID v7**, set the count, then select
**Generate IDs**. Nano IDs use the standard 64-character URL-safe alphabet;
length is 4–64 and batch count is 1–10,000. UUIDs offer uppercase, hyphen and brace
options. Changing an option clears the previous result until you generate again.

**Copy all IDs** copies newline-separated values without a final newline.
**Save IDs** writes a text file with a final newline through the system picker.
Generation uses operating-system randomness; it does not guarantee uniqueness.
UUID v7 captures a millisecond timestamp and fresh random bits, without promising
ordering within that millisecond. A reference instant can make the time repeatable.

The independent **UUID to inspect** field reports syntax, variant, version,
canonical form and embedded v1/v6/v7 timestamps. Inspection preserves the generated
batch. Nil and Max UUIDs are distinguished. Custom Nano alphabets are not implemented.

## Test a regex

Enter a pattern and test text, select `g`, `i`, `m`, `s`, `u` or `y`, then choose
**Test pattern**. The searchable library contains 16 patterns with original
examples. Applying a pattern lets you keep your text or replace it with its sample.
**Open text file** imports bounded UTF-8; cancelling preserves the draft.

Results show matches and captures with end-exclusive UTF-16 positions. Turn on
**Replace matches** to use JavaScript replacement tokens, including `$1`, `$<name>`, `$&`
and `$$`; an empty replacement deletes matches. Copy actions preserve the complete
computed value even when its preview is shortened. Unpaired UTF-16 values have
explicit code-unit copying instead of silently copying replacement characters. The cheatsheet explains syntax alongside the editor.

Desktop testing runs a fixed JavaScript program in a separate process with a
three-second deadline. Pattern and replacement inputs are limited to 4 KiB each,
test text to 64 KiB, and displayed matches to 5,000. Truncation is explicit;
replacement refuses truncated matches. This is deadline isolation, not an OS
memory quota. Android execution needs a separate worker solution and remains pending.
The patterns identify shapes; they are not complete address, HTML or payment validators.

## Convert timestamps and calendar dates

Choose Auto or explicit seconds, milliseconds, microseconds or nanoseconds.
The initial `now` input resolves when you select **Convert timestamp**; the live
clock does not alter a completed result. **Use current time** explicitly refreshes
the input. Copy rows include exact epoch units, UTC ISO time, local time,
RFC 2822, relative time, day number and ISO week-year.

Calculations retain nanoseconds without floating-point conversion. Whole-unit
outputs floor negative values: `-0.5` seconds produces `-1` whole seconds and
`-500` milliseconds. Auto units use magnitude thresholds shown in the result;
select an explicit unit when interpretation is ambiguous.

Blank local-zone settings resolve the Mac's IANA zone, with a visible UTC fallback
if resolution fails. Add or remove comparison zones; the limit is 32 distinct
zones including the display zone. Bundled IANA data works offline.

**Convert date** has a separate wall-time draft and timezone. Ambiguous or missing
daylight-saving times reject by default; select Earlier or Later explicitly to
resolve them. Date-only forward input means midnight UTC. Reverse input must be a wall time
without an offset or bracketed zone; choose its timezone separately. Leap-second
values reject instead of silently rounding to the preceding second. Relative results use a
captured reference, fixed 30-day months and 365-day years, and remain unchanged
until you calculate again.
