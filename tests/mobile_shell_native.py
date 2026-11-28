#!/usr/bin/env python3
"""Native egui phone-shell acceptance; explicitly supplied candidate binary only.

Run after the new desktop candidate is built:
  POLYMATH_QA_BINARY=/absolute/new/polymath python3 tests/mobile_shell_native.py

Uses synthetic documents, one owned process, existing macOS capture/input
permissions, and a private authenticated loopback endpoint. This checks the
desktop --mobile-preview UI, not Android URI grants, IME, GPU, or device Back.
"""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import os
import stat
import struct
import subprocess
import time
import zlib

from native_ui_helper import Native, native_helper_source

ROOT = Path(__file__).resolve().parents[1]


def fixture_png(path):
    def chunk(kind, data):
        return (struct.pack(">I", len(data)) + kind + data
                + struct.pack(">I", zlib.crc32(kind + data) & 0xffffffff))
    pixels = (b"\0" + bytes((43, 108, 139)) * 240) * 160
    path.write_bytes(b"\x89PNG\r\n\x1a\n"
                     + chunk(b"IHDR", struct.pack(">IIBBBBB", 240, 160, 8, 2, 0, 0, 0))
                     + chunk(b"IDAT", zlib.compress(pixels)) + chunk(b"IEND", b""))


