#!/usr/bin/env python3
"""Exercise the bundled macOS LaTeX workflow with synthetic files and one app instance.

Set POLYMATH_QA_BINARY to the newly built candidate. This does not build, install,
modify preferences, or touch the owner's documents. Requires Pillow, PyMuPDF,
and macOS Accessibility access for PID-targeted native Save dialog automation.
"""
from pathlib import Path
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
import stat
import subprocess
import time

import fitz
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BINARY = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath-verify.app/Contents/MacOS/Polymath")).resolve()
if not BINARY.is_file():
    raise SystemExit(f"Missing candidate: {BINARY}; build it before running this check.")
OUT = ROOT / "artifacts/latex" / datetime.now(timezone.utc).strftime("native-%Y%m%dT%H%M%S-%f")
OUT.mkdir(parents=True)
PROJECT = OUT / "project"
PROJECT.mkdir()
ENDPOINT = OUT / "control.json"
spec = importlib.util.spec_from_file_location("polymath_bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)

SOURCE = PROJECT / "sample with spaces.tex"
CHAPTER = PROJECT / "chapter.tex"
CHAPTER.write_text("Relative include sentinel.\n", encoding="utf-8")
art = Image.new("RGB", (240, 90), "white")
draw = ImageDraw.Draw(art)
draw.rectangle((10, 10, 90, 80), fill="#28786f")
draw.ellipse((130, 10, 200, 80), fill="#326a8d")
art.save(PROJECT / "shapes.png")
TEX = r"""\documentclass{article}
\usepackage[margin=25mm]{geometry}
\usepackage{amsmath,graphicx,hyperref}
\title{Polymath LaTeX Preview}
\author{Synthetic validation document}
\date{}
\begin{document}
\maketitle
\section{Local compilation}\label{sec:local}
First build sentinel. See Section~\ref{sec:local}.
\input{chapter}
\[E=mc^2\qquad\int_0^1 x^2\,dx=\frac{1}{3}\]
\begin{tabular}{lr}Item & Value\\Alpha & 42\\Beta & 17\end{tabular}
\par\includegraphics[width=55mm]{shapes.png}
\end{document}
"""
SOURCE.write_text(TEX, encoding="utf-8")
INVALID = PROJECT / "invalid.tex"
INVALID.write_text(r"\documentclass{article}\begin{document}\notarealpolymathcommand\end{document}", encoding="utf-8")
LOOP = PROJECT / "cancel.ltx"
LOOP.write_text(r"\documentclass{article}\begin{document}\loop\iftrue\repeat\end{document}", encoding="utf-8")
DEFERRED = PROJECT / "deferred.latex"
DEFERRED.write_text(TEX.replace("First build sentinel", "Deferred build sentinel"), encoding="utf-8")
fixture_names = {path.name for path in PROJECT.iterdir()}
fixture_hashes = {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in PROJECT.iterdir()}
receipt = {"save_validation": "Actual native Save sheet via PID-targeted System Events", "automation_limitation": "ui.pick save returns Picked::Paths, while upstream SaveFlow expects Picked::Saved; native save is exercised instead.", "status": "running", "binary": str(BINARY), "binary_sha256": hashlib.file_digest(BINARY.open("rb"), "sha256").hexdigest(), "observations": [], "screenshots": [], "output": str(OUT)}
log = (OUT / "app.log").open("w")
env = os.environ.copy()
env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(OUT / "app-data"))
process = subprocess.Popen([str(BINARY), "--control", str(ENDPOINT)], stdout=log, stderr=log, env=env)


def call(method, params=None):
    return bridge.request(ENDPOINT, method, params)


def wait_for(fn, timeout=20):
    deadline = time.monotonic() + timeout
    while True:
        value = fn()
        if value:
            return value
        if process.poll() is not None:
            raise RuntimeError(f"Candidate exited: {process.returncode}")
        if time.monotonic() >= deadline:
            raise TimeoutError("Timed out waiting for the LaTeX workflow")
        time.sleep(.1)


def compiled():
    state = wait_for(lambda: (s if not s["compiler"]["running"] else None) if (s := call("app.latex.inspect")) else None, timeout=150)
    assert state["compiler"]["state"] == "ready", state
    return state


