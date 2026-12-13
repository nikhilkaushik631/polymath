#!/usr/bin/env python3
"""Bounded Mac tool-library captures and one native discovery/run/return workflow.

Uses an existing candidate and helpers. No builds, clipboard, export, installed
app control or network. Input text is a synthetic API fixture; category, search,
tool opening, Run and return use owned native input. Captures preserve focus.
--capture-only records visual evidence without claiming interaction acceptance.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import signal
import statistics
import struct
import subprocess
import sys
import tempfile
import time
import traceback

from native_control_geometry import inspect_button
from utilities_all_forms_native import FormNative, HELPERS, existing_executable, exact_control_boxes
from utilities_catalogue_smoke import ROOT, Candidate, CheckFailure, digest, require, strict_json

MAX_BYTES = 32 * 1024 * 1024
CAPTURE_BUDGET = MAX_BYTES - 1024 * 1024  # Reserve space for JSON/diagnostics.


def captured_theme(path):
    """Check the captured canvas, not only the requested app theme/state."""
    from utilities_design_native import png_pixels
    width, height, channels, rows = png_pixels(path)
    samples = []
    for y in (.24, .32, .40, .48, .56):
        row = rows[int(height * y)]
        for x in (.35, .45, .55, .65, .75, .85, .93):
            offset = int(width * x) * channels
            red, green, blue = row[offset:offset + 3]
            samples.append(round(.2126 * red + .7152 * green + .0722 * blue, 2))
    median = statistics.median(samples)
    return {"theme": "dark" if median < 80 else "light" if median > 180 else "unknown",
            "medianCanvasLuminance": median, "sampleCount": len(samples)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--activation-helper", type=Path, default=HELPERS / "activate-owned")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-dashboard-native")
    parser.add_argument("--timeout", type=int, default=160)
    parser.add_argument("--capture-only", action="store_true")
    parser.add_argument("--desktop-width", type=int, choices=(1280, 1600), default=1280,
                        help="1600 exercises the wide tool-card layout at125%% scale")
    args = parser.parse_args()
    if sys.platform != "darwin" or not 60 <= args.timeout <= 165:
        parser.error("Requires macOS and timeout60–165seconds; cleanup is separately bounded")
    binary, helper, activation = map(existing_executable, (args.binary, args.helper, args.activation_helper))
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    for name in ("tmp", "app-data"):
        (output / name).mkdir(mode=0o700)
    report = {
        "status": "running", "captureOnly": args.capture_only, "nativeInteractionAccepted": False,
        "binarySha256": digest(binary), "harnessSha256": digest(Path(__file__)),
        "helperSha256": digest(helper), "activationHelperSha256": digest(activation),
        "checks": [], "captures": [], "nativeRunCalls": 0, "apiRunCalls": 0,
        "visualReview": "pending",
        "limitations": [
            "Visual quality requires review of the retained screenshots.",
            "One kept JSON formatter fixture; output/extension/unsaved preservation only. Headless regressions verify private input/options retention.",
            "No complete catalogue, import/export, clipboard or native field-editing acceptance.",
            "Requested narrow Mac geometry may be constrained by the native minimum; actual bounds are recorded.",
            "No Android, Windows, packaged release or security-audit acceptance.",
        ],
    }
    process = candidate = native = None
    started = time.monotonic()
    deadline = started + args.timeout
    old_handler = signal.getsignal(signal.SIGALRM)

    def artifact_bytes():
        return sum(path.stat().st_size for path in output.rglob("*") if path.is_file())

    def budget():
        require(time.monotonic() < deadline, "Dashboard native deadline exceeded")
        require(artifact_bytes() <= CAPTURE_BUDGET, "Dashboard artifacts exceed32MiB")

    def wait(predicate, message, seconds=12):
        until = min(deadline, time.monotonic() + seconds)
        while time.monotonic() < until:
            budget()
            value = predicate()
            if value:
                return value
            time.sleep(.1)
        raise CheckFailure(message)

    def inspect():
        state = candidate.call("app.utilities.inspect")
        report["lastState"] = state
        return state

    def capture(name, expected=(), expected_dark=None):
        budget()
        theme_receipt = None
        missing = []
        for attempt in range(3):
            path, rows = native.shot(name)
            text = " ".join(row["text"] for row in rows).casefold()
            missing = [label for label in expected if label.casefold() not in text]
            theme_ready = True
            if expected_dark is not None:
                theme_receipt = captured_theme(path)
                report.setdefault("themeCaptures", []).append({"file": path.name, "attempt": attempt + 1,
                    "expected": "dark" if expected_dark else "light", **theme_receipt})
                theme_ready = theme_receipt["theme"] == ("dark" if expected_dark else "light")
            if theme_ready and not missing:
                break
            budget()
            time.sleep(.2)
        if expected_dark is not None:
            require(theme_receipt["theme"] == ("dark" if expected_dark else "light"),
                    "Captured canvas did not show the requested theme: " + name)
        if artifact_bytes() > CAPTURE_BUDGET:
            path.unlink(missing_ok=True)
            raise CheckFailure("Capture would exceed32MiB artifact cap; removed it")
        text = " ".join(row["text"] for row in rows).casefold()
        missing = [label for label in expected if label.casefold() not in text]
        report["captures"].append({"file": path.name, "bounds": dict(native.window["bounds"]),
                                   "ocr": rows, "missingLabels": missing})
        require(not missing, "Dashboard capture missing expected text: " + ", ".join(missing))
        budget()

    def resize(width, height, constrained=False):
        budget()
        native.raise_window()
        result = subprocess.run([str(activation), str(process.pid), native.window_title,
                                 "--size", str(width), str(height)], capture_output=True,
                                text=True, timeout=min(8, native.remaining()))
        receipt = strict_json(result.stdout)
        report.setdefault("resizeReceipts", []).append(receipt)
        require(result.returncode == 0 and receipt.get("status") == "ready"
                and receipt.get("frontmostPid") == process.pid and receipt.get("hitPid") == process.pid,
                "Owned dashboard resize failed")
        time.sleep(.25)
        native.working_shot()
        actual = dict(native.window["bounds"])
        applied = abs(actual["Width"] - width) < 10 and abs(actual["Height"] - height) < 40
        report.setdefault("viewports", []).append({"requested": [width, height], "actual": actual,
                                                   "requestedSizeApplied": applied})
        require(applied or constrained, "Dashboard desktop viewport was not applied")
        if not applied:
            report["limitations"].append("Requested800×650capture used native minimum instead; it does not prove compact dashboard layout.")
        budget()

    def ocr_button_point(label):
        resized = report.get("resizeReceipts", [])[-1:]
        require(resized and resized[0].get("fullscreenState") == "false"
                and resized[0].get("status") == "ready",
                "OCR fallback requires an explicit non-fullscreen resize receipt")
        expected_bounds = resized[0].get("bounds")
        require(isinstance(expected_bounds, dict), "Resize receipt lacks native bounds")
        previous = None
        for _ in range(2):
            path = native.working_shot()  # Observation only, no focus change.
            bounds = dict(native.window["bounds"])
            require(native.window.get("title") == native.window_title and native.window.get("onScreen") is True,
                    "OCR fallback capture is not the exact visible owned window")
            require(all(abs(bounds[key] - expected_bounds[key]) <= 2 for key in ("X", "Y", "Width", "Height")),
                    "Window differs from normal resize receipt; OCR fallback refused")
            with path.open("rb") as stream:
                header = stream.read(24)
            require(header[:8] == b"\x89PNG\r\n\x1a\n", "Invalid fallback capture")
            width, height = struct.unpack("!II", header[16:24])
            scales = (width / bounds["Width"], height / bounds["Height"])
            require(.9 <= scales[0] <= 4.1 and abs(scales[0] - scales[1]) <= .02,
                    "Capture aspect/scale does not match normal window geometry")
            rows = strict_json(native.call("ocr-rects", str(path)))
            if label == "Data":
                matches = strict_json(native.call("ocr-phrase", str(path), label))
                # The Data navigation target is in the leftmost fifth of this
                # verified desktop window; Structured data lives in main content.
                matches = [box for box in matches if box["x"] + box["width"] < .2
                           and (1 - box["y"] - box["height"]) * bounds["Height"] > 100]
            elif label == "All utilities":
                matches = strict_json(native.call("ocr-phrase", str(path), label))
            elif label == "Workspaces":
                matches = strict_json(native.call("ocr-phrase", str(path), label))
                matches = [box for box in matches if box["x"] + box["width"] < .25
                           and (1 - box["y"] - box["height"]) > .5]
            else:
                matches = exact_control_boxes(rows, label)
                filters = strict_json(native.call("ocr-phrase", str(path), "Clear filters"))
                require(len(filters) == 1, "Cannot distinguish result tool from search input")
                cutoff = (1 - filters[0]["y"]) * bounds["Height"]
                matches = [box for box in matches if box["x"] > .2
                           and (1 - box["y"] - box["height"]) * bounds["Height"] > cutoff]
            require(len(matches) == 1, "OCR fallback target is missing or ambiguous: " + label)
            box = matches[0]
            point = {"x": bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"],
                     "y": bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"]}
            require(bounds["X"] < point["x"] < bounds["X"] + bounds["Width"]
                    and bounds["Y"] < point["y"] < bounds["Y"] + bounds["Height"],
                    "OCR fallback point is outside owned window")
            sample = tuple(bounds[key] for key in ("X", "Y", "Width", "Height")) + scales + (point["x"], point["y"])
            if previous is not None:
                require(all(abs(a - b) <= 1 for a, b in zip(previous[:4] + previous[6:], sample[:4] + sample[6:]))
                        and all(abs(a - b) <= .01 for a, b in zip(previous[4:6], sample[4:6])),
                        "OCR fallback geometry did not remain stable across two captures")
                report.setdefault("ocrFallbacks", []).append({"label": label, "bounds": bounds,
                    "point": point, "scales": scales, "stableCaptures": 2, "fullscreen": False})
                return point
            previous = sample
            time.sleep(.15)
        raise CheckFailure("OCR fallback could not establish stable geometry")

    def click_button(label):
        budget()
        native.raise_window()
        receipt = inspect_button(process.pid, native.window_title, label,
                                 timeout=min(4.0, native.remaining()))
        report.setdefault("buttonGeometry", []).append(receipt)
        matches = receipt.get("matches", [])
        require(receipt.get("status") not in ("ambiguous", "ambiguous_window") and len(matches) <= 1,
                "Accessible button is ambiguous; fallback forbidden: " + label)
        require(not any(match.get("enabled") is False for match in matches),
                "Accessible button is disabled; fallback forbidden: " + label)
        if receipt.get("status") == "matched" and matches[0].get("enabled") is True and matches[0].get("point"):
            point, bounds = matches[0]["point"], receipt.get("windowRect")
            require(bounds and bounds["x"] < point["x"] < bounds["x"] + bounds["width"]
                    and bounds["y"] < point["y"] < bounds["y"] + bounds["height"],
                    "Button lies outside owned window: " + label)
            native.window = {"bounds": {"X": bounds["x"], "Y": bounds["y"],
                                         "Width": bounds["width"], "Height": bounds["height"]}}
        else:
            require(receipt.get("status") in ("limited", "no_match", "missing_geometry", "matched"),
                    "Owned accessibility window unavailable; fallback forbidden: " + label)
            point = ocr_button_point(label)
        native.event("click", point["x"], point["y"])
        budget()

    def alarm(*_):
        raise CheckFailure("Dashboard native total deadline exceeded")

    signal.signal(signal.SIGALRM, alarm)
    signal.setitimer(signal.ITIMER_REAL, args.timeout)
    try:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "TMPDIR": str(output / "tmp"),
               "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0",
               "POLYMATH_DATA_DIR": str(output / "app-data")}
        if "HOME" in os.environ:
            env["HOME"] = os.environ["HOME"]
        # No unbounded child log: the report retains only scoped synthetic state.
        process = subprocess.Popen([str(binary), "--control", str(endpoint)], cwd=output, env=env,
                                   stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        report["ownedPid"] = process.pid
        candidate = Candidate(process, endpoint, deadline)
        wait(endpoint.is_file, "Candidate endpoint did not appear", 30)
        candidate.record()
        native = FormNative(binary, helper, output, report, candidate)
        native.activation_helper = activation
        tools = candidate.call("app.utilities.list")["tools"]
        formatter = next(tool for tool in tools if tool["id"] == "json-formatter")
        require(len(tools) == 67 and all(tool["id"] != "uppercase" for tool in tools), "Enabled scope changed")
        report["toolCount"] = len(tools)
        candidate.call("app.utilities.browse", {"category": ""})
        for width, height, constrained, layout in [(args.desktop_width, 900, False, "desktop"), (1280, 800, False, "medium"), (800, 650, True, "narrow-request")]:
            resize(width, height, constrained)
            for dark in (False, True):
                candidate.call("app.theme", {"dark": dark})
                time.sleep(.15)
                capture(layout + ("-dark" if dark else "-light"), ("Selected tools", "Search tools"), expected_dark=dark)
                if layout == "narrow-request" and not args.capture_only:
                    click_button("Workspaces")
                    suffix = "-dark" if dark else "-light"
                    capture("sidebar-menu" + suffix,
                            ("Documents", "PDF Tools", "Images", "Media tools", "Compress"),
                            expected_dark=dark)
                    native.event("keymod", 53, "", "direct")
                    capture("sidebar-menu-dismissed" + suffix,
                            ("Selected tools", "Workspaces"), expected_dark=dark)
                    dismissed_text = " ".join(row["text"] for row in report["captures"][-1]["ocr"]).casefold()
                    require("media tools" not in dismissed_text and "compress" not in dismissed_text,
                            "Escape did not dismiss the workspace menu")
                    require(process.poll() is None, "Escape closed the app instead of the workspace menu")
                    report["checks"].append({"id": "short-sidebar-workspaces" + suffix,
                                             "status": "passed", "allFiveDestinationsVisible": True,
                                             "escapeDismissedMenuWithoutClosingApp": True})
        if args.capture_only:
            report["status"] = "captures-only"
        else:
            resize(args.desktop_width, 900)
            candidate.call("app.theme", {"dark": False})
            click_button("Data")
            wait(lambda: inspect().get("browse", {}).get("category") == "Data", "Native category click did not filter Data")
            native.raise_window()
            native.event("keymod", 40, "cmd", "direct")  # Cmd+K
            native.event("text", "json formatter")
            wait(lambda: inspect().get("browse", {}).get("query") == "json formatter", "Cmd+K did not focus the tool search")
            capture("category-search", (formatter["name"], "Search tools"))
            click_button(formatter["name"])
            wait(lambda: inspect().get("selected") == "json-formatter", "Native tool selection failed")
            prepared = candidate.call("app.utilities.open", {"id": "json-formatter", "input": '{"title":"Polymath café","exact":9007199254740993}', "parameters": {"indent":"4 spaces"}})
            require(prepared.get("output") is None and prepared.get("running") is False, "Synthetic input unexpectedly executed")
            capture("tool-before-run", (formatter["name"], "Result will appear here", "Run tool"))
            native.click_run()
            report["nativeRunCalls"] += 1

            def completed():
                state = inspect()
                require(state.get("error") is None and state.get("selected") == "json-formatter", "JSON formatter native run failed")
                return state if not state.get("running") and state.get("output") == json.dumps({"title":"Polymath café","exact":9007199254740993}, ensure_ascii=False, sort_keys=True, indent=4) else None

            original = wait(completed, "Native Run did not produce the expected formatted JSON result")
            capture("tool-workspace", (formatter["name"], "Reset tool", "Result"))
            candidate.call("app.theme", {"dark": True})
            capture("tool-workspace-dark", (formatter["name"], "Result"), expected_dark=True)
            candidate.call("app.theme", {"dark": False})
            native.scroll(2000)
            click_button("All utilities")
            wait(lambda: inspect().get("selected") is None, "All utilities did not return to the dashboard")
            returned = inspect()
            require(returned.get("browse", {}).get("category") == "Data"
                    and returned["browse"].get("query") == "json formatter", "Returning lost category/search context")
            capture("return-preserves-search", (formatter["name"], "Search tools"))
            click_button(formatter["name"])
            def reopened():
                state = inspect()
                return state if state.get("selected") == "json-formatter" else None

            restored = wait(reopened, "Native reopen failed")
            require(all(key in restored and key in original and restored[key] == original[key]
                        for key in ("output", "extension", "unsaved")),
                    "Dashboard navigation changed the result/extension/unsaved state")
            require(original["unsaved"] is True and restored["unsaved"] is True,
                    "Returning made the unfinished tool appear saved")
            require(restored.get("running") is False, "Dashboard reopen reran the tool")
            report["checks"].append({"id": "category-search-run-return", "status": "passed",
                                     "nativeRunCalls": 1, "retainedOutputExtensionAndUnsaved": True,
                                     "privateInputOptionsVerified": False})
            resize(800, 650, constrained=True)
            capture("tool-narrow", (formatter["name"], "Run tool"))
            require(inspect().get("output") == original["output"], "Resizing changed the result")
            resize(args.desktop_width, 900)
            candidate.call("app.utilities.open", {"id": "json-formatter", "input": "{invalid-json", "parameters": {"indent":"4 spaces"}})
            native.click_run()
            report["nativeRunCalls"] += 1
            failed = wait(lambda: (state if state.get("error") and not state.get("running") else None)
                          if (state := inspect()) else None, "Malformed JSON did not show a bounded error")
            require(failed.get("output") is None, "Malformed input kept a stale successful result")
            capture("tool-error", ("Unable to run this tool", "Run tool"))
            resize(800, 650, constrained=True)
            capture("tool-error-narrow", ("Unable to run this tool", "Run tool"))
            report["checks"].append({"id": "narrow-form-and-invalid-input", "status": "passed",
                                      "resizePreservedOutput": True, "staleOutputCleared": True})
            report["nativeInteractionAccepted"] = True
            report["status"] = "passed"
        require(digest(binary) == report["binarySha256"], "Candidate changed during dashboard checks")
    except (Exception, KeyboardInterrupt) as error:
        report.update(status="failed", error=str(error) if isinstance(error, CheckFailure) else type(error).__name__)
        (output / "failure.txt").write_text(traceback.format_exc())
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, old_handler)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=2)
        if endpoint.is_file() and not endpoint.is_symlink() and process is not None:
            try:
                if strict_json(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                pass
        # The transient working capture is unnecessary once named evidence exists.
        (output / "working.png").unlink(missing_ok=True)
        report["durationSeconds"] = round(time.monotonic() - started, 2)
        report["artifactBytes"] = artifact_bytes()
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] in ("passed", "captures-only") else 1


if __name__ == "__main__":
    raise SystemExit(main())
