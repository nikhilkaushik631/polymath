#!/usr/bin/env python3
"""Native macOS Utilities import/cancel/save/reopen acceptance.

Supply an already-built --binary. Uses existing helpers/permissions, one owned
process, and synthetic UTF-8 files in one private run directory. Never reads or
writes the clipboard. AppKit panel structure is checked before keyboard input;
an unfamiliar/localized panel fails explicitly rather than guessing coordinates.
This desktop test does not establish Android document-provider acceptance.
"""
from __future__ import annotations

import argparse
import ctypes as ct
import importlib.util
import json
import os
from pathlib import Path
import re
import signal
import stat
import subprocess
import sys
import tempfile
import time

from native_ui_helper import Native
from utilities_native import ROOT, HELPERS, digest, executable


class Accessibility:
    """Read-only AX inspection of this process; no permission requests or AX writes."""

    def __init__(self, pid: int):
        self.pid = pid
        self.ax = ct.CDLL("/System/Library/Frameworks/ApplicationServices.framework/ApplicationServices")
        self.cf = ct.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
        signatures = [
            (self.ax, "AXIsProcessTrusted", [], ct.c_bool),
            (self.ax, "AXUIElementCreateApplication", [ct.c_int], ct.c_void_p),
            (self.ax, "AXUIElementCreateSystemWide", [], ct.c_void_p),
            (self.ax, "AXUIElementCopyAttributeValue", [ct.c_void_p, ct.c_void_p, ct.POINTER(ct.c_void_p)], ct.c_int),
            (self.ax, "AXUIElementGetPid", [ct.c_void_p, ct.POINTER(ct.c_int)], ct.c_int),
            (self.cf, "CFStringCreateWithCString", [ct.c_void_p, ct.c_char_p, ct.c_uint32], ct.c_void_p),
            (self.cf, "CFStringGetCString", [ct.c_void_p, ct.c_char_p, ct.c_long, ct.c_uint32], ct.c_bool),
            (self.cf, "CFGetTypeID", [ct.c_void_p], ct.c_ulong),
            (self.cf, "CFStringGetTypeID", [], ct.c_ulong),
            (self.cf, "CFArrayGetTypeID", [], ct.c_ulong),
            (self.cf, "CFBooleanGetTypeID", [], ct.c_ulong),
            (self.cf, "CFBooleanGetValue", [ct.c_void_p], ct.c_bool),
            (self.cf, "CFArrayGetCount", [ct.c_void_p], ct.c_long),
            (self.cf, "CFArrayGetValueAtIndex", [ct.c_void_p, ct.c_long], ct.c_void_p),
            (self.cf, "CFRelease", [ct.c_void_p], None),
        ]
        for library, name, arguments, result in signatures:
            function = getattr(library, name)
            function.argtypes, function.restype = arguments, result
        if not self.ax.AXIsProcessTrusted():
            raise RuntimeError("Existing Accessibility permission unavailable; no permission was requested")
        self.app = self.ax.AXUIElementCreateApplication(pid)
        self.system = self.ax.AXUIElementCreateSystemWide()
        self.references = []
        self.focus_snapshot = None

    def close(self):
        self.clear()
        self.cf.CFRelease(self.app)
        self.cf.CFRelease(self.system)

    def clear(self):
        for reference in reversed(self.references):
            self.cf.CFRelease(reference)
        self.references.clear()

    def attribute_status(self, element, name):
        key = self.cf.CFStringCreateWithCString(None, name.encode(), 0x08000100)
        value = ct.c_void_p()
        try:
            status = self.ax.AXUIElementCopyAttributeValue(element, key, ct.byref(value))
        finally:
            self.cf.CFRelease(key)
        if status != 0 or not value.value:
            return None, status
        self.references.append(value.value)
        return value.value, status

    def attribute(self, element, name):
        return self.attribute_status(element, name)[0]

    def text(self, element, name):
        value = self.attribute(element, name)
        if not value or self.cf.CFGetTypeID(value) != self.cf.CFStringGetTypeID():
            return ""
        buffer = ct.create_string_buffer(8192)
        if not self.cf.CFStringGetCString(value, buffer, len(buffer), 0x08000100):
            return ""
        return buffer.value.decode("utf-8")

    def children(self, element, name="AXChildren"):
        value = self.attribute(element, name)
        if not value or self.cf.CFGetTypeID(value) != self.cf.CFArrayGetTypeID():
            return []
        return [self.cf.CFArrayGetValueAtIndex(value, index)
                for index in range(min(self.cf.CFArrayGetCount(value), 256))]

    def nodes(self, root):
        queue, seen = [(root, 0)], set()
        while queue and len(seen) < 256:
            element, depth = queue.pop(0)
            if not element or element in seen:
                continue
            seen.add(element)
            yield element
            if depth < 10:
                queue.extend((child, depth + 1) for child in self.children(element, "AXSheets"))
                queue.extend((child, depth + 1) for child in self.children(element))

    def foreground_diagnostic(self):
        """Record AX status only; the compiled helper owns the actual input guard."""
        if self.focus_snapshot is not None:
            return {**self.focus_snapshot, "cachedAXDiagnostic": True}
        self.clear()
        app, status = self.attribute_status(self.system, "AXFocusedApplication")
        pid = ct.c_int()
        pid_status = self.ax.AXUIElementGetPid(app, ct.byref(pid)) if app else None
        self.focus_snapshot = {"expectedPID": self.pid, "axFocusedApplicationStatus": status,
                               "axPIDStatus": pid_status, "axFocusedPID": pid.value if pid_status == 0 else None,
                               "authoritativeGuard": "compiled helper NSWorkspace foreground PID"}
        return {**self.focus_snapshot, "cachedAXDiagnostic": False}

    def panel(self, action):
        self.clear()
        candidates = 0
        for window in self.children(self.app, "AXWindows")[:8]:
            for node in self.nodes(window):
                role, subrole = self.text(node, "AXRole"), self.text(node, "AXSubrole")
                # Reader's macOS folder service uses a free-standing NSOpenPanel,
                # observed as AXStandardWindow/open-panel rather than a sheet.
                # Keep matching scoped to this process and this exact identifier.
                open_panel = role == "AXWindow" and self.text(node, "AXIdentifier") == "open-panel"
                if role != "AXSheet" and subrole != "AXDialog" and not open_panel:
                    continue
                candidates += 1
                if candidates > 8:
                    return None
                labels = {self.text(child, "AXTitle") for child in self.nodes(node)
                          if self.text(child, "AXRole") == "AXButton"}
                if action in labels and "Cancel" in labels:
                    return node
        return None

    def go_path_field(self):
        """Modern AppKit's GoToWindow has PathTextField and no Go button."""
        self.clear()
        for window in self.children(self.app, "AXWindows")[:8]:
            for sheet in self.nodes(window):
                if self.text(sheet, "AXRole") != "AXSheet" or self.text(sheet, "AXIdentifier") != "GoToWindow":
                    continue
                for node in self.nodes(sheet):
                    if self.text(node, "AXRole") == "AXTextField" and self.text(node, "AXIdentifier") == "PathTextField":
                        return node
        return None

    def go_to_folder(self):
        field = self.go_path_field()
        if not field:
            return False
        focused = self.attribute(field, "AXFocused")
        if focused and self.cf.CFGetTypeID(focused) == self.cf.CFBooleanGetTypeID():
            return bool(self.cf.CFBooleanGetValue(focused))
        # Some remote AppKit proxies omit AXFocused. The app-scoped focused
        # element is a fallback; global AXFocusedApplication is not consulted.
        focused = self.attribute(self.app, "AXFocusedUIElement")
        return bool(focused and self.text(focused, "AXIdentifier") == "PathTextField")

    def focused_value_equals(self, text):
        field = self.go_path_field()
        return bool(field and self.text(field, "AXValue") == text)

    def panel_contains(self, action, text, selected=False):
        panel = self.panel(action)
        if not panel:
            return False
        for node in self.nodes(panel):
            if selected:
                selected_nodes = []
                for attribute in ("AXSelectedRows", "AXSelectedChildren", "AXSelectedCells"):
                    selected_nodes.extend(self.children(node, attribute))
                for row in selected_nodes:
                    if any(self.text(child, key) == text for child in self.nodes(row)
                           for key in ("AXValue", "AXTitle", "AXDescription")):
                        return True
            elif any(self.text(node, key) == text for key in ("AXValue", "AXTitle", "AXDescription")):
                return True
        return False

    def structure_diagnostic(self):
        """Owned-process control structure only; never file names or field values."""
        self.clear()
        _focused, status = self.attribute_status(self.app, "AXFocusedUIElement")
        records = []
        for window in self.children(self.app, "AXWindows")[:4]:
            for node in self.nodes(window):
                role = self.text(node, "AXRole")
                record = {"role": role, "subrole": self.text(node, "AXSubrole"),
                          "identifier": self.text(node, "AXIdentifier")}
                if role == "AXButton":
                    title = self.text(node, "AXTitle")
                    record["buttonLabel"] = title if title in ("Go", "Cancel", "Open", "Save", "Back", "Forward") else "other"
                records.append(record)
        return {"ownedPID": self.pid, "focusedElementStatus": status, "nodes": records}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-files-native")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Native AppKit file-panel acceptance requires macOS")
    binary, helper = executable(args.binary), executable(args.helper)
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    source = output / f"synthetic-source-{output.name}.txt"
    source_bytes = "Polymath synthetic café\r\nnaïve e\u0301 🧩\nlast line".encode("utf-8")
    source.write_bytes(source_bytes)
    expected = source_bytes.decode("utf-8").upper().encode("utf-8")
    destination = output / "uppercase.txt"
    endpoint = output / "control.json"
    spec = importlib.util.spec_from_file_location("utilities_files_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {"status": "running", "checks": [], "binary": str(binary), "binarySha256": digest(binary),
              "deviceTested": False, "mode": "macOS native file panels", "output": str(output),
              "limitations": ["Requires existing Accessibility, native event and capture permissions; none are requested.",
                              "English AppKit panel labels/structure are checked, not guessed; unfamiliar panels abort.",
                              "Android URI grants, document providers, lifecycle and touch input are not tested.",
                              "No clipboard content is read or written; only synthetic files are opened."]}
    process, accessibility, panel_active = None, None, False

    def call(method, params=None):
        if process is None or process.poll() is not None:
            raise AssertionError("The owned candidate is not running")
        discovery = json.loads(endpoint.read_text())
        if discovery.get("pid") != process.pid or discovery.get("host") != "127.0.0.1":
            raise AssertionError("Control endpoint does not belong to this loopback process")
        return bridge.request(endpoint, method, params)

    class FilesNative(Native):
        def _activate(self, raise_window):
            if panel_active:
                raise AssertionError("Refusing to raise the parent while a native panel is active")
            call("app.window.show")
            time.sleep(.15)

    native = FilesNative(binary, helper, output, report)
    native.window_title = "Polymath — Utilities"

    def wait(check, label, seconds=20):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if process.poll() is not None:
                raise AssertionError("Owned candidate exited; inspect app.log")
            result = check()
            if result:
                return result
            time.sleep(.15)
        raise AssertionError(f"Timed out: {label}")

    def finished():
        state = call("app.utilities.inspect")
        if state.get("running"):
            return None
        if state.get("error"):
            raise AssertionError(f"Synthetic utility failed: {state['error']}")
        return state

    def mark(name):
        report["checks"].append({"name": name, "status": "passed"})
        print(f"PASS: {name}", flush=True)

    def main_control(label):
        if panel_active:
            raise AssertionError("Main-window control requested while a native panel is active")
        native.raise_window()
        native.shot("main-control-start")
        bounds = native.window["bounds"]
        native.event("scroll", bounds["X"] + bounds["Width"] * .97,
                     bounds["Y"] + bounds["Height"] * .65, 0, 1800, "", "pixel")
        for attempt in range(8):
            path, rows = native.shot("main-control-locate")
            matches = json.loads(native.call("ocr-phrase", str(path), label))
            # Phrase OCR also finds 'Save result' inside explanatory 'save
            # results'. Require whole words in its containing recognized row.
            pattern = r"(?<!\w)" + r"\s+".join(map(re.escape, label.split())) + r"(?!\w)"
            allowed = [row for row in rows if re.search(pattern, row["text"], re.IGNORECASE)]
            matches = [box for box in matches if any(
                row["x"] - .002 <= box["x"] + box["width"] / 2 <= row["x"] + row["width"] + .002
                and row["y"] - .002 <= box["y"] + box["height"] / 2 <= row["y"] + row["height"] + .002
                for row in allowed)]
            if len(matches) == 1:
                box, bounds = matches[0], native.window["bounds"]
                native.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"],
                             bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])
                return
            if len(matches) > 1:
                raise AssertionError(f"Ambiguous visible control: {label}")
            bounds = native.window["bounds"]
            native.event("scroll", bounds["X"] + bounds["Width"] * .97,
                         bounds["Y"] + bounds["Height"] * .65, 0, -300, "", "pixel")
        raise AssertionError(f"Native control was not reachable: {label}")

    def panel_event(kind, *values):
        if not panel_active:
            raise AssertionError("Native panel input requires an active owned panel")
        # AXFocusedApplication may be temporarily absent or unsupported even
        # while an owned AppKit sheet is visible. Keep it diagnostic only. The
        # existing compiled helper independently checks NSWorkspace's foreground
        # PID before posting every key/text event and refuses a different PID.
        diagnostic = accessibility.foreground_diagnostic()
        diagnostic["eventKind"] = kind
        report.setdefault("panelInputDiagnostics", []).append(diagnostic)
        # event() does not activate or raise the app. Never call shot/expect here.
        try:
            native.event(kind, *values)
        except Exception:
            diagnostic["helperStatus"] = "refused_or_error"
            raise
        diagnostic["helperStatus"] = "posted"

    def open_import():
        nonlocal panel_active
        dirty = call("app.utilities.inspect")["unsaved"]
        main_control("Import text file")
        if dirty:
            native.expect("replacement-confirmation", "Choose replacement file", "Keep current input")
            main_control("Choose replacement file")
        panel_active = True
        wait(lambda: accessibility.panel("Open"), "owned native Open sheet")

    def choose_path(path, action):
        if not accessibility.panel(action):
            raise AssertionError("Expected native file panel before path entry")
        panel_event("keymod", 5, "cmd+shift")  # Command-Shift-G
        wait(accessibility.go_to_folder, "native Go to Folder entry")
        panel_event("keymod", 0, "cmd")
        panel_event("text", str(path))
        wait(lambda: accessibility.focused_value_equals(str(path)), "exact synthetic path in Go to Folder")
        panel_event("keymod", 36, "")
        wait(lambda: accessibility.go_path_field() is None, "Go to Folder accepted synthetic path")
        if action == "Open":
            wait(lambda: accessibility.panel_contains("Open", path.name, selected=True),
                 "synthetic file selected in the Open sheet")
        else:
            # The Save panel's default filename is deliberately kept. Both its
            # destination folder and filename must be visible before accepting.
            wait(lambda: accessibility.panel_contains("Save", path.name), "synthetic destination folder")
            wait(lambda: accessibility.panel_contains("Save", destination.name), "expected export filename")
        if not accessibility.panel(action):
            raise AssertionError("Native file panel disappeared before explicit acceptance")
        panel_event("keymod", 36, "")

    def complete_panel():
        nonlocal panel_active
        state = wait(finished, "native picker completion")
        if accessibility.panel("Open") or accessibility.panel("Save"):
            raise AssertionError("Native panel remained open after operation completed")
        panel_active = False
        return state

    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(output / "app-data"))
    def overall_timeout(_signum, _frame):
        raise TimeoutError("Native file acceptance exceeded its 240-second budget")
    signal.signal(signal.SIGALRM, overall_timeout)
    signal.alarm(240)
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report["pid"] = process.pid
        wait(endpoint.is_file, "private endpoint", 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Discovery file is not private")
        accessibility = Accessibility(process.pid)
        call("app.utilities.run", {"id": "uppercase", "input": "Keep this synthetic draft café"})
        before = wait(finished, "initial draft result")["output"]
        open_import()
        panel_event("keymod", 53, "")
        if complete_panel()["output"] != before:
            raise AssertionError("Cancelling native import changed the result")
        call("app.utilities.run", {"id": "uppercase"})
        if wait(finished, "rerun preserved draft")["output"] != before:
            raise AssertionError("Cancelling native import changed the input draft")
        mark("native-import-cancel-preserves-draft-and-result")

        open_import()
        choose_path(source, "Open")
        complete_panel()
        main_control("Run tool")
        if wait(finished, "imported UTF-8 transformation")["output"].encode("utf-8") != expected:
            raise AssertionError("Native import/run did not preserve the synthetic UTF-8 content")
        native.shot("imported-result")
        mark("native-import-and-run")

        if destination.exists():
            raise AssertionError("Synthetic export destination must not already exist")
        main_control("Save result")
        panel_active = True
        wait(lambda: accessibility.panel("Save"), "owned native Save sheet")
        choose_path(output, "Save")
        complete_panel()
        if not destination.is_file() or destination.read_bytes() != expected:
            raise AssertionError("Exported bytes differ from the complete result")
        mark("native-export-exact-utf8")

        open_import()
        choose_path(destination, "Open")
        complete_panel()
        main_control("Run tool")
        if wait(finished, "reopened result")["output"].encode("utf-8") != expected:
            raise AssertionError("Reopened export differs from its original result")
        if source.read_bytes() != source_bytes:
            raise AssertionError("Import altered the source fixture")
        mark("native-reopen-integrity-and-source-unchanged")
        native.shot("reopened-result")
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error), nativePanelActive=panel_active)
        if accessibility is not None and panel_active:
            report["panelStructure"] = accessibility.structure_diagnostic()
        # Do not activate the main window to capture a failure behind a picker.
        if process is not None and process.poll() is None and not panel_active and endpoint.exists():
            try:
                native.shot("failure")
            except Exception:
                report["failureScreenshot"] = "unavailable"
    finally:
        signal.alarm(0)
        if accessibility is not None:
            accessibility.close()
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if process is not None and endpoint.exists():
            try:
                if json.loads(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                report["endpointCleanup"] = "Ownership could not be verified; left untouched"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "deviceTested": False, "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
