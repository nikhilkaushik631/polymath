#!/usr/bin/env python3
"""Guarded native Mac acceptance for five time workspaces on an existing candidate.

No builds. API selects/seeds each route once and inspects bounded state; native
buttons perform every calculation, clipboard/export, timing action and navigation.
Clocks are real. Sound is disabled through the native checkbox before any Start.
Importing this module or --help performs no GUI, clipboard or audio action.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import signal
import sys
import time

from markup_formatters_native import MarkupRun
from utilities_native import ROOT, HELPERS, digest
from utilities_files_native import control_boxes, require_stable_control
from structured_formatters_native import action_row_triplet

REFERENCE = "2024-01-01T00:00:00Z"
CASES = (
    dict(id="timezone-converter", input="1970-01-01T00:00:00", action="Compare time",
         parameters={"mode": "Fixed", "source_zone": "UTC", "zones": "Asia/Kolkata", "disambiguation": "Reject"},
         check={"utc": "1970-01-01T00:00:00Z"}, copy_label="Copy UTC ISO", copy="1970-01-01T00:00:00Z",
         save_label="Save comparison", extension="tsv",
         saved="UTC\t1970-01-01T00:00:00Z\nUTC\t1970-01-01T00:00:00+00:00\tnight\nAsia/Kolkata\t1970-01-01T05:30:00+05:30\tnight"),
    dict(id="world-clock", input="2024-01-01T12:00:00", action="Compare time",
         parameters={"mode": "Fixed", "source_zone": "UTC", "zones": "Asia/Tokyo", "disambiguation": "Reject"},
         check={"utc": "2024-01-01T12:00:00Z"}, copy_label="Copy UTC ISO", copy="2024-01-01T12:00:00Z",
         save_label="Save comparison", extension="tsv",
         saved="UTC\t2024-01-01T12:00:00Z\nUTC\t2024-01-01T12:00:00+00:00\tworking\nAsia/Tokyo\t2024-01-01T21:00:00+09:00\toff-hours"),
    dict(id="relative-time", input="2024-01-02T00:00:00Z", action="Update result",
         parameters={"reference": REFERENCE, "zone": "UTC"},
         check={"signedSeconds": "86400", "signedNanoseconds": "86400000000000"},
         # Frozen numeric:auto contract uses "tomorrow" for exactly +1 day.
         copy_label="Copy phrase", copy="tomorrow", save_label="Save snapshot", extension="txt",
         saved="tomorrow\nSigned seconds: 86400\nNanoseconds: 86400000000000\nAbsolute hours: 24.0"),
    dict(id="countdown-timer", input="2024-01-05T00:00:00Z", action="Update result",
         parameters={"reference": REFERENCE, "zone": "UTC", "label": "Native launch"},
         check={"targetUtc": "2024-01-05T00:00:00Z", "signedSeconds": "345600", "weekdaysRemaining": 4},
         copy_label="Copy countdown", copy="Until Native launch\nTarget: 2024-01-05T00:00:00+00:00\nSigned seconds: 345600\nWeekdays remaining: 4",
         save_label="Save snapshot", extension="txt",
         saved="Until Native launch\nTarget: 2024-01-05T00:00:00+00:00\nSigned seconds: 345600\nWeekdays remaining: 4"),
)


def milliseconds(text):
    match = re.fullmatch(r"(\d+):([0-5]\d):([0-5]\d)\.(\d{3})", text)
    if not match:
        raise AssertionError("Lap duration is not a complete HH:MM:SS.mmm value")
    hours, minutes, seconds, millis = map(int, match.groups())
    return ((hours * 60 + minutes) * 60 + seconds) * 1000 + millis


class TimeRun(MarkupRun):
    def __init__(self, args):
        super().__init__(args)
        self.report.update(harness="time-workspaces-native", harnessSha256=digest(Path(__file__).resolve()),
                           selection=args.only, timeoutSeconds=args.timeout)
        self.report["limitations"] = [
            "Each route's initial fields/options are API seeded once; every calculation and timing action is native.",
            "Fixed references make four computation routes exact; retained timing uses the real host monotonic clock.",
            "Native Sound on completion is switched off and inspected before any Start; physical audio and sleep/wake are not tested.",
            "Snapshot files are human reports, not accepted time inputs; native reopen is intentionally not claimed.",
            "Clipboard snapshots remain in RAM; unrelated changes are preserved; identical first updates cannot be attributed.",
            "Stopwatch Copy bytes are cross-checked against a native Save plus independent lap arithmetic/bounds; elapsed values are never fabricated.",
            "One initial activation; ownership, unchanged geometry, foreground, English-panel, timeout and storage guards remain active.",
            "Dashboard search requires exact owned AX editor resolution; unavailable labels abort without guessed input coordinates.",
            "Focused Mac checks only: no exhaustive IANA/DST, mobile, Windows or complete keyboard/accessibility acceptance.",
        ]
        self.seeded = set()

    def seed(self, tool, value, parameters):
        if tool in self.seeded:
            raise AssertionError("Only one initial API seed per route is allowed")
        self.seeded.add(tool)
        super().seed(tool, value, parameters)
        if self.call("app.utilities.inspect").get("tool_count", 0) < 272:
            raise AssertionError("Candidate does not include all five time workspaces")

    def copy(self, label, expected, name):
        # Unlike document tools, the retained stopwatch has no generic output.
        from native_clipboard_guard import ClipboardGuard
        self.click(label, locate_only=True)
        self.clipboard = ClipboardGuard(expected)
        self.clipboard.ready()
        self.click(label)
        receipt = self.clipboard.finish()
        self.clipboard = None
        self.report.setdefault("clipboardChecks", []).append({"name": name, **receipt})
        self.wait(self.ready, "native Copy completion")
        self.mark(name)

    def state(self):
        state = self.call("app.utilities.inspect")
        value = state.get("timing")
        required = ("mode", "running", "started", "elapsedNanoseconds", "lapCount", "sound")
        if not isinstance(value, dict) or any(key not in value for key in required):
            raise AssertionError("Candidate lacks bounded retained timing inspection")
        if not isinstance(value["elapsedNanoseconds"], str) or not value["elapsedNanoseconds"].isdigit():
            raise AssertionError("Elapsed nanoseconds must be exact decimal text")
        return value

    def require_muted(self):
        if self.state()["sound"] is not False:
            raise AssertionError("Completion sound is not disabled; refusing Start")

    def snapshot_save(self, label, filename, expected):
        destination = self.output / filename
        if destination.exists():
            raise AssertionError("Synthetic destination exists; no overwrite")
        before = self.wait(self.ready, "before Save cancellation")
        self.open_panel(label, "Save")
        self.cancel_panel(before)
        if destination.exists():
            raise AssertionError("Cancelled Save wrote a report")
        self.mark(self.tool + "-save-cancel")
        self.open_panel(label, "Save")
        self.choose_path(self.output, filename)
        if (destination.is_symlink() or not destination.is_file()
                or destination.stat().st_size > 65536):
            raise AssertionError("Missing or unbounded synthetic report")
        data = destination.read_bytes()
        if expected is not None and data != expected.encode("utf-8"):
            raise AssertionError("Native report bytes differ from independent expectation")
        self.report.setdefault("exports", []).append({"tool": self.tool, "path": str(destination),
                                                       "bytes": len(data), "sha256": digest(destination)})
        self.mark(self.tool + "-save-exact" if expected is not None else self.tool + "-save-real-laps")
        return data.decode("utf-8")

    def calculation(self, case):
        self.seed(case["id"], case["input"], case["parameters"])
        self.click(case["action"])
        result = self.result()
        if any(result.get(key) != value for key, value in case["check"].items()):
            raise AssertionError("Native calculation differs from independent expectation")
        self.mark(case["id"] + "-native-calculate")
        self.copy(case["copy_label"], case["copy"], case["id"] + "-copy-exact")
        self.snapshot_save(case["save_label"], case["id"] + "." + case["extension"], case["saved"])
        self.click(case["action"])
        if self.result() != result:
            raise AssertionError("Fixed calculation changed after native Save/cancel")
        self.native.shot(case["id"] + "-result")

    def navigate(self, label, tool):
        self.click("All utilities")
        self.wait(lambda: self.call("app.utilities.inspect").get("selected") is None, "native utility catalogue")
        self.edit_labelled("Search tools", "world" if tool == "world-clock" else "stopw")
        self.click(label, exact=True)
        self.tool = tool
        self.wait(self.ready, "native route navigation")
        self.mark("navigate-" + tool, "Actual All utilities, Search tools and named tool control; no API selection")

    def select_mode(self, label):
        # The module heading also says Stopwatch. Identify the actual three-mode
        # toolbar by all three whole-word controls on the same stable row.
        names = ("Stopwatch", "Timer", "Pomodoro")
        target = names.index(label)
        if self.panel:
            raise AssertionError("Mode input above native panel forbidden")
        self.native.raise_window()
        def capture(tag):
            self.owned()
            path, rows = self.native.shot(tag)
            groups = [control_boxes(rows, json.loads(self.native.call("ocr-phrase", str(path), name)), name)
                      for name in names]
            return action_row_triplet(*groups, self.native.window)
        for attempt in range(20):
            triplet = capture("mode-before")
            if triplet:
                before = self.native.window
                fresh = capture("mode-confirm")
                if not fresh:
                    raise AssertionError("Timing mode toolbar disappeared; no click posted")
                points = [require_stable_control(before, self.native.window, old, new, self.native.window_title)
                          for old, new in zip(triplet, fresh)]
                self.native.event("click", *points[target])
                self.wait(lambda: self.state()["mode"] == label, "native mode " + label)
                return
            self.scroll(2000 if attempt == 0 else -300)
        raise AssertionError("Timing mode toolbar is not visible/reachable")

    def stopwatch(self):
        self.seed("stopwatch", "", {})
        if self.state()["started"] or self.state()["lapCount"]:
            raise AssertionError("Fresh native timing state required")
        # Sound is exposed in Timer/Pomodoro. Switching idle modes preserves this
        # setting, and it is rechecked before every native Start/Resume below.
        self.select_mode("Timer")
        if self.state()["sound"]:
            self.click("Sound on completion")
        self.wait(lambda: self.state()["sound"] is False, "native completion mute")
        self.select_mode("Stopwatch")
        self.require_muted()
        started_at = time.monotonic()
        self.click("Start", exact=True)
        self.wait(lambda: self.state()["running"], "native stopwatch Start")
        first = self.state()
        self.click("Lap", exact=True)
        self.wait(lambda: self.state()["lapCount"] == 1, "first native lap")
        self.click("Pause", exact=True)
        self.wait(lambda: not self.state()["running"], "native Pause")
        paused = self.state()
        elapsed = int(paused["elapsedNanoseconds"])
        if not 0 < int(first["elapsedNanoseconds"]) <= elapsed <= int((time.monotonic() - started_at + 2) * 1e9):
            raise AssertionError("Actual elapsed clock outside monotonic host bounds")
        time.sleep(.35)
        if self.state()["elapsedNanoseconds"] != paused["elapsedNanoseconds"]:
            raise AssertionError("Paused elapsed time advanced")
        self.mark("stopwatch-real-monotonic-pause")
        self.require_muted()
        self.click("Resume", exact=True)
        self.wait(lambda: self.state()["running"], "native Resume")
        self.navigate("World Clock", "world-clock")
        retained = self.state()
        if not retained["running"] or retained["lapCount"] != 1 or int(retained["elapsedNanoseconds"]) <= elapsed:
            raise AssertionError("Native navigation reset or stopped retained timing")
        self.navigate("Stopwatch", "stopwatch")
        self.click("Lap", exact=True)
        self.wait(lambda: self.state()["lapCount"] == 2, "second native lap")
        self.click("Pause", exact=True)
        self.wait(lambda: not self.state()["running"], "second Pause")
        paused = self.state()
        self.click("Reset", exact=True)
        self.click("Keep current timer")
        kept = self.state()
        if any(kept[key] != paused[key] for key in ("elapsedNanoseconds", "lapCount", "running")):
            raise AssertionError("Cancelled Reset changed retained timing")
        self.mark("stopwatch-reset-cancel-and-navigation-retention")
        laps = self.snapshot_save("Save laps", "stopwatch.tsv", None)
        entries = [line.split("\t") for line in laps.split("\n")]
        if len(entries) != 2 or any(len(row) != 3 for row in entries):
            raise AssertionError("Native lap report must contain exactly two complete rows")
        last = 0
        for number, (index, split, total) in enumerate(entries, 1):
            split_ms, total_ms = milliseconds(split), milliseconds(total)
            if index != str(number) or split_ms <= 0 or abs(last + split_ms - total_ms) > 1:
                raise AssertionError("Lap split/cumulative arithmetic is inconsistent")
            if total_ms > int(paused["elapsedNanoseconds"]) // 1_000_000:
                raise AssertionError("A saved lap exceeds observed paused elapsed time")
            last = total_ms
        self.copy("Copy laps", laps, "stopwatch-copy-matches-validated-native-save")
        self.native.shot("stopwatch-paused-laps")
        self.click("Reset", exact=True)
        self.click("Reset timer")
        reset = self.state()
        if reset["started"] or reset["running"] or reset["lapCount"] or reset["elapsedNanoseconds"] != "0":
            raise AssertionError("Confirmed native Reset did not clear timing")
        self.mark("stopwatch-confirmed-reset")
        for mode in ("Timer", "Pomodoro"):
            self.select_mode(mode)
            self.require_muted()
            self.click("Start", exact=True)
            self.wait(lambda: self.state()["running"], mode + " Start")
            self.click("Pause", exact=True)
            self.wait(lambda: not self.state()["running"], mode + " Pause")
            if int(self.state()["elapsedNanoseconds"]) <= 0:
                raise AssertionError(mode + " did not advance on the real host clock")
            self.native.shot(mode.lower() + "-paused-muted")
            self.click("Reset", exact=True)
            self.click("Reset timer")
            def reset_state():
                value = self.state()
                return value if (
                    value["mode"] == mode
                    and value["started"] is False
                    and value["running"] is False
                    and value.get("completed") is False
                    and value["elapsedNanoseconds"] == "0"
                    and value["lapCount"] == 0
                    and value["sound"] is False
                ) else None
            self.wait(reset_state, mode + " confirmed Reset cleared retained timing")
            self.mark(mode.lower() + "-native-muted-start-pause-reset")
        self.require_muted()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/time-workspaces-verification/native")
    parser.add_argument("--only", choices=("all", "calculations", "stopwatch") + tuple(case["id"] for case in CASES), default="all")
    parser.add_argument("--timeout", type=int, default=600)
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Native acceptance requires macOS")
    if not 60 <= args.timeout <= 600:
        parser.error("Timeout must be between 60 and 600 seconds")
    run = TimeRun(args)
    def timeout(_signal, _frame):
        raise TimeoutError("Time native acceptance exceeded its bounded timeout")
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(args.timeout)
    try:
        run.start()
        for case in CASES:
            if args.only in ("all", "calculations", case["id"]):
                run.calculation(case)
        if args.only in ("all", "stopwatch"):
            run.stopwatch()
        run.report["status"] = "passed"
    except Exception as error:
        run.report.update(status="failed", error=str(error), nativePanel=run.panel)
        if run.ax is not None and run.panel:
            run.report["panelStructure"] = run.ax.structure_diagnostic()
    finally:
        run.finish()
    return 0 if run.report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
