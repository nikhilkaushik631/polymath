#!/usr/bin/env python3
"""Mac interleave acceptance on an explicitly supplied candidate, using synthetic PDFs.

Injects Reader's file-drop control through the combined host, then exercises visible
front/back controls and native confirmation. Separate raw-input regressions check
host routing. With --save-reopen, native Save As/Open panels write a fresh copy
and reopen it; built-in macOS PDFKit verifies every saved page label. Separate
--scenario runs cover forward/reversed backs and both unequal remainder roles. This is
not an OS/Finder drag test.
Screenshots need visual review; no Android or installed-app acceptance is implied.
"""
from __future__ import annotations

import argparse
import ctypes as ct
import importlib.util
import json
import os
import re
from pathlib import Path
import signal
import stat
import subprocess
import sys
import tempfile
import time
from urllib.parse import unquote, urlsplit

from native_ui_helper import Native
from utilities_native import ROOT, HELPERS, digest, executable
from utilities_files_native import Accessibility, require_stable_control

MAX_ARTIFACT_BYTES = 64 * 1024 * 1024
MAX_PDF_BYTES = 1024 * 1024
# These physical-page oracles are authored explicitly, not derived with the
# application's interleave planner. Each scenario gets a fresh process/directory.
SCENARIOS = {
    "forward": {
        "fronts": ["A - front 1", "C - front 2", "E - front 3"],
        "backs": ["B - back 1", "D - back 2", "F - back 3"],
        "reverse": False, "append": False,
        "expected": ["A - front 1", "B - back 1", "C - front 2", "D - back 2", "E - front 3", "F - back 3"],
        "preview": "Front 1 → Back 1 → Front 2 → Back 2 → Front 3 → Back 3",
    },
    "reverse": {
        "fronts": ["A - front 1", "C - front 2", "E - front 3"],
        "backs": ["F - back 3", "D - back 2", "B - back 1"],
        "reverse": True, "append": False,
        "expected": ["A - front 1", "B - back 1", "C - front 2", "D - back 2", "E - front 3", "F - back 3"],
        "preview": "Front 1 → Back 3 → Front 2 → Back 2 → Front 3 → Back 1",
    },
    "unequal-reject": {
        "fronts": ["A - front 1", "C - front 2", "E - unmatched front"],
        "backs": ["B - back 1", "D - back 2"],
        "reverse": False, "append": False, "expected": None, "preview": None,
    },
    "append-front": {
        "fronts": ["A - front 1", "C - front 2", "E - unmatched front"],
        "backs": ["B - back 1", "D - back 2"],
        "reverse": False, "append": True,
        "expected": ["A - front 1", "B - back 1", "C - front 2", "D - back 2", "E - unmatched front"],
        "preview": "Front 1 → Back 1 → Front 2 → Back 2 → Front 3",
    },
    "append-back": {
        "fronts": ["A - front 1", "C - front 2"],
        "backs": ["E - unmatched back", "D - back 2", "B - back 1"],
        "reverse": True, "append": True,
        "expected": ["A - front 1", "B - back 1", "C - front 2", "D - back 2", "E - unmatched back"],
        "preview": "Front 1 → Back 3 → Front 2 → Back 2 → Back 1",
    },
}


def verify_extracted_pages(extracted, expected):
    """Independent exact page count/order, allowing only outer extractor newlines."""
    pages = extracted.get("pages")
    if (not isinstance(pages, list) or extracted.get("pageCount") != len(expected)
            or len(pages) != len(expected)
            or any(not isinstance(text, str) or len(text) > 4096 for text in pages)):
        raise AssertionError("PDFKit returned an unexpected page schema")
    labels = [text.strip() for text in pages]
    if labels != expected:
        raise AssertionError("Saved PDF page labels are missing, duplicated or out of order")
    return labels


