#!/usr/bin/env python3
"""Exercise Polymath's signed Apple Foundation Models helper with synthetic text."""

from pathlib import Path
import importlib.util
import os
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)
OUT = ROOT / "target/apple-ai-qa"
OUT.mkdir(parents=True, exist_ok=True)
BINARY = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath.app/Contents/MacOS/Polymath"))


with tempfile.TemporaryDirectory(prefix="polymath-ai-qa-") as folder:
    endpoint = Path(folder) / "control.json"
    env = os.environ.copy()
    env["POLYMATH_NO_PREFS"] = "1"
    with (OUT / "app.log").open("w") as log:
        app = subprocess.Popen([str(BINARY), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 45
            while not endpoint.exists():
                if app.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("Polymath did not start")
                time.sleep(0.2)
            while not endpoint.read_text().strip():
                if app.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("Polymath control endpoint did not become ready")
                time.sleep(0.1)

            def call(method, params=None):
                assert app.poll() is None, "Polymath exited during Apple model QA"
                return bridge.request(endpoint, method, params)

            call("app.workspace", {"workspace": "writer"})
            opened = call("app.ai.open")
            assert opened["visible"] and opened["model"] == "system"
            call("ui.screenshot", {"path": str(OUT / "apple-ai-empty.png")})
            try:
                call("app.ai.generate", {"model": "pcc", "instruction": "Summarize", "text": "Synthetic text"})
                raise AssertionError("Private Cloud Compute was offered without an app entitlement")
            except RuntimeError as error:
                assert "entitlement" in str(error).lower(), error

            started = call("app.ai.generate", {
                "model": "system",
                "instruction": "Reply with only the word READY.",
                "text": "Synthetic test text. No personal document is used.",
            })
            assert started["busy"], started
            deadline = time.monotonic() + 90
            while True:
                state = call("app.ai.inspect")
                if not state["busy"]:
                    break
                if time.monotonic() > deadline:
                    raise TimeoutError("Apple model did not complete")
                time.sleep(0.3)
            assert "ready" in state["output"].lower(), state
            call("ui.screenshot", {"path": str(OUT / "apple-ai-result.png")})
            call("app.theme", {"dark": True})
            call("ui.screenshot", {"path": str(OUT / "apple-ai-dark.png")})
            call("app.theme", {"dark": False})
            call("app.ai.insert")
            document = call("document.inspect", {"workspace": "writer"})
            assert "READY" in str(document).upper(), document
            saved = OUT / "synthetic-result.docx"
            call("engine.execute", {"workspace": "writer", "command": "file.saveAs", "params": {"path": str(saved)}})
            assert saved.is_file()
            call("app.ai.close")
            note = OUT / "synthetic-note.md"
            note.write_text("# Synthetic note\nA short paragraph for Reader.\n")
            call("app.open", {"path": str(note)})
            reader_ai = call("app.ai.open")
            assert reader_ai["visible"] and reader_ai["inputChars"] == len(note.read_text())
            call("ui.screenshot", {"path": str(OUT / "apple-ai-reader.png")})
            call("app.ai.close")
            call("app.workspace", {"workspace": "tools"})
            assert call("app.ai.open")["inputChars"] == 0
            call("app.ai.close")
            call("app.quit")
            app.wait(timeout=15)
            assert app.returncode == 0
            print("PASS: on-device Apple model responds and inserts into Writer")
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=15)
