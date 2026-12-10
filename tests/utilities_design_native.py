#!/usr/bin/env python3
"""Eight Design tools in an existing Mac candidate, using native Run/Preview.

Only synthetic catalogue inputs and an owned disposable app process. Reuses
compiled helpers; no build, clipboard, export, external URLs or permission edits.
Automated state/output/OCR/pixel checks complement required screenshot review.
Preview input targets use unique painted headings and full-window OCR geometry;
missing geometry fails explicitly. Captures never reactivate the candidate.
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
from pathlib import Path
import signal
import struct
import subprocess
import sys
import tempfile
import time
import traceback
import zlib

from utilities_all_forms_native import FormNative, HELPERS, existing_executable, exact_control_boxes
from utilities_catalogue_smoke import (
    ROOT, Candidate, CheckFailure, check_output, digest, expectation, require, strict_json,
)

CATALOGUE = ROOT / "docs/testing/utilities-design-generators.json"
TITLES = {
    "palette-generator": ("#ff0000", "#00ffff"),
    "css-blob-generator": ("Organic rounded shape",),
    "css-pattern-generator": ("Repeating pattern",),
    "mesh-gradient-generator": ("Layered mesh",),
    "css-button-generator": ("Button states", "Default", "Hover"),
    "glassmorphism-generator": ("Translucent panel",),
    "neumorphism-generator": ("Paired surface lighting",),
    "neo-brutalism-generator": ("Hard-edge panel",),
}
MAX_ARTIFACT_BYTES = 180 * 1024 * 1024


def options_scroll_point(bounds, result_top):
    """Point inside the form, above its fixed result panel, in screen points."""
    values = [bounds.get(key) for key in ("X", "Y", "Width", "Height")] + [result_top]
    require(all(isinstance(value, (int, float)) and not isinstance(value, bool)
                and math.isfinite(value) for value in values), "Invalid options geometry")
    # The desktop outer margin is 20 egui points at 125% = 25 screen points.
    # The old 18-point gutter was outside the scroll viewport. Match the
    # shared FormNative target, without moving down into the native preview.
    x, y = bounds["Width"] - 40, result_top - 35
    require(270 < x < bounds["Width"] - 25
            and 120 < y < result_top < bounds["Height"] - 20,
            "Invalid options scrolling target")
    return bounds["X"] + x, bounds["Y"] + y


def records():
    selected = {}
    for index, case in enumerate(strict_json(CATALOGUE.read_text())["cases"]):
        extension, checks, parameters = expectation(case, "design-generators")
        selected.setdefault(case["id"], {"case": case, "index": index, "catalogue": "design-generators",
                                       "extension": extension, "checks": checks, "parameters": parameters})
    require(set(selected) == set(TITLES), "Design fixture IDs differ from the eight intended tools")
    return selected


def normalized_ocr(text):
    # Vision separates monospace glyphs and reads zero as capital O:
    # saved synthetic evidence contains "#f f 0000", "#OOf f f f", "#ffOOOO".
    # Correct only six-character HEX-shaped tokens beginning with #; leave
    # prose and other numbers untouched. Exact API output and swatch pixels
    # independently verify the palette, rather than relying on OCR alone.
    return re.sub(r"#[0-9a-fA-FO](?:\s*[0-9a-fA-FO]){5}(?![0-9a-fA-FO])",
                  lambda match: re.sub(r"\s+", "", match.group()).replace("O", "0"), text)


def png_pixels(path):
    """Read only bounded native 8-bit RGB/RGBA PNGs, without an image dependency."""
    data = path.read_bytes()
    require(len(data) <= 16 * 1024 * 1024 and data[:8] == b"\x89PNG\r\n\x1a\n", "Unsupported native capture")
    position, compressed, header = 8, bytearray(), None
    while position + 12 <= len(data):
        size, kind = struct.unpack_from("!I4s", data, position)
        require(size <= len(data) - position - 12, "Truncated PNG chunk")
        body = data[position + 8:position + 8 + size]
        if kind == b"IHDR":
            header = struct.unpack("!IIBBBBB", body)
        elif kind == b"IDAT":
            compressed.extend(body)
        position += size + 12
        if kind == b"IEND":
            break
    require(header is not None, "Missing PNG header")
    width, height, depth, kind, compression, filtering, interlace = header
    require(depth == 8 and kind in (2, 6) and compression == filtering == interlace == 0
            and 0 < width * height <= 12_000_000, "Unsupported native PNG pixel format")
    channels = 3 if kind == 2 else 4
    stride = width * channels
    expected = height * (stride + 1)
    inflater = zlib.decompressobj()
    raw = inflater.decompress(compressed, expected + 1)
    require(len(raw) == expected and inflater.eof, "PNG decoded size differs")
    rows, previous = [], bytearray(stride)
    for y in range(height):
        offset = y * (stride + 1)
        mode, row = raw[offset], bytearray(raw[offset + 1:offset + 1 + stride])
        require(mode <= 4, "Unknown PNG row filter")
        for x in range(stride):
            left = row[x - channels] if x >= channels else 0
            up = previous[x]
            corner = previous[x - channels] if x >= channels else 0
            if mode == 1:
                predictor = left
            elif mode == 2:
                predictor = up
            elif mode == 3:
                predictor = (left + up) // 2
            elif mode == 4:
                base = left + up - corner
                distances = (abs(base - left), abs(base - up), abs(base - corner))
                predictor = (left, up, corner)[distances.index(min(distances))]
            else:
                predictor = 0
            row[x] = (row[x] + predictor) & 255
        rows.append(row)
        previous = row
    return width, height, channels, rows


def palette_pixels(path):
    width, height, channels, rows = png_pixels(path)
    counts = {"red": 0, "cyan": 0}
    for row in rows[height // 3:]:
        for x in range(0, len(row), channels * 2):
            r, g, b = row[x:x + 3]
            counts["red"] += r >= 235 and g <= 25 and b <= 25
            counts["cyan"] += r <= 25 and g >= 235 and b >= 235
    require(all(value > 300 for value in counts.values()), "Expected red/cyan swatch areas were not rendered")
    return counts


class DesignNative(FormNative):
    def click_control(self, label):
        self.raise_window()
        path = self.working_shot()
        matches = exact_control_boxes(strict_json(self.call("ocr-rects", str(path))), label)
        bounds = self.window["bounds"]
        # Controls live in the form/result column, never the left catalogue.
        matches = [box for box in matches if box["x"] * bounds["Width"] > 270
                   and (1 - box["y"] - box["height"]) * bounds["Height"] > 105]
        require(len(matches) == 1, "Expected one visible Design control: " + label)
        box = matches[0]
        self.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"],
                   bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--window-helper", type=Path, default=HELPERS / "mobile-window")
    parser.add_argument("--activation-helper", type=Path, default=HELPERS / "activate-owned")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-design-native")
    parser.add_argument("--timeout", type=int, default=720)
    parser.add_argument("--validate-only", action="store_true")
    args = parser.parse_args()
    cases = records()
    if args.validate_only:
        print(json.dumps({"status": "fixtures-validated-only", "tools": len(cases), "nativeTested": False}))
        return 0
    if sys.platform != "darwin" or args.binary is None or not 120 <= args.timeout <= 1200:
        parser.error("Requires macOS, an existing --binary and timeout120–1200seconds")
    binary, helper, window_helper, activation_helper = map(existing_executable,
        (args.binary, args.helper, args.window_helper, args.activation_helper))
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    for name in ("tmp", "app-data"):
        (output / name).mkdir(mode=0o700)
    report = {"status": "running", "checks": [], "nativeRunCalls": 0, "apiRunCalls": 0, "designToolCount": 8,
              "binarySha256": digest(binary), "harnessSha256": digest(Path(__file__)),
              "helperSha256": digest(helper), "windowHelperSha256": digest(window_helper),
              "activationHelperSha256": digest(activation_helper),
              "catalogueSha256": digest(CATALOGUE), "visualReview": {"status": "pending", "screenshots": []},
              "limitations": ["Eight first positive fixtures; other parameters require core suites.",
                              "Eight Design Run/Preview actions use native clicks; two existing contrast-checker reference calculations use typed API execution.",
                              "Palette follow-up uses a native click; return selection uses typed navigation without replacing either session.",
                              "Focus appearance and all CSS visual quality require screenshot review.",
                              "No held-pointer pressed-state, clipboard, export, Android, Windows, network or security-audit acceptance."]}
    process = native = candidate = None
    started = time.monotonic()
    old_handler = signal.getsignal(signal.SIGALRM)

    def budget():
        require(time.monotonic() < started + args.timeout, "Design native deadline exceeded")
        require(sum(p.stat().st_size for p in output.rglob("*") if p.is_file()) <= MAX_ARTIFACT_BYTES,
                "Design native artifact budget exceeded")

    def wait(predicate, message, seconds=20):
        end = min(started + args.timeout, time.monotonic() + seconds)
        while time.monotonic() < end:
            budget()
            value = predicate()
            if value:
                return value
            time.sleep(.12)
        raise CheckFailure(message)

    def preview_state():
        state = candidate.call("app.utilities.preview.inspect")
        report["lastPreviewState"] = state
        return state

    def native_ready():
        state = preview_state()
        return state if state.get("key") and state.get("native", {}).get("ready") is True and state["native"].get("visible") is True else None

    def hidden():
        return preview_state().get("native", {}).get("visible") is False

    def capture(name, labels=()):
        budget()
        path, rows = native.shot(name)
        text = "\n".join(normalized_ocr(row["text"]) for row in rows).lower()
        missing = [label for label in labels if label.lower() not in text]
        # Keep the bounded, synthetic screenshot/OCR evidence even when the
        # expectation fails. Reuse the rectangles already read by shot().
        report["visualReview"]["screenshots"].append({"path": str(path), "expectedLabels": labels,
            "missingLabels": missing, "ocr": rows, "bounds": native.window["bounds"]})
        require(not missing, "Expected Design preview text missing: " + name + ": " + ", ".join(missing))
        budget()
        return path

    def resize(width, height, allow_minimum=False):
        native.raise_window()
        result = subprocess.run([str(activation_helper), str(process.pid), native.window_title,
                                 "--size", str(width), str(height)], capture_output=True, text=True,
                                timeout=min(8, native.remaining()))
        status = strict_json(result.stdout)
        report.setdefault("resizeReceipts", []).append(status)
        require(result.returncode == 0 and status.get("status") == "ready"
                and status.get("frontmostPid") == process.pid and status.get("hitPid") == process.pid,
                "Exact owned-window resize failed")
        time.sleep(.35)
        native.working_shot()
        actual = native.window["bounds"]
        applied = abs(actual["Width"] - width) < 10 and abs(actual["Height"] - height) < 40
        report.setdefault("viewports", []).append({"requested": {"width": width, "height": height},
            "actual": actual, "requestedSizeApplied": applied})
        require(applied or allow_minimum, "Requested Design test viewport was not applied")
        if not applied:
            report["limitations"].append("Native minimum window size prevented the requested narrow viewport; constrained screenshots record actual bounds and do not prove800px layout.")

    def canvas_point(label):
        # Locate a unique heading actually painted inside the generated page.
        # OCR is normalized against the full captured window, so this uses no
        # guessed egui zoom or missing content/titlebar coordinate transform.
        native.raise_window()
        path = native.working_shot()
        rows = strict_json(native.call("ocr-rects", str(path)))
        headings = exact_control_boxes(rows, label)
        results = exact_control_boxes(rows, "Result")
        require(len(headings) == len(results) == 1,
                "Cannot locate a unique visible Design page heading/result boundary: " + label)
        box, bounds = headings[0], native.window["bounds"]
        local_y = (1 - box["y"] - box["height"] / 2) * bounds["Height"]
        result_bottom = (1 - results[0]["y"]) * bounds["Height"]
        local_x = (box["x"] + box["width"] / 2) * bounds["Width"]
        require(270 < local_x < bounds["Width"] - 10
                and result_bottom < local_y < bounds["Height"] - 10,
                "Design page heading lies outside the visible result area")
        point = (bounds["X"] + local_x, bounds["Y"] + local_y)
        report.setdefault("canvasTargets", []).append({"label": label, "bounds": bounds,
                                                       "point": point, "source": "visible heading OCR"})
        return point

    def same_result(actual, expected, label):
        require(all(key in actual and key in expected and actual[key] == expected[key]
                    for key in ("output", "extension")), label + " result changed during navigation")

    def palette_draft_visible(path, record):
        # Result swatches repeat the base color; require the original input and
        # chosen mode above the result canvas, rather than accepting those repeats.
        state = candidate.call("app.utilities.inspect")
        canvas = state.get("design_preview", {}).get("canvas")
        require(isinstance(canvas, dict), "Palette canvas was not visible after return")
        rows = strict_json(native.call("ocr-rects", str(path)))
        result_label = exact_control_boxes(rows, "Result")
        require(len(result_label) == 1, "Cannot locate the fixed result boundary")
        limit = (1 - result_label[0]["y"] - result_label[0]["height"]) * native.window["bounds"]["Height"]
        def upper_text(records):
            return "\n".join(normalized_ocr(row["text"]) for row in records
                if (1 - row["y"] - row["height"] / 2) * native.window["bounds"]["Height"] < limit).lower()
        upper = upper_text(rows)
        require(record["case"]["input"].lower() in upper, "Original palette input is not visible in the retained form")
        mode = record["parameters"]["mode"].lower()
        if mode not in upper:
            # Options have their own upper scroll viewport. The mode can sit
            # below the base field even at the native minimum window height.
            result_label = exact_control_boxes(rows, "Result")
            require(len(result_label) == 1, "Cannot locate the boundary above the fixed result panel")
            bounds = native.window["bounds"]
            result_top = (1 - result_label[0]["y"] - result_label[0]["height"]) * bounds["Height"]
            x, y = options_scroll_point(bounds, result_top)
            report.setdefault("optionsScrollTargets", []).append({
                "bounds": dict(bounds), "resultTop": result_top, "point": [x, y],
                "source": "unique visible Result OCR; 40-point interior right margin"})
            native.event("scroll", x, y, 0, -420, "", "pixel")
            path = capture("palette-return-retained-mode")
            rows = strict_json(native.call("ocr-rects", str(path)))
            upper = upper_text(rows)
        require(mode in upper, "Original palette mode is not visible in the retained form")

    def button_feedback(name):
        path = capture(name)
        boxes = strict_json(native.call("ocr-rects", str(path)))
        rows = [box["text"] for box in boxes]
        for label, expected in contrast_references.items():
            # Each visible feedback row must associate its state with the exact
            # ratio and AA verdict produced by the existing contrast engine.
            ratio = expected[0].split(": ", 1)[1]
            verdict = expected[1].rsplit(": ", 1)[1]
            matching = [row for row in rows if label.lower() in row.lower()
                        and "contrast ratio" in row.lower()]
            require(len(matching) == 1 and ratio in matching[0] and verdict.lower() in matching[0].lower(),
                    "Button " + label + " feedback differs from the core contrast checker")
        report["checks"].append({"id": "button-contrast-feedback", "status": "passed",
                                 "source": "existing contrast-checker reference results", "screenshot": str(path)})

    def run_record(record):
        case = record["case"]
        state = candidate.call("app.utilities.open", {"id": case["id"], "input": case["input"],
                               "parameters": {**defaults[case["id"]], **record["parameters"]}})
        require(state.get("output") is None and state.get("running") is False, "Form opened with stale output")
        native.click_run()
        report["nativeRunCalls"] += 1
        def completed():
            state = candidate.call("app.utilities.inspect")
            require(state.get("selected") == case["id"] and state.get("error") is None, "Design execution failed")
            return state if not state.get("running") and isinstance(state.get("output"), str) else None
        state = wait(completed, "Native Design Run produced no result")
        check_output(record, state, lambda *_: (_ for _ in ()).throw(CheckFailure("Unexpected roundtrip")))
        native.click_control("Preview")
        if case["id"] != "palette-generator":
            wait(native_ready, "Design native preview never became ready")
        return state

    def timeout(*_):
        raise CheckFailure("Design native total deadline exceeded")

    signal.signal(signal.SIGALRM, timeout)
    signal.setitimer(signal.ITIMER_REAL, args.timeout)
    try:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin",
               "TMPDIR": str(output / "tmp"), "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1",
               "PDFCRAFT_SYSTEM_FONTS": "0", "POLYMATH_DATA_DIR": str(output / "app-data")}
        if "HOME" in os.environ:
            env["HOME"] = os.environ["HOME"]
        with (output / "candidate.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, cwd=output,
                                       stdin=subprocess.DEVNULL, stdout=log, stderr=log)
        report["ownedPid"] = process.pid
        candidate = Candidate(process, endpoint, started + args.timeout)
        wait(endpoint.is_file, "Candidate endpoint did not appear", 60)
        candidate.record()
        native = DesignNative(binary, helper, output, report, candidate)
        native.activation_helper = activation_helper
        tools = candidate.call("app.utilities.list")["tools"]
        defaults = {tool["id"]: {field["key"]: field["default"] for field in tool["fields"]} for tool in tools}
        require(set(cases) <= defaults.keys(), "Candidate lacks one of the eight Design tools")
        candidate.call("app.workspace", {"workspace": "utilities"})
        candidate.call("app.theme", {"dark": False})
        resize(1280, 900)
        # These are reference calculations from an existing tool, not additional
        # Design tools or native Run checks. Retain the final draft for follow-up.
        button = cases["css-button-generator"]
        button_parameters = {**defaults["css-button-generator"], **button["parameters"]}
        foreground = button_parameters["foreground"]
        contrast_references = {}
        for label, background in (("Default", button["case"]["input"]), ("Hover", button_parameters["hover"])):
            saved_contrast = candidate.run("contrast-checker", foreground, {"background": background},
                                           defaults, candidate.deadline)
            report["apiRunCalls"] += 1
            lines = saved_contrast["output"].splitlines()
            require(len(lines) >= 2 and lines[0].startswith("Contrast ratio: ")
                    and lines[1].startswith("AA normal text (4.5:1): "), "Unexpected contrast reference format")
            contrast_references[label] = lines[:2]
        for tool_id, record in cases.items():
            original = run_record(record)
            if tool_id == "css-button-generator":
                button_feedback("button-contrast-feedback")
            path = capture(tool_id + "-light", TITLES[tool_id])
            detail = {"id": tool_id, "status": "passed", "documentedOutputMatches": True}
            if tool_id == "palette-generator":
                detail["swatchPixelCounts"] = palette_pixels(path)
                require(hidden(), "Palette unexpectedly retained a native HTML child")
                native.click_control("Open contrast checker")
                def checker_selected():
                    state = candidate.call("app.utilities.inspect")
                    return state if state.get("selected") == "contrast-checker" else None
                retained_checker = wait(checker_selected, "Native palette follow-up did not open contrast checker")
                same_result(retained_checker, saved_contrast, "Contrast checker")
                capture("contrast-follow-up-preserves-draft", (foreground, button_parameters["hover"]))
                # Selecting only an ID must retain the input/options/output, unlike
                # app.utilities.open with replacement inputs used in run_record.
                retained_palette = candidate.call("app.utilities.open", {"id": "palette-generator"})
                same_result(retained_palette, original, "Palette")
                returned = capture("palette-return-preserves-work", TITLES[tool_id])
                palette_draft_visible(returned, record)
                detail["contrastFollowUp"] = "native action + typed return: both exact results retained; original visible colors and palette mode verified by OCR"
                candidate.call("app.utilities.reset", {"id": "contrast-checker"})
            report["checks"].append(detail)
            candidate.call("app.utilities.reset", {"id": tool_id})
            wait(hidden, "Reset left an old Design child visible")
        # Narrow, dark layout and native scrolling exercise states below the fixed stage.
        resize(800, 650, allow_minimum=True)
        candidate.call("app.theme", {"dark": True})
        run_record(cases["css-button-generator"])
        capture("button-constrained-top", ("Button states",))
        x, y = canvas_point("Button states")
        native.event("click", x, y)
        native.event("keymod", 48, "", "direct")
        capture("button-native-tab-focus")
        native.event("keymod", 49, "", "direct")
        require(native_ready(), "Space on a demo button left or hid the preview")
        native.event("scroll", x, y, 0, -1800, "", "pixel")
        capture("button-constrained-bottom", ("Disabled", "Preview"))
        report["checks"].append({"id": "button-native-keys-and-scroll", "status": "passed",
                                 "focusRingReview": "pending; inspect button-native-tab-focus.png"})
        # Shared native child yields to menus, workspaces, changed inputs and reset.
        native.click_control("Preview")  # Focus host chrome before its Settings shortcut.
        native.event("keymod", 43, "cmd", "direct")
        wait(hidden, "Settings overlay did not hide native preview")
        capture("design-settings-overlay")
        native.event("keymod", 53, "", "direct")
        wait(native_ready, "Closing settings did not restore preview")
        old_key = preview_state()["key"]
        candidate.call("app.workspace", {"workspace": "home"})
        wait(hidden, "Home retained the native Design child")
        native.window_title = "Polymath"
        candidate.call("app.workspace", {"workspace": "utilities"})
        native.window_title = "Polymath — Utilities"
        wait(native_ready, "Returning to Utilities did not restore preview")
        candidate.call("app.utilities.open", {"id": "css-button-generator", "input": "#336699",
                       "parameters": defaults["css-button-generator"]})
        wait(hidden, "Changed input retained stale native output")
        require(candidate.call("app.utilities.inspect").get("output") is None, "Changed input retained stale output")
        run_record(cases["neo-brutalism-generator"])
        require(preview_state()["key"] != old_key, "A different tool reused stale preview identity")
        x, y = canvas_point("Hard-edge panel")
        native.event("scroll", x, y, 0, -2000, "", "pixel")
        capture("panel-constrained-bottom", ("Pressed", "Preview"))
        candidate.call("app.utilities.reset", {"id": "neo-brutalism-generator"})
        wait(hidden, "Final reset retained native preview")
        report["checks"].append({"id": "preview-lifecycle", "status": "passed"})
        require(digest(binary) == report["binarySha256"], "Candidate changed during checks")
        report["status"] = "passed"
    except (Exception, KeyboardInterrupt) as error:
        report.update(status="failed", error=str(error) if isinstance(error, CheckFailure) else type(error).__name__)
        (output / "failure.txt").write_text(traceback.format_exc())
        if native is not None and process.poll() is None:
            try:
                native.shot("failure-state")
            except Exception:
                pass
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, old_handler)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if process is not None and endpoint.is_file() and not endpoint.is_symlink():
            try:
                if strict_json(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                pass
        report["durationSeconds"] = round(time.monotonic() - started, 2)
        report["artifactBytes"] = sum(p.stat().st_size for p in output.rglob("*") if p.is_file())
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