def verify_blocked_state(snapshot, files):
    combine = snapshot.get("combine", {})
    if (snapshot.get("documents") != [] or snapshot.get("active") is not None
            or combine.get("files") != files or combine.get("running") is not False
            or combine.get("append_remainder") is not False
            or combine.get("order_preview") is not None
            or not isinstance(combine.get("error"), str)
            or "choose matching ranges or enable Append remaining pages" not in combine["error"]):
        raise AssertionError("Unequal inputs were not blocked without changing the document session")


def exact_control_boxes(rows, label):
    key = re.sub(r"\s+", "", label.casefold())
    return [row for row in rows if re.sub(r"\s+", "", row["text"].casefold()) == key]

# macOS ships these frameworks and JXA; no dependency download/helper build.
# The sole argument is the synthetic saved PDF inside this owned run directory.
PDFKIT_TEXT = r'''
function run(argv) {
    if (argv.length !== 1) throw new Error("Expected one synthetic PDF");
    ObjC.import("Foundation");
    ObjC.import("PDFKit");
    const doc = $.PDFDocument.alloc.initWithURL($.NSURL.fileURLWithPath($(argv[0])));
    if (!doc || doc.isNil()) throw new Error("Saved PDF could not be reopened");
    const count = Number(doc.pageCount);
    if (count < 1 || count > 8) throw new Error("Synthetic PDF page count outside 1..8");
    const pages = [];
    for (let index = 0; index < count; index++) {
        const text = ObjC.unwrap(doc.pageAtIndex(index).string);
        if (typeof text !== "string" || text.length > 4096)
            throw new Error("Synthetic page text missing or oversized");
        pages.push(text);
    }
    return JSON.stringify({pageCount: count, pages: pages});
}
'''


def saved_page_text(path, expected):
    metadata = path.lstat()
    if not stat.S_ISREG(metadata.st_mode) or not 0 < metadata.st_size <= MAX_PDF_BYTES:
        raise AssertionError("Saved synthetic PDF must be a regular file of at most 1 MiB")
    result = subprocess.run(["/usr/bin/osascript", "-l", "JavaScript", "-e", PDFKIT_TEXT, str(path)],
                            capture_output=True, text=True, timeout=20)
    if result.returncode or len(result.stdout.encode("utf-8")) > 128 * 1024:
        raise AssertionError("Bounded PDFKit saved-page extraction failed")
    extracted = json.loads(result.stdout)
    return verify_extracted_pages(extracted, expected)


def fixture(path, labels):
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"",
               b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    kids = []
    for label in labels:
        page = len(objects) + 1
        kids.append(f"{page} 0 R")
        objects.append((f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] "
                        f"/Resources << /Font << /F1 3 0 R >> >> /Contents {page + 1} 0 R >>").encode())
        content = f"BT /F1 24 Tf 40 300 Td ({label}) Tj ET".encode()
        objects.append(f"<< /Length {len(content)} >>\nstream\n".encode() + content + b"\nendstream")
    objects[1] = f"<< /Type /Pages /Kids [{' '.join(kids)}] /Count {len(labels)} >>".encode()
    data = bytearray(b"%PDF-1.7\n")
    offsets = [0]
    for i, obj in enumerate(objects, 1):
        offsets.append(len(data))
        data.extend(f"{i} 0 obj\n".encode() + obj + b"\nendobj\n")
    start = len(data)
    data.extend(f"xref\n0 {len(offsets)}\n0000000000 65535 f \n".encode())
    for offset in offsets[1:]:
        data.extend(f"{offset:010d} 00000 n \n".encode())
    data.extend(f"trailer << /Root 1 0 R /Size {len(offsets)} >>\nstartxref\n{start}\n%%EOF\n".encode())
    with path.open("xb") as stream:
        stream.write(data)


