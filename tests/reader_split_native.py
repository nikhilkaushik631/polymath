#!/usr/bin/env python3
"""Exercise two Reader panes across document and media preview types."""

from pathlib import Path
import importlib.util
import os
import subprocess
import tempfile
import time
import wave
import zipfile

from images_smoke import fixture as image_fixture

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)
OUT = ROOT / "target/split-qa"
OUT.mkdir(parents=True, exist_ok=True)
BINARY = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath.app/Contents/MacOS/Polymath"))


with tempfile.TemporaryDirectory(prefix="polymath-split-qa-") as folder:
    endpoint = Path(folder) / "control.json"
    env = os.environ.copy()
    env["POLYMATH_NO_PREFS"] = "1"
    env["PDFCRAFT_SYSTEM_FONTS"] = "0"
    with (OUT / "app.log").open("w") as log:
        app = subprocess.Popen([str(BINARY), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        try:
            deadline = time.monotonic() + 45
            while not endpoint.exists():
                if app.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError("Polymath did not start")
                time.sleep(0.2)

            def call(method, params=None):
                assert app.poll() is None, "Polymath exited during split view"
                return bridge.request(endpoint, method, params)

            def screenshot(name):
                for attempt in range(3):
                    subprocess.run(
                        ["swift", "-e", f"import AppKit; NSRunningApplication(processIdentifier: {app.pid})?.activate(options: [])"],
                        capture_output=True, timeout=15,
                    )
                    time.sleep(0.8)
                    try:
                        call("ui.screenshot", {"path": str(OUT / f"{name}.png")})
                        return
                    except RuntimeError:
                        if attempt == 2:
                            raise

            first = ROOT.parent / "reader/target/interface-scale/bookmarks.pdf"
            second = ROOT.parent / "reader/target/agent-integration/rotated.pdf"
            for path in (first, second):
                call("app.open", {"path": str(path)})
            tabs = call("app.reader.split", {"path": str(first)})
            assert tabs["secondary"] and tabs["secondary"] != tabs["active"]
            time.sleep(1.5)
            screenshot("two-pdfs")
            call("app.theme", {"dark": True})
            screenshot("two-pdfs-dark")
            call("app.theme", {"dark": False})

            call("app.reader.select", {"path": str(first)})
            assert call("app.reader.tabs")["secondary"] == tabs["active"]
            note = OUT / "notes.md"
            note.write_text("# Side by side\nA separate source tab.\n")
            call("app.open", {"path": str(note)})
            time.sleep(1)
            screenshot("source-and-pdf")
            assert call("app.reader.tabs")["secondary"] is not None

            image = OUT / "split-image.png"
            image_fixture(image)
            call("app.open", {"path": str(image)})
            call("app.reader.select", {"path": str(second)})
            screenshot("pdf-and-image")

            audio = OUT / "split-audio.wav"
            with wave.open(str(audio), "wb") as sound:
                sound.setnchannels(1)
                sound.setsampwidth(2)
                sound.setframerate(8000)
                sound.writeframes(bytes(16000))
            call("app.open", {"path": str(audio)})
            call("app.reader.select", {"path": str(image)})
            assert call("app.reader.tabs")["secondary"] is not None
            screenshot("image-and-audio")
            call("app.theme", {"dark": True})
            screenshot("image-and-audio-dark")
            call("app.theme", {"dark": False})

            archive = OUT / "split-archive.zip"
            with zipfile.ZipFile(archive, "w") as package:
                package.writestr("notes.txt", "Side by side archive preview")
            call("app.open", {"path": str(archive)})
            call("app.reader.select", {"path": str(audio)})
            screenshot("audio-and-archive")

            if subprocess.run(["which", "ffmpeg"], capture_output=True).returncode == 0:
                video = OUT / "split-video.mp4"
                subprocess.run([
                    "ffmpeg", "-hide_banner", "-loglevel", "error", "-y",
                    "-f", "lavfi", "-i", "testsrc2=size=320x180:rate=15",
                    "-t", "1", "-c:v", "libx264", "-pix_fmt", "yuv420p", str(video),
                ], check=True, timeout=30)
                call("app.open", {"path": str(video)})
                call("app.reader.select", {"path": str(archive)})
                screenshot("archive-and-video")

            call("app.reader.split", {"enabled": False})
            assert call("app.reader.tabs")["secondary"] is None
            call("app.quit")
            app.wait(timeout=15)
            assert app.returncode == 0
            print("PASS: Reader files render side by side; tab swap and split close work")
        finally:
            if app.poll() is None:
                app.terminate()
                app.wait(timeout=15)