def fixture_pdf(path):
    stream = b"BT /F1 24 Tf 40 320 Td (Phone reading sample) Tj 0 -38 Td /F1 14 Tf (Synthetic local acceptance document.) Tj ET"
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
        b"<< /Length " + str(len(stream)).encode() + b" >>\nstream\n" + stream + b"\nendstream",
    ]
    data, offsets = bytearray(b"%PDF-1.4\n"), [0]
    for index, obj in enumerate(objects, 1):
        offsets.append(len(data))
        data.extend(f"{index} 0 obj\n".encode() + obj + b"\nendobj\n")
    xref = len(data)
    data.extend(b"xref\n0 6\n0000000000 65535 f \n")
    for offset in offsets[1:]:
        data.extend(f"{offset:010d} 00000 n \n".encode())
    data.extend(f"trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode())
    path.write_bytes(data)


def prepare_helper(output, source, name, override):
    if override:
        path = Path(override).resolve(strict=True)
        if not os.access(path, os.X_OK):
            raise RuntimeError(f"Helper is not executable: {path}")
        return path
    source_path, binary = output / (name + ".swift"), output / name
    if not source_path.exists() or source_path.read_text() != source:
        source_path.write_text(source)
    if not binary.exists() or binary.stat().st_mtime < source_path.stat().st_mtime:
        subprocess.run(["/usr/bin/swiftc", str(source_path), "-o", str(binary)],
                       check=True, capture_output=True, timeout=90)
    return binary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", default=os.environ.get("POLYMATH_QA_BINARY"),
                        help="New candidate executable; there is no installed-app fallback")
    parser.add_argument("--output", type=Path,
                        default=Path(os.environ.get("POLYMATH_QA_OUTPUT", ROOT / "artifacts/mobile-shell-native")))
    parser.add_argument("--continue-on-escape-failure", action="store_true",
                        help="Record failed Escape dismissals, close via Done, and continue diagnosis; result still fails")
    args = parser.parse_args()
    if not args.binary:
        parser.error("Supply --binary or POLYMATH_QA_BINARY for the newly built candidate")
    binary = Path(args.binary).resolve(strict=True)
    if not os.access(binary, os.X_OK):
        parser.error("Candidate is not executable")
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    expected = os.environ.get("POLYMATH_QA_BINARY_SHA256")
    if expected and expected != digest:
        parser.error("Candidate hash differs from POLYMATH_QA_BINARY_SHA256")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    # The shared desktop helper excludes small utility windows. This run owns a
    # phone-sized main window and still filters captures by its exact process.
    source = native_helper_source().replace(
        "$0.frame.width >= 600 && $0.frame.height >= 500",
        "$0.frame.width >= 240 && $0.frame.height >= 240")
    helper = prepare_helper(output, source, "mobile-native-helper",
                            os.environ.get("POLYMATH_QA_MOBILE_HELPER"))
    window_helper = prepare_helper(output, (ROOT / "tests/native_window.swift").read_text(),
                                   "mobile-window", os.environ.get("POLYMATH_QA_WINDOW_HELPER"))
    spec = importlib.util.spec_from_file_location("bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    endpoint = output / f"control-{os.getpid()}.json"
    if endpoint.exists():
        raise RuntimeError(f"Refusing to replace existing endpoint: {endpoint}")
    report = {"checks": [], "binary": str(binary), "binarySha256": digest,
              "mode": "desktop --mobile-preview", "deviceTested": False,
              "limitations": ["Native Android document picker, URI lifecycle, keyboard and hardware Back require a device test."]}

    class MobileNative(Native):
        def shot(self, name):
            # Engines may own hidden auxiliary surfaces larger than a short
            # phone window. Capture the named root, not the largest owned surface.
            current = bridge.request(self.endpoint, "app.inspect")["workspace"]
            label = {"tools": "PDF Tools", "android": "Android files"}.get(current, current.title())
            self.window_title = "Polymath — " + label
            return super().shot(name)

        def _activate(self, raise_window):
            # egui exposes app.window.show; app.activate belongs to the GPUI bridge.
            if self.endpoint and self.endpoint.exists():
                bridge.request(self.endpoint, "app.window.show")
                time.sleep(.15)

        def click_text(self, label, *, exact=False, occurrence=0, dx=0, dy=0):
            # Phrase boxes keep adjacent navigation labels from becoming one hit target.
            self.raise_window()
            path, _ = self.shot("control-locate")
            matches = json.loads(self.call("ocr-phrase", str(path), label))
            matches.sort(key=lambda rect: -rect["y"])
            if label in ("Home", "Files", "Workspaces", "Settings") and occurrence == 0:
                # Shell navigation is at the bottom; the title and Home section
                # can contain the same wording without being interactive.
                occurrence = -1
            if len(matches) <= occurrence:
                raise AssertionError(f"Cannot locate phone control: {label}")
            box, bounds = matches[occurrence], self.window["bounds"]
            self.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"] + dx,
                       bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"] + dy)

    native = MobileNative(binary, helper, output, report)
    note = output / "Phone acceptance.txt"
    note.write_text("Phone acceptance document.\nKeep this text while switching workspaces.\n")
    picture = output / "Phone acceptance.png"
    fixture_png(picture)
    book = output / "Phone reading sample.pdf"
    fixture_pdf(book)
    original_hashes = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in (note, picture, book)}
    env = {**os.environ, "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0",
           "POLYMATH_DATA_DIR": str(output / "app-data"), "POLYMATH_NATIVE_OCR_ACCURATE": "0"}
    # Helpers inherit OCR settings too; no persistent system settings are changed.
    os.environ["POLYMATH_NATIVE_OCR_ACCURATE"] = "0"
    with (output / "app.log").open("w") as log:
        process = subprocess.Popen([str(binary), "--mobile-preview", "--control", str(endpoint)],
                                   stdout=log, stderr=log, env=env)
        native.process, native.endpoint = process, endpoint
        report["pid"] = process.pid

        def call(method, params=None):
            return bridge.request(endpoint, method, params)

        def wait(predicate, seconds=35):
            until = time.monotonic() + seconds
            while time.monotonic() < until:
                if process.poll() is not None:
                    raise AssertionError("Candidate exited unexpectedly; inspect app.log")
                if predicate():
                    return
                time.sleep(.15)
            raise AssertionError("Timed out waiting for candidate state")

        def workspace():
            return call("app.inspect")["workspace"]

        def resize(width, height):
            subprocess.run([str(window_helper), str(process.pid), str(width), str(height)],
                           check=True, capture_output=True, timeout=20)
            time.sleep(.5)
            native.shot(f"viewport-{width}-{height}")
            bounds = native.window["bounds"]
            assert abs(bounds["Width"] - width) <= 8, bounds
            assert abs(bounds["Height"] - height) <= 35, bounds

        def key_escape():
            native.event("keymod", 53, "", "direct")

        def close_overlay(name, marker):
            key_escape()
            try:
                native.expect_absent(name, marker, timeout=2)
            except AssertionError:
                if not args.continue_on_escape_failure:
                    raise
                report.setdefault("failures", []).append({"name": name, "error": "Escape did not dismiss " + marker})
                native.click_text("Done", exact=True)
                native.expect_absent(name + "-done", marker)

        def execute(editor, command, params=None):
            return call("engine.execute", {"workspace": editor, "command": command, "params": params or {}})

        def home():
            native.click_text("Home", exact=True)
            wait(lambda: workspace() == "home")

        def choose(editor):
            native.click_text("Workspaces", exact=True)
            native.expect(f"choose-{editor}", "Your workspaces")
            bounds = native.window["bounds"]
            native.event("scroll", bounds["X"] + bounds["Width"] * .7,
                         bounds["Y"] + bounds["Height"] * .7, 0, 1200, "", "pixel")
            native.click_text(editor.title())
            wait(lambda: workspace() == editor)

        try:
            wait(endpoint.is_file, 60)
            assert stat.S_IMODE(endpoint.stat().st_mode) == 0o600
            resize(412, 850)
            native.expect("home-portrait-light", "Polymath", "Workspaces", "Open a file")
            assert workspace() == "home"
            # Redirection is asserted through the public API as well as inspecting
            # the visible workspace chooser. It must never enter the USB worker.
            assert call("app.workspace", {"workspace": "android"})["workspace"] == "home"
            native.click_text("Workspaces", exact=True)
            native.expect("workspaces-open", "Your workspaces", "Done")
            native.expect_absent("workspaces-no-transfer-top", "Android")
            bounds = native.window["bounds"]
            native.event("scroll", bounds["X"] + bounds["Width"] * .7,
                         bounds["Y"] + bounds["Height"] * .7, 0, -700, "", "pixel")
            native.expect_absent("workspaces-no-transfer-bottom", "Android")
            close_overlay("workspaces-back", "Your workspaces")

            # Open/create real synthetic documents, then use the actual shell to
            # leave and return. Engine inspection confirms sessions survive.
            choose("writer")
            call("app.open", {"path": str(note), "edit": True})
            wait(lambda: workspace() == "writer")
            snapshots = {"writer": call("document.inspect", {"workspace": "writer"})}
            home()
            choose("sheets")
            execute("sheets", "file.new")
            execute("sheets", "cell.set", {"cell": "A1", "input": "Phone acceptance cell"})
            snapshots["sheets"] = call("document.inspect", {"workspace": "sheets"})
            home()
            choose("slides")
            execute("slides", "file.new")
            snapshots["slides"] = call("document.inspect", {"workspace": "slides"})
            home()
            choose("images")
            call("app.open", {"path": str(picture), "edit": True})
            wait(lambda: workspace() == "images")
            _, welcome = native.shot("images-first-open")
            if any("welcome" in row["text"].lower() for row in welcome):
                native.click_text("Skip", exact=True)
                native.expect_absent("images-welcome-dismissed", "Welcome to LightCraft")
            home()

            for dark in (False, True):
                call("app.theme", {"dark": dark})
                theme = "dark" if dark else "light"
                for width, height in ((412, 850), (360, 520)):
                    resize(width, height)
                    call("app.workspace", {"workspace": "home"})
                    wait(lambda: workspace() == "home")
                    native.expect(f"home-{theme}-{width}", "Your documents", "Open a file", "Workspaces")
                    for editor in ("writer", "sheets", "slides", "images"):
                        # At the short height some workspace rows require scrolling;
                        # navigation through the chooser was already exercised above.
                        call("app.workspace", {"workspace": editor})
                        wait(lambda: workspace() == editor)
                        native.expect(f"{editor}-{theme}-{width}", editor.title(), "Tools", "Home")
                        native.click_text("Tools", exact=True)
                        native.expect(f"{editor}-tools-{theme}-{width}", "Find a tool", "Done")
                        close_overlay(f"{editor}-tools-back-{theme}-{width}", "Find a tool")
                        assert workspace() == editor, "Closing Tools navigated away from the document"
                        home()
                    native.click_text("Files", exact=True)
                    native.expect(f"files-{theme}-{width}", "Your files", "Done")
                    close_overlay(f"files-back-{theme}-{width}", "Your files")
                    assert workspace() == "home", "Closing Files changed the active workspace"
                    native.click_text("Settings", exact=True)
                    settings = native.expect(f"settings-{theme}-{width}", "Appearance", "Done")
                    motion = settings
                    for attempt in range(3):
                        if any("reduce motion" in row["text"].lower() for row in motion):
                            break
                        bounds = native.window["bounds"]
                        native.event("scroll", bounds["X"] + bounds["Width"] * .7,
                                     bounds["Y"] + bounds["Height"] * .65, 0, -230, "", "pixel")
                        _, motion = native.shot(f"settings-scroll-{theme}-{width}-{attempt}")
                    motion = native.expect(f"settings-comfort-{theme}-{width}", "Reduce motion", "Done")
                    # Exercise the actual checkbox twice and restore its initial
                    # preference; captures retain the visual state evidence.
                    native.click_text("Reduce motion")
                    native.expect(f"settings-motion-toggled-{theme}-{width}", "Reduce motion", "Done")
                    native.click_text("Reduce motion")
                    native.expect(f"settings-motion-restored-{theme}-{width}", "Reduce motion", "Done")
                    settings += motion
                    settings_text = " ".join(row["text"] for row in settings).lower()
                    for unavailable in ("voice", "dictation"):
                        assert unavailable not in settings_text, f"Phone Settings exposes {unavailable}: {settings_text}"
                    report["checks"].append({"name": f"settings-no-speech-{theme}-{width}", "status": "passed"})
                    close_overlay(f"settings-back-{theme}-{width}", "Reduce motion")

                # Review the other APK workspaces too; the shared editor rail is
                # not evidence for Reader/PDF Tools, Whiteboard or Compress.
                call("app.open", {"path": str(book)})
                wait(lambda: workspace() == "reader")
                for width, height in ((412, 850), (360, 520)):
                    resize(width, height)
                    call("app.workspace", {"workspace": "reader"})
                    native.expect(f"reader-{theme}-{width}", "Reader", "Home", "Phone reading")
                    # Phone tabs use a filename menu so the document title keeps
                    # its width beside the two 48-point icon actions.
                    native.click_text("Phone reading")
                    native.expect(f"reader-files-{theme}-{width}", "Open files", "Phone reading")
                    close_overlay(f"reader-files-back-{theme}-{width}", "Open files")
                    assert workspace() == "reader", "Closing the file menu left Reader"
                    call("app.workspace", {"workspace": "tools"})
                    wait(lambda: workspace() == "tools")
                    tools = native.expect(f"tools-{theme}-{width}", "PDF tools", "Home", "Export a PDF")
                    export = next(row for row in tools if "export a pdf" in row["text"].lower())
                    top = (1 - export["y"] - export["height"]) * native.window["bounds"]["Height"]
                    assert top < 240, f"PDF tools catalog starts below its workspace: {top}px"
                    report["checks"].append({"name": f"pdf-tools-full-height-{theme}-{width}", "status": "passed"})
                resize(412, 850)
                for editor, label in (("whiteboard", "Whiteboard"), ("compress", "Compress")):
                    call("app.workspace", {"workspace": editor})
                    wait(lambda: workspace() == editor)
                    native.expect(f"{editor}-{theme}-412", label, "Home")
                home()

            for editor, snapshot in snapshots.items():
                call("app.workspace", {"workspace": editor})
                current = call("document.inspect", {"workspace": editor})
                report.setdefault("documents", {})[editor] = current
                # View positions may change, but document identity/content cannot.
                if editor == "writer":
                    assert "Phone acceptance document" in json.dumps(current), current
                elif editor == "sheets":
                    value = execute("sheets", "cell.get", {"cell": "A1"})
                    assert "Phone acceptance cell" in json.dumps(value), value
                else:
                    assert current["slides"] == snapshot["slides"], "Slides changed during shell navigation"
            assert all(hashlib.sha256(Path(p).read_bytes()).hexdigest() == value
                       for p, value in original_hashes.items()), "Synthetic source was modified"
            report["checks"].append({"name": "session-preservation-and-source-hashes", "status": "passed"})
            if report.get("failures"):
                raise AssertionError(f"{len(report['failures'])} Escape dismissal checks failed; see report.json")
            report["status"] = "passed"
        except Exception as error:
            report.update(status="failed", error=str(error))
            if process.poll() is None and endpoint.exists():
                try:
                    report["failedState"] = call("app.inspect")
                    native.shot("failure")
                except Exception as capture_error:
                    report["failureCaptureError"] = str(capture_error)
            raise
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
            endpoint.unlink(missing_ok=True)
            (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
            print(json.dumps({"status": report.get("status"), "report": str(output / "report.json")}, indent=2))


if __name__ == "__main__":
    main()
