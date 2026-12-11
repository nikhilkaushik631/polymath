#!/usr/bin/env python3
"""Owned macOS QR scanner file-picker and Copy acceptance; no camera or API decode.

Requires an existing binary, compiled native helpers and existing permissions.
Only synthetic committed images are opened. Copy uses the existing RAM-only
complete pasteboard guard; no previous clipboard contents are logged or saved.
Importing this module performs no native actions. This script never builds.
"""
from __future__ import annotations

import argparse
import base64
import importlib.util
import json
import os
from pathlib import Path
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

PAYLOAD = "Polymath independent QR"
FIXTURES = ROOT / "tests/fixtures/qr-scanner-independent"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/qr-scanner-native")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Native scanner acceptance requires macOS")
    binary, helper = executable(args.binary), executable(args.helper)
    activation = executable(HELPERS / "activate-owned")
    manifest = json.loads((FIXTURES / "manifest.json").read_text())
    for name in ("ascii.png", "blank.png"):
        case = next(item for item in manifest["cases"] if item["file"] == name)
        path = FIXTURES / name
        if path.is_symlink() or path.stat().st_size != case["bytes"] or digest(path) != case["sha256"]:
            raise AssertionError(f"Independent synthetic fixture changed: {name}")
    args.output.mkdir(parents=True, exist_ok=True)
    if shutil.disk_usage(args.output).free < 3 * 1024**3:
        raise AssertionError("Stopped at the 3 GiB free-space reserve")
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    spec = importlib.util.spec_from_file_location("qr_native_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {"schemaVersion": 1, "status": "running", "checks": [], "binary": str(binary),
              "binarySha256": digest(binary), "helperSha256": digest(helper),
              "activationHelperSha256": digest(activation), "physicalCameraActivated": False,
              "fixtureManifestSha256": digest(FIXTURES / "manifest.json"),
              "scope": "Native Open images, PNG decoding, exact Copy, picker cancel and blank image",
              "limitations": ["No camera, drag, image paste, external link, other image formats or Android/Windows acceptance.",
                  "API selects the tool and reads state only; native events select all images and Copy.",
                  "Existing permissions and English AppKit panels required; unfamiliar panels fail without guessed input.",
                  "Pasteboard snapshot stays in RAM; unrelated updates are preserved. Identical first updates cannot be attributed."]}
    process, ax, clipboard, panel_active = None, None, None, False

    def budget():
        if shutil.disk_usage(output).free < 3 * 1024**3:
            raise AssertionError("Stopped at the 3 GiB free-space reserve")
        if sum(p.stat().st_size for p in output.rglob("*") if p.is_file()) > 96 * 1024**2:
            raise AssertionError("Exceeded the 96 MiB artifact budget")

    def owned():
        budget()
        if process is None or process.poll() is not None:
            raise AssertionError("Owned candidate is not running")
        discovery = json.loads(endpoint.read_text())
        if discovery.get("pid") != process.pid or discovery.get("host") != "127.0.0.1":
            raise AssertionError("Control endpoint does not belong to the owned loopback process")

    def call(method, params=None):
        owned()
        if method not in ("app.utilities.open", "app.utilities.inspect", "app.window.show"):
            raise AssertionError("Scanner native harness disallows API decode or file injection")
        return bridge.request(endpoint, method, params)

    class ScannerNative(Native):
        def _activate(self, raise_window):
            owned()
            if not raise_window:
                return  # Capture must not raise the parent or dismiss a panel.
            if panel_active:
                raise AssertionError("Refusing to raise parent while a native panel is active")
            # Activate once at the start of the authorized run. Afterwards the
            # per-event helper must refuse a user focus change, never steal it back.
            if getattr(self, "initial_activation_done", False):
                return
            call("app.window.show")
            result = subprocess.run([str(activation), str(process.pid), self.window_title],
                                    capture_output=True, text=True, timeout=8)
            state = json.loads(result.stdout)
            if not (result.returncode == 0 and state.get("status") == "ready"
                    and state.get("frontmostPid") == process.pid and state.get("hitPid") == process.pid):
                raise AssertionError("Owned candidate activation failed; no input posted")
            self.initial_activation_done = True
            time.sleep(.15)

    native = ScannerNative(binary, helper, output, report)
    native.window_title = "Polymath — Utilities"

    def wait(check, label, seconds=20):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            budget()
            if process.poll() is not None:
                raise AssertionError("Owned candidate exited")
            value = check()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError(f"Timed out: {label}")

    def click(label):
        if panel_active:
            raise AssertionError("Cannot click main controls over a native panel")
        native.raise_window()
        path, rows = native.shot("control-before")
        boxes = control_boxes(rows, json.loads(native.call("ocr-phrase", str(path), label)), label)
        if len(boxes) != 1:
            raise AssertionError(f"Expected one visible control: {label}; no guessed click")
        before = native.window
        path, rows = native.shot("control-confirm")
        fresh = control_boxes(rows, json.loads(native.call("ocr-phrase", str(path), label)), label)
        if len(fresh) != 1:
            raise AssertionError(f"Control is no longer unique: {label}")
        point = require_stable_control(before, native.window, boxes[0], fresh[0], native.window_title)
        native.event("click", *point)

    def panel_event(kind, *values):
        if not panel_active:
            raise AssertionError("Panel input requires a recognized owned Open panel")
        owned()
        # The compiled event helper independently refuses a different foreground PID.
        report.setdefault("panelInputDiagnostics", []).append(ax.foreground_diagnostic())
        native.event(kind, *values)

    def open_picker():
        nonlocal panel_active
        click("Open images")
        wait(lambda: ax.panel("Open"), "recognized owned Open panel")
        panel_active = True

    def close_picker():
        nonlocal panel_active
        wait(lambda: not ax.panel("Open"), "Open panel dismissed")
        panel_active = False

    def choose(path):
        open_picker()
        panel_event("keymod", 5, "cmd+shift")
        wait(ax.go_to_folder, "Go to Folder")
        panel_event("keymod", 0, "cmd")
        panel_event("text", str(path))
        wait(lambda: ax.focused_value_equals(str(path)), "exact synthetic path")
        panel_event("keymod", 36, "")
        wait(lambda: ax.go_path_field() is None, "synthetic path accepted")
        wait(lambda: ax.panel_contains("Open", path.name, selected=True), "synthetic image selected")
        if not ax.panel("Open"):
            raise AssertionError("Open panel disappeared before acceptance")
        panel_event("keymod", 36, "")
        close_picker()

    def scanner(count):
        state = call("app.utilities.inspect")
        scan = state.get("scanner") or {}
        if state.get("selected") != "qr-scanner" or scan.get("cameraActive"):
            raise AssertionError("Unexpected selected tool or camera activation")
        if state.get("error"):
            raise AssertionError("Scanner host operation failed")
        if state.get("running") or scan.get("running") or len(scan.get("sources", [])) != count:
            return None
        return scan

    def mark(name):
        report["checks"].append({"name": name, "status": "passed"})

    def timeout(_signal, _frame):
        raise TimeoutError("Native scanner acceptance exceeded 240 seconds")

    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(output / "app-data"))
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(240)
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report["pid"] = process.pid
        wait(endpoint.is_file, "private control endpoint", 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Control discovery file is not private")
        ax = Accessibility(process.pid)
        call("app.utilities.open", {"id": "qr-scanner"})
        choose((FIXTURES / "ascii.png").resolve())
        first = wait(lambda: scanner(1), "native image decode")
        entry = first["sources"][0]
        codes = (entry.get("result") or {}).get("codes", [])
        if entry.get("error") or len(codes) != 1 or codes[0].get("text") != PAYLOAD or codes[0].get("payloadBase64") != base64.b64encode(PAYLOAD.encode()).decode():
            raise AssertionError("Native image result differs from independent literal payload")
        native.expect("decoded-result", "Copy content", PAYLOAD)
        mark("native-open-image-and-independent-payload")
        from native_clipboard_guard import ClipboardGuard
        clipboard = ClipboardGuard(PAYLOAD)
        clipboard.ready()
        click("Copy content")
        report["clipboardCheck"] = clipboard.finish()
        mark("native-copy-exact-content-and-clipboard-restoration")
        before = wait(lambda: scanner(1), "Copy completion")
        open_picker()
        panel_event("keymod", 53, "")
        close_picker()
        after = wait(lambda: scanner(1), "cancelled picker completion")
        if before != after:
            raise AssertionError("Cancelling Open images changed scanner history")
        mark("native-open-cancel-preserves-history")
        choose((FIXTURES / "blank.png").resolve())
        second = wait(lambda: scanner(2), "blank image decode")
        blank = second["sources"][1]
        result = blank.get("result") or {}
        if second["sources"][0] != before["sources"][0] or blank.get("error") or result.get("codes") != [] or result.get("status") != "no-code":
            raise AssertionError("Blank image did not preserve history and report no-code")
        native.expect("blank-result", "No QR code found")
        mark("native-blank-image-no-code-preserves-earlier-result")
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error), nativePanelActive=panel_active)
        if ax is not None and panel_active:
            report["panelStructure"] = ax.structure_diagnostic()
    finally:
        signal.alarm(0)
        if clipboard is not None:
            try:
                report["clipboardCheck"] = clipboard.finish()
            except Exception:
                report.update(status="failed", clipboardFailure="Copy/restoration failed; no clipboard contents recorded")
        if ax is not None:
            ax.close()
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
                report["endpointCleanup"] = "Ownership uncertain; left untouched"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
