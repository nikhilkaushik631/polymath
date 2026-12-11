#!/usr/bin/env python3
"""Bounded native Mac ID, regex and timestamp acceptance against an existing binary.

API only seeds/selects and inspects. Generate/Test/Convert, edits, Copy and file
panels use owned native input. Synthetic exports/imports stay in a private run
folder. Clipboard restoration uses the existing RAM-only guard. No builds,
network requests, real documents, scheduled tasks or broad file-list capture.
"""
from __future__ import annotations

import argparse
import base64
import ctypes as ct
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time

from native_ui_helper import Native
from utilities_native import ROOT, HELPERS, digest, executable
from utilities_files_native import Accessibility, control_boxes, require_stable_control

REFERENCE = "2026-12-12T00:00:00Z"


class Run:
    def __init__(self, args):
        self.binary, self.helper = executable(args.binary), executable(args.helper)
        self.activation = executable(HELPERS / "activate-owned")
        args.output.mkdir(parents=True, exist_ok=True)
        self.output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
        self.endpoint = self.output / "control.json"
        self.process = self.ax = self.clipboard = self.panel = None
        self.tool = None
        spec = importlib.util.spec_from_file_location("ids_time_native_bridge", ROOT / "packaging/agent_bridge.py")
        self.bridge = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.bridge)
        self.report = {"schemaVersion": 1, "status": "running", "checks": [], "attemptedTools": [],
            "binary": str(self.binary), "binarySha256": digest(self.binary),
            "helperSha256": digest(self.helper), "activationHelperSha256": digest(self.activation),
            "selection": args.only, "limitations": [
                "Requires existing permissions, exact owned Accessibility editor labels and English native panels.",
                "One initial activation only; every input is foreground/ownership guarded. Focus changes abort.",
                "API seeds initial fields and inspects results; it never executes tools or injects imported files.",
                "Clipboard stays in RAM; unrelated changes are preserved. Identical first updates cannot be attributed.",
                "Focused Mac checks only; no exhaustive regex/UUID/timezone, Android or Windows acceptance."]}
        owner = self

        class OwnedNative(Native):
            def _activate(self, raise_window):
                owner.owned()
                if not raise_window:
                    return
                if owner.panel:
                    raise AssertionError("Refusing to raise parent above native panel")
                if getattr(self, "activated", False):
                    return
                owner.call("app.window.show")
                result = subprocess.run([str(owner.activation), str(owner.process.pid), self.window_title],
                                        capture_output=True, text=True, timeout=8)
                state = json.loads(result.stdout)
                if result.returncode or state.get("status") != "ready" or any(
                        state.get(key) != owner.process.pid for key in ("frontmostPid", "hitPid")):
                    raise AssertionError("Initial owned activation failed")
                self.activated = True
                time.sleep(.2)

        self.native = OwnedNative(self.binary, self.helper, self.output, self.report)
        self.native.window_title = "Polymath — Utilities"

    def budget(self):
        if shutil.disk_usage(self.output).free < 3 * 1024**3:
            raise AssertionError("Stopped at the 3 GiB free-space reserve")
        if sum(p.stat().st_size for p in self.output.rglob("*") if p.is_file()) > 128 * 1024**2:
            raise AssertionError("Exceeded 128 MiB artifact budget")

    def owned(self):
        self.budget()
        if self.process is None or self.process.poll() is not None:
            raise AssertionError("Owned candidate is not running")
        state = json.loads(self.endpoint.read_text())
        if state.get("pid") != self.process.pid or state.get("host") != "127.0.0.1":
            raise AssertionError("Endpoint ownership changed")

    def call(self, method, params=None):
        self.owned()
        if method not in ("app.utilities.open", "app.utilities.inspect", "app.window.show"):
            raise AssertionError("API execution/file injection forbidden")
        return self.bridge.request(self.endpoint, method, params)

    def wait(self, predicate, label, seconds=20):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            self.budget()
            if self.process.poll() is not None:
                raise AssertionError("Owned candidate exited")
            value = predicate()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError("Timed out: " + label)

    def ready(self, output=False):
        state = self.call("app.utilities.inspect")
        if state.get("selected") != self.tool:
            raise AssertionError("Selected utility changed")
        if state.get("running"):
            return None
        if state.get("error"):
            raise AssertionError("Synthetic utility failed: " + str(state["error"]))
        return state if not output or state.get("output") is not None else None

    def result(self):
        return json.loads(self.wait(lambda: self.ready(True), "native result")["output"])

    def mark(self, name, scope=None):
        self.report["checks"].append({"name": name, "status": "passed", "scope": scope})
        print("PASS: " + name, flush=True)

    def seed(self, tool, value, parameters):
        self.tool = tool
        self.report["attemptedTools"].append(tool)
        self.report.setdefault("apiSeeds", []).append({"tool": tool, "input": value, "parameters": parameters})
        self.call("app.utilities.open", {"id": tool, "input": value, "parameters": parameters})
        self.wait(self.ready, "initial selection")

    def scroll(self, amount):
        b = self.native.window["bounds"]
        self.native.event("scroll", b["X"] + .96 * b["Width"], b["Y"] + .74 * b["Height"], 0, amount, "", "pixel")

    def click(self, label, exact=False, locate_only=False):
        if self.panel:
            raise AssertionError("Main-window input above native panel forbidden")
        self.native.raise_window()
        bounds = None
        for attempt in range(20):
            path, rows = self.native.shot("control-before")
            current = dict(self.native.window["bounds"])
            if bounds is not None and bounds != current:
                raise AssertionError("Window moved while locating control")
            bounds = current
            boxes = control_boxes(rows, json.loads(self.native.call("ocr-phrase", str(path), label)), label, exact)
            if len(boxes) > 1:
                raise AssertionError("Ambiguous visible control: " + label)
            if boxes:
                before, box = self.native.window, boxes[0]
                for settle in range(6):
                    path, rows = self.native.shot("control-confirm")
                    fresh = control_boxes(rows, json.loads(self.native.call("ocr-phrase", str(path), label)), label, exact)
                    if len(fresh) != 1:
                        raise AssertionError("Control no longer unique: " + label)
                    try:
                        point = require_stable_control(before, self.native.window, box, fresh[0], self.native.window_title)
                        if not locate_only:
                            self.native.event("click", *point)
                        return point
                    except AssertionError as error:
                        if str(error) != "Control moved between owned captures; no click posted" or settle == 5:
                            raise
                        before, box = self.native.window, fresh[0]
                        time.sleep(.35)
            self.scroll(2000 if attempt == 0 else -300)
        raise AssertionError("Control not visible/reachable: " + label)

    def type_text(self, value):
        self.native.event("keymod", 0, "cmd")
        for index, line in enumerate(value.split("\n")):
            if index:
                self.native.event("keymod", 36, "")
            if line:
                self.native.event("text", line)
        if not value:
            self.native.event("keymod", 51, "")

    def edit(self, seed, value):
        self.click(seed)
        self.type_text(value)

    def field_frame(self, label):
        """Retry lazy AccessKit hydration; never infer an editor from nearby text."""
        self.owned()
        if self.panel:
            raise AssertionError("Main-window AX lookup above native panel forbidden")
        # This is a timeout for queries to this test-owned process, not an AX
        # action or a system setting. Individual stale AX calls stay bounded too.
        self.ax.ax.AXUIElementSetMessagingTimeout.argtypes = [ct.c_void_p, ct.c_float]
        self.ax.ax.AXUIElementSetMessagingTimeout.restype = ct.c_int
        timeout_status = self.ax.ax.AXUIElementSetMessagingTimeout(self.ax.app, .1)
        if timeout_status != 0:
            raise AssertionError("Cannot bound owned AX queries")
        self.ax.ax.AXUIElementGetTypeID.argtypes = []
        self.ax.ax.AXUIElementGetTypeID.restype = ct.c_ulong
        self.ax.ax.AXValueGetValue.argtypes = [ct.c_void_p, ct.c_int, ct.c_void_p]
        self.ax.ax.AXValueGetValue.restype = ct.c_bool
        deadline, attempt, snapshots = time.monotonic() + 2, 0, []

        def owned_element(element):
            if self.ax.cf.CFGetTypeID(element) != self.ax.ax.AXUIElementGetTypeID():
                return False
            pid = ct.c_int()
            return self.ax.ax.AXUIElementGetPid(element, ct.byref(pid)) == 0 and pid.value == self.process.pid

        def text_attribute(element, name):
            raw, status = self.ax.attribute_status(element, name)
            if not raw or self.ax.cf.CFGetTypeID(raw) != self.ax.cf.CFStringGetTypeID():
                return "", status
            buffer = ct.create_string_buffer(8192)
            if not self.ax.cf.CFStringGetCString(raw, buffer, len(buffer), 0x08000100):
                return "", status
            return buffer.value.decode("utf-8"), status

        def record(result):
            # Leave the pre-existing native-panel helper's timeout policy alone.
            self.ax.ax.AXUIElementSetMessagingTimeout(self.ax.app, 0)
            records = self.report.setdefault("axEditorLookups", [])
            if len(records) < 32:
                records.append({"label": label, "result": result, "attempts": attempt,
                                "lastAttempts": snapshots[-3:],
                                "scope": "Owned-window labels and geometry only; no editor values recorded"})

        while time.monotonic() < deadline:
            attempt += 1
            self.owned()
            self.ax.clear()
            owned_windows = self.ax.children(self.ax.app, "AXWindows")
            if len(owned_windows) > 8:
                record("window-budget-exceeded")
                raise AssertionError("Owned AX window enumeration exceeded its bound")
            windows = []
            for window in owned_windows:
                if time.monotonic() >= deadline:
                    break
                if owned_element(window) and self.ax.text(window, "AXTitle") == self.native.window_title:
                    windows.append(window)
            summary = {"attempt": attempt, "matchingWindows": len(windows), "nodes": 0,
                       "roles": {}, "editors": [], "nodeBudgetPossiblyReached": False}
            snapshots.append(summary)
            snapshots = snapshots[-3:]
            if len(windows) > 1:
                record("ambiguous-window")
                raise AssertionError("Owned main AX window is not unique")
            found = []
            if windows:
                for node in self.ax.nodes(windows[0]):
                    if time.monotonic() >= deadline:
                        summary["deadlineReached"] = True
                        break
                    summary["nodes"] += 1
                    role = self.ax.text(node, "AXRole")
                    if role in summary["roles"] or len(summary["roles"]) < 24:
                        summary["roles"][role] = summary["roles"].get(role, 0) + 1
                    if role not in ("AXTextField", "AXTextArea") or not owned_element(node):
                        continue
                    labels, statuses = [], {}
                    for name in ("AXTitle", "AXDescription", "AXHelp"):
                        text, status = text_attribute(node, name)
                        labels.append(text)
                        statuses[name] = {"status": status, "present": bool(text), "exactMatch": text == label}
                    title, title_status = self.ax.attribute_status(node, "AXTitleUIElement")
                    if title and owned_element(title):
                        labels.append(self.ax.text(title, "AXTitle"))
                        # AXValue is a label only for static text. Never read an
                        # editor's value as an inferred accessible name.
                        if self.ax.text(title, "AXRole") == "AXStaticText":
                            labels.append(self.ax.text(title, "AXValue"))
                    if len(summary["editors"]) < 24:
                        summary["editors"].append({"role": role, "attributes": statuses,
                                                   "titleRelationStatus": title_status,
                                                   "exactMatch": label in labels})
                    if label not in labels:
                        continue
                    values = []
                    for name, kind in (("AXPosition", 1), ("AXSize", 2)):
                        raw, pair = self.ax.attribute(node, name), (ct.c_double * 2)()
                        if not raw or not self.ax.ax.AXValueGetValue(raw, kind, ct.byref(pair)):
                            record("geometry-unavailable")
                            raise AssertionError("Editor geometry unavailable: " + label)
                        values.extend(pair)
                    found.append(tuple(values))
                summary["nodeBudgetPossiblyReached"] = summary["nodes"] >= 256
            summary["exactMatches"] = len(found)
            if len(found) > 1:
                record("ambiguous-editor")
                raise AssertionError("Exact labelled AX editor is not unique: " + label)
            if len(found) == 1 and not summary.get("deadlineReached") and not summary["nodeBudgetPossiblyReached"]:
                record("resolved")
                return found[0]
            remaining = deadline - time.monotonic()
            if remaining > 0:
                time.sleep(min(.1, remaining))
        record("unavailable")
        raise AssertionError("Exact labelled AX editor unavailable after bounded retry: " + label)

    def edit_labelled(self, label, value):
        self.click(label)  # Locate/scroll to the actual heading; no assumed offset.
        first = self.field_frame(label)
        self.native.shot("editor-confirm")
        second = self.field_frame(label)
        if first != second:
            raise AssertionError("Editor geometry changed before native input")
        x, y, width, height = first
        b = self.native.window["bounds"]
        if not (width >= 12 and height >= 12 and b["X"] <= x and b["Y"] <= y
                and x + width <= b["X"] + b["Width"] and y + height <= b["Y"] + b["Height"]):
            raise AssertionError("Editor frame outside owned visible window")
        self.native.event("click", x + width / 2, y + min(height / 2, 20))
        self.type_text(value)

    def copy(self, label, expected, name):
        from native_clipboard_guard import ClipboardGuard
        # Finish any scrolling before the clipboard guard's bounded observation.
        self.click(label, locate_only=True)
        self.clipboard = ClipboardGuard(expected)
        self.clipboard.ready()
        self.click(label)
        receipt = self.clipboard.finish()
        self.clipboard = None
        self.report.setdefault("clipboardChecks", []).append({"name": name, **receipt})
        self.wait(lambda: self.ready(True), "Copy operation completion")
        self.mark(name)

    def open_panel(self, label, action):
        self.click(label)
        self.wait(lambda: self.ax.panel(action), "recognized owned " + action + " panel")
        self.panel = action
        time.sleep(.5)

    def panel_event(self, kind, *args):
        self.owned()
        if not self.panel or not self.ax.panel(self.panel):
            raise AssertionError("Recognized owned native panel required")
        self.native.event(kind, *args)

    def close_panel(self):
        self.wait(lambda: not self.ax.panel(self.panel), "native panel dismissal")
        self.panel = None
        return self.wait(self.ready, "native file operation")

    def choose_path(self, path, filename=None):
        if not path.resolve().is_relative_to(self.output.resolve()):
            raise AssertionError("Native file action outside synthetic directory")
        self.panel_event("keymod", 5, "cmd+shift")
        self.wait(self.ax.go_to_folder, "Go to Folder")
        self.panel_event("keymod", 0, "cmd")
        self.panel_event("text", str(path))
        self.wait(lambda: self.ax.focused_value_equals(str(path)), "exact synthetic path")
        self.panel_event("keymod", 36, "")
        self.wait(lambda: self.ax.go_path_field() is None, "synthetic path accepted")
        self.wait(lambda: self.ax.panel_contains(self.panel, path.name, selected=self.panel == "Open"), "synthetic file/folder")
        if filename:
            self.wait(lambda: self.ax.panel_contains("Save", filename), "exact export filename")
        self.panel_event("keymod", 36, "")
        return self.close_panel()

    def cancel_panel(self, before):
        self.panel_event("keymod", 53, "")
        after = self.close_panel()
        for key in ("selected", "input", "output", "extension", "error", "unsaved"):
            if before.get(key) != after.get(key):
                raise AssertionError("Cancelled panel changed " + key)

    def nano(self):
        self.seed("nanoid-generator", "", {"mode": "Nano ID", "count": "3", "length": "21"})
        self.click("Generate IDs")
        result = self.result()
        ids = result.get("ids", [])
        if len(ids) != 3 or not all(re.fullmatch(r"[A-Za-z0-9_-]{21}", v) for v in ids) or result.get("text") != "\n".join(ids):
            raise AssertionError("Generated batch structure differs from requested three 21-character IDs")
        text = result["text"]
        self.mark("native-nano-generate", "Count/length API seeded; Generate clicked natively; no uniqueness probability assertion")
        self.copy("Copy all IDs", text, "native-nano-copy-complete-batch")
        before = self.wait(lambda: self.ready(True), "generated state")
        destination = self.output / "nanoid-generator.txt"
        self.open_panel("Save IDs", "Save")
        self.cancel_panel(before)
        if destination.exists():
            raise AssertionError("Cancelled Save wrote a file")
        self.mark("native-nano-save-cancel-keeps-state")
        self.open_panel("Save IDs", "Save")
        self.choose_path(self.output, destination.name)
        expected = (text + "\n").encode()
        if destination.is_symlink() or not destination.is_file() or destination.stat().st_size != len(expected) or destination.read_bytes() != expected:
            raise AssertionError("Saved ID bytes differ from owned generated batch plus final newline")
        self.report["export"] = {"path": str(destination), "bytes": len(expected), "sha256": digest(destination)}
        self.mark("native-nano-save-exact-bytes")
        self.seed("base64", "", {})
        self.click("Import text file")
        self.open_panel("Choose replacement file", "Open")
        self.choose_path(destination)
        self.click("Run tool")
        state = self.wait(lambda: self.ready(True), "native reopen")
        if state["output"] != base64.b64encode(expected).decode() or destination.read_bytes() != expected:
            raise AssertionError("Native reopen changed saved ID bytes")
        self.mark("native-nano-reopen-byte-integrity", "Actual Open into Base64 followed by native Run")

    def regex(self):
        self.seed("regex-library", "NATIVE_TEXT_SEED", {"pattern": "NATIVE_PATTERN_SEED", "flags": "g", "replace": "No", "replacement": "NATIVE_REPLACEMENT_SEED"})
        self.edit_labelled("Regular expression", "(cat)")
        self.edit_labelled("Test text", "cat CAT")
        self.click("Ignore case")
        self.click("Test pattern")
        result = self.result()
        if result.get("literal") != "/(cat)/gi" or [x["text"] for x in result.get("matches", [])] != ["cat", "CAT"]:
            raise AssertionError("Native pattern/text/flag edits did not produce expected matches")
        self.mark("native-regex-pattern-text-flags-test")
        self.copy("Copy regex literal", "/(cat)/gi", "native-regex-copy-literal")
        self.click("Replace matches")
        self.edit_labelled("Replacement text", "[$1]")
        self.click("Test pattern")
        if self.result().get("replacement", {}).get("text") != "[cat] [CAT]":
            raise AssertionError("Native replacement differs from ECMAScript expectation")
        self.copy("Copy replacement", "[cat] [CAT]", "native-regex-copy-replacement")
        source = self.output / "regex-synthetic.txt"
        source.write_bytes(b"cat\nCAT")
        before = self.wait(lambda: self.ready(True), "replacement result")
        self.click("Open text file")
        self.open_panel("Choose replacement file", "Open")
        self.cancel_panel(before)
        self.mark("native-regex-import-cancel-keeps-state")
        self.click("Open text file")
        self.open_panel("Choose replacement file", "Open")
        self.choose_path(source)
        self.click("Test pattern")
        result = self.result()
        if result.get("count") != 2 or result.get("replacement", {}).get("text") != "[cat]\n[CAT]" or source.read_bytes() != b"cat\nCAT":
            raise AssertionError("Native regex import did not retain exact synthetic text/options")
        self.mark("native-regex-import-and-test")

    def timestamp(self):
        self.seed("timestamp-converter", "1700000000", {"unit": "Seconds", "timezone": "Etc/GMT+1", "zones": "", "reference": REFERENCE})
        self.edit("1700000000", "0")
        self.edit("Etc/GMT+1", "Asia/Kolkata")
        self.click("Convert timestamp")
        result = self.result()
        if result.get("iso") != "1970-01-01T00:00:00Z" or result.get("local") != "1970-01-01T05:30:00+05:30" or result.get("seconds") != "0":
            raise AssertionError("Native epoch/timezone edits did not produce expected instant")
        self.mark("native-timestamp-input-timezone-convert", "Reference instant API seeded; epoch and display zone edited natively")
        self.copy("Copy ISO 8601 (UTC)", "1970-01-01T00:00:00Z", "native-timestamp-copy-iso")
        self.edit_labelled("Local date and time", "1970-01-01T05:30:00")
        self.edit_labelled("Date timezone (blank uses local)", "Asia/Kolkata")
        self.click("Convert date")
        result = self.result()
        if result.get("action") != "Reverse" or result.get("iso") != "1970-01-01T00:00:00Z" or result.get("seconds") != "0":
            raise AssertionError("Native reverse date/timezone conversion differs from epoch")
        self.mark("native-timestamp-reverse-date-timezone-convert")
        self.copy("Copy Date ISO 8601", "1970-01-01T00:00:00Z", "native-timestamp-copy-reverse-iso")

    def start(self):
        self.budget()
        env = {k: os.environ[k] for k in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if k in os.environ}
        env.update(POLYMATH_NO_PREFS="1", POLYMATH_DATA_DIR=str(self.output / "app-data"))
        self.report["systemFontPolicy"] = "Normal native fallback enabled; no font opt-out override"
        with (self.output / "app.log").open("w") as log:
            self.process = subprocess.Popen([str(self.binary), "--control", str(self.endpoint)], env=env, stdout=log, stderr=log)
        self.native.process, self.native.endpoint = self.process, self.endpoint
        self.report["pid"] = self.process.pid
        self.wait(self.endpoint.is_file, "private endpoint", 60)
        if stat.S_IMODE(self.endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Control discovery file is not private")
        self.ax = Accessibility(self.process.pid)

    def finish(self):
        signal.alarm(0)
        if self.clipboard is not None:
            try:
                self.report["pendingClipboardCheck"] = self.clipboard.finish()
            except Exception:
                self.report.update(status="failed", clipboardFailure="Restoration failed; no previous contents recorded")
        if self.ax is not None:
            self.ax.close()
        if self.process is not None and self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait(timeout=5)
        if self.process is not None and self.endpoint.exists():
            try:
                if json.loads(self.endpoint.read_text()).get("pid") == self.process.pid:
                    self.endpoint.unlink()
            except (OSError, ValueError):
                self.report["endpointCleanup"] = "Ownership uncertain; left untouched"
        (self.output / "report.json").write_text(json.dumps(self.report, indent=2) + "\n")
        print(json.dumps({"status": self.report["status"], "report": str(self.output / "report.json")}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/developer-ids-time-native")
    parser.add_argument("--only", choices=("all", "nano", "regex", "timestamp"), default="all")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Native acceptance requires macOS")
    run = Run(args)
    def timeout(_signal, _frame):
        raise TimeoutError("Native acceptance exceeded 600 seconds")
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(600)
    try:
        run.start()
        for name in ("nano", "regex", "timestamp"):
            if args.only in ("all", name):
                getattr(run, name)()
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
