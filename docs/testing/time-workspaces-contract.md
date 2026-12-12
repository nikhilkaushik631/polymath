# Time workspaces: native capability contract

12 December 2026. Integration is in progress; registered source is not a signed-release or native acceptance receipt. The five inventory IDs are `timezone-converter`, `world-clock`, `relative-time`, `countdown-timer` and `stopwatch`. Controls were researched from public route bundles; hydrated reference behavior was not verified. These are original native policies, without copied reference code or interface.

[time-workspaces-fixtures.json](time-workspaces-fixtures.json) preserves the original frozen independent requests, expected values, lifecycle traces and rejection classes byte-for-byte. [utilities-time-tools.json](utilities-time-tools.json) projects 106 computation cases and 22 lifecycle cases into the common runtime schema without altering expected values. [time-workspaces-provenance.json](time-workspaces-provenance.json) records sources, hashes, independent timezone data and reproducibility instructions. The accepted 202/548 release baseline remains unchanged until the broader acceptance process records a new result.

## Clocks and accepted input

Pure computations never read the clock. The host supplies a frozen `reference` instant, selected IANA zone and, for running timers, monotonic `atMs`. Each live repaint must use one coherent reference rather than reading time separately for each row. Core timezone data must be bundled offline; show the chosen zone, timezone database version and any local-zone fallback. Never silently substitute UTC for an invalid zone.

Explicit instants use four-digit ISO calendar dates and `T` time with seconds, an explicit `Z`/`±HH:MM`, and optionally 1–9 fractional-second digits. Preserve nanoseconds with integer arithmetic. Local civil input uses `YYYY-MM-DDTHH:MM[:SS]` and a separate zone. Reject invalid dates, leap seconds, offset/zone suffixes in local input, more than nine fractional digits, nonfinite input and implicit timezone guesses. Public numeric outputs representing nanoseconds or monotonic milliseconds use decimal strings to avoid JSON precision loss.

For ambiguous folds and nonexistent gaps, offer **Reject / Earlier / Later**, defaulting to Reject. Earlier/Later select the earlier/later possible instant; a gap explicitly shifts the displayed civil time and reports that resolution. Reject must distinguish ambiguity from nonexistence. Cases include New York/London hour changes, Lord Howe's half-hour changes and Apia's skipped date.

## Time Zone Converter and World Clock

Both routes retain local date/time editing, source-zone selection, copyable UTC ISO, ordered comparison rows, add-zone selection and individual removal. Rows show full zone, local time/date/weekday, UTC offset and hours-of-day status. Working means local 09:00–17:59, night means before 07:00 or from 22:00, otherwise off-hours. This is a clock-hour label, not a holiday-aware business-hours calculation.

Converter defaults to a fixed source moment rounded down to the current local hour. World Clock is **Live** by default and also offers a fixed-moment mode, an original improvement over the unticked reference component. Fixed mode does not change when the host clock advances. Live uses the supplied reference exactly, including seconds.

Default comparisons are UTC, New York, London, Kolkata and Tokyo, omitting the source; Sydney is the suggested add-zone choice. Preserve insertion order and suppress exact-ID duplicates. Bound raw selections at 64 before deduplication and non-source rows at 32. All supported IANA zones remain selectable; these bounds limit rows, not the available zone catalogue.

## Relative Time

Retain editable target date/time, copyable phrase, exact signed duration components and absolute total hours to one decimal. The initial target is three elapsed 24-hour days earlier. Refresh live references approximately every ten seconds; expose explicit reference/zone options for deterministic use.

`target − reference` is exact. Return one direction (`past`, `present`, `future`), signed total nanoseconds and seconds, and nonnegative days/hours/minutes/seconds/nanoseconds. Days here mean 24-hour units. Absolute total hours uses one decimal, half-up rounding. Never put a negative sign on every component or silently discard the remainder.

Human wording is approximate: choose the largest threshold reached among 365-day years, 30-day months, 7-day weeks, days, hours, minutes and seconds. Round the chosen-unit magnitude to nearest integer, with **half away from zero**, then restore direction. Thus ±90 seconds gives ±2 minutes; ±0.5 seconds gives ±1 second; 3,599 seconds gives 60 minutes. This deliberately avoids JavaScript's asymmetric negative-half rounding.

English numeric:auto wording includes now, yesterday/tomorrow, last/next week, month and year; other results use “in N units” / “N units ago.” The proposal does not claim a hydrated Intl oracle. Unit choice precedes rounding: a 29-day leap February is four approximate weeks, not a calendar month. January31→February29, leap/common Februaries and 366-day years have independent examples. No calendar month-addition behavior is implied.

## Event Countdown

`countdown-timer` is an event-date countdown, distinct from the Stopwatch duration mode. Retain event label, editable local target, one-second updates, days/hours/minutes/seconds, target calendar date and weekday count. The initial target is the next January1 in the chosen local zone. At target use `reached`; later use `elapsed` with nonnegative magnitude cells. No alarm, pause or duration presets are claimed for this route.

