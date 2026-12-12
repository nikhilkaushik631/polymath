# Time workspaces

Five native time workspaces are available in **Utilities → Calculators**, bringing the source registry and signed development candidate to **272 tools**. The delivered DMG is unchanged; the accepted release baseline remains 202/548.

The integrated core passed 344 unit tests, and the corrected time integration suite passed all four tests covering 128 positive cases, 57 rejections and seven initialization cases. Final app checks passed four focused host tests, thirteen component tests and review of 48 production captures at 125% scale. The prior integration sweep also exercised all 272 forms and sixteen shared-state regressions. All 1,185 signed-app runtime cases and 26 scoped native controls passed; release delivery remains pending; see the [validation record](testing/time-workspaces-validation.json).

## Compare times

**Time Zone Converter** starts with a fixed local moment. Choose a date, time and source zone, then **Compare time**. Add or remove comparison zones; each row shows the full zone name, date, time, offset and clock-hour status. Up to 32 distinct comparison zones can be displayed. “Working” means 09:00–17:59, without holiday or weekend rules.

**World Clock** starts live and offers **Fixed moment** to capture the displayed instant. Fixed fields stay unchanged as time passes. **Use current time** explicitly captures a fresh moment. Copy the UTC instant or one full local timestamp; **Save comparison** writes ordered UTF-8 tab-separated rows.

For daylight-saving gaps or repeated times, the default is **Reject**. Choose **Earlier** or **Later** deliberately and review the resulting local time. Missing times may shift to another local time. Invalid zones never silently become UTC.

## Relative time and event countdown

**Relative Time** shows a readable phrase plus exact signed duration. Its approximate wording uses 30-day months and 365-day years; exact duration days are 24 hours. **Copy phrase** copies only the phrase, while **Copy details** and **Save snapshot** retain the complete calculated values.

**Event Countdown** accepts an event name and target date/time. It shows time remaining, then time elapsed after the event. Weekdays count Monday–Friday dates from the reference date up to, but excluding, the target date in the selected zone. Holidays are not considered. This workspace does not start an alarm.

Both tools expose **Reference and time zone**. Use **Fixed reference** for a reproducible result, or **Live now** for updates. Editing inputs invalidates older results and their exports until recalculated.

## Stopwatch, Timer and Pomodoro

The **Stopwatch** workspace contains three modes:

- **Stopwatch:** Start, Pause/Resume and record laps. Newest laps appear first; Copy/Save exports chronological lap, split and cumulative times. Hours do not wrap at 24. Up to 10,000 laps are retained.
- **Timer:** set minutes/seconds or choose a 1/3/5/10/15/30/60-minute preset. Zero duration completes once when started. Pause freezes remaining time. Completion stays visible when sound is off.
- **Pomodoro:** customize focus, short-break and long-break durations. Every fourth focus period leads to a long break; phases advance automatically. A delayed update catches up without playing one sound per skipped phase.

Timing belongs to the app, so changing workspaces must preserve it. Resetting progress or switching an active mode requires confirmation; **Keep current timer** cancels the change. Space toggles timing and L records a lap only when the timing workspace owns keyboard focus and no input or dialog is using the key.

Timing uses a checked continuous clock rather than wall-clock changes or repaint counts. No alarm is promised while the app is closed. Actual speaker output, physical sleep/wake behavior and Android platform support require their own verification; isolated tests do not establish those claims.

## Automation and evidence

The pure utility API requires explicit reference instants. Its Stopwatch route evaluates bounded synthetic traces and never changes the running native timer or plays sound. See the [capability contract](testing/time-workspaces-contract.md) and [fixture provenance](testing/time-workspaces-provenance.json) for exact limits and independent cases. Native calculation, exact Copy/Save/cancel, navigation with retained timing, reset cancellation and muted timing controls passed in 26 checks. Time snapshots are exported reports, so reopening them as time inputs is not claimed. Final themed rendering and signed runtime checks passed; installer delivery remains separate.
