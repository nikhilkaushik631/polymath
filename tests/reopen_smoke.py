#!/usr/bin/env python3
"""Check red-button/PID-targeted reopen events without an agent repaint loop."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
APP = Path(os.environ.get("POLYMATH_TEST_APP", ROOT / "dist/Polymath.app"))
SWIFT = '''import AppKit
import CoreGraphics
import ApplicationServices
let pid = Int32(CommandLine.arguments[1])!
let windows = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID)! as! [[String:Any]]
let window = windows.first { ($0[kCGWindowOwnerPID as String] as? Int32) == pid && ($0[kCGWindowName as String] as? String ?? "").hasPrefix("Polymath") }
let bounds = window?[kCGWindowBounds as String] as? [String:Any] ?? [:]
let result:[String:Any] = ["visible":window?[kCGWindowIsOnscreen as String] as? Bool ?? false, "bounds":bounds, "front":NSWorkspace.shared.frontmostApplication?.processIdentifier ?? 0, "policy":NSRunningApplication(processIdentifier:pid)?.activationPolicy.rawValue ?? -1]
if CommandLine.arguments.count > 2 {
 // Resolve the owned window's actual close control. Guessed screen coordinates
 // can miss the title bar after macOS restores a different window placement.
 guard AXIsProcessTrusted() else { print("Existing accessibility permission unavailable"); exit(2) }
 let app = AXUIElementCreateApplication(pid)
 var value: CFTypeRef?
 guard AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &value) == .success,
       let windows = value as? [AXUIElement], let ownedWindow = windows.first else { exit(3) }
 var button: CFTypeRef?
 guard AXUIElementCopyAttributeValue(ownedWindow, kAXCloseButtonAttribute as CFString, &button) == .success,
       let button = button else { exit(4) }
 guard AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString) == .success else { exit(5) }
}

print(String(data:try! JSONSerialization.data(withJSONObject:result),encoding:.utf8)!)
'''

with tempfile.TemporaryDirectory(prefix="polymath-reopen-qa-") as temporary:
    folder = Path(temporary)
    source = folder / "window.swift"
    observer = folder / "window"
    source.write_text(SWIFT)
    subprocess.run(["/usr/bin/swiftc", str(source), "-o", str(observer)], check=True, timeout=30)
    sender = folder / "send_open_event"
    subprocess.run(["/usr/bin/swiftc", str(ROOT / "tests/send_open_event.swift"), "-o", str(sender)], check=True, timeout=30)
    (folder / "preferences.json").write_text(json.dumps({"clipboard_enabled":False,"global_dictation":False,"reduce_motion":True,
        "read_aloud_shortcut":"disabled", "reader_shortcut":"ctrl+option+shift+r"}))
    env = os.environ.copy()
    env.pop("POLYMATH_NO_PREFS", None)
    env["POLYMATH_DATA_DIR"] = str(folder / "app-data")
    env["POLYMATH_PREFS_PATH"] = str(folder / "preferences.json")
    env["POLYMATH_CLIPBOARD_DIR"] = str(folder / "clips")
    with (folder / "app.log").open("w") as log:
        process = subprocess.Popen([str(APP / "Contents/MacOS/Polymath")], env=env, stdout=log, stderr=log)
        def state(close=False):
            args = [str(observer), str(process.pid)]
            if close:
                args.append("close")
            return json.loads(subprocess.check_output(args, text=True, timeout=10))
        def wait_for(predicate, seconds=10):
            deadline = time.monotonic() + seconds
            while time.monotonic() < deadline:
                assert process.poll() is None, "Polymath exited unexpectedly"
                value = state()
                if predicate(value):
                    return value
                time.sleep(0.1)
            raise AssertionError("Window state did not recover: " + json.dumps(value))
        try:
            wait_for(lambda value: value["visible"], 45)
            for _ in range(2):
                subprocess.run(["/usr/bin/osascript", "-e", f'tell application "System Events" to set frontmost of first application process whose unix id is {process.pid} to true'], check=True, timeout=10)
                time.sleep(0.5)
                state(close=True)
                wait_for(lambda value: not value["visible"] and value["policy"] == 1)
                subprocess.run([str(sender), str(process.pid), "--reopen"], check=True, timeout=10)
                wait_for(lambda value: value["visible"] and value["front"] == process.pid and value["policy"] == 0)
            print("PASS: red-button close and PID-targeted reopen Apple events restore a visible owned window twice, without agent control.", flush=True)
            print("NOT TESTED: Finder/Launch Services routing between copies sharing a bundle ID.", flush=True)
        except BaseException:
            log.flush()
            evidence = ROOT / "target/reopen-qa"
            evidence.mkdir(parents=True, exist_ok=True)
            (evidence / "failure.log").write_bytes((folder / "app.log").read_bytes())
            raise
        finally:
            if process.poll() is None:
                try:
                    subprocess.run([str(sender), str(process.pid), "--quit"],
                                   check=False, timeout=10, stdout=subprocess.DEVNULL)
                    process.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    process.terminate()
                    try:
                        process.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait(timeout=5)
