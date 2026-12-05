#!/usr/bin/env python3
"""Verify the packaged Whiteboard library across two app launches with isolated data."""

import importlib.util
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "target/native-qa/whiteboard-068"
SPEC = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
BRIDGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BRIDGE)
BOARDS = {
    "version": 1,
    # The loader advances this past the highest object ID when it saves.
    "next_id": 3,
    "active": 2,
    "boards": [
        {"id": 1, "title": "Planning", "objects": [{
            "id": 3, "position": [620.0, 420.0], "rotation": 0.0,
            "flip_x": False, "flip_y": False,
            "kind": {"type": "note", "text": "Draft agenda", "size": [210.0, 120.0]},
        }]},
        {"id": 2, "title": "Sketches", "objects": [{
            "id": 4, "position": [640.0, 440.0], "rotation": 0.0,
            "flip_x": False, "flip_y": False,
            "kind": {"type": "shape", "shape": "rectangle", "size": [200.0, 100.0],
                     "color": [60, 108, 160], "width": 3.0, "filled": False},
        }]},
    ],
}


def candidate_binary() -> Path:
    supplied = os.environ.get("POLYMATH_QA_BINARY")
    if supplied:
        binary = Path(supplied).expanduser().resolve()
    elif sys.platform == "win32":
        raise SystemExit("Set POLYMATH_QA_BINARY to the Windows executable under test.")
    else:
        app = Path(os.environ.get("POLYMATH_TEST_APP", ROOT / "dist/Polymath.app"))
        binary = app / "Contents/MacOS/Polymath"
    if not binary.is_file():
        raise SystemExit(f"Whiteboard test candidate was not found: {binary}")
    return binary


def launch_and_capture(binary: Path, profile: Path, output: Path, name: str) -> None:
    endpoint = profile / f"control-{name}.json"
    env = os.environ.copy()
    env["POLYMATH_PREFS_PATH"] = str(profile / "preferences.json")
    env["PDFCRAFT_SYSTEM_FONTS"] = "0"
    env.pop("POLYMATH_NO_PREFS", None)
    if sys.platform == "win32":
        env["POLYMATH_DATA_DIR"] = str(profile / "app-data")
    with (output / f"{name}.log").open("wb") as log:
        process = subprocess.Popen(
            [str(binary), "--control", str(endpoint)],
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
            if sys.platform == "darwin":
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
            capture = output / f"native-library-{name}.png"
            BRIDGE.request(endpoint, "ui.screenshot", {"path": str(capture)})
            with capture.open("rb") as screenshot:
                assert screenshot.read(8) == b"\x89PNG\r\n\x1a\n"
            BRIDGE.request(endpoint, "app.quit")
            process.wait(timeout=15)
            assert process.returncode == 0
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


def main() -> None:
    binary = candidate_binary()
    if sys.platform == "win32":
        profile_parent = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa"
        profile_parent.mkdir(parents=True, exist_ok=True)
        output = OUTPUT / f"windows-{time.time_ns()}"
    else:
        output = profile_parent = OUTPUT
    output.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="polymath-whiteboard-", dir=profile_parent) as folder:
        profile = Path(folder)
        saved = profile / "whiteboards.json"
        saved.write_text(json.dumps(BOARDS), encoding="utf-8")
        for name in ("first", "reopened"):
            launch_and_capture(binary, profile, output, name)
            state = json.loads(saved.read_text(encoding="utf-8"))
            assert state["boards"] == BOARDS["boards"]
            assert state["next_id"] == 5, "The app did not save the loaded Whiteboard fixture."

    print(f"PASS: saved boards survive restart and the packaged Whiteboard library opens. Evidence: {output}")


if __name__ == "__main__":
    main()
