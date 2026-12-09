#!/usr/bin/env python3
"""Four PDF tool dialogs in one owned Mac phone-preview process, no builds.

Uses a synthetic three-page PDF, existing native helpers and existing macOS
permissions. Captures light/dark 320x640 dialogs, applies/undoes a fixed date,
and checks odd-page extraction. --webp-output also drives the native folder
picker and checks lossless WebP dimensions. Screenshots require human review;
this is not Android, touch, text-content or screen-reader acceptance.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
import time

from native_ui_helper import Native
from upstream_migration_native import pdf_fixture
from utilities_native import ROOT, HELPERS, digest, executable


def lossless_webp_size(path):
    data = path.read_bytes()
    if (len(data) < 25 or data[:4] != b"RIFF" or data[8:12] != b"WEBP"
            or int.from_bytes(data[4:8], "little") + 8 != len(data)):
        raise AssertionError(f"Invalid RIFF/WebP output: {path.name}")
    offset = 12
    while offset + 8 <= len(data):
        kind, size = data[offset:offset + 4], int.from_bytes(data[offset + 4:offset + 8], "little")
        payload = data[offset + 8:offset + 8 + size]
        if len(payload) != size:
            raise AssertionError("Truncated WebP chunk")
        if kind == b"VP8L":
            if len(payload) < 5 or payload[0] != 0x2F:
                raise AssertionError("Invalid lossless WebP header")
            bits = int.from_bytes(payload[1:5], "little")
            return (bits & 0x3FFF) + 1, ((bits >> 14) & 0x3FFF) + 1
        offset += 8 + size + (size & 1)
    raise AssertionError("Expected a lossless VP8L image")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/pdf-tools-batch-native")
    parser.add_argument("--webp-output", action="store_true", help="Also drive an owned AppKit folder picker")
    parser.add_argument("--date-only", action="store_true", help="Diagnose only native date Escape, apply and undo")
    parser.add_argument("--export-only", action="store_true", help="Diagnose only WebP confirmation and the owned folder picker")
    args = parser.parse_args()
    if args.export_only and args.date_only:
        parser.error("--export-only and --date-only are mutually exclusive")
    if args.export_only:
        args.webp_output = True
    if args.date_only and args.webp_output:
        parser.error("--date-only cannot be combined with --webp-output")
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    binary = executable(args.binary)
    if str(binary).startswith("/Applications/"):
        parser.error("Use the candidate binary, not the installed app")
    helper = executable(HELPERS / "mobile-native-helper")
    window_helper = executable(HELPERS / "mobile-window")
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    source = output / "three-pages.pdf"
    pdf_fixture(source)
    original_digest = digest(source)
    spec = importlib.util.spec_from_file_location("pdf_batch_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {
        "status": "running", "checks": [], "binarySha256": digest(binary),
        "phase": "export-only" if args.export_only else "date-only" if args.date_only else "full-batch",
        "mode": "macOS --mobile-preview", "deviceTested": False, "visualReview": "pending",
        "limitations": ["Screenshots need human review for clipping, alignment and contrast.",
                        "Date apply/undo checks edit lifecycle, not rendered date text.",
                        "No Android providers, touch, IME or screen-reader acceptance."],
    }
    if args.export_only:
        report["limitations"] = ["WebP diagnosis only: no gallery, geometry, date or extraction acceptance in this run.",
                                  "No Android providers, touch, IME or screen-reader acceptance."]
    elif args.date_only:
        report["limitations"].append("Date diagnosis only: no four-dialog gallery, geometry, extraction or WebP acceptance in this run.")
    else:
        report["limitations"].append("Extraction checks page count and source preservation, not content order.")
        if not args.webp_output:
            report["limitations"].append("WebP dialog only; use --webp-output for native file export acceptance.")
    process = None
    accessibility = None

    def call(method, params=None):
        if process is None or process.poll() is not None:
            raise AssertionError("Owned candidate is not running")
        record = json.loads(endpoint.read_text())
        if record.get("pid") != process.pid or record.get("host") != "127.0.0.1":
            raise AssertionError("Endpoint does not identify the owned loopback process")
        return bridge.request(endpoint, method, params)

    class PdfNative(Native):
        def _activate(self, raise_window):
            call("app.window.show")
            time.sleep(.15)

    native = PdfNative(binary, helper, output, report)
    native.window_title = "Polymath — PDF Tools"

    def wait(predicate, label, seconds=35):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if process.poll() is not None:
                raise AssertionError("Owned candidate exited")
            value = predicate()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError(f"Timed out: {label}")

    def state():
        return call("document.inspect", {"workspace": "tools"})

    def active(snapshot=None):
        snapshot = state() if snapshot is None else snapshot
        doc_id = (snapshot.get("active") or {}).get("doc")
        return next((doc for doc in snapshot.get("documents", []) if doc["doc"] == doc_id), None)

    def execute(command):
        result = call("engine.execute", {"workspace": "tools", "command": command})
        if result.get("ran") != command:
            raise AssertionError(f"Command did not execute: {command}: {result}")

    def fields(values):
        call("ui.dialog.set", {"dialog": "top", "fields": [
            {"field": key, "value": value} for key, value in values.items()]})

    def close_dialog(confirm=False):
        call("ui.dialog.confirm" if confirm else "ui.dialog.cancel", {"dialog": "top"})
        wait(lambda: state().get("dialog") is None, "dialog closed")

    def open_dialog(command, key, values):
        execute(command)
        wait(lambda: state().get("dialog") == key, f"{key} opened")
        fields(values)

    def capture(command, key, title, values):
        open_dialog(command, key, values)
        for dark in (False, True):
            call("app.theme", {"dark": dark})
            native.expect(f"{command}-{'dark' if dark else 'light'}", title, "Cancel", timeout=12)
        report["checks"].append({"command": command, "dialog": key, "status": "passed",
                                  "typedFieldsAccepted": list(values), "visualReview": "pending"})

    def geometry_scroll_accept():
        # Derive native scroll targets from OCR-confirmed form body labels;
        # narrow modals are inset from the window and its edge is not a safe
        # input target. Inner page-list scrolling may consume events. Theme changes
        # retain scroll position, so inspect before scrolling to avoid passing
        # a detail that is already visible in the second theme.
        compact = lambda text: re.sub(r"\s+", "", text).casefold()
        for dark in (False, True):
            call("app.theme", {"dark": dark})
            theme = "dark" if dark else "light"
            native.shot(f"geometry-{theme}-before-scroll")
            for attempt in range(25):
                path, rects = native.shot(f"geometry-{theme}-lower-details")
                bounds = native.window["bounds"]
                if "effectivecropbox" not in compact(" ".join(rect["text"] for rect in rects)):
                    if attempt == 24:
                        raise AssertionError("Geometry lower details were not reachable with native scrolling")
                    body_prefixes = (
                        "dimensionsin", "effectivepaperandvisiblecrop", "sizesincludeuserunit",
                        "selectapage", "paper:", "visible:", "rotation:", "pagelabel",
                        "paperdimensions", "visiblecropdimensions", "userunit", "boxcoordinates",
                        "effectivemediabox", "declaredmediabox", "declaredcropbox",
                    )
                    for retry in range(2):
                        native.raise_window()
                        _, target_rects = native.shot(f"geometry-{theme}-scroll-target")
                        target_bounds = native.window["bounds"]
                        targets = []
                        for rect in target_rects:
                            center_x = rect["x"] + rect["width"] / 2
                            center_y = 1 - rect["y"] - rect["height"] / 2
                            if (compact(rect["text"]).startswith(body_prefixes)
                                    and .12 <= center_x <= .88 and .25 <= center_y <= .77):
                                targets.append((center_y, center_x, rect["text"]))
                        if not targets:
                            raise AssertionError("No OCR-confirmed geometry body label is safe for native scrolling")
                        center_y, center_x, label = min(targets)
                        try:
                            native.event("scroll", target_bounds["X"] + target_bounds["Width"] * center_x,
                                         target_bounds["Y"] + target_bounds["Height"] * center_y, 0, -60, "", "pixel")
                            report.setdefault("scrollTargets", []).append({"theme": theme, "label": label,
                                                                             "relativePoint": [center_x, center_y]})
                            break
                        except RuntimeError as error:
                            # The shared helper retries only a verified skipped
                            # input: nothing was posted to any window.
                            if not native._refused_main_window_input(error, retry):
                                raise
                    continue
                # OCR locations are normalized from the bottom-left. Require
                # both footer actions fully inside the lower third, then use
                # a real pointer click on OK to establish footer usability.
                for label in ("Cancel", "OK"):
                    matches = [rect for rect in rects if compact(rect["text"]) == compact(label)]
                    if len(matches) != 1:
                        raise AssertionError(f"Geometry footer must have one visible {label} action")
                    box = matches[0]
                    top = (1 - box["y"] - box["height"]) * bounds["Height"]
                    bottom = (1 - box["y"]) * bounds["Height"]
                    if not bounds["Height"] * .65 <= top < bottom <= bounds["Height"] - 3:
                        raise AssertionError(f"Geometry footer {label} is clipped or outside its footer")
                report["checks"].append({"name": f"geometry-{theme}-native-scroll", "status": "passed",
                                          "scrollEvents": attempt, "visibleDetail": "Effective CropBox",
                                          "footerActions": ["Cancel", "OK"], "screenshot": str(path)})
                break
            else:
                raise AssertionError("Geometry lower details were not reachable with native scrolling")
        native.click_text("OK", exact=True)
        wait(lambda: state().get("dialog") is None, "native geometry OK closed the dialog")

    def date_escape_cancel():
        before = active()
        execute("edit.date")
        wait(lambda: state().get("dialog") == "marks.header_footer", "unmodified date dialog opened")
        native.expect("date-before-native-escape", "Add date", "Cancel", timeout=12)
        for retry in range(2):
            native.raise_window()
            native.shot("date-native-escape-target")
            if state().get("dialog") != "marks.header_footer":
                raise AssertionError("Expected the owned date dialog before native Escape")
            try:
                native.event("keymod", 53, "")  # macOS Escape; compiled helper guards the foreground PID.
                break
            except RuntimeError as error:
                if not native._refused_main_window_input(error, retry):
                    raise
        wait(lambda: state().get("dialog") is None, "native Escape cancelled date dialog")
        after = active()
        if (after is None or after["doc"] != before["doc"] or after["pages"] != before["pages"]
                or after["dirty"] or digest(source) != original_digest):
            raise AssertionError("Cancelling an unmodified date dialog changed the clean source")
        # A closed model alone is insufficient: wait for the presented window
        # to stop showing the dialog before starting another instance.
        native.expect_absent("date-after-native-escape", "Add date", timeout=12)
        report["checks"].append({"name": "date-native-escape", "status": "passed", "sourceRemainsClean": True})

    def owned_ax_diagnostic():
        # Only this process's windows; never record window titles, path values,
        # file rows or popup labels. Button titles outside standard actions are
        # redacted because toolbar/path buttons can contain personal names.
        accessibility.clear()
        safe_titles = {"Choose", "Open", "Cancel", "Save", "Select", "OK", "Export", "New Folder", "New Folder…", "Go"}
        def attribute_status(node, name):
            return accessibility.attribute_status(node, name)[1]

        def identity(node):
            return {"role": accessibility.text(node, "AXRole")[:80],
                    "subrole": accessibility.text(node, "AXSubrole")[:80],
                    "identifier": accessibility.text(node, "AXIdentifier")[:128],
                    "attributeStatus": {name: attribute_status(node, name)
                                        for name in ("AXRole", "AXSubrole", "AXIdentifier")}}

        windows = []
        for window in accessibility.children(accessibility.app, "AXWindows")[:4]:
            entry = {**identity(window), "panels": [], "buttons": []}
            queue, seen = [(window, 0)], set()
            while queue and len(seen) < 256:
                node, depth = queue.pop(0)
                if not node or node in seen:
                    continue
                seen.add(node)
                role = accessibility.text(node, "AXRole")
                subrole = accessibility.text(node, "AXSubrole")
                if (role == "AXSheet" or subrole == "AXDialog") and len(entry["panels"]) < 8:
                    entry["panels"].append(identity(node))
                if role == "AXButton" and len(entry["buttons"]) < 32:
                    title = accessibility.text(node, "AXTitle")
                    description = accessibility.text(node, "AXDescription")
                    enabled, enabled_status = accessibility.attribute_status(node, "AXEnabled")
                    is_boolean = enabled and accessibility.cf.CFGetTypeID(enabled) == accessibility.cf.CFBooleanGetTypeID()
                    entry["buttons"].append({
                        "title": title if title in safe_titles else "[other title omitted]" if title else "",
                        "description": description if description in safe_titles else "[other description omitted]" if description else "",
                        "enabled": bool(accessibility.cf.CFBooleanGetValue(enabled)) if is_boolean else None,
                        "attributeStatus": {"AXTitle": attribute_status(node, "AXTitle"),
                                            "AXDescription": attribute_status(node, "AXDescription"), "AXEnabled": enabled_status},
                    })
                if depth < 12 and role not in {"AXTable", "AXOutline", "AXList", "AXBrowser", "AXRow"}:
                    queue.extend((child, depth + 1) for child in accessibility.children(node, "AXSheets"))
                    queue.extend((child, depth + 1) for child in accessibility.children(node))
            entry["nodesVisited"] = len(seen)
            entry["nodeLimitReached"] = bool(queue)
            windows.append(entry)
        return {"pid": process.pid, "windows": windows, "bounded": True}

    def export_webp():
        nonlocal accessibility
        from utilities_files_native import Accessibility
        accessibility = Accessibility(process.pid)
        destination = output / "webp-output"
        destination.mkdir()
        # Do not activate the main window while entering a native-panel path.
        report["webpBeforeControlConfirm"] = state()
        close_dialog(confirm=True)
        report["webpAfterControlConfirm"] = state()
        def panel_action():
            return next((action for action in ("Choose", "Open") if accessibility.panel(action)), None)
        action = wait(panel_action, "owned folder picker")
        native.event("keymod", 5, "cmd+shift")
        wait(accessibility.go_to_folder, "native Go to Folder entry")
        native.event("keymod", 0, "cmd")
        native.event("text", str(destination))
        wait(lambda: accessibility.focused_value_equals(str(destination)), "exact synthetic folder path")
        native.event("keymod", 36, "")
        wait(lambda: accessibility.go_path_field() is None, "synthetic folder accepted")
        wait(lambda: accessibility.panel_contains(action, destination.name), "synthetic export folder visible")
        if not accessibility.panel(action):
            raise AssertionError("Owned folder picker disappeared before acceptance")
        native.event("keymod", 36, "")
        expected = [destination / f"three-pages_page_{page}.webp" for page in (1, 2, 3)]
        wait(lambda: all(path.is_file() for path in expected) and state().get("progress") is None,
             "three WebP exports", seconds=60)
        for path in expected:
            if lossless_webp_size(path) != (300, 400):
                raise AssertionError(f"Wrong 72 dpi image dimensions: {path.name}")
        if accessibility.panel(action):
            raise AssertionError("Native folder picker remained open after export")
        report["checks"].append({"name": "webp-files", "status": "passed", "dimensions": [300, 400],
                                  "files": [path.name for path in expected], "codec": "VP8L"})

    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(output / "app-data"))
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--mobile-preview", "--control", str(endpoint)],
                                       env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        def endpoint_ready():
            if not endpoint.is_file():
                return False
            # Creation precedes the initial JSON write. Wait for complete discovery
            # data, then retain the normal private-file, PID and loopback checks.
            try:
                json.loads(endpoint.read_text())
            except json.JSONDecodeError:
                return False
            return True
        wait(endpoint_ready, "complete private endpoint", 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Discovery file is not private")
        call("app.open", {"path": str(source)})
        call("app.workspace", {"workspace": "tools"})
        wait(lambda: active() is not None, "PDF open")
        initial = active()
        if initial["pages"] != 3 or initial["dirty"]:
            raise AssertionError("Synthetic source did not open cleanly")
        call("app.window.show")
        subprocess.run([str(window_helper), str(process.pid), "320", "640"],
                       check=True, capture_output=True, timeout=20)
        native.shot("viewport-check")
        bounds = native.window["bounds"]
        if abs(bounds["Width"] - 320) > 8 or abs(bounds["Height"] - 640) > 35:
            raise AssertionError("Requested narrow viewport was not applied")

        if not args.date_only and not args.export_only:
            # Gather every dialog before exercising native input. An early scroll
            # or keyboard failure must not hide unrelated forms from visual review.
            cases = [
                ("file.page_dimensions", "file.properties", "Document Properties", {"geometry.units": "mm"}),
                ("edit.date", "marks.header_footer", "Add date", {"date.text": "2028-02-29"}),
                ("export.webp", "export.image", "Export to Image", {"format": "webp", "dpi": "72"}),
                ("page.extract_subset", "page.extract", "Extract pages", {"subset": "odd", "name": "odd-pages"}),
            ]
            for command, key, title, values in cases:
                capture(command, key, title, values)
                close_dialog()
                unchanged = active()
                if (unchanged is None or unchanged["doc"] != initial["doc"] or unchanged["pages"] != 3
                        or unchanged["dirty"] or digest(source) != original_digest):
                    raise AssertionError(f"Opening/cancelling {command} changed the clean source")

            open_dialog("file.page_dimensions", "file.properties", {"geometry.units": "mm"})
            geometry_scroll_accept()
            if active()["dirty"]:
                raise AssertionError("Read-only dimensions edited the document")

        if not args.export_only:
            date_escape_cancel()
            open_dialog("edit.date", "marks.header_footer", {"date.text": "2028-02-29"})
            # Exercise the visible footer, including the narrow-layout correction.
            # A programmatic confirm is a separate bridge contract; it does not
            # establish that a user can apply the date through this native window.
            native.expect("date-ready-to-apply", "Add date", "2028-02-29", "OK", timeout=12)
            report["dateBeforeApply"] = state()
            native.click_text("OK", exact=True)
            wait(lambda: state().get("dialog") is None, "native date OK closed the dialog")
            report["dateAfterNativeConfirm"] = state()
            wait(lambda: active()["dirty"], "fixed date applied")
            execute("edit.undo")
            wait(lambda: not active()["dirty"], "date undo restored clean source")
            if digest(source) != original_digest:
                raise AssertionError("Date apply/undo changed the source file on disk")
            report["checks"].append({"name": "date-apply-undo", "status": "passed", "input": "native pointer on OK"})

            # Verify the host control-reply repaint separately: closing a model
            # dialog must also run Reader's result consumer and apply its edit.
            open_dialog("edit.date", "marks.header_footer", {"date.text": "2028-02-29"})
            report["dateBeforeControlConfirm"] = state()
            close_dialog(confirm=True)
            report["dateAfterControlConfirm"] = state()
            applied = wait(lambda: (doc if (doc := active()) and doc["dirty"] else None),
                           "control-confirmed fixed date applied")
            if applied["doc"] != initial["doc"] or applied["pages"] != initial["pages"]:
                raise AssertionError("Programmatic date confirmation changed the active document")
            report["dateControlApplied"] = state()
            execute("edit.undo")
            wait(lambda: (doc := active()) is not None and doc["doc"] == initial["doc"] and not doc["dirty"],
                 "control-confirmed date undo restored clean source")
            if digest(source) != original_digest:
                raise AssertionError("Programmatic date apply/undo changed the source file on disk")
            report["checks"].append({"name": "date-control-confirm-undo", "status": "passed",
                                      "input": "ui.dialog.confirm", "sourceRemainsCleanAfterUndo": True})

        if not args.date_only:
            open_dialog("export.webp", "export.image", {"format": "webp", "dpi": "72"})
            if args.webp_output:
                export_webp()
            else:
                close_dialog()

        if not args.date_only and not args.export_only:
            open_dialog("page.extract_subset", "page.extract", {"subset": "odd", "name": "odd-pages"})
            close_dialog(confirm=True)
            extracted = wait(lambda: (doc if (doc := active()) and doc["doc"] != initial["doc"] else None), "extracted tab")
            if extracted["pages"] != 2 or extracted["name"] != "odd-pages.pdf":
                raise AssertionError(f"Odd-page extraction differs: {extracted}")
            original = next(doc for doc in state()["documents"] if doc["doc"] == initial["doc"])
            if original["pages"] != 3 or original["dirty"] or digest(source) != original_digest:
                raise AssertionError("Source changed during non-destructive PDF tools")
            report["checks"].append({"name": "odd-extraction", "status": "passed", "outputPages": 2, "sourcePages": 3})
        if args.export_only:
            unchanged = active()
            if (unchanged is None or unchanged["doc"] != initial["doc"] or unchanged["pages"] != initial["pages"]
                    or unchanged["dirty"] or digest(source) != original_digest):
                raise AssertionError("WebP export changed the source document")
            report["checks"].append({"name": "webp-source-preserved", "status": "passed"})
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
        # Retain the owned synthetic document's notice, active identity and
        # dialog fields: a timeout must not erase a useful refusal/error reason.
        if process is not None and process.poll() is None:
            try:
                report["failureState"] = state()
                if accessibility is not None:
                    report["failureOwnedAX"] = owned_ax_diagnostic()
                    report["failureScreenshotOmitted"] = "A native file panel may expose unrelated folder names."
                else:
                    path, rects = native.shot("failure-state")
                    report["failureScreenshot"] = str(path)
                    report["failureOcr"] = rects
            except Exception as diagnostic_error:
                report["failureDiagnosticsError"] = str(diagnostic_error)
    finally:
        if accessibility is not None:
            accessibility.close()
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if endpoint.exists() and process is not None:
            try:
                if json.loads(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                report["endpointCleanup"] = "Ownership could not be verified"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
