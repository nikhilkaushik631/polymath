#!/usr/bin/env python3
"""Run up to eight fixture-backed tools in one owned Mac phone-preview process.

Uses an existing binary and native helpers; never builds or changes permissions.
Checks one positive case per distinct ID, then captures each form and result in
both themes. Screenshots need human review. This is not Android acceptance.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import time

from native_ui_helper import Native
from utilities_native import ROOT, HELPERS, digest, executable


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--catalogue", type=Path, action="append", required=True)
    parser.add_argument("--expected-tools", type=int, required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-batch-native")
    args = parser.parse_args()
    if sys.platform != "darwin" or args.expected_tools < 1:
        parser.error("Requires macOS and a positive expected registry count")
    cases = {}
    for catalogue in args.catalogue:
        for case in json.loads(catalogue.read_text())["cases"]:
            cases.setdefault(case["id"], case)
    if not 1 <= len(cases) <= 8:
        parser.error("Use between one and eight distinct tools per isolated run")
    for case in cases.values():
        if not ("expectedJson" in case or "expectedEquals" in case or "expectedFields" in case):
            parser.error("Each selected case needs expected JSON, JSON fields or exact text")
    binary = executable(args.binary)
    helper = executable(HELPERS / "mobile-native-helper")
    window_helper = executable(HELPERS / "mobile-window")
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    spec = importlib.util.spec_from_file_location("batch_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {
        "status": "running", "checks": [], "binarySha256": digest(binary),
        "expectedToolCount": args.expected_tools, "deviceTested": False,
        "catalogues": [{"path": str(p), "sha256": digest(p)} for p in args.catalogue],
        "mode": "macOS --mobile-preview", "visualReview": "pending",
        "limitations": ["First positive case per ID only; core suites cover other cases.",
                        "No Android providers, touch, IME or screen-reader acceptance.",
                        "No clipboard or file-panel interaction in this run."],
    }
    process = None

    def call(method, params=None):
        if process is None or process.poll() is not None:
            raise AssertionError("Owned candidate is not running")
        record = json.loads(endpoint.read_text())
        if record.get("pid") != process.pid or record.get("host") != "127.0.0.1":
            raise AssertionError("Endpoint does not identify the owned loopback process")
        return bridge.request(endpoint, method, params)

    class BatchNative(Native):
        def _activate(self, raise_window):
            call("app.window.show")
            time.sleep(.15)

        def shot(self, name):
            self.window_title = "Polymath — Utilities"
            return super().shot(name)

    native = BatchNative(binary, helper, output, report)

    def wait(predicate, seconds=35):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if process.poll() is not None:
                raise AssertionError("Owned candidate exited")
            value = predicate()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError("Owned candidate timed out")

    def result():
        state = call("app.utilities.inspect")
        if state.get("running"):
            return None
        if state.get("error"):
            raise AssertionError(state["error"])
        return state

    def scroll(pixels):
        native.raise_window()
        bounds = native.window["bounds"]
        native.event("scroll", bounds["X"] + bounds["Width"] - 10,
                     bounds["Y"] + bounds["Height"] * .75, 0, pixels, "", "pixel")

    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(output / "app-data"))
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--mobile-preview", "--control", str(endpoint)],
                                       env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        wait(endpoint.is_file, 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Discovery file is not private")
        tools = call("app.utilities.list")["tools"]
        if len(tools) != args.expected_tools or len({t["id"] for t in tools}) != args.expected_tools:
            raise AssertionError("Unexpected registry count or duplicate tool IDs")
        call("app.workspace", {"workspace": "utilities"})
        call("app.window.show")
        subprocess.run([str(window_helper), str(process.pid), "320", "640"],
                       check=True, capture_output=True, timeout=20)
        time.sleep(.4)
        native.shot("viewport-check")
        bounds = native.window["bounds"]
        if abs(bounds["Width"] - 320) > 8 or abs(bounds["Height"] - 640) > 35:
            raise AssertionError("Requested narrow viewport was not applied")
        for tool_id, case in cases.items():
            call("app.utilities.run", {"id": tool_id, "input": case.get("input", ""),
                                       "parameters": case["parameters"]})
            state = wait(result)
            if "expectedJson" in case and json.loads(state["output"]) != case["expectedJson"]:
                raise AssertionError(f"{tool_id}: JSON result differs")
            if "expectedEquals" in case and state["output"] != case["expectedEquals"]:
                raise AssertionError(f"{tool_id}: exact text differs")
            if "expectedFields" in case:
                actual = json.loads(state["output"])
                for key, value in case["expectedFields"].items():
                    if key not in actual or actual[key] != value:
                        raise AssertionError(f"{tool_id}: {key} differs")
            for dark in (False, True):
                call("app.theme", {"dark": dark})
                name = f"{tool_id}-{'dark' if dark else 'light'}"
                scroll(1800)
                native.shot(name + "-top")
                for _ in range(12):
                    path, _ = native.shot(name + "-result")
                    matches = json.loads(native.call("ocr-phrase", str(path), "Copy result"))
                    height = native.window["bounds"]["Height"]
                    # Keep the entire action clear of the header and fixed phone navigation,
                    # including padding around the OCR label, not just a visible text sliver.
                    if any((1 - box["y"] - box["height"]) * height >= 100
                           and (1 - box["y"]) * height <= height - 90
                           for box in matches):
                        break
                    scroll(-350)
                else:
                    raise AssertionError(f"{tool_id}: result actions unreachable by scrolling")
            report["checks"].append({"id": tool_id, "status": "passed",
                                     "documentedExpectationMatches": True, "visualReview": "pending"})
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if endpoint.exists() and process is not None:
            try:
                if json.loads(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                report["endpointCleanup"] = "Ownership could not be verified"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
