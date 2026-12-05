#!/usr/bin/env python3
"""Verify that Polymath for Windows saves an English OCRS text layer on an image-only PDF.

Supply the new executable with POLYMATH_QA_BINARY. Use models beside the
executable or explicitly supply a development directory with PDFCRAFT_MODELS.
"""

from functools import partial
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time
import zlib

from PIL import Image, ImageDraw, ImageFont
from reportlab.lib.utils import ImageReader
from reportlab.pdfgen import canvas


ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
assert SPEC and SPEC.loader
bridge = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bridge)
PHRASE = "GARDEN LANTERN"
SETTINGS = {"engine": "ocrs", "language": "en", "output_mode": "searchable", "strategy": "primary", "dpi": "300"}
MODELS = ("text-detection.onnx", "text-recognition.onnx")
LAYER_HEADER = re.compile(rb"<<[^<>]{0,1024}/PCMark\s*/OCR\b[^<>]{0,1024}>>\s*stream(?:\r\n|\n|\r)")


def sha256(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def make_scan(path: Path, font_path: Path) -> None:
    size = (1600, 900)
    image = Image.new("RGB", size, "white")
    font = ImageFont.truetype(str(font_path), 120)
    draw = ImageDraw.Draw(image)
    left, top, right, bottom = draw.textbbox((0, 0), PHRASE, font=font)
    assert right - left < size[0] - 160 and bottom - top < size[1] - 160
    at = ((size[0] - right - left) // 2, (size[1] - bottom - top) // 2)
    draw.text(at, PHRASE, font=font, fill="black")

    width, height = (pixels * 72 / 300 for pixels in size)
    pdf = canvas.Canvas(str(path), pagesize=(width, height), invariant=True)
    pdf.drawImage(ImageReader(image), 0, 0, width, height)
    pdf.showPage()
    pdf.save()
    data = path.read_bytes()
    assert b"/Subtype /Image" in data and PHRASE.encode("ascii") not in data
    assert not saved_ocr_words(path), "Synthetic scan started with an OCR layer"


def saved_ocr_words(path: Path) -> list[str]:
    """Read the Latin text-show operators in PDFCraft's saved OCR streams for this fixture."""
    assert path.stat().st_size <= 8 * 1024 * 1024, "Unexpectedly large OCR smoke PDF"
    pdf = path.read_bytes()
    assert pdf.startswith(b"%PDF-"), path
    words = []
    for header in LAYER_HEADER.finditer(pdf):
        length = re.search(rb"/Length\s+(\d+)\b", header.group())
        assert length, "Missing OCR stream length"
        end = header.end() + int(length[1])
        assert pdf[end:end + 24].lstrip().startswith(b"endstream"), "Invalid OCR stream length"
        layer = pdf[header.end():end]
        if b"/FlateDecode" in header.group():
            decoded = zlib.decompressobj()
            layer = decoded.decompress(layer, 65537)
            assert decoded.eof and len(layer) <= 65536, "Invalid or oversized OCR text layer"
        else:
            assert b"/Filter" not in header.group(), "Unexpected OCR stream filter"
        assert re.search(rb"/OCR\s+BMC\b", layer) and re.search(rb"\b3\s+Tr\b", layer), "Expected invisible OCR text"
        for value in re.findall(rb"\(([A-Za-z ]+)\)\s*Tj\b", layer):
            words.extend(value.decode("ascii").upper().split())
    return words


def wait_for(read, accepts, label: str, seconds: int = 30):
    deadline = time.monotonic() + seconds
    while True:
        state = read()
        if accepts(state):
            return state
        if time.monotonic() >= deadline:
            raise RuntimeError(f"Timed out waiting for {label}. Last state: {state!r}")
        time.sleep(0.2)


def recognize_and_save(binary: Path, models: Path, output: Path, scan: Path) -> dict:
    private_root = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa"
    private_root.mkdir(parents=True, exist_ok=True)
    log_path = output / "app.log"
    with tempfile.TemporaryDirectory(prefix="ocr-control-", dir=private_root) as folder, log_path.open("wb") as log:
        profile = Path(folder)
        endpoint = profile / "control.json"
        env = os.environ.copy()
        env.update(POLYMATH_DATA_DIR=str(profile / "app-data"), POLYMATH_PREFS_PATH=str(profile / "preferences.json"),
                   POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0")
        if "PDFCRAFT_MODELS" in env:
            env["PDFCRAFT_MODELS"] = str(models)
        app = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        call = partial(bridge.request, endpoint)
        try:
            wait_for(lambda: endpoint.is_file() or app.poll() is not None, bool, "control endpoint", 60)
            assert app.poll() is None and endpoint.is_file(), f"Polymath did not start. See {log_path}"
            # Reader opens the scan without auto-OCR. PDF Tools shares its document and allows edits.
            assert call("app.open", {"path": str(scan)})["workspace"] == "reader"
            assert call("app.workspace", {"workspace": "tools"})["workspace"] == "tools"

            def inspect():
                return call("document.inspect", {"workspace": "tools"})

            def active_scan(state):
                active = state.get("active") or {}
                for document in state.get("documents", []):
                    if (document["doc"] == active.get("doc") and document.get("path")
                            and Path(document["path"]).resolve() == scan):
                        return document
                return None

            ready = wait_for(inspect, active_scan, "the working scan")
            document = active_scan(ready)
            assert document["pages"] == 1 and not document["dirty"], ready
            document_id = document["doc"]

            def execute(command):
                result = call("engine.execute", {"workspace": "tools", "command": command})
                assert result["ran"] == command, result

            execute("ocr.recognize")
            wait_for(inspect, lambda state: state.get("dialog") == "ocr.recognize", "Recognize Text dialog")
            call("ui.dialog.set", {"dialog": "top", "fields": [
                {"field": field, "value": value} for field, value in SETTINGS.items()
            ]})
            call("ui.dialog.confirm", {"dialog": "top"})

            def ocr_applied(state):
                active = active_scan(state)
                return (active is not None and active["doc"] == document_id and active["dirty"]
                        and state.get("dialog") is None and state.get("progress") is None)

            recognized = wait_for(inspect, ocr_applied, "OCR to apply to the working scan", 120)
            # The working PDF has an existing path, so Save never asks for a destination.
            execute("file.save")

            def saved(state):
                active = active_scan(state)
                return active is not None and active["doc"] == document_id and not active["dirty"]

            wait_for(inspect, saved, "searchable PDF save")
            words = saved_ocr_words(scan)
            assert " ".join(words) == PHRASE, f"Unexpected recognized words in the saved PDF: {words!r}"
            quit_result = call("app.quit")
            assert not quit_result["dirtyWorkspaces"], quit_result
            assert app.wait(timeout=15) == 0, log_path
            return {"recognizedWords": words, "ocrNotice": recognized.get("notice")}
        finally:
            if app.poll() is None:
                app.kill()
                app.wait(timeout=10)


def main() -> None:
    if sys.platform != "win32":
        raise SystemExit("This OCR smoke test requires Windows.")
    candidate = os.environ.get("POLYMATH_QA_BINARY")
    if not candidate or not Path(candidate).is_file():
        raise SystemExit("Set POLYMATH_QA_BINARY to the Windows executable under test.")
    binary = Path(candidate).resolve()
    models = Path(os.environ.get("PDFCRAFT_MODELS", binary.parent / "models")).resolve()
    if not all((models / name).is_file() for name in MODELS):
        raise SystemExit("Use the staged Windows OCR models or set PDFCRAFT_MODELS to the provisioned model directory.")
    font = Path(os.environ["WINDIR"]) / "Fonts" / "arial.ttf"
    if not font.is_file():
        raise SystemExit("The Windows Arial font is required to generate the synthetic OCR scan.")

    root = ROOT / "target/native-qa"
    root.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="windows-ocr-", dir=root)).resolve()
    print(f"Windows OCR evidence: {output}", flush=True)
    source = output / "source scan.pdf"
    scan = output / "searchable scan.pdf"
    make_scan(source, font)
    shutil.copyfile(source, scan)
    before = sha256(source)
    binary_hash = sha256(binary)
    model_hashes = {name: sha256(models / name) for name in MODELS}
    assert sha256(scan) == before
    result = recognize_and_save(binary, models, output, scan)
    assert sha256(source) == before, "Original scan changed"
    after = sha256(scan)
    assert after != before, "The saved PDF still matches the image-only input"
    receipt = {
        "exeSHA256": binary_hash,
        "modelSHA256": model_hashes,
        "ocrSettings": SETTINGS,
        "sourceSHA256": before,
        "sourceUnchanged": True,
        "output": scan.name,
        "outputSHA256": after,
        **result,
    }
    receipt_path = output / "receipt.json"
    receipt_path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(f"PASS: saved an invisible English OCRS layer with the expected words. Receipt: {receipt_path}")


if __name__ == "__main__":
    main()
