#!/usr/bin/env python3
"""Focused migrated-engine acceptance; explicit new binary, synthetic local files only.

Run after building the migration:
  POLYMATH_QA_BINARY=/absolute/path/to/new/polymath python3 tests/upstream_migration_native.py
No installed-app fallback. JSON evidence distinguishes output checks from unavailable UI coverage.
"""
from contextlib import nullcontext
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zipfile
import xml.etree.ElementTree as ET

from images_smoke import fixture as image_fixture

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)


def wait_for(read, accepts, label, seconds=45):
    deadline = time.monotonic() + seconds
    while True:
        value = read()
        if accepts(value):
            return value
        if time.monotonic() >= deadline:
            raise RuntimeError(f"Timed out: {label}; last value: {value!r}")
        time.sleep(0.15)


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def pdf_fixture(path):
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>",
               b"<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 >>"]
    objects.extend([b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Resources << >> >>"] * 3)
    data = bytearray(b"%PDF-1.7\n")
    offsets = [0]
    for index, obj in enumerate(objects, 1):
        offsets.append(len(data))
        data.extend(f"{index} 0 obj\n".encode() + obj + b"\nendobj\n")
    xref = len(data)
    data.extend(f"xref\n0 {len(offsets)}\n0000000000 65535 f \n".encode())
    for offset in offsets[1:]:
        data.extend(f"{offset:010d} 00000 n \n".encode())
    data.extend(f"trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode())
    path.write_bytes(data)


def ruby_text(path):
    ns = {"w": "http://schemas.openxmlformats.org/wordprocessingml/2006/main"}
    with zipfile.ZipFile(path) as package:
        document = ET.fromstring(package.read("word/document.xml"))
    return ["".join(node.itertext()) for node in document.findall(".//w:ruby/w:rt/w:r/w:t", ns)]


def main():
    supplied = os.environ.get("POLYMATH_QA_BINARY")
    if not supplied:
        raise SystemExit("POLYMATH_QA_BINARY must explicitly name the newly built migration executable.")
    binary = Path(supplied).expanduser().resolve(strict=True)
    check(binary.is_file() and os.access(binary, os.X_OK), "QA binary is not executable")
    check(not str(binary).startswith("/Applications/"), "Do not test the installed baseline app")
    manifest = ROOT.parent / "manifest.json"
    if manifest.exists():
        check(binary.stat().st_mtime >= manifest.stat().st_mtime,
              "Binary predates migration setup; build the migrated candidate first")
    out = ROOT / "target/native-qa" / f"upstream-{time.time_ns()}"
    out.mkdir(parents=True)
    if sys.platform == "win32":
        # The control token inherits its directory's Windows ACLs.
        private = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa"
        private.mkdir(parents=True, exist_ok=True)
        control = tempfile.TemporaryDirectory(prefix="upstream-control-", dir=private)
    else:
        control = nullcontext(out)
    with control as directory:
        return verify_migration(binary, out, Path(directory) / "control.json")


def verify_migration(binary, out, endpoint):
    with binary.open("rb") as executable:
        digest = hashlib.file_digest(executable, "sha256").hexdigest()
    report = {"binary": str(binary), "sha256": digest,
              "cases": [], "not_covered": [
                  "Reader XFA/forms/attachment authoring: host engine.execute accepts UI command IDs only, not PDF operation parameters.",
                  "Reader view checks are migration regressions, not proof of a newly introduced PDF feature.",
                  "Native keyboard/pointer, screenshots, popup layout, presenter display and Android device behavior require separate UI checks.",
                  "Images slideshow video export, color-managed printing and RAW camera coverage are not exercised."]}
    env = os.environ.copy()
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str((out / f"app-data-{time.time_ns()}").resolve()))
    process = None
    try:
        with (out / "app.log").open("wb") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], stdout=log, stderr=log, env=env)
            wait_for(lambda: endpoint.exists() or process.poll() is not None, bool, "control endpoint", 60)
            check(process.poll() is None and endpoint.exists(), "Candidate failed to start; inspect app.log")

            def call(method, params=None):
                return bridge.request(endpoint, method, params)

            def execute(workspace, command, params=None):
                return call("engine.execute", {"workspace": workspace, "command": command, "params": params or {}})

            def case(name, action):
                try:
                    evidence = action()
                    report["cases"].append({"name": name, "status": "passed", "evidence": evidence})
                    print("PASS:", name, flush=True)
                except Exception as error:
                    report["cases"].append({"name": name, "status": "failed", "error": str(error)})
                    print("FAIL:", name, error, flush=True)

            def reader():
                source = out / "three-pages.pdf"
                pdf_fixture(source)
                original = source.read_bytes()
                call("app.open", {"path": str(source)})
                wait_for(lambda: call("document.inspect", {"workspace": "reader"}),
                         lambda state: state.get("active") is not None, "PDF open")
                execute("reader", "view.layout.two_up")
                execute("reader", "view.last_page")
                state = call("document.inspect", {"workspace": "reader"})
                check(state["active"]["layout"] == "TwoUp", "Two-page command did not change layout")
                check(state["active"]["page"] == 3, "Last-page navigation did not reach page 3")
                check(source.read_bytes() == original, "Reader changed its source")
                return {"layout": state["active"]["layout"], "page": state["active"]["page"], "source_unchanged": True}

            def writer():
                execute("writer", "file.new")
                execute("writer", "text.insert", {"text": "I read 漢字 daily."})
                execute("writer", "select.text", {"text": "漢字"})
                result = execute("writer", "format.phonetic", {"ruby": "かんじ", "align": "distributeSpace"})
                check(result.get("ruby") == "かんじ" and result.get("base") == "漢字", "Phonetic guide was not applied")
                saved, reopened = out / "phonetic.docx", out / "phonetic-reopened.docx"
                execute("writer", "file.save", {"path": str(saved)})
                wait_for(lambda: saved.is_file() and zipfile.is_zipfile(saved), bool, "Writer DOCX save")
                check("かんじ" in ruby_text(saved), "DOCX lost its ruby text")
                execute("writer", "file.closeDocument")
                execute("writer", "file.open", {"path": str(saved)})
                execute("writer", "file.save", {"path": str(reopened)})
                wait_for(lambda: reopened.is_file() and zipfile.is_zipfile(reopened), bool, "Writer reopened save")
                check("かんじ" in ruby_text(reopened), "DOCX reopen lost the phonetic guide")
                return {"ruby": ruby_text(reopened), "round_trip": str(reopened)}

            def sheets():
                execute("sheets", "file.new")
                execute("sheets", "cell.set", {"cell": "A1", "input": '=TEXTSPLIT("alpha,beta",",")'})
                values = [execute("sheets", "cell.get", {"cell": cell}).get("value") for cell in ("A1", "B1")]
                check(values == ["alpha", "beta"], f"TEXTSPLIT spill differs: {values}")
                saved = out / "dynamic-array.xlsx"
                execute("sheets", "file.save", {"path": str(saved)})
                wait_for(lambda: saved.is_file() and zipfile.is_zipfile(saved), bool, "Sheets save")
                execute("sheets", "file.close", {"document": True})
                execute("sheets", "file.open", {"path": str(saved)})
                values = [execute("sheets", "cell.get", {"cell": cell}).get("value") for cell in ("A1", "B1")]
                check(values == ["alpha", "beta"], f"XLSX reopen lost dynamic-array results: {values}")
                return {"reopened_cells": dict(zip(("A1", "B1"), values)), "round_trip": str(saved)}

            def slides():
                source = out / "legacy-show.pps"
                shutil.copyfile(ROOT.parent / "slides/crates/ppt/tests/fixtures/old-talk.pps", source)
                original = source.read_bytes()
                call("app.open", {"path": str(source), "edit": True})
                before = execute("slides", "document.inspect")
                check(len(before["slides"]) == 1 and before["slides"][0]["title"] == "Old talk", "Legacy PowerPoint slide/title was not imported")
                saved = out / "legacy-converted.pptx"
                execute("slides", "file.save", {"path": str(saved), "format": "pptx"})
                execute("slides", "file.close")
                execute("slides", "file.open", {"path": str(saved)})
                after = execute("slides", "document.inspect")
                check(len(after["slides"]) == 1 and after["slides"][0]["title"] == "Old talk", "Legacy-to-PPTX round-trip changed the slide")
                check(source.read_bytes() == original, "Legacy input changed")
                return {"title": after["slides"][0]["title"], "round_trip": str(saved), "source_unchanged": True}

            def images():
                source, composed = out / "source.png", out / "slideshow.png"
                image_fixture(source)
                original = source.read_bytes()
                call("app.open", {"path": str(source), "edit": True})
                wait_for(lambda: call("document.inspect", {"workspace": "images"}), lambda state: bool(state.get("photo")), "image import")
                output = execute("images", "slideshow.preview", {"path": str(composed), "width": 640, "height": 360})
                raw = composed.read_bytes()
                check(raw.startswith(b"\x89PNG\r\n\x1a\n"), "Slideshow output is not PNG")
                check(struct.unpack(">II", raw[16:24]) == (640, 360), "Composed PNG has wrong dimensions")
                check(source.read_bytes() == original, "Slideshow composition changed the source")
                call("app.open", {"path": str(composed)})
                state = wait_for(lambda: call("document.inspect", {"workspace": "reader"}), lambda value: value.get("state") == "ready", "reopen composed PNG")
                return {"composed_size": [output["width"], output["height"]], "reopened": state, "source_unchanged": True}

            for name, action in [("Reader page-layout regression", reader), ("Writer phonetic DOCX round-trip", writer),
                                 ("Sheets dynamic-array XLSX round-trip", sheets), ("Slides legacy PowerPoint round-trip", slides),
                                 ("Images slideshow composition and reopen", images)]:
                case(name, action)
            call("app.quit")
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                report["shutdown"] = "Normal quit remained guarded; fixture process terminated during cleanup."
    finally:
        if process is not None and process.poll() is None:
            process.terminate()
            process.wait(timeout=15)
        endpoint.unlink(missing_ok=True)
        (out / "results.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print("Evidence:", out / "results.json", flush=True)
    return 1 if any(case["status"] != "passed" for case in report["cases"]) else 0


if __name__ == "__main__":
    sys.exit(main())