def preview_id(source):
    state = call("app.latex.inspect")
    ids = [item["id"] for item in state["previews"] if item["source"] == str(source)]
    assert len(ids) == 1, state
    return ids[0]


def observe(name, detail):
    receipt["observations"].append({"check": name, "result": "passed", "detail": detail})
    print(f"PASS: {name}", flush=True)


def shot(name):
    if os.environ.get("POLYMATH_SKIP_SCREENSHOTS") == "1":
        return
    path = OUT / f"{name}.png"
    deadline = time.monotonic() + 15
    while True:
        for attempt in range(3):
            try:
                subprocess.run(["osascript", "-e", f'tell application "System Events" to set frontmost of first application process whose unix id is {process.pid} to true'], check=True, capture_output=True, timeout=15)
                time.sleep(.7)
                call("ui.screenshot", {"path": str(path)})
                break
            except RuntimeError as error:
                if attempt == 2 or "Screenshot timed out" not in str(error):
                    raise
        if not name.startswith("source-pdf-split"):
            break
        # The source-primary bridge cannot expose the secondary PDF's ui.state.
        # Require the known synthetic image in that half, catching blank renders
        # after a theme switch instead of treating a fixed sleep as completion.
        with Image.open(path) as capture:
            rgb = capture.convert("RGB")
            region = rgb.crop((rgb.width // 2, 0, rgb.width, rgb.height))
            colors = region.getcolors(region.width * region.height) or []
            teal = sum(count for count, (r, g, b) in colors
                       if abs(r - 40) <= 12 and abs(g - 120) <= 12 and abs(b - 111) <= 12)
        if teal >= 8:
            break
        if time.monotonic() >= deadline:
            raise TimeoutError(f"PDF fixture image never rendered in {name}")
        time.sleep(.25)
    receipt["screenshots"].append(str(path))


def native_save(path):
    # Target only this test process and its Save sheet. Script arguments preserve
    # spaces/quotes without shell or AppleScript string interpolation.
    script = r'''on run argv
    set targetPID to (item 1 of argv) as integer
    set saveDirectory to item 2 of argv
    set saveName to item 3 of argv
    tell application "System Events"
        tell first application process whose unix id is targetPID
            set frontmost to true
            repeat 100 times
                if exists sheet 1 of window 1 then exit repeat
                delay 0.1
            end repeat
            if not (exists sheet 1 of window 1) then error "Native Save sheet did not open"
            keystroke "g" using {command down, shift down}
            repeat 100 times
                if exists sheet 1 of sheet 1 of window 1 then exit repeat
                delay 0.1
            end repeat
            if not (exists sheet 1 of sheet 1 of window 1) then error "Save directory entry did not open"
            set value of text field 1 of sheet 1 of sheet 1 of window 1 to saveDirectory
            key code 36
            repeat 100 times
                if not (exists sheet 1 of sheet 1 of window 1) then exit repeat
                delay 0.1
            end repeat
            if exists sheet 1 of sheet 1 of window 1 then error "Save directory was not accepted"
            set value of text field "Save As:" of splitter group 1 of sheet 1 of window 1 to saveName
            click button "Save" of splitter group 1 of sheet 1 of window 1
        end tell
    end tell
end run
'''
    subprocess.run(["osascript", "-", str(process.pid), str(path.parent), path.name],
                   input=script, text=True, check=True, capture_output=True, timeout=40)


def save_preview(source, filename, sentinel):
    ident = preview_id(source)
    call("app.reader.split", {"enabled": False})
    call("app.reader.select", {"id": ident})
    state = wait_for(lambda: (state if state.get("active") and not state["active"]["render_pending"]
                              else None) if (state := call("document.inspect", {"workspace": "reader"})) else None)
    assert state["active"], state
    doc = next(doc for doc in state["documents"] if doc["active"])
    assert doc["pages"] >= 1 and not doc["dirty"], state
    assert not state["active"]["page_errors"], state
    path = OUT / filename
    call("app.latex.save", {"path": str(source)})
    native_save(path)
    wait_for(lambda: path.exists() and path.stat().st_size > 0)
    pdf = fitz.open(path)
    text = "\n".join(page.get_text() for page in pdf)
    normalized_text = " ".join(text.split())
    for expected in [sentinel, "Relative include sentinel", "Alpha", "42", "Section 1"]:
        assert expected in normalized_text, (expected, text)
    assert sum(len(page.get_images()) for page in pdf) >= 1
    (OUT / f"{filename}.txt").write_text(text, encoding="utf-8")
    return {"id": ident, "pages": len(pdf), "bytes": path.stat().st_size, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}


try:
    wait_for(ENDPOINT.exists, timeout=60)
    assert stat.S_IMODE(ENDPOINT.stat().st_mode) == 0o600
    assert call("app.latex.inspect")["compiler"]["available"] is True
    call("app.open", {"path": str(SOURCE)})
    detail = call("document.inspect", {"workspace": "reader"})
    assert detail["kind"] == "source" and detail["text"] == TEX
    shot("source-light")
    call("app.latex.compile")
    compiled()
    wait_for(lambda: call("app.latex.inspect")["previews"])
    shot("source-pdf-split-light")
    call("app.theme", {"dark": True})
    shot("source-pdf-split-dark")
    call("app.theme", {"dark": False})
    first = save_preview(SOURCE, "first-preview.pdf", "First build sentinel")
    observe("Real compiled PDF: math, table, image, include and reference", first)

    SOURCE.write_text(TEX.replace("First build sentinel", "Second build sentinel"), encoding="utf-8")
    fixture_hashes[SOURCE.name] = hashlib.sha256(SOURCE.read_bytes()).hexdigest()
    call("app.latex.compile", {"path": str(SOURCE)})
    compiled()
    second = save_preview(SOURCE, "second-preview.pdf", "Second build sentinel")
    tabs = call("app.reader.tabs")
    assert second["id"] != first["id"] and all(tab["id"] != first["id"] for tab in tabs["tabs"]), tabs
    observe("Recompile reloads saved source and replaces clean preview", second)

    call("app.latex.compile", {"path": str(INVALID)})
    state = wait_for(lambda: (s if not s["compiler"]["running"] else None) if (s := call("app.latex.inspect")) else None, timeout=150)
    assert state["compiler"]["state"] == "failed" and state["compiler"]["log"], state
    assert "undefined" in state["compiler"]["log"].lower(), state
    shot("compiler-error-light")
    observe("Invalid LaTeX reports bounded compiler diagnostics", state["compiler"]["log"][:1500])

    call("app.latex.compile", {"path": str(LOOP)})
    call("app.latex.cancel")
    state = wait_for(lambda: (s if not s["compiler"]["running"] else None) if (s := call("app.latex.inspect")) else None, timeout=15)
    assert "cancelled" in state["compiler"]["log"].lower(), state
    observe("Cancel ends an unfinished build", state["compiler"]["state"])

    call("app.latex.compile", {"path": str(DEFERRED)})
    call("app.workspace", {"workspace": "home"})
    state = compiled()
    assert call("app.inspect")["workspace"] == "home"
    assert state["readySource"] == str(DEFERRED), state
    call("app.workspace", {"workspace": "reader"})
    call("app.latex.preview", {"path": str(DEFERRED)})
    deferred = save_preview(DEFERRED, "deferred-preview.pdf", "Deferred build sentinel")
    observe("Completion preserves navigation; explicit Show PDF opens result", deferred)

    assert {path.name for path in PROJECT.iterdir()} == fixture_names
    assert {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in PROJECT.iterdir()} == fixture_hashes
    observe("Compilation leaves source files and project folder unchanged", sorted(fixture_names))
    receipt["status"] = "passed"
except Exception as error:
    receipt["status"] = "failed"
    receipt["error"] = f"{type(error).__name__}: {error}"
    raise
finally:
    try:
        if process.poll() is None and ENDPOINT.exists():
            call("app.latex.cancel")
            call("app.quit")
            process.wait(timeout=15)
    except Exception:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait(timeout=5)
    log.close()
    receipt["exit_code"] = process.poll()
    receipt["recorded_utc"] = datetime.now(timezone.utc).isoformat()
    (OUT / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(f"Receipt: {OUT / 'receipt.json'}", flush=True)
