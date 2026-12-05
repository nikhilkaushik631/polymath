#!/usr/bin/env python3
"""Check ZIP Reader tabs and Windows archive listing through the bundled OS tar."""
from pathlib import Path
import importlib.util
import os
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
assert SPEC and SPEC.loader
BRIDGE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BRIDGE)


def fixtures(folder: Path) -> list[tuple[Path, int]]:
    archive = folder / "notes.zip"
    with zipfile.ZipFile(archive, "w") as bundle:
        bundle.writestr("notes/first.txt", "First note")
        bundle.writestr("notes/second.txt", "Second note")
        bundle.writestr("../outside.txt", "Unsafe path")
    cases = [(archive, 3)]
    if sys.platform == "win32":
        notes = folder / "notes"
        notes.mkdir()
        (notes / "first.txt").write_text("First note", encoding="utf-8")
        (notes / "second.txt").write_text("Second note", encoding="utf-8")
        archive = folder / "nested notes.7z"
        subprocess.run(
            ["tar.exe", "--format=7zip", "-cf", str(archive), "-C", str(folder),
             "notes/first.txt", "notes/second.txt"],
            check=True, capture_output=True, timeout=15, creationflags=subprocess.CREATE_NO_WINDOW,
        )
        cases.append((archive, 2))
    return cases


def verify_archives(binary: Path, folder: Path) -> None:
    cases = fixtures(folder)
    endpoint = folder / "control.json"
    env = os.environ.copy()
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0")
    if sys.platform == "win32":
        env.update(POLYMATH_DATA_DIR=str(folder / "app-data"), POLYMATH_PREFS_PATH=str(folder / "preferences.json"))
    with (folder / "app.log").open("wb") as log:
        app = subprocess.Popen([str(binary), "--control", str(endpoint)],
                               env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + (60 if sys.platform == "win32" else 40)
            while not endpoint.exists():
                if app.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("Polymath did not start")
                time.sleep(.2)

            def call(name, args=None):
                return BRIDGE.request(endpoint, name, args)

            for archive, expected_entries in cases:
                assert call("app.open", {"path": str(archive)})["workspace"] == "reader"
                deadline = time.monotonic() + 15
                while True:
                    state = call("app.inspect")["archivePreview"]
                    if state["state"] != "loading":
                        break
                    if time.monotonic() > deadline:
                        raise RuntimeError(f"Archive listing timed out: {archive.name}")
                    time.sleep(.2)
                assert state["state"] == "ready" and state["entries"] == expected_entries, state
                tabs = call("app.reader.tabs")["tabs"]
                assert len(tabs) == 1 and tabs[0]["kind"] == "Archive", tabs
                assert call("app.reader.close", {"path": str(archive)})["closeRequested"]
                assert call("app.reader.tabs")["tabs"] == []

            call("app.quit")
            assert app.wait(timeout=15) == 0
            formats = "ZIP and 7z" if len(cases) > 1 else "ZIP"
            print(f"PASS: {formats} archives open, list, and close in Reader tabs")
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=10)


def main() -> None:
    supplied = os.environ.get("POLYMATH_QA_BINARY")
    if sys.platform == "win32" and not supplied:
        raise SystemExit("Set POLYMATH_QA_BINARY to the Windows executable under test.")
    binary = Path(supplied or ROOT.parent / "reader/target/debug/polymath").resolve()
    if not binary.is_file():
        raise SystemExit(f"Archive test candidate was not found: {binary}")
    parent = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa" if sys.platform == "win32" else ROOT / "target"
    parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="polymath-archive-", dir=parent) as scratch:
        verify_archives(binary, Path(scratch))


if __name__ == "__main__":
    main()
