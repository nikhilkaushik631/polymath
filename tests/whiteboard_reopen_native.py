#!/usr/bin/env python3
"""Verify the packaged Whiteboard library across two app launches with isolated data."""

import importlib.util
import json
import os
import subprocess
import tempfile
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "target/native-qa/whiteboard-068"
OUTPUT.mkdir(parents=True, exist_ok=True)
SPEC = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
BRIDGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BRIDGE)
APP = Path(os.environ.get("POLYMATH_TEST_APP", ROOT / "dist/Polymath.app"))
BINARY = APP / "Contents/MacOS/Polymath"
BOARDS = {
    "version": 1,
    "next_id": 3,
    "active": 2,
    "boards": [
        {"id": 1, "title": "Planning", "objects": []},
        {"id": 2, "title": "Sketches", "objects": []},
    ],
}


def launch_and_capture(profile: Path, name: str) -> None:
    endpoint = profile / f"control-{name}.json"
    env = os.environ.copy()
    env["POLYMATH_PREFS_PATH"] = str(profile / "preferences.json")
    env["PDFCRAFT_SYSTEM_FONTS"] = "0"
    with (OUTPUT / f"{name}.log").open("w") as log:
        process = subprocess.Popen(
            [str(BINARY), "--control", str(endpoint)],
            env=env,
            stdout=log,
            stderr=log,
        )
        try:
            deadline = time.monotonic() + 60
            while not endpoint.exists():
                if process.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError(f"Polymath did not start; see {name}.log")
                time.sleep(0.2)
            assert BRIDGE.request(endpoint, "app.workspace", {"workspace": "whiteboard"})[
                "workspace"
            ] == "whiteboard"
            subprocess.run(
                [
                    "swift",
                    "-e",
                    f"import AppKit; NSRunningApplication(processIdentifier: {process.pid})?.activate(options: [])",
                ],
                capture_output=True,
                timeout=15,
                check=True,
            )
            time.sleep(0.5)
            capture = OUTPUT / f"native-library-{name}.png"
            BRIDGE.request(endpoint, "ui.screenshot", {"path": str(capture)})
            assert capture.is_file() and capture.stat().st_size > 0
            BRIDGE.request(endpoint, "app.quit")
            process.wait(timeout=15)
            assert process.returncode == 0
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


with tempfile.TemporaryDirectory(prefix="polymath-whiteboard-", dir=OUTPUT) as folder:
    profile = Path(folder)
    saved = profile / "whiteboards.json"
    saved.write_text(json.dumps(BOARDS))
    launch_and_capture(profile, "first")
    launch_and_capture(profile, "reopened")
    assert json.loads(saved.read_text())["boards"] == BOARDS["boards"]

print("PASS: saved boards survive restart and the packaged Whiteboard library opens.")
