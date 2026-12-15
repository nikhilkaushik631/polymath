#!/usr/bin/env python3
"""Check owned-process close/reopen/Quit; defer global shortcut dispatch."""
from pathlib import Path
import importlib.util
import json
import os
import plistlib
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)


def find_helper(parent, mode):
    result = subprocess.run(["/bin/ps", "-axo", "pid=,ppid=,command="], capture_output=True, text=True, check=True)
    for line in result.stdout.splitlines():
        fields = line.strip().split(None, 2)
        if len(fields) == 3 and fields[1] == str(parent) and "PolymathGlobalDictation" in fields[2] and mode in fields[2]:
            return int(fields[0])
    return None


def clipboard_helper(parent):
    return find_helper(parent, "--clipboard")


def voice_helper(parent):
    return find_helper(parent, "--test-hotkey")


def native_state(pid):
    # A second full-screen app may own the active Space during this test, so
    # check the window's existence and native activation policy across Spaces.
    script = (
        "import AppKit; import CoreGraphics; "
        "let windows = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID)! as! [[String:Any]]; "
        f'let present = windows.contains {{ ($0[kCGWindowOwnerPID as String] as? Int) == {pid} && ($0[kCGWindowName as String] as? String ?? "").hasPrefix("Polymath") }}; '
        f"print(present, NSRunningApplication(processIdentifier: pid_t({pid}))?.activationPolicy.rawValue ?? -1, NSRunningApplication(processIdentifier: pid_t({pid}))?.isHidden ?? false)"
    )
    result = subprocess.run(["/usr/bin/swift", "-e", script], capture_output=True, text=True, check=True, timeout=30)
    present, policy, hidden = result.stdout.split()
    return present == "true", int(policy), hidden == "true"


def dock_records():
    data = plistlib.loads(subprocess.check_output(['defaults', 'export', 'com.apple.dock', '-']))
    return {item.get('GUID') for item in data.get('recent-apps', [])
            if item.get('tile-data', {}).get('bundle-identifier') == 'local.polymath.app'}


with tempfile.TemporaryDirectory(prefix="polymath-background-qa-") as folder:
    folder = Path(folder)
    endpoint = folder / "control.json"
    env = os.environ.copy()
    (folder / "preferences.json").write_text(json.dumps({
        "clipboard_enabled": False, "global_dictation": False,
        "read_aloud_shortcut": "disabled", "reader_shortcut": "ctrl+option+shift+r",
        "reduce_motion": True,
    }))
    env.pop("POLYMATH_NO_PREFS", None)
    env["POLYMATH_DATA_DIR"] = str(folder / "app-data")
    env["POLYMATH_PREFS_PATH"] = str(folder / "preferences.json")
    env["POLYMATH_CLIPBOARD_DIR"] = str(folder / "clips")
    env["POLYMATH_GLOBAL_DICTATION_TEST_HOTKEY"] = "1"
    app = Path(os.environ.get("POLYMATH_TEST_APP", ROOT / "dist/Polymath.app")) / "Contents/MacOS/Polymath"
    with (folder / "app.log").open("w") as log:
        dock_before = dock_records()
        process = subprocess.Popen([str(app), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 45
            while not endpoint.exists() or clipboard_helper(process.pid) is None:
                if process.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("Polymath or its menu bar helper did not start")
                time.sleep(0.2)
            deadline = time.monotonic() + 15
            while native_state(process.pid) != (True, 0, False) and time.monotonic() < deadline:
                time.sleep(0.25)
            assert native_state(process.pid) == (True, 0, False), "Polymath window did not finish opening"
            clipboard_pid = clipboard_helper(process.pid)
            assert clipboard_pid is not None
            voice = bridge.request(endpoint, "app.dictation.global", {"enabled": True})
            assert voice["enabled"] is True
            deadline = time.monotonic() + 15
            while voice_helper(process.pid) is None:
                assert process.poll() is None and time.monotonic() < deadline
                time.sleep(0.2)
            voice_pid = voice_helper(process.pid)
            time.sleep(.5)
            assert len(dock_records() - dock_before) <= 1, "Background helpers added extra Dock history entries"
            closed = bridge.request(endpoint, "app.window.close")
            assert closed["background"] is True
            deadline = time.monotonic() + 6
            close_states = []
            while time.monotonic() < deadline:
                state = native_state(process.pid)
                close_states.append(state)
                if state == (True, 0, True):
                    break
                time.sleep(0.25)
            assert process.poll() is None, "Closing the window exited Polymath"
            assert native_state(process.pid) == (True, 0, True), f"Close must hide the app without changing its Dock identity: {close_states}"
            assert clipboard_helper(process.pid) == clipboard_pid, "Menu bar helper stopped after window close"
            assert voice_helper(process.pid) == voice_pid, "Voice shortcut helper stopped after window close"
            from reportlab.pdfgen import canvas
            pdf_path = folder / "finder-open.pdf"
            pdf = canvas.Canvas(str(pdf_path))
            pdf.drawString(72, 720, "Open With Polymath smoke check")
            pdf.save()
            # Target the test process by PID. Launch Services can redirect a
            # path-based open to another installed copy with the same bundle ID.
            sender = folder / "send_open_event"
            subprocess.run(["/usr/bin/swiftc", str(ROOT / "tests/send_open_event.swift"),
                            "-o", str(sender)], check=True, timeout=30)
            subprocess.run([str(sender), str(process.pid), str(pdf_path)], check=True, timeout=15)
            deadline = time.monotonic() + 8
            while native_state(process.pid) != (True, 0, False) and time.monotonic() < deadline:
                time.sleep(0.25)
            after_open = native_state(process.pid)
            inspected_open = bridge.request(endpoint, "app.inspect")
            assert after_open == (True, 0, False), (
                f"PID-targeted document-open event left Reader hidden: state={after_open}, "
                f"workspace={inspected_open['workspace']}"
            )
            assert inspected_open["workspace"] == "reader"
            assert bridge.request(endpoint, "app.window.close")["background"] is True
            deadline = time.monotonic() + 6
            while native_state(process.pid) != (True, 0, True) and time.monotonic() < deadline:
                time.sleep(0.25)
            assert native_state(process.pid) == (True, 0, True)
            # Never broadcast Control-R: another installed Polymath helper can
            # own it, and this test must not route input into the user's session.
            print("SKIP: global Control-R dispatch is deferred to an isolated session; no system-wide key was posted.", flush=True)
            subprocess.run([str(sender), str(process.pid), "--reopen"], check=True, timeout=15)
            deadline = time.monotonic() + 6
            states = []
            while time.monotonic() < deadline:
                state = native_state(process.pid)
                states.append(state)
                if state == (True, 0, False):
                    break
                time.sleep(0.25)
            assert native_state(process.pid) == (True, 0, False), f"PID-targeted reopen event did not restore Polymath to the Dock: {states}"
            inspected = bridge.request(endpoint, "app.inspect")
            assert inspected["application"] == "Polymath"
            bridge.request(endpoint, "app.quit")
            process.wait(timeout=15)
            assert process.returncode == 0
            assert clipboard_helper(process.pid) is None
            assert voice_helper(process.pid) is None
            print("PASS: closing hides the owned window; PID-targeted document-open/reopen Apple events restore it; Quit stops both owned helpers.")
            print("NOT TESTED: Finder/Launch Services routing between copies sharing a bundle ID, or global Control-R dispatch.")
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
