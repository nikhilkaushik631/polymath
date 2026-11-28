#!/usr/bin/env python3
"""Real macOS Escape and End Show acceptance for the Slides editor, never the installed baseline.

POLYMATH_QA_BINARY=/absolute/new/polymath python3 tests/slideshow_escape_native.py
Uses existing Accessibility/input permissions and only one test-owned process.
"""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import time

from native_ui_helper import ACTIVATE, Native, native_helper_source
from upstream_migration_native import check, wait_for

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)

# This branch runs BEFORE the shared helper's activation/unminimize code. Inspecting
# after Escape must not repair a minimized/hidden window and accidentally pass the test.
WINDOWS = r'''
if CommandLine.arguments.count >= 3 && ["window-state", "focus-window"].contains(CommandLine.arguments[2]) {
    guard AXIsProcessTrusted() else { print("Existing Accessibility permission unavailable"); exit(4) }
    let owned = AXUIElementCreateApplication(pid)
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(owned, kAXWindowsAttribute as CFString, &value) == .success,
          let windows = value as? [AXUIElement] else { print("Could not inspect test-owned windows"); exit(4) }
    func attribute(_ window: AXUIElement, _ name: String) -> Any? {
        var item: CFTypeRef?
        guard AXUIElementCopyAttributeValue(window, name as CFString, &item) == .success else { return nil }
        return item
    }
    if CommandLine.arguments[2] == "focus-window" {
        guard CommandLine.arguments.count == 4,
              let target = windows.first(where: { (attribute($0, kAXTitleAttribute) as? String) == CommandLine.arguments[3] }) else { exit(5) }
        NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows, .activateIgnoringOtherApps])
        AXUIElementPerformAction(target, kAXRaiseAction as CFString)
        AXUIElementSetAttributeValue(target, kAXMainAttribute as CFString, kCFBooleanTrue)
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.4))
        print("{\"status\":\"posted\"}")
        exit(0)
    }
    let focusedWindow = attribute(owned, kAXFocusedWindowAttribute)
    let records: [[String: Any]] = windows.map { window in
        ["title": attribute(window, kAXTitleAttribute) as? String ?? "",
         "focused": focusedWindow.map { CFEqual(window, $0 as CFTypeRef) } ?? false,
         "fullscreen": (attribute(window, "AXFullScreen") as? Bool).map { $0 as Any } ?? NSNull(),
         "minimized": (attribute(window, kAXMinimizedAttribute) as? Bool).map { $0 as Any } ?? NSNull(),
         "main": (attribute(window, kAXMainAttribute) as? Bool).map { $0 as Any } ?? NSNull()]
    }
    let onScreen = (CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? [])
        .filter { ($0[kCGWindowOwnerPID as String] as? Int) == Int(pid) && ($0[kCGWindowLayer as String] as? Int) == 0 }
    let output: [String: Any] = ["windows": records, "onScreenCount": onScreen.count, "displayCount": NSScreen.screens.count,
        "frontmost": NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
        "hidden": NSRunningApplication(processIdentifier: pid)?.isHidden ?? true]
    print(String(decoding: try JSONSerialization.data(withJSONObject: output), as: UTF8.self))
    exit(0)
}
'''