class InterleaveAccessibility(Accessibility):
    """Strict read-only checks for this harness's owned native file panels."""

    def __init__(self, pid):
        super().__init__(pid)
        for name, arguments, result in [
            ("CFEqual", [ct.c_void_p, ct.c_void_p], ct.c_bool),
            ("CFURLGetTypeID", [], ct.c_ulong),
            ("CFURLCopyFileSystemPath", [ct.c_void_p, ct.c_long], ct.c_void_p),
        ]:
            function = getattr(self.cf, name)
            function.argtypes, function.restype = arguments, result
        self.ax.AXUIElementSetMessagingTimeout.argtypes = [ct.c_void_p, ct.c_float]
        self.ax.AXUIElementSetMessagingTimeout.restype = ct.c_int
        self.ax.AXUIElementSetMessagingTimeout(self.app, 0.1)
        self.picker_diagnostic = {}

    def same(self, first, second):
        return bool(first and second and self.cf.CFEqual(first, second))

    def owned(self, element):
        pid = ct.c_int()
        if self.ax.AXUIElementGetPid(element, ct.byref(pid)) != 0 or pid.value != self.pid:
            raise AssertionError("Picker AX ownership unavailable or different from the owned process")

    def bounded_children(self, element, attribute="AXChildren"):
        value, status = self.attribute_status(element, attribute)
        # Unsupported/no-value is legitimate for leaf nodes. Other AX failures
        # cannot establish uniqueness and must not silently hide another panel.
        if status in (-25205, -25212):
            return []
        if status != 0:
            raise AssertionError("Picker AX tree read failed")
        if not value or self.cf.CFGetTypeID(value) != self.cf.CFArrayGetTypeID():
            raise AssertionError("Picker AX child array unavailable")
        count = self.cf.CFArrayGetCount(value)
        if count > 256:
            raise AssertionError("Picker AX child array exceeds 256 entries")
        return [self.cf.CFArrayGetValueAtIndex(value, index) for index in range(count)]

    def tree(self, root):
        queue, seen = [(root, 0)], []
        while queue:
            node, depth = queue.pop(0)
            if any(self.same(node, old) for old in seen):
                continue
            if len(seen) >= 256 or depth > 10:
                raise AssertionError("Picker AX tree exceeds its bounded inspection limit")
            self.owned(node)
            seen.append(node)
            children = self.bounded_children(node) + self.bounded_children(node, "AXSheets")
            if len(queue) + len(children) > 512:
                raise AssertionError("Picker AX inspection queue exceeds its limit")
            queue.extend((child, depth + 1) for child in children)
        return seen

    def unique_picker(self, action):
        self.clear()
        windows = self.bounded_children(self.app, "AXWindows")
        if not windows or len(windows) > 8:
            raise AssertionError("Expected one to eight owned windows for picker inspection")
        # AppKit attaches a Save sheet directly to its parent window; Open can
        # be a free-standing open-panel. Do not inspect unrelated document UI.
        roots = []
        for window in windows:
            self.owned(window)
            roots.extend([window, *self.bounded_children(window, "AXSheets")])
        candidates = []
        for root in roots:
            role, subrole = self.text(root, "AXRole"), self.text(root, "AXSubrole")
            identifier = self.text(root, "AXIdentifier")
            if role != "AXSheet" and subrole != "AXDialog" and identifier not in ("open-panel", "save-panel"):
                continue
            if any(self.same(root, candidate[0]) for candidate in candidates):
                continue
            nodes = self.tree(root)
            labels = {self.text(node, "AXTitle") for node in nodes if self.text(node, "AXRole") == "AXButton"}
            if action in labels and "Cancel" in labels:
                candidates.append((root, nodes))
        self.picker_diagnostic.update(action=action, matchingPanels=len(candidates), windowCount=len(windows))
        if len(candidates) != 1:
            raise AssertionError("Expected exactly one owned " + action + " picker")
        panel, nodes = candidates[0]
        focused = self.attribute(self.app, "AXFocusedUIElement")
        if not focused or not any(self.same(focused, node) for node in nodes):
            raise AssertionError("Focused element is not inside the unique owned picker")
        self.owned(focused)
        return panel, nodes

    def canonical_url(self, node, key):
        value = self.attribute(node, key)
        if not value:
            return None
        if self.cf.CFGetTypeID(value) == self.cf.CFURLGetTypeID():
            value = self.cf.CFURLCopyFileSystemPath(value, 0)
            if not value:
                return None
            self.references.append(value)
        if self.cf.CFGetTypeID(value) != self.cf.CFStringGetTypeID():
            return None
        buffer = ct.create_string_buffer(8192)
        if not self.cf.CFStringGetCString(value, buffer, len(buffer), 0x08000100):
            return None
        text = buffer.value.decode("utf-8")
        if text.startswith("file:"):
            parsed = urlsplit(text)
            if parsed.netloc not in ("", "localhost") or parsed.query or parsed.fragment:
                return None
            text = unquote(parsed.path)
        if not text.startswith("/"):
            return None
        return Path(text).resolve()

    def verify_destination(self, action, destination):
        panel, nodes = self.unique_picker(action)
        parent = destination.parent.resolve(strict=True)
        # Only panel or path-control metadata can identify the current folder.
        # A folder merely listed in the file browser is not destination evidence.
        directory_nodes = [panel] + [node for node in nodes if self.text(node, "AXRole") == "AXPathControl"]
        directories = {path for node in directory_nodes for key in ("AXURL", "AXDocument", "AXValue")
                       if (path := self.canonical_url(node, key)) is not None}
        self.picker_diagnostic["exactDirectoryMetadata"] = parent in directories
        if parent not in directories:
            raise AssertionError("Picker does not expose the exact canonical destination folder")
        if action == "Save":
            fields = []
            for node in nodes:
                if self.text(node, "AXRole") != "AXTextField":
                    continue
                label = self.attribute(node, "AXTitleUIElement")
                labels = {self.text(node, key) for key in ("AXTitle", "AXDescription", "AXIdentifier")}
                if label:
                    labels.update(self.text(label, key) for key in ("AXTitle", "AXValue"))
                if labels & {"Save As:", "Save As", "saveNameTextField", "NSSavePanelNameField"}:
                    fields.append(node)
            self.picker_diagnostic["identifiedFilenameFields"] = len(fields)
            if len(fields) != 1 or self.text(fields[0], "AXValue") != destination.name:
                raise AssertionError("Unique Save As filename field does not equal the expected filename")
            if os.path.lexists(destination):
                raise AssertionError("Refusing to replace an existing destination or symlink")
        else:
            selected = []
            for node in nodes:
                for key in ("AXSelectedRows", "AXSelectedChildren", "AXSelectedCells"):
                    for row in self.bounded_children(node, key):
                        if not any(self.same(row, old) for old in selected):
                            selected.append(row)
                            if len(selected) > 256:
                                raise AssertionError("Open picker selection exceeds 256 AX elements")
            urls = {path for row in selected for node in self.tree(row) for key in ("AXURL", "AXDocument")
                    if (path := self.canonical_url(node, key)) is not None}
            self.picker_diagnostic["exactSelectedFileMetadata"] = urls == {destination.resolve(strict=True)}
            if urls != {destination.resolve(strict=True)}:
                raise AssertionError("Open picker selection does not expose exactly the expected saved file URL")
        # Attribute inspection can take time: verify focus again immediately
        # before returning to the foreground-PID-guarded native Enter event.
        self.unique_picker(action)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/pdf-interleave-native")
    parser.add_argument("--activation-helper", type=Path, default=HELPERS / "activate-owned")
    parser.add_argument("--scenario", choices=tuple(SCENARIOS), default="reverse")
    parser.add_argument("--save-reopen", action="store_true", help="Also test owned native Save As/Open panels and saved page order")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Requires macOS")
    binary = executable(args.binary)
    if str(binary).startswith("/Applications/"):
        parser.error("Use the candidate, not an installed application")
    helper = executable(HELPERS / "mobile-native-helper")
    activation_helper = executable(args.activation_helper)
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    front, back = output / "fronts.pdf", output / "backs.pdf"
    destination = output / "Interleaved.pdf"
    scenario = SCENARIOS[args.scenario]
    fixture(front, scenario["fronts"])
    fixture(back, scenario["backs"])
    expected = scenario["expected"]
    source_hashes = {p.name: digest(p) for p in (front, back)}
    spec = importlib.util.spec_from_file_location("interleave_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {"status": "running", "scenario": args.scenario, "expectedPhysicalLabels": expected,
              "harnessSha256": digest(Path(__file__)), "binarySha256": digest(binary), "checks": [],
              "activationHelperSha256": digest(activation_helper), "inputHelperSha256": digest(helper),
              "saveReopenRequested": args.save_reopen,
              "sharedHelperSha256": {name: digest(ROOT / "tests" / name) for name in
                                      ("native_ui_helper.py", "utilities_files_native.py", "utilities_native.py")},
              "sourceSha256": source_hashes, "visualReview": "pending",
              "limits": {"totalSeconds": 300, "artifactBytes": MAX_ARTIFACT_BYTES,
                         "savedPdfBytes": MAX_PDF_BYTES, "pdfKitSeconds": 20, "pdfKitCharactersPerPage": 4096},
              "dependencies": ["Existing native input/capture/activation helpers and permissions",
                               "macOS AppKit Accessibility", "Built-in PDFKit via /usr/bin/osascript (save/reopen mode only)"],
              "limitations": ["English native panels only; unfamiliar panel structures fail without guessing.",
                               "Picker confirmation requires canonical folder/file URL and focus metadata; unavailable metadata fails before acceptance.",
                               "Saved-page text is independently checked with macOS PDFKit, not Reader's extraction API.",
                               "Sources are staged by Reader control, not a Finder drop or native input picker.",
                               "Native controls/save/open are separate from retained core permission/form/link tests.",
                               "No Android, Windows or screen-reader acceptance."]}
    if not args.save_reopen:
        report["limitations"].append("Native Save As/reopen was not requested; engine tests separately verify saved content.")
    process, accessibility, panel_active = None, None, False
    started = time.monotonic()

    def budget():
        if time.monotonic() - started >= 300:
            raise TimeoutError("Interleave acceptance exceeded its 300-second budget")
        if sum(path.stat().st_size for path in output.rglob("*") if path.is_file()) > MAX_ARTIFACT_BYTES:
            raise AssertionError("Interleave acceptance exceeded its 64 MiB artifact budget")

    def call(method, params=None):
        budget()
        if process is None or process.poll() is not None:
            raise AssertionError("Owned candidate is not running")
        record = json.loads(endpoint.read_text())
        if record.get("pid") != process.pid or record.get("host") != "127.0.0.1":
            raise AssertionError("Endpoint ownership mismatch")
        return bridge.request(endpoint, method, params)

    def state():
        return call("document.inspect", {"workspace": "tools"})

    def wait(read, label, seconds=45):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            budget()
            if process.poll() is not None:
                raise AssertionError("Owned candidate exited")
            value = read()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError(f"Timed out: {label}")

    class InterleaveNative(Native):
        def _activate(self, raise_window):
            if panel_active:
                raise AssertionError("Refusing to raise the parent while an owned native panel is active")
            call("app.window.show")
            activated = subprocess.run([str(activation_helper), str(process.pid), self.window_title],
                                       capture_output=True, text=True, timeout=8)
            status = json.loads(activated.stdout)
            if (activated.returncode or status.get("status") != "ready"
                    or status.get("frontmostPid") != process.pid or status.get("hitPid") != process.pid):
                report.setdefault("activationFailures", []).append(status)
                raise AssertionError("Owned candidate activation failed")

        def shot(self, name):
            budget()
            result = super().shot(name)
            budget()
            return result

    native = InterleaveNative(binary, helper, output, report)
    native.window_title = "Polymath — PDF Tools"

    def click_control(label):
        """One event after two exact, unique, stable owned captures; no click retry."""
        if panel_active:
            raise AssertionError("Cannot click a parent control while a native panel is active")
        native.raise_window()
        _, rows = native.shot("control-locate")
        matches = exact_control_boxes(rows, label)
        if len(matches) != 1:
            raise AssertionError("Expected one visible exact control: " + label)
        before, first = native.window, matches[0]
        _, fresh_rows = native.shot("control-confirm")
        fresh = exact_control_boxes(fresh_rows, label)
        if len(fresh) != 1:
            raise AssertionError("Control no longer uniquely visible: " + label)
        point = require_stable_control(before, native.window, first, fresh[0], native.window_title)
        report.setdefault("controlGeometryChecks", []).append({
            "label": label, "windowId": native.window["id"], "bounds": native.window["bounds"],
            "status": "two-stable-owned-captures"})
        native.event("click", *point)

    def verify_sources():
        if {p.name: digest(p) for p in (front, back)} != source_hashes:
            raise AssertionError("An interleave source file changed")

    def panel_event(kind, *values):
        if not panel_active:
            raise AssertionError("Native panel input requires an active owned panel")
        budget()
        # event() checks foreground PID and does not raise the main window.
        native.event(kind, *values)

    def choose_path(path, action):
        accessibility.unique_picker(action)
        panel_event("keymod", 5, "cmd+shift")
        wait(accessibility.go_to_folder, "native Go to Folder entry", 20)
        panel_event("keymod", 0, "cmd")
        panel_event("text", str(path))
        wait(lambda: accessibility.focused_value_equals(str(path)), "exact synthetic path", 20)
        panel_event("keymod", 36, "")
        wait(lambda: accessibility.go_path_field() is None, "Go to Folder path accepted", 20)
        if action == "Save":
            wait(lambda: accessibility.panel_contains("Save", output.name), "owned output folder visible", 20)
            wait(lambda: accessibility.panel_contains("Save", destination.name), "expected new PDF filename", 20)
            if destination.exists():
                raise AssertionError("Refusing to overwrite any existing destination")
        else:
            wait(lambda: accessibility.panel_contains("Open", destination.name, selected=True),
                 "saved synthetic PDF selected", 20)
        accessibility.verify_destination(action, destination)
        panel_event("keymod", 36, "")

    def native_save_reopen():
        nonlocal accessibility, panel_active
        accessibility = InterleaveAccessibility(process.pid)
        if destination.exists():
            raise AssertionError("Expected an unused synthetic output destination")
        native.raise_window()
        native.event("keymod", 1, "cmd+shift")  # Reader's native Save As shortcut.
        panel_active = True
        wait(lambda: accessibility.panel("Save"), "owned native Save panel", 20)
        choose_path(output, "Save")
        wait(lambda: not accessibility.panel("Save"), "native Save panel completion", 20)
        panel_active = False

        def saved_document():
            current = state()
            matching = [doc for doc in current.get("documents", [])
                        if doc.get("path") and Path(doc["path"]).resolve() == destination.resolve()]
            return matching[0] if len(matching) == 1 and not matching[0].get("dirty") else None

        saved = wait(saved_document, "clean saved copy with the exact output path", 45)
        if saved.get("pages") != len(expected):
            raise AssertionError("Saved copy lost pages")
        labels = saved_page_text(destination, expected)
        saved_hash = digest(destination)
        report["checks"].append({"name": "native-save-as-exact-page-order", "status": "passed",
                                 "output": destination.name, "sha256": saved_hash, "pages": labels,
                                 "extractor": "macOS PDFKit/JXA", "savedDocument": saved})
        native.shot("saved-interleaved-output")
        before_close = state()
        if before_close.get("active", {}).get("doc") != saved.get("doc"):
            raise AssertionError("Native close requires the exact clean saved document to be active")
        native.raise_window()
        native.event("keymod", 13, "cmd")  # Reader file.close; never send when no active PDF.
        wait(lambda: not state().get("documents"), "saved document closed without quitting", 20)
        call("app.workspace", {"workspace": "tools"})
        native.raise_window()
        native.event("keymod", 31, "cmd")
        panel_active = True
        wait(lambda: accessibility.panel("Open"), "owned native Open panel", 20)
        choose_path(destination, "Open")
        wait(lambda: not accessibility.panel("Open"), "native Open panel completion", 20)
        panel_active = False
        reopened = wait(saved_document, "native reopened copy path and clean state", 45)
        if reopened.get("pages") != len(expected) or digest(destination) != saved_hash:
            raise AssertionError("Native reopening changed saved bytes or lost pages")
        verify_sources()
        reopened_labels = saved_page_text(destination, expected)
        # Global Cmd-O can route to Reader. Return to the same Tools view for the
        # screenshot only; this does not open or save any document.
        call("app.workspace", {"workspace": "tools"})
        native.shot("reopened-interleaved-output")
        report["checks"].append({"name": "native-open-saved-copy", "status": "passed",
                                 "document": reopened, "pages": reopened_labels, "savedBytesUnchanged": True, "sourceFilesUnchanged": True})
    env = {k: os.environ[k] for k in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if k in os.environ}
    env.update(POLYMATH_NO_PREFS="1", POLYMATH_DATA_DIR=str(output / "app-data"))
    def total_timeout(_signum, _frame):
        raise TimeoutError("Interleave acceptance exceeded its 300-second budget")
    signal.signal(signal.SIGALRM, total_timeout)
    signal.alarm(300)
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report["pid"] = process.pid

        def ready():
            try:
                return endpoint.is_file() and bool(json.loads(endpoint.read_text()))
            except json.JSONDecodeError:
                return False

        wait(ready, "private endpoint", 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Endpoint is not private")
        call("app.workspace", {"workspace": "tools"})
        call("engine.execute", {"workspace": "tools", "command": "page.interleave"})
        wait(lambda: state().get("combine", {}).get("interleave"), "Interleave preset")
        call("app.window.show")
        resized = subprocess.run(
            [str(activation_helper), str(process.pid), native.window_title, "--size", "1100", "780"],
            capture_output=True, text=True, timeout=8)
        geometry = json.loads(resized.stdout)
        report["resizeAttempt"] = geometry
        # A restored fullscreen window is a valid PDF workspace. Do not toggle
        # fullscreen or guess when AX omits its flag just to force test geometry.
        # Raise the owned window and test its actual, recorded dimensions instead.
        if resized.returncode and geometry.get("reason") == "Explicit resize requires a confirmed non-fullscreen window":
            raised = subprocess.run(
                [str(activation_helper), str(process.pid), native.window_title],
                capture_output=True, text=True, timeout=8)
            geometry = json.loads(raised.stdout)
            report["resizeApplied"] = False
            report["windowGeometry"] = geometry
            if (raised.returncode or geometry.get("status") != "ready"
                    or geometry.get("frontmostPid") != process.pid or geometry.get("hitPid") != process.pid):
                raise AssertionError("Owned existing window could not be raised")
        else:
            report["resizeApplied"] = resized.returncode == 0
            report["windowGeometry"] = geometry
            if resized.returncode:
                raise AssertionError("Owned window resize failed")
        if report["resizeApplied"] and (resized.returncode or geometry.get("status") != "ready"
                or geometry.get("frontmostPid") != process.pid or geometry.get("hitPid") != process.pid
                or geometry.get("requestedSize") != {"width": 1100, "height": 780}
                or geometry.get("sizeResult") != 0 or geometry.get("positionResult") != 0):
            raise AssertionError("Owned non-fullscreen window resize failed")
        bounds = geometry.get("bounds", {})
        if not (980 <= bounds.get("Width", 0) <= 4096 and 650 <= bounds.get("Height", 0) <= 4096):
            raise AssertionError("Owned window bounds do not provide a desktop test area")
        report["windowGeometry"]["minimumSizeApplied"] = bounds["Width"] != 1100 or bounds["Height"] != 780
        # Aim the injected file drop at the Combine body, below the shared header.
        call("ui.drop", {"workspace": "tools", "paths": [str(front), str(back)], "x": 400, "y": 350})
        wait(lambda: state().get("combine", {}).get("files") == [front.name, back.name], "both scans in Combine")
        initial = state()
        if initial["documents"]:
            raise AssertionError("Dropping scans opened document tabs instead of staging files")
        report["checks"].append({"name": "injected-reader-drop-to-combine", "status": "passed"})
        controls = initial["combine"]
        if controls.get("reverse_back") is not False or controls.get("append_remainder") is not False:
            raise AssertionError("Fresh Interleave options do not use the safe defaults")
        if len(scenario["fronts"]) != len(scenario["backs"]):
            verify_blocked_state(initial, [front.name, back.name])
            native.expect("unequal-blocked", "matching ranges", "fronts.pdf", "backs.pdf")
            click_control("Interleave")
            # A disabled native click must neither start a job nor create a tab.
            # Read for a bounded interval after posting once; never invoke the API operation.
            until = time.monotonic() + 1.5
            while time.monotonic() < until:
                verify_blocked_state(state(), [front.name, back.name])
                time.sleep(.15)
            verify_sources()
            report["checks"].append({"name": "native-unequal-default-refusal", "status": "passed",
                                     "noDocumentCreated": True, "sourceFilesUnchanged": True})
        if scenario["reverse"]:
            click_control("Reverse back pages")
            wait(lambda: state()["combine"].get("reverse_back") is True, "native reverse-back option")
            report["checks"].append({"name": "native-reverse-back-checkbox", "status": "passed"})
        if scenario["append"]:
            click_control("Append remaining pages")
            wait(lambda: state()["combine"].get("append_remainder") is True, "native explicit remainder consent")
            report["checks"].append({"name": "native-append-remainder-checkbox", "status": "passed"})
        report["readyState"] = state()
        ready = report["readyState"]["combine"]
        if expected is None:
            verify_blocked_state(report["readyState"], [front.name, back.name])
            if destination.exists():
                raise AssertionError("Rejected interleave wrote an output file")
            report["saveReopenApplicable"] = False
        else:
            if ready.get("order_preview") != scenario["preview"] or ready.get("error") is not None:
                raise AssertionError("Displayed order does not match the independent scenario oracle")
            for dark in (False, True):
                call("app.theme", {"dark": dark})
                native.expect(f"interleave-{'dark' if dark else 'light'}", "Reverse", "fronts.pdf", "backs.pdf")
            click_control("Interleave")
            result = wait(lambda: (s if (s := state()).get("active") and s["documents"] else None), "interleaved document", 60)
            active_id = result["active"]["doc"]
            document = next(d for d in result["documents"] if d["doc"] == active_id)
            if document["pages"] != len(expected) or len(result["documents"]) != 1:
                raise AssertionError("Expected exactly one new document with every selected page")
            if not document["dirty"] or document.get("path") is not None:
                raise AssertionError("Expected a new unsaved document")
            verify_sources()
            report["checks"].append({"name": "native-interleave-confirm", "status": "passed",
                                     "outputPages": len(expected), "sourceFilesUnchanged": True})
            report["resultState"] = result
            native.shot("interleaved-output")
            if args.save_reopen:
                native_save_reopen()
        verify_sources()
        report["finalSourceSha256"] = {p.name: digest(p) for p in (front, back)}
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
        if accessibility is not None and panel_active:
            report["pickerDiagnostic"] = accessibility.picker_diagnostic
            report["panelStructure"] = accessibility.structure_diagnostic()
        if process is not None and process.poll() is None and not panel_active:
            try:
                report["failureState"] = state()
                native.shot("failure-state")
            except Exception as diagnostic:
                report["diagnosticError"] = str(diagnostic)
    finally:
        signal.alarm(0)
        report["finalSourceSha256"] = {p.name: digest(p) for p in (front, back)}
        report["sourceFilesUnchanged"] = report["finalSourceSha256"] == source_hashes
        if not report["sourceFilesUnchanged"]:
            report.update(status="failed", error="An interleave source changed")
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