Weekdays count Monday–Friday **calendar dates** in `[reference local date, target local date)`, both evaluated in the target zone. Same-date targets give zero; past targets give null/dash. Holidays are excluded from consideration. Friday→Monday counts Friday only; Saturday→Monday gives zero. Calculate whole weeks plus at most six remainder dates, not one loop per day. These are original explicit rules, not a claimed reproduction of an unverified reference inclusion policy. A DST spring day may contain 23 elapsed hours while still spanning one calendar date; a fall day may contain 25.

## Stopwatch, duration Timer and Pomodoro

The `stopwatch` workspace must offer all three observed modes. Do not mark separate `timer` or `pomodoro-timer` inventory IDs complete without registering and verifying their own routes.

Use elapsed monotonic time, not frame counts or wall-clock subtraction. `atMs` is an explicit nonnegative u64 integer in tests; backward time rejects without corrupting prior state. Platform sleep-inclusive behavior needs a proven adapter and native testing. No alarms while closed or suspended are promised.

**Stopwatch:** Start, Pause/Resume, Reset and Lap while running; Space toggle only when an editable control is not consuming it. Paused intervals do not accrue. Keep at most 10,000 laps; reject the next lap while retaining history and running elapsed time. Display newest first but copy chronological tab-separated lap/split/cumulative rows without a final LF. Original duration format is `HH:MM:SS.mmm`, with unbounded hour digits rather than 24-hour wrap. Highlight shortest/longest splits only when at least two distinct durations exist; equal splits get no false distinction. Reset and mode changes that discard laps require host confirmation; cancellation preserves state.

**Duration Timer:** Default five minutes; stopped inputs minutes0–1440, seconds0–59, integer-only; presets1/3/5/10/15/30/60 minutes; progress, completion and default-on sound. A zero duration completes once on Start. Pause freezes remaining time; resume excludes the paused interval. Delayed ticks clamp at zero and emit one logical completion, never negative cells or repeated completion on repaint. The maximum independent fields allow 1440minutes59seconds. Sound-off retains visible completion. Progress uses exact elapsed/duration values; zero duration is complete.

**Pomodoro:** Focus25, short5, long15 minutes by default; ranges1–180,1–60,1–120 respectively. Every fourth focus completion starts a long break; other focus completions start a short break. A break completion increments the round and begins focus. Phases advance automatically. Start/Pause/Resume/Reset and sound remain available. Delayed ticks preserve overrun into the correct later phase. Compute completed full cycles arithmetically and report the completion count; never allocate a phase event for every elapsed interval. At most one audible cue request is emitted per update, even if multiple phases elapsed. Reset stops at focus round1. Mode switching clears timing/laps and starts the selected mode stopped.

## Validation boundary

Positive snapshots, initialization cases, literal event traces and invalid requests are separate. Expected state checkpoints may assert only the fields relevant to that transition; unspecified fields are not permission to discard features. Native plans cover all controls, clipboard bytes, focus-safe Space, mouse/trackpad scrolling, 125% light/dark/narrow layouts, restrained screen-reader announcements, local-zone resolution and actual sound/wake behavior. Isolated prototype tests and image reviews are preparation evidence only. Production compilation, public API tests, signed runtime/native checks and release acceptance must be recorded separately.


## Registry transport and resource bounds

All five routes appear in the native Calculators category; the frozen source inventory groups them as utilities. The pure API accepts bounded `Parameters` and returns JSON. It never reads the wall clock, plays sound, or changes the retained native timer. Explicit-reference calculations must receive a valid reference; native initialization captures it separately.

Comparison parameters are `mode`, `source_zone`, comma-separated `zones`, `disambiguation`, and `reference`. Local input is used only in Fixed mode; Live requires empty input and an explicit reference. Relative/countdown input is an explicit-offset target; parameters are `zone`, `reference`, and countdown `label`. Stopwatch input is an optional synthetic action array, with `mode`, `minutes`, `seconds`, `focus_minutes`, `short_minutes`, `long_minutes`, and `sound` parameters. The native workspace uses typed retained state instead of this trace representation.

The adapter bounds ordinary input to 256 bytes, traces to 1 MiB/1,024 steps, parameters to 16 entries/16 KiB total, names to 64 bytes, ordinary values to 256 bytes, labels to 512 bytes, and zone CSV to 8,255 bytes. CSV permits surrounding ordinary spaces but rejects control characters and empty tokens. Raw zone count is checked before deduplication. Core zone/duration limits still apply. Trace output has a 1 MiB aggregate snapshot budget and uses the existing bounded JSON writer.

The public structured-request hook additionally bounds a directly supplied JSON value to 1 MiB when serialized, 65,536 values and 64 nesting levels before dispatch. This protects callers that construct JSON values without using the string parser.
