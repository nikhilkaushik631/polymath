#!/usr/bin/env python3
"""Check Reader presentation fullscreen using synthetic decks and the native renderer."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import time

from pptx import Presentation
from pptx.dml.color import RGBColor
from pptx.util import Inches

ROOT = Path(__file__).resolve().parent.parent
binary = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath-verify.app/Contents/MacOS/Polymath"))
if not binary.is_file():
    raise SystemExit(f"Missing native test candidate: {binary}. Build dist/Polymath-verify.app or set POLYMATH_QA_BINARY to the verified new binary; no older build will be used.")
OUT = Path(os.environ.get("POLYMATH_QA_OUTPUT", ROOT / "artifacts/presentation-fullscreen"))
OUT.mkdir(parents=True, exist_ok=True)
ENDPOINT = OUT / f"control-{os.getpid()}.json"
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)
from native_ui_helper import ACTIVATE, native_helper_source
from slideshow_escape_native import WINDOWS

helper = OUT / "native-helper"
helper_source = OUT / "native-helper.swift"
# The shared helper's direct-event character map does not yet include Command-L.
helper_source.write_text(native_helper_source().replace(ACTIVATE, WINDOWS + ACTIVATE, 1).replace("13:119,", "13:119, 37:108,"))
subprocess.run(["swiftc", str(helper_source), "-o", str(helper)], check=True, capture_output=True, timeout=60)


def deck(name, width, height):
    presentation = Presentation()
    presentation.slide_width = Inches(width)
    presentation.slide_height = Inches(height)
    for color in ((225, 236, 241), (238, 226, 211), (220, 235, 222)):
        slide = presentation.slides.add_slide(presentation.slide_layouts[6])
        slide.background.fill.solid()
        slide.background.fill.fore_color.rgb = RGBColor(*color)
    path = OUT / f"{name}.pptx"
    presentation.save(path)
    return path


with (OUT / "app.log").open("w") as log:
    process = subprocess.Popen(
        [binary, "--control", str(ENDPOINT)], stdout=log, stderr=log,
        env={**os.environ, "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0", "POLYMATH_DATA_DIR": str((OUT / f"app-data-{time.time_ns()}").resolve())},
    )

    def call(method, params=None):
        return bridge.request(ENDPOINT, method, params)

    def state():
        return call("ui.state", {"workspace": "reader"})["active"]

    def key(code, modifiers=""):
        for attempt in range(3):
            subprocess.run(['osascript', '-e', f'tell application "System Events" to set frontmost of first application process whose unix id is {process.pid} to true'],
                check=True, capture_output=True, timeout=20)
            result = subprocess.run(
                [str(helper), str(process.pid), "keymod", str(code), modifiers],
                check=True, capture_output=True, text=True, timeout=20,
            )
            status = json.loads(result.stdout)
            if status.get("status") == "posted":
                time.sleep(0.4)
                return
            assert 'not foreground' in status.get('reason', '') and attempt < 2, result.stdout

    def native_state():
        # This helper branch only observes; it never raises or unminimizes a window.
        return json.loads(subprocess.check_output(
            [str(helper), str(process.pid), "window-state"], text=True, timeout=20))

    def fitted(page, ratio):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            current = state()
            visible = current["pages_on_screen"]
            if (current["page"] == page and not current["render_pending"]
                    and current["full_screen"] and current["native_fullscreen"] is True
                    and len(visible) == 1 and visible[0]["page"] == page):
                x0, y0, x1, y1 = visible[0]["rect"]
                vx0, vy0, vx1, vy1 = current["viewport"]
                if x0 >= vx0 - 1 and y0 >= vy0 - 1 and x1 <= vx1 + 1 and y1 <= vy1 + 1:
                    assert current["layout"] == "Single" and current["fit"] == "Page", current
                    assert abs((x1 - x0) / (y1 - y0) - ratio) < 0.01, current
                    assert abs((x0 + x1) - (vx0 + vx1)) < 2, current
                    assert abs((y0 + y1) - (vy0 + vy1)) < 2, current
                    assert not current["page_errors"], current
                    return current
            time.sleep(0.2)
        raise AssertionError(f"Slide did not fit: {current}")

    results = {}
    try:
        deadline = time.monotonic() + 60
        while not ENDPOINT.exists():
            if process.poll() is not None or time.monotonic() > deadline:
                raise RuntimeError("Native app did not start; see app.log")
            time.sleep(0.2)
        subprocess.run(
            ["swift", "-e", f"import AppKit; NSRunningApplication(processIdentifier: {process.pid})?.activate(options: [])"],
            check=True, capture_output=True, timeout=20,
        )
        for name, width, height in (("wide", 16, 9), ("standard", 4, 3), ("portrait", 3, 4)):
            path = deck(name, width, height)
            call("app.open", {"path": str(path)})
            time.sleep(1.5)
            subprocess.run(['osascript', '-e', f'tell application "System Events" to set frontmost of first application process whose unix id is {process.pid} to true'],
                check=True, capture_output=True, timeout=20)
            shot = OUT / f"{name}-reading.png"
            window = json.loads(subprocess.check_output([str(helper), str(process.pid), 'capture-window', str(shot)], text=True, timeout=30))
            bounds = window['bounds']
            click = json.loads(subprocess.check_output([str(helper), str(process.pid), 'click',
                str(bounds['X'] + bounds['Width'] * .65), str(bounds['Y'] + bounds['Height'] * .65)], text=True, timeout=20))
            assert click.get('status') == 'posted', click
            # The new Reader selects the page under a pointer click. Establish
            # a known page after focusing, then verify keyboard navigation.
            key(123)
            key(123)
            assert state()["page"] == 1, state()
            key(124)  # Focus the reading canvas, then start fullscreen at slide two.
            before = state()
            results[name] = {"before": before, "native_before_entry": native_state()}
            assert before["page"] == 2, before
            key(37, "cmd")  # Command-L: the actual fullscreen shortcut.
            results[name]["presenting"] = fitted(2, width / height)
            key(124)
            fitted(3, width / height)
            key(116)
            fitted(2, width / height)
            call("ui.screenshot", {"path": str(OUT / f"{name}.png")})
            results[name]["before_escape"] = {"reader": state(), "native": native_state()}
            key(53)
            deadline = time.monotonic() + 20
            samples = []
            results[name]["after_escape"] = samples
            while time.monotonic() < deadline:
                restored = state()
                native = native_state()
                sample = {"reader": restored, "native": native}
                if not samples or sample != samples[-1]:
                    samples.append(sample)
                    if len(samples) > 20:
                        samples.pop(1)
                root_windows = [window for window in native["windows"]
                                if window["title"].startswith("Polymath")]
                if (not restored["full_screen"] and restored["native_fullscreen"] is False
                        and root_windows and not native["hidden"]
                        and all(window["fullscreen"] is False and window["minimized"] is False
                                for window in root_windows)
                        and restored["page"] == 2 and restored["layout"] == before["layout"]
                        and restored["fit"] == before["fit"]
                        and restored["continuous"] == before["continuous"]
                        and abs(restored["zoom_percent"] - before["zoom_percent"]) <= 1):
                    break
                time.sleep(0.2)
            else:
                raise AssertionError(f"Native Escape did not restore {name}: {samples[-1]}")
        window_source = OUT / 'narrow-window.swift'
        window_source.write_text((ROOT / 'tests/native_window.swift').read_text().replace('width: 1200, height: 800', 'width: 980, height: 700'))
        window_helper = OUT / 'narrow-window'
        subprocess.run(['swiftc', str(window_source), '-o', str(window_helper)], check=True, capture_output=True, timeout=60)
        subprocess.run([str(window_helper), str(process.pid)], check=True, capture_output=True, timeout=20)
        time.sleep(.5)
        call("ui.screenshot", {"path": str(OUT / "header-narrow.png")})
        assert call("app.inspect")["dirtyWorkspaces"] == []
        (OUT / "results.json").write_text(json.dumps(results, indent=2))
        print("PASS: wide, standard and portrait slides fit and center; navigation and exit restore the reading view.")
    finally:
        (OUT / "results.json").write_text(json.dumps(results, indent=2))
        if process.poll() is None:
            try:
                call("app.quit")
                process.wait(timeout=15)
            finally:
                if process.poll() is None:
                    process.terminate()
                    process.wait(timeout=10)
        ENDPOINT.unlink(missing_ok=True)