def main():
    if sys.platform != "darwin":
        raise SystemExit("This native Escape test requires macOS.")
    supplied = os.environ.get("POLYMATH_QA_BINARY")
    if not supplied:
        raise SystemExit("POLYMATH_QA_BINARY must explicitly name the newly built migration executable.")
    binary = Path(supplied).expanduser().resolve(strict=True)
    check(binary.is_file() and os.access(binary, os.X_OK), "QA binary is not executable")
    check(not str(binary).startswith("/Applications/"), "Do not test the installed baseline app")
    manifest = ROOT.parent / "manifest.json"
    if manifest.exists():
        check(binary.stat().st_mtime >= manifest.stat().st_mtime, "Binary predates migration setup")
    out = Path(os.environ.get("POLYMATH_QA_OUTPUT", ROOT / "target/native-qa" / f"slideshow-escape-{time.time_ns()}"))
    out.mkdir(parents=True, exist_ok=True)
    endpoint = out / f"control-{os.getpid()}.json"
    helper, source = out / "native-helper", out / "native-helper.swift"
    helper_source = native_helper_source().replace(ACTIVATE, WINDOWS + ACTIVATE, 1)
    # Add mouse-move to this runner only. It shares the helper's foreground and
    # hit-PID guards, wakes the audience toolbar, and never presses a button.
    helper_source = helper_source.replace('"drag", "scroll"].contains', '"drag", "scroll", "move"].contains', 1)
    helper_source = helper_source.replace('        if command == "scroll" {', r'''        if command == "move" {
            guard let move = CGEvent(mouseEventSource: source, mouseType: .mouseMoved,
                mouseCursorPosition: CGPoint(x:x,y:y), mouseButton: .left) else { exit(3) }
            move.post(tap: .cghidEventTap)
            RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
            print("{\"status\":\"posted\"}"); exit(0)
        }
        if command == "scroll" {''', 1)
    source.write_text(helper_source)
    reusable_helper = os.environ.get("POLYMATH_QA_HELPER")
    if reusable_helper:
        supplied_helper = Path(reusable_helper).resolve(strict=True)
        check(supplied_helper.with_suffix(".swift").read_text() == helper_source,
              "Reusable native helper source does not match this runner")
        shutil.copyfile(supplied_helper, helper)
        helper.chmod(0o755)
    else:
        subprocess.run(["swiftc", str(source), "-o", str(helper)], check=True, capture_output=True, timeout=60)
    deck = out / "synthetic-show.pps"
    shutil.copyfile(ROOT.parent / "slides/crates/ppt/tests/fixtures/old-talk.pps", deck)
    original = deck.read_bytes()
    with binary.open("rb") as executable:
        digest = hashlib.file_digest(executable, "sha256").hexdigest()
    report = {"binary": str(binary), "sha256": digest, "key_route": "global native HID Escape (keycode 53)", "cases": [], "limitations": [], "button_route": "native pointer click on the visible End / End Show button"}
    process = None
    try:
        with (out / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], stdout=log, stderr=log,
                                       env={**os.environ, "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0", "POLYMATH_DATA_DIR": str((out / f"app-data-{time.time_ns()}").resolve())})
            wait_for(lambda: endpoint.exists() or process.poll() is not None, bool, "control endpoint", 60)
            check(process.poll() is None and endpoint.exists(), "Candidate failed to start")

            def call(method, params=None):
                return bridge.request(endpoint, method, params)

            def execute(command, params=None):
                return call("engine.execute", {"workspace": "slides", "command": command, "params": params or {}})

            def native(action, *args):
                result = subprocess.run([str(helper), str(process.pid), action, *map(str, args)],
                                        check=True, capture_output=True, text=True, timeout=20)
                return json.loads(result.stdout)

            def ui():
                # show state belongs to ui.inspect; document.inspect is the deck model.
                return call("ui.inspect", {"workspace": "slides"})

            call("app.open", {"path": str(deck), "edit": True})
            before = call("document.inspect", {"workspace": "slides"})
            check(len(before["slides"]) == 1 and before["slides"][0]["title"] == "Old talk", "Synthetic deck not loaded")
            report["default_presenter_view"] = ui()["ui"]["presenterView"]
            check(report["default_presenter_view"] is False, "Fresh Polymath must default to slide-only presentation without a timer")
            class SlideshowNative(Native):
                def _activate(self, raise_window):
                    # The egui bridge has no app.activate route. Target the
                    # explicitly named test-owned slideshow window, not the
                    # main editor, before capturing/clicking its End button.
                    if self.window_title:
                        native("focus-window", self.window_title)
                        if self.window:
                            bounds = self.window["bounds"]
                            self._wake_offset = 8 if getattr(self, "_wake_offset", 0) == 0 else 0
                            self.event("move", bounds["X"] + bounds["Width"] / 2 + self._wake_offset,
                                       bounds["Y"] + bounds["Height"] - 60)
                    else:
                        call("app.window.show")
            pointer = SlideshowNative(binary, helper, out, report)
            pointer.process, pointer.endpoint = process, endpoint
            for presenter, exit_action in ((False, "escape"), (True, "escape"),
                                           (False, "end-button"), (True, "end-button")):
                name = "presenter-window" if presenter else "audience-window"
                display_count = native("window-state")["displayCount"]
                separate_presenter = presenter and display_count >= 2
                if presenter and not separate_presenter:
                    # Current upstream intentionally uses only the audience view
                    # on one display, even with Presenter View enabled.
                    name = "single-display-presenter-fallback"
                    limitation = "Separate presenter-window Escape and End Show require a second physical display; not validated on this one-display host."
                    if limitation not in report["limitations"]:
                        report["limitations"].append(limitation)
                if exit_action == "end-button":
                    name += "-end-button"
                record = {"name": name, "exit_action": exit_action, "status": "failed"}
                report["cases"].append(record)
                execute("show.presenter", {"on": presenter})
                execute("show.start")
                record["showing_before"] = wait_for(ui, lambda value: value.get("showing") is not None, "slideshow start")["showing"]
                check(record["showing_before"]["presenter"] == separate_presenter,
                      "Slideshow presenter mode does not match the connected displays")
                state = wait_for(lambda: native("window-state"),
                                 lambda value: any(window.get("fullscreen") is True for window in value["windows"]),
                                 "native fullscreen entry")
                if separate_presenter:
                    state = wait_for(lambda: native("window-state"),
                                     lambda value: any("presenter" in window["title"].lower() for window in value["windows"]),
                                     "native presenter window")
                    target = next(window for window in state["windows"] if "presenter" in window["title"].lower())
                else:
                    target = next(window for window in state["windows"] if window.get("fullscreen") is True)
                record["native_before"] = state
                record["ui_before_exit"] = ui()
                native("focus-window", target["title"])
                if exit_action == "escape":
                    posted = native("keymod", 53, "")
                    # Spaces can briefly take foreground ownership during entry.
                    # Retry only a refused event: once Escape is posted, never send
                    # another key or activate a window while observing the result.
                    for _ in range(2):
                        if posted.get("status") != "skipped" or "not foreground" not in posted.get("reason", ""):
                            break
                        record.setdefault("refused_input_retries", []).append(posted)
                        time.sleep(.5)
                        native("focus-window", target["title"])
                        posted = native("keymod", 53, "")
                    check(posted.get("status") == "posted", f"Native Escape unavailable: {posted}")
                else:
                    pointer.window_title = target["title"]
                    pointer.shot(name + "-before")
                    bounds = pointer.window["bounds"]
                    pointer.event("move", bounds["X"] + bounds["Width"] / 2,
                                  bounds["Y"] + bounds["Height"] - 60)
                    label = "End Show" if separate_presenter else "End"
                    path, rows = pointer.shot(name + "-end-control")
                    # Vision groups the compact toolbar into one OCR row. Use
                    # its precise phrase rectangle instead of requiring End to
                    # be a standalone row, without guessing a button position.
                    import re
                    check(any(re.search(r"\b" + re.escape(label) + r"\b", row["text"]) for row in rows),
                          f"Visible slideshow control missing: {label}; OCR: {rows}")
                    matches = json.loads(pointer.call("ocr-phrase", str(path), label))
                    check(len(matches) == 1, f"Expected one visible {label} control: {matches}")
                    box, bounds = matches[0], pointer.window["bounds"]
                    x = bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"]
                    y = bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"]
                    pointer.event("move", x, y)
                    pointer.event("click", x, y)
                    record["button_capture"] = str(path)
                    record["button_phrase_box"] = box
                # Do not activate, raise, capture, or unminimize after the exit action.
                samples = []
                record["after_exit"] = samples

                def observe_exit():
                    observation = {"ui": ui(), "native": native("window-state")}
                    samples.append(observation)
                    if len(samples) > 20:
                        samples.pop(1)
                    return observation

                def editor_restored(observation):
                    root_windows = [window for window in observation["native"]["windows"]
                                    if window["title"].startswith("Polymath")]
                    return (observation["ui"].get("showing") is None
                            and observation["ui"].get("nativeFullscreen") is False
                            and bool(root_windows)
                            and all(window.get("fullscreen") is False for window in root_windows))

                restored = wait_for(observe_exit, editor_restored,
                                    f"{exit_action} restores the actual editor window and ends presentation", 20)
                state = restored["native"]
                check(not state["hidden"] and state["onScreenCount"] > 0, f"{exit_action} hid the app instead of leaving the slideshow")
                check(all(window.get("minimized") is False for window in state["windows"]), f"{exit_action} minimized an app window")
                after = call("document.inspect", {"workspace": "slides"})
                check(after["path"] == before["path"] and after["slides"] == before["slides"], f"{exit_action} replaced or changed the deck")
                check(deck.read_bytes() == original, "Slideshow changed its source")
                check(process.poll() is None, f"{exit_action} closed the app")
                record.update(status="passed", native_after=state, deck_retained=True)
                print("PASS:", name, exit_action, "restores the editor without minimizing or losing the deck", flush=True)
                time.sleep(0.5)
            call("app.quit")
            process.wait(timeout=15)
    except Exception as error:
        report["error"] = str(error)
        raise
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            process.wait(timeout=15)
        endpoint.unlink(missing_ok=True)
        (out / "results.json").write_text(json.dumps(report, indent=2) + "\n")
        print("Evidence:", out / "results.json", flush=True)


if __name__ == "__main__":
    main()
