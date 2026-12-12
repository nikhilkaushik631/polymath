#!/usr/bin/env python3
"""Check native Run buttons for generic Utilities, or an explicit subset.

Inputs/options are supplied through the owned candidate's API; execution uses
only a real native pointer click on the visible primary Run/Search button. This does not
test native field editing, all options, keyboard access, or Android. No builds,
clipboard actions, installed-app control, permission changes, or external network.
Screenshots are bounded: one overwritten working PNG plus a few retained images.
Captures preserve focus. Pointer recovery permits one retry only at unchanged
window bounds; keyboard or persistent ownership refusal stops the entire run.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import struct
import sys
import tempfile
import time

from native_ui_helper import Native
from native_control_geometry import inspect_button
from utilities_catalogue_smoke import (
    ROOT, EXPECTED_TOOLS, Candidate, CheckFailure, check_output, digest,
    load_catalogues, require, strict_json,
)

HELPERS = ROOT / "artifacts/mobile-shell-native"
CODE_GENERATORS = {"qr-generator", "wifi-qr", "vcard-qr", "barcode-generator", "ean-barcode", "upc-barcode"}

SAFE_REPRESENTATIVES = {*CODE_GENERATORS,
    "uppercase", "json-formatter", "percentile-calculator",
    "url-parser", "date-calculator", "xml-formatter",
    "conversion-rate", "revenue-calculator", "binary-converter",
    "bold-text-generator", "fancy-text-generator",
    "markdown-link-extractor", "strip-html-tags",
    "caption-formatter", "hashtag-formatter", "line-break-formatter", "thread-splitter",
    "ascii-table", "http-status", "http-headers-reference", "mime-lookup",
}
MAX_RETAINED_BYTES = 64 * 1024 * 1024
MAX_CAPTURE_BYTES = 16 * 1024 * 1024


def selected_cases(overrides=()):
    cases, receipts, ids = load_catalogues()
    selected = {}
    for record in cases:
        selected.setdefault(record["case"]["id"], record)
    overridden = set()
    for reference in overrides:
        name, separator, index = reference.rpartition(":")
        require(separator and index.isascii() and index.isdigit() and int(index) > 0,
                "Use a catalogue name and one-based positive case index")
        matches = [record for record in cases
                   if record["catalogue"] == name and record["index"] == int(index)]
        require(len(matches) == 1, "Explicit fixture was not found")
        record = matches[0]
        tool_id = record["case"]["id"]
        require(tool_id not in overridden, "Only one fixture override per tool is allowed")
        selected[tool_id] = record
        overridden.add(tool_id)
    require(len(selected) == EXPECTED_TOOLS and set(selected) == ids,
            "One positive fixture per registry ID is required")
    return list(selected.values()), receipts, ids


def existing_executable(path):
    path = path.expanduser().resolve(strict=True)
    require(path.is_file() and os.access(path, os.X_OK), "Required existing executable unavailable")
    require(not path.is_relative_to(Path("/Applications")), "Installed applications are not test candidates")
    return path


def exact_control_boxes(records, label):
    """Match complete OCR labels, excluding instructions that mention a button."""
    target = " ".join(label.split()).casefold()
    return [box for box in records if " ".join(box.get("text", "").split()).casefold() == target]


class NativeOwnershipFailure(CheckFailure):
    """Stop the run when owned input cannot be established safely."""


class FormNative(Native):
    """Use existing helpers, with owned-endpoint checks and bounded receipts."""
    def __init__(self, binary, helper, output, report, candidate):
        super().__init__(binary, helper, output, report)
        self.candidate = candidate
        self.process, self.endpoint = candidate.process, candidate.endpoint
        self.window_title = "Polymath — Utilities"
        self.deadline = candidate.deadline
        self.activation_helper = None
        self.ocr = []
        self.phase = "startup"
        self.diagnostics = []

    def remaining(self):
        self.candidate.record()
        remaining = min(self.deadline, self.candidate.deadline) - time.monotonic()
        require(remaining > 0, "Native form deadline exceeded")
        return remaining

    def diagnose(self, **fields):
        # Geometry, phases and exit status only; never helper stdout/stderr,
        # OCR text, typed data, token-bearing arguments or document contents.
        if len(self.diagnostics) < 160:
            self.diagnostics.append({"phase": self.phase, **fields})

    def call(self, *args):
        operation = str(args[0]) if args and str(args[0]).startswith("ocr") else (str(args[1]) if len(args) > 1 else "unknown")
        operation = operation if operation in {"ocr-rects", "ocr-phrase", "capture-window", "click", "scroll", "keymod", "text"} else "other"
        started = time.monotonic()
        try:
            result = subprocess.run([str(self.helper), *map(str, args)], capture_output=True,
                                    text=True, timeout=min(25, self.remaining()))
        except subprocess.TimeoutExpired:
            self.diagnose(operation=operation, status="timeout", seconds=round(time.monotonic()-started, 3))
            raise CheckFailure("Native helper timeout: " + operation + " during " + self.phase) from None
        if result.returncode:
            transient = "Failed to start stream due to audio/video capture failure" in result.stdout + result.stderr
            self.diagnose(operation=operation, status="failed", returnCode=result.returncode,
                          seconds=round(time.monotonic()-started, 3),
                          reason="transient_capture_start" if transient else "unclassified_helper_exit",
                          stdoutBytes=len(result.stdout.encode()), stderrBytes=len(result.stderr.encode()))
            if transient:
                raise RuntimeError("Failed to start stream due to audio/video capture failure")
            raise CheckFailure("Native helper failed: " + operation + " during " + self.phase + " (exit " + str(result.returncode) + ")")
        return result.stdout

    def _activate(self, raise_window):
        # Native.shot calls activate(False). Captures must not change the
        # responder/Space being tested, especially during WebView key checks.
        if not raise_window:
            self.candidate.record()
            return
        self.candidate.call("app.window.show", deadline=self.deadline)
        if self.activation_helper is not None:
            self.candidate.record()
            result = subprocess.run([str(self.activation_helper), str(self.process.pid), self.window_title],
                                    capture_output=True, text=True, timeout=min(8, self.remaining()))
            status = strict_json(result.stdout)
            if result.returncode != 0 or status.get("status") != "ready":
                self.report.setdefault("activationFailures", []).append({key: status.get(key)
                    for key in ("status", "reason", "frontmostPid", "hitPid", "ownedWindowTitles")})
            if not (result.returncode == 0 and status.get("status") == "ready"
                    and status.get("frontmostPid") == self.process.pid and status.get("hitPid") == self.process.pid):
                raise NativeOwnershipFailure("Owned candidate activation failed")
        time.sleep(min(.12, self.remaining()))

    def event(self, kind, *args):
        for attempt in range(2):
            result = strict_json(self.call(str(self.process.pid), kind, *map(str, args)))
            if result.get("status") == "posted":
                counts = self.report.setdefault("nativeEventCounts", {})
                counts[kind] = counts.get(kind, 0) + 1
                time.sleep(min(.12, self.remaining()))
                return
            reason = result.get("reason", "")
            known_reasons = {
                "The test-owned app is not foreground for native input",
                "Pointer target is not the test-owned foreground window",
                "Pointer target changed before scroll delivery",
                "Existing macOS event permission unavailable",
            }
            self.diagnose(operation=kind, status="refused", attempt=attempt,
                          reason=reason if reason in known_reasons else "unclassified_refusal",
                          expectedPid=result.get("expected_pid"), frontmostPid=result.get("frontmost_pid"),
                          hitPid=result.get("hit_pid"))
            refused_focus = result.get("status") == "skipped" and reason in {
                "The test-owned app is not foreground for native input",
                "Pointer target is not the test-owned foreground window",
            }
            if attempt == 0 and refused_focus and kind in {"click", "scroll"}:
                # The helper explicitly posted nothing. Retry a pointer event
                # only if raising retained its measured window geometry. Key
                # focus cannot be reconstructed safely after another app wins it.
                before = dict(self.window["bounds"]) if self.window else None
                self.report["refusedFocusRetries"] = self.report.get("refusedFocusRetries", 0) + 1
                self.raise_window()
                self.working_shot()
                after = self.window["bounds"]
                if before is None or any(abs(before[key] - after[key]) > 1
                                         for key in ("X", "Y", "Width", "Height")):
                    raise NativeOwnershipFailure("Owned window moved during input recovery; stale point rejected")
                continue
            raise NativeOwnershipFailure("Native input refused; no event posted")

    def working_shot(self):
        path, self.ocr = super().shot("working")
        require(path.stat().st_size <= MAX_CAPTURE_BYTES, "Native screenshot exceeds artifact limit")
        return path

    def scroll(self, pixels):
        self.phase = "form-scroll"
        self.raise_window()
        self.working_shot()
        bounds = self.window["bounds"]
        self.diagnose(operation="scroll-target", bounds=dict(bounds),
                      point=[round(bounds["X"] + bounds["Width"] - 40, 2),
                             round(bounds["Y"] + bounds["Height"] * .75, 2)], delta=pixels)
        # Desktop host margin is20egui points at125% =25screen points.
        # Keep the pointer40points from the right edge, inside the outer form;
        # the former18point gutter was outside its scroll viewport. Short
        # synthetic text fields bubble wheel input when they cannot scroll.
        self.event("scroll", bounds["X"] + bounds["Width"] - 40,
                   bounds["Y"] + bounds["Height"] * .75, 0, pixels, "", "pixel")

    def run_boxes(self):
        bounds = self.window["bounds"]
        width, height = bounds["Width"], bounds["Height"]
        return [box for box in exact_control_boxes(self.ocr, getattr(self, "run_label", "Run tool"))
                if box["x"] * width > 270
                and (1 - box["y"] - box["height"]) * height >= 115
                and (1 - box["y"]) * height <= height - 45]

    def normal_capture(self, path):
        resize_receipts = self.report.get("resizeReceipts", [])
        setup = resize_receipts[-1] if resize_receipts else self.report.get("windowSetup", {})
        require(setup.get("status") == "ready" and setup.get("fullscreenState") == "false",
                "Run OCR fallback needs an explicit normal-window resize receipt")
        bounds = self.window["bounds"]
        require(self.window.get("title") == self.window_title and self.window.get("onScreen") is True,
                "Run capture is not the exact visible owned window")
        expected = setup.get("bounds", {})
        require(all(key in expected and abs(bounds[key]-expected[key]) <= 2
                    for key in ("X", "Y", "Width", "Height")),
                "Run capture moved from its resize receipt")
        with path.open("rb") as stream:
            header = stream.read(24)
        require(header[:8] == b"\x89PNG\r\n\x1a\n", "Invalid Run capture")
        width, height = struct.unpack("!II", header[16:24])
        scale = (width / bounds["Width"], height / bounds["Height"])
        require(.9 <= scale[0] <= 4.1 and abs(scale[0]-scale[1]) <= .02,
                "Run capture aspect/scale mismatch")
        return tuple(bounds[key] for key in ("X", "Y", "Width", "Height")) + scale

    def click_run(self, label="Run tool"):
        self.run_label = label
        self.phase = "find-run"
        self.raise_window()
        # Opening a fresh form normally starts at the top. Inspect it first;
        # two unconditional scroll-to-top captures only consumed the deadline.
        for scrolls in range(15):
            self.phase = "find-run"
            path = self.working_shot()
            bounds = dict(self.window["bounds"])
            visible = self.run_boxes()
            require(len(visible) <= 1, "Run tool target is ambiguous")
            ax = inspect_button(self.process.pid, self.window_title, self.run_label,
                                timeout=max(.1, min(2.0, self.remaining())))
            self.diagnose(operation="run-geometry", status=ax.get("status"),
                          matches=len(ax.get("matches", [])), visited=ax.get("visited"),
                          readFailures=ax.get("readFailures"), ocrMatches=len(visible),
                          scrollStep=scrolls, bounds=bounds,
                          anchors={label: [round((1-box["y"])*bounds["Height"], 1)
                                           for box in exact_control_boxes(self.ocr, label)]
                                   for label in ("All utilities", "Method", self.run_label, "Reset tool")})
            matches = ax.get("matches", [])
            require(ax.get("status") not in {"ambiguous", "ambiguous_window"} and len(matches) <= 1,
                    "Accessible Run tool is ambiguous; OCR fallback forbidden")
            require(not any(match.get("enabled") is False for match in matches),
                    "Accessible Run tool is disabled; OCR fallback forbidden")
            point, route = None, None
            if ax.get("status") == "matched" and len(matches) == 1 and matches[0].get("enabled") is True:
                rect, candidate = matches[0].get("rect"), matches[0].get("point")
                if rect and candidate and (bounds["X"] <= rect["x"] and bounds["Y"]+100 <= rect["y"]
                        and rect["x"]+rect["width"] <= bounds["X"]+bounds["Width"]
                        and rect["y"]+rect["height"] <= bounds["Y"]+bounds["Height"]-20):
                    # Probe again without raising: reject a changed window or control.
                    again = inspect_button(self.process.pid, self.window_title, self.run_label,
                                           timeout=max(.1, min(2.0, self.remaining())))
                    require(again.get("status") == "matched" and len(again.get("matches", [])) == 1
                            and again["matches"][0].get("enabled") is True
                            and again.get("windowRect") == ax.get("windowRect")
                            and again["matches"][0].get("rect") == rect,
                            "Accessible Run geometry changed before input")
                    point, route = candidate, "accessibility"
            elif visible:
                require(ax.get("status") in {"limited", "no_match", "missing_geometry", "matched"},
                        "Owned accessibility window unavailable; OCR fallback forbidden")
                geometry = self.normal_capture(path)
                first = visible[0]
                self.phase = "verify-run-ocr"
                path = self.working_shot()
                after = self.normal_capture(path)
                matches = self.run_boxes()
                require(len(matches) == 1, "Run OCR target disappeared or became ambiguous")
                second = matches[0]
                require(all(abs(a-b) <= (1 if i < 4 else .01)
                            for i, (a,b) in enumerate(zip(geometry,after)))
                        and abs(first["x"]-second["x"])*bounds["Width"] <= 1
                        and abs(first["y"]-second["y"])*bounds["Height"] <= 1
                        and abs(first["width"]-second["width"])*bounds["Width"] <= 1
                        and abs(first["height"]-second["height"])*bounds["Height"] <= 1,
                        "Run OCR geometry changed between captures")
                point = {"x": bounds["X"]+(second["x"]+second["width"]/2)*bounds["Width"],
                         "y": bounds["Y"]+(1-second["y"]-second["height"]/2)*bounds["Height"]}
                route = "stable-ocr"
            if point:
                self.phase = "click-run"
                self.event("click", point["x"], point["y"])
                return {"scrollSteps": scrolls, "runPoint": [round(point["x"],1), round(point["y"],1)],
                        "runTargetRoute": route, "runLabel": self.run_label}
            if scrolls < 14:
                self.scroll(-320)
        raise CheckFailure("Run tool was not reachable by native form scrolling")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, help="Existing candidate; required unless --validate-only")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-all-forms-native")
    parser.add_argument("--case-timeout", type=float, default=100)
    parser.add_argument("--total-timeout", type=float, default=3600)
    parser.add_argument("--theme", choices=("light", "dark"), default="light")
    parser.add_argument("--validate-only", action="store_true")
    parser.add_argument("--tool", action="append", default=[], help="Check only this exact tool ID; repeat for a subset")
    parser.add_argument("--fixture", action="append", default=[],
                        help="Choose an existing positive fixture, e.g. social-tools:70; one per tool")
    parser.add_argument("--system-fonts", action="store_true",
                        help="Enable normal macOS font fallback, including Unicode glyph coverage")
    args = parser.parse_args()
    records, catalogues, ids = selected_cases(args.fixture)
    if args.tool:
        requested = set(args.tool)
        require(len(requested) == len(args.tool) and requested <= ids, "Subset contains duplicate or unknown tool IDs")
        explicit = {(ref.rpartition(":")[0], int(ref.rpartition(":")[2])) for ref in args.fixture}
        require(all(record["case"]["id"] in requested for record in records
                    if (record["catalogue"], record["index"]) in explicit),
                "Fixture override is outside the requested tool subset")
        records = [record for record in records if record["case"]["id"] in requested]
    dedicated_ids = {"qr-scanner", "timezone-converter", "world-clock", "relative-time", "countdown-timer", "stopwatch", "css-noise-generator", "noise-texture-generator", "placeholder-image"}
    dedicated = [record["case"]["id"] for record in records if record["case"]["id"] in dedicated_ids]
    require(not (args.tool and dedicated), "Scanner, time and generated-image workspaces require dedicated native workflows, not the generic Run-button driver")
    records = [record for record in records if record["case"]["id"] not in dedicated_ids]
    if args.validate_only:
        print(json.dumps({"status": "fixtures-validated-only", "uniqueForms": len(records),
                          "catalogues": len(catalogues), "registeredTools": EXPECTED_TOOLS,
                          "fullCatalogue": len(records) == EXPECTED_TOOLS, "dedicatedWorkflowsExcluded": dedicated, "nativeInputTested": False}))
        return 0
    if sys.platform != "darwin" or args.binary is None:
        parser.error("Requires macOS and an explicit existing candidate binary")
    if not 20 <= args.case_timeout <= 180 or not 60 <= args.total_timeout <= 7200:
        parser.error("Use per-case 20–180s and total 60–7200s deadlines")
    binary = existing_executable(args.binary)
    helper = existing_executable(HELPERS / "mobile-native-helper")
    activation_helper = existing_executable(HELPERS / "activate-owned")
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    temporary, data = output / "tmp", output / "app-data"
    for folder in (temporary, data):
        folder.mkdir(mode=0o700)
    report = {
        "status": "running", "mode": "macOS desktop native Run buttons", "theme": args.theme,
        "binary": str(binary), "binarySha256": digest(binary),
        "harnessSha256": digest(Path(__file__)), "catalogues": catalogues,
        "systemFontsEnabled": args.system_fonts, "fixtureOverrides": args.fixture,
        "expectedForms": len(records), "registeredTools": EXPECTED_TOOLS,
        "fullCatalogue": len(records) == EXPECTED_TOOLS, "dedicatedWorkflowsExcluded": dedicated,
        "activationHelperSha256": digest(activation_helper), "apiRunCalls": 0, "nativeRunCalls": 0,
        "nativeRoundtripCalls": 0, "resetCalls": 0, "retainedImages": [],
        "checks": [{"id": record["case"]["id"], "catalogue": record["catalogue"],
                    "caseIndex": record["index"], "status": "not_run"} for record in records],
        "limitations": [
            "One positive fixture per tool; inputs/options are populated by API, not edited natively.",
            "Native scrolling and clicking prove Run reachability and fixture output, not every field or option.",
            "One desktop viewport/theme per run; no Android, Windows, keyboard or screen-reader acceptance.",
            "No clipboard, file picker, installed application, external network or security-audit acceptance.",
            "A few retained screenshots require review; no claim of visual review for every form.",
        ],
    }
    process = None
    candidate = native = None
    started = time.monotonic()
    retained_bytes = retained_failures = 0
    previous_handler = signal.getsignal(signal.SIGALRM)

    def total_timeout(_number, _frame):
        raise CheckFailure("Total native form deadline exceeded")

    def retain_image(tool_id, kind, index):
        nonlocal retained_bytes, retained_failures
        working = output / "working.png"
        # Never preserve generated key/token output or secret-bearing forms.
        if tool_id not in SAFE_REPRESENTATIVES or not working.is_file():
            return
        if len(report["retainedImages"]) >= 8 or (kind == "failure" and retained_failures >= 2):
            return
        size = working.stat().st_size
        if size > MAX_CAPTURE_BYTES or retained_bytes + size > MAX_RETAINED_BYTES:
            return
        target = output / f"{kind}-{index:03d}.png"
        shutil.copyfile(working, target)
        retained_bytes += size
        retained_failures += kind == "failure"
        report["retainedImages"].append({"id": tool_id, "kind": kind, "file": target.name, "bytes": size})

    signal.signal(signal.SIGALRM, total_timeout)
    signal.setitimer(signal.ITIMER_REAL, args.total_timeout)
    try:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "TMPDIR": str(temporary),
               "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1",
               "PDFCRAFT_SYSTEM_FONTS": "1" if args.system_fonts else "0",
               "POLYMATH_DATA_DIR": str(data)}
        if "HOME" in os.environ:
            env["HOME"] = os.environ["HOME"]
        process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, cwd=output,
                                   stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        report["ownedPid"] = process.pid
        candidate = Candidate(process, endpoint, started + args.total_timeout)
        startup_deadline = min(started + 60, candidate.deadline)
        while True:
            try:
                candidate.record()
                break
            except (FileNotFoundError, json.JSONDecodeError):
                require(process.poll() is None, "Candidate exited during startup")
                require(time.monotonic() < startup_deadline, "Candidate startup timed out")
                time.sleep(.1)
        tools = candidate.call("app.utilities.list")["tools"]
        require(len(tools) == EXPECTED_TOOLS and {tool["id"] for tool in tools} == ids,
                "Candidate registry does not match the complete fixture catalogue")
        defaults = {tool["id"]: {field["key"]: field["default"] for field in tool["fields"]} for tool in tools}
        require(all(len(defaults[t["id"]]) == len(t["fields"]) for t in tools), "Duplicate registry field")
        require(all(isinstance(v, str) for fields in defaults.values() for v in fields.values()), "Invalid registry defaults")
        native = FormNative(binary, helper, output, report, candidate)
        native.activation_helper = activation_helper
        candidate.call("app.workspace", {"workspace": "utilities"})
        candidate.call("app.theme", {"dark": args.theme == "dark"})
        candidate.call("app.window.show")
        resized = subprocess.run([str(activation_helper), str(process.pid), native.window_title, "--size", "1280", "900"],
                                 capture_output=True, text=True, timeout=min(20, native.remaining()))
        report["windowSetup"] = strict_json(resized.stdout)
        require(resized.returncode == 0, "Owned desktop window could not be sized")
        native.working_shot()
        bounds = native.window["bounds"]
        require(abs(bounds["Width"] - 1280) <= 8 and abs(bounds["Height"] - 900) <= 35,
                "Desktop test viewport was not applied")
        report["viewport"] = {"width": bounds["Width"], "height": bounds["Height"]}

        def run_native(tool_id, text, parameters, used_ids, detail):
            require(tool_id in defaults and set(parameters) <= set(defaults[tool_id]), "Invalid fixture parameters")
            state = candidate.call("app.utilities.open", {"id": tool_id, "input": text,
                                   "parameters": {**defaults[tool_id], **parameters}}, native.deadline)
            used_ids.add(tool_id)
            require(state.get("selected") == tool_id and state.get("running") is False
                    and state.get("output") is None and state.get("error") is None,
                    "Fresh form was not prepared without execution")
            label = {"git-commands": "Find commands", "gitignore-generator": "Generate .gitignore",
                     "cron-helper": "Calculate next runs"}.get(tool_id)
            if tool_id in {"yaml-formatter", "yaml-json"}:
                operation = parameters.get("operation", defaults[tool_id].get("operation"))
                label = {"Format YAML": "Format YAML", "YAML to JSON": "Convert to JSON",
                         "JSON to YAML": "Convert to YAML"}[operation]
            elif tool_id in {"sql-formatter", "sql-minifier"}:
                operation = parameters.get("mode", defaults[tool_id].get("mode"))
                label = {"Format": "Format SQL", "Minify": "Minify SQL"}[operation]
            if label is None:
                label = "Generate code" if tool_id in CODE_GENERATORS else "Search references" if tool_id in {"ascii-table", "http-status", "http-headers-reference", "mime-lookup"} else "Run tool"
            detail.update(native.click_run(label))
            report["nativeRunCalls"] += 1
            native.phase = "await-run-result"
            while True:
                state = candidate.call("app.utilities.inspect", deadline=native.deadline)
                require(state.get("selected") == tool_id, "Native click navigated away from the selected form")
                require(state.get("error") is None, "Utility returned an error after native Run")
                if state.get("running") is False and isinstance(state.get("output"), str):
                    return state
                require(time.monotonic() < native.deadline, "Native Run did not produce a result before deadline")
                time.sleep(.08)

        for index, (record, check) in enumerate(zip(records, report["checks"]), 1):
            require(time.monotonic() < candidate.deadline, "Total native form deadline exceeded")
            require(process.poll() is None, "Owned candidate exited")
            check["status"] = "running"
            case_started = time.monotonic()
            native.deadline = min(case_started + args.case_timeout, candidate.deadline)
            used_ids = set()
            native.diagnostics = []
            native.phase = "prepare-form"
            try:
                case = record["case"]
                state = run_native(case["id"], case["input"], record["parameters"], used_ids, check)

                def reopen_envelope(text, options):
                    detail = {}
                    result = run_native("decrypt-text", text, options, used_ids, detail)
                    report["nativeRoundtripCalls"] += 1
                    check["nativeRoundtrip"] = detail
                    return result

                check_output(record, state, reopen_envelope)
                check.update(status="passed", outputBytes=len(state["output"].encode()), extension=state["extension"],
                             expectationMatched=True, nativeRunReachable=True)
                if case["id"] in SAFE_REPRESENTATIVES:
                    native.working_shot()
                    retain_image(case["id"], "representative", index)
            except (Exception, KeyboardInterrupt) as error:
                message = str(error) if isinstance(error, CheckFailure) else type(error).__name__
                check.update(status="failed", error=message)
                retain_image(check["id"], "failure", index)
                if isinstance(error, (KeyboardInterrupt, NativeOwnershipFailure)):
                    raise
            finally:
                check["durationSeconds"] = round(time.monotonic() - case_started, 3)
                check["lastPhase"] = native.phase
                check["diagnostics"] = list(native.diagnostics)
                # Every session here belongs to an explicit synthetic fixture; clear it
                # after inspection so the eight-session guard never evicts unseen work.
                native.deadline = min(time.monotonic() + 10, candidate.deadline)
                try:
                    for tool_id in sorted(used_ids):
                        candidate.call("app.utilities.reset", {"id": tool_id}, native.deadline)
                        report["resetCalls"] += 1
                    cleared = candidate.call("app.utilities.inspect", deadline=native.deadline)
                    require(cleared.get("unsaved") is False and cleared.get("running") is False
                            and cleared.get("output") is None and cleared.get("error") is None,
                            "Synthetic fixture reset was not verified")
                    check["resetVerified"] = True
                except (Exception, KeyboardInterrupt):
                    check.update(status="failed", error="Synthetic fixture reset failed", resetVerified=False)
                    raise
                check["resetIds"] = sorted(used_ids)
                check["resetReason"] = "checked synthetic fixture" if check["status"] == "passed" else "failed owned synthetic fixture"
                if index % 10 == 0 or check["status"] == "failed":
                    print(json.dumps({"attemptedForms": index, "totalForms": len(records),
                                      "passedForms": sum(c["status"] == "passed" for c in report["checks"])}), flush=True)
        report["binarySha256After"] = digest(binary)
        require(report["binarySha256After"] == report["binarySha256"], "Candidate changed during native checks")
        report["status"] = "passed" if all(c["status"] == "passed" for c in report["checks"]) else "failed"
    except (Exception, KeyboardInterrupt) as error:
        message = str(error) if isinstance(error, CheckFailure) else type(error).__name__
        report.update(status="failed", error=message)
        for check in report["checks"]:
            if check["status"] == "running":
                check.update(status="failed", error=message)
            elif check["status"] == "not_run":
                check["reason"] = "Run stopped before this form: " + message
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous_handler)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if process is not None and endpoint.exists():
            try:
                if endpoint.is_file() and not endpoint.is_symlink() and endpoint.stat().st_size <= 8192 and strict_json(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
                else:
                    report["endpointCleanup"] = "Ownership could not be verified"
            except (OSError, ValueError, CheckFailure):
                report["endpointCleanup"] = "Ownership could not be verified"
        (output / "working.png").unlink(missing_ok=True)
        for folder in (temporary, data):
            if folder.is_dir() and not folder.is_symlink() and folder.parent == output:
                shutil.rmtree(folder)
        report["passedForms"] = sum(c["status"] == "passed" for c in report["checks"])
        report["failedForms"] = sum(c["status"] == "failed" for c in report["checks"])
        report["notRunForms"] = sum(c["status"] == "not_run" for c in report["checks"])
        report["retainedImageBytes"] = retained_bytes
        report["durationSeconds"] = round(time.monotonic() - started, 3)
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "passedForms": report["passedForms"],
                          "failedForms": report["failedForms"], "notRunForms": report["notRunForms"],
                          "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
