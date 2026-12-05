#!/usr/bin/env python3
"""Check Recent cleanup and Windows legacy-shortcut/microphone preferences."""

import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
assert spec and spec.loader
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)

def verify_recent(binary: Path, folder: Path) -> None:
    existing = folder / "existing.txt"
    existing.write_text("still here", encoding="utf-8")
    missing = folder / "moved.txt"
    prefs = folder / "preferences.json"
    initial = {"recent": [str(missing), str(existing)]}
    if sys.platform == "win32":
        initial.update(global_dictation=True, read_aloud_shortcut="ctrl+option+r",
                       reader_shortcut="ctrl+option+shift+v", clipboard_shortcut="ctrl+option+shift+v")
    prefs.write_text(json.dumps(initial), encoding="utf-8")
    endpoint = folder / "control.json"
    env = os.environ.copy()
    env.pop("POLYMATH_NO_PREFS", None)
    env["POLYMATH_PREFS_PATH"] = str(prefs)
    if sys.platform == "win32":
        env["POLYMATH_DATA_DIR"] = str(folder / "app-data")
    with (folder / "app.log").open("wb") as log:
        process = subprocess.Popen(
            [str(binary), "--control", str(endpoint)], stdout=log, stderr=log, env=env
        )
        try:
            deadline = time.monotonic() + (60 if sys.platform == "win32" else 30)
            while not endpoint.is_file():
                assert process.poll() is None and time.monotonic() < deadline
                time.sleep(0.1)

            def recent():
                return bridge.request(endpoint, "app.inspect")["recent"]

            assert recent() == [str(existing)], recent()
            assert json.loads(prefs.read_text(encoding="utf-8"))["recent"] == [str(existing)]
            if sys.platform == "win32":
                assert bridge.request(endpoint, "app.dictation.global")["enabled"] is False
                restored = json.loads(prefs.read_text(encoding="utf-8"))
                assert restored["windows_actions_version"] == 1, restored
                assert restored["read_aloud_shortcut"] == "ctrl+option+shift+r", restored
                assert restored["reader_shortcut"] == "ctrl+option+shift+v", restored
                assert restored["windows_global_dictation_opt_in"] is False, restored

            existing.unlink()
            deadline = time.monotonic() + 10
            while recent() and time.monotonic() < deadline:
                time.sleep(0.2)
            assert recent() == []
            assert json.loads(prefs.read_text(encoding="utf-8"))["recent"] == []
            bridge.request(endpoint, "app.quit")
            assert process.wait(timeout=15) == 0
            assert json.loads(prefs.read_text(encoding="utf-8"))["recent"] == []
            print("PASS: moved Recent files disappear on launch and during use, then stay removed")
            if sys.platform == "win32":
                print("PASS: legacy preferences keep microphone capture off, migrate read-aloud, and release the unused history shortcut")
        finally:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


def main() -> None:
    supplied = os.environ.get("POLYMATH_QA_BINARY")
    if sys.platform == "win32" and not supplied:
        raise SystemExit("Set POLYMATH_QA_BINARY to the Windows executable under test.")
    binary = Path(supplied or ROOT.parent / "reader/target/debug/polymath").resolve()
    if not binary.is_file():
        raise SystemExit(f"Recent-file test candidate was not found: {binary}")
    parent = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa" if sys.platform == "win32" else ROOT / "target"
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="polymath-recent-", dir=parent) as scratch:
        verify_recent(binary, Path(scratch))


if __name__ == "__main__":
    main()
