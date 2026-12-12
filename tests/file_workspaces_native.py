#!/usr/bin/env python3
"""Guarded Mac smoke acceptance for six file workspaces; existing signed app only.

Preparation/--help performs no native action. API only selects an initially empty
route and inspects bounded state. Native pickers/buttons do all reads/calculations/
exports. --only scopes avoid repeating accepted checks. Drop is an explicitly
interactive, separately requested scope; no fabricated API drop event is used.
"""
from __future__ import annotations

import argparse
import ctypes as ct
import hashlib
import json
import math
import os
from pathlib import Path
import selectors
import shutil
import signal
import stat
import subprocess
import sys
import time
import zipfile

from markup_formatters_native import MarkupRun
from native_clipboard_guard import ClipboardGuard
from utilities_native import ROOT, HELPERS, digest
from native_owned_viewport import OwnedViewportMixin

A_SHA = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
B_SHA = hashlib.sha256(b"abd").hexdigest()
SPARSE_OFFSET = 512 * 1024**2 + 16
SCOPES = ("hash", "compare", "size", "folder", "hex", "zip", "paste", "retention", "drop")
TOOLS = {"file-hash": "File Hash", "file-compare": "File Compare",
         "file-size-analyzer": "File Size Analyzer", "folder-inspector": "Folder Inspector",
         "hex-viewer": "Hex Viewer", "zip-create": "ZIP Archive"}

# Full pasteboard item/type snapshot stays in this subprocess's RAM. Only this
# run's one verified synthetic file URL is installed, using Finder-compatible
# public.file-url data. Restore only if our exact change count still owns it.
FILE_LIST_SCRIPT = r'''
ObjC.import('AppKit');
function emit(v) { $.NSFileHandle.fileHandleWithStandardOutput.writeData($(JSON.stringify(v)+'\n').dataUsingEncoding($.NSUTF8StringEncoding)); }
function run(argv) {
 const board=$.NSPasteboard.generalPasteboard, original=Number(board.changeCount), saved=[];
 const items=board.pasteboardItems; let bytes=0;
 if(Number(items.count)>32) throw Error('Pasteboard item budget; untouched');
 for(let i=0;i<Number(items.count);i++) {
  const item=items.objectAtIndex(i), types=item.types, values=[];
  if(Number(types.count)>64) throw Error('Pasteboard type budget; untouched');
  for(let j=0;j<Number(types.count);j++) {
   const type=types.objectAtIndex(j), data=item.dataForType(type);
   if(data.isNil()) throw Error('Unavailable pasteboard data; untouched');
   bytes+=Number(data.length); if(bytes>16*1024*1024) throw Error('Pasteboard memory budget; untouched');
   values.push([type,data.copy]);
  } saved.push(values);
 }
 const restore=$.NSMutableArray.alloc.init;
 for(const values of saved) {
  const item=$.NSPasteboardItem.alloc.init;
  for(const pair of values) if(!item.setDataForType(pair[1],pair[0])) throw Error('Cannot prepare restoration; untouched');
  restore.addObject(item);
 }
 if(Number(board.changeCount)!==original) throw Error('Pasteboard changed; untouched');
 const fixture=$.NSPasteboardItem.alloc.init;
 fixture.setStringForType($.NSURL.fileURLWithPath($(argv[0])).absoluteString,$('public.file-url'));
 fixture.setStringForType($(argv[2]),$('org.polymath.native-file-fixture'));
 const replacements=$.NSMutableArray.alloc.init; replacements.addObject(fixture);
 let owned=-1, restored=false;
 try {
  board.clearContents; owned=Number(board.changeCount);
  const written=board.writeObjects(replacements); owned=Number(board.changeCount);
  if(!written) throw Error('Could not install owned fixture');
  emit({ready:true});
  const deadline=Date.now()+30000;
  while(Date.now()<deadline && !$.NSFileManager.defaultManager.fileExistsAtPath($(argv[1]))) $.NSThread.sleepForTimeInterval(.1);
 } finally {
  if(Number(board.changeCount)===owned) {
   board.clearContents;
   if(saved.length && !board.writeObjects(restore)) throw Error('Restoration failed');
   const recovered=board.pasteboardItems; restored=Number(recovered.count)===saved.length;
   for(let i=0;restored&&i<saved.length;i++) {
    const item=recovered.objectAtIndex(i); restored=Number(item.types.count)===saved[i].length;
    for(const pair of saved[i]) { const actual=item.dataForType(pair[0]); restored=restored&&!actual.isNil()&&Boolean(actual.isEqualToData(pair[1])); }
   }
  }
  emit({restored:restored});
 }
}
'''


class OwnedFileClipboard:
    def __init__(self, path, output):
        if path.is_symlink() or not path.is_file() or not path.resolve().is_relative_to(output.resolve()):
            raise AssertionError("File clipboard fixture must be an owned regular file")
        self.ack = output / ("clipboard-ack-" + os.urandom(8).hex())
        self.process = subprocess.Popen(["/usr/bin/osascript", "-l", "JavaScript", "-e",
                                        FILE_LIST_SCRIPT, str(path), str(self.ack), os.urandom(16).hex()],
                                       stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
        self.result = None

    def ready(self):
        with selectors.DefaultSelector() as watcher:
            watcher.register(self.process.stdout, selectors.EVENT_READ)
            if not watcher.select(10):
                # The helper self-restores at its 30s ceiling even if readiness
                # failed after mutation; never kill it before that cleanup.
                self.finish()
                raise AssertionError("Owned file clipboard did not become ready")
        line = bytearray()
        while len(line) < 128:
            char = os.read(self.process.stdout.fileno(), 1)
            if not char or char == b"\n":
                break
            line.extend(char)
        if json.loads(line or b"{}") != {"ready": True}:
            self.finish()
            raise AssertionError("Owned file clipboard readiness failed")

    def finish(self):
        if self.result is None:
            self.ack.write_text("restore\n")  # No clipboard content written to disk.
            stdout, _ = self.process.communicate(timeout=35)
            lines = [json.loads(line) for line in stdout.splitlines() if line.strip()]
            self.result = lines[-1] if lines else {}
            self.ack.unlink(missing_ok=True)
        if self.process.returncode or self.result != {"restored": True}:
            raise AssertionError("File clipboard changed externally or restoration failed; unrelated updates kept")
        return self.result




class FileRun(OwnedViewportMixin, MarkupRun):
    def __init__(self, args):
        super().__init__(args)
        self.seeded = set()
        self.initialize_owned_viewport()
        self.sparse = None
        self.file_clipboard = None
        self.collision_target = None
        self.sources = self.output / "synthetic-sources"
        self.sources.mkdir(mode=0o700)
        self.exports = self.output / "exports"
        self.exports.mkdir(mode=0o700)
        self.report.update(harness="file-workspaces-native", harnessSha256=digest(Path(__file__).resolve()),
                           requestedScopes=args.only, idleAcknowledged=args.ack_idle,
                           sourcePolicy="Private synthetic file fixtures only; no user documents or external resources")
        self.report["limitations"] = [
            "Empty route selection and bounded inspect only through API; no path injection, run, import, export or fake drop API.",
            "Synthetic fixture allocated disk blocks stay <=2 MiB; a >512 MiB logical sparse file tests only bounded hex windows.",
            "One initial owned-window activation/resize to1100×760 at80,80 occurs before native input; verified display containment is required. Later focus changes never trigger reactivation or resizing.",
            "Native file pickers, actions and file-list paste use owned foreground/window guards; unfamiliar panels abort.",
            "File-list clipboard uses one owned Finder-compatible file URL; all prior item/type data remains in RAM and is restored only while still owned.",
            "Drop is separately requested and interactive; no Finder window control or cross-process drag guard weakening.",
            "A filter-worker failure cannot be safely forced through public native UI. Exact Retry filter transitions remain component tests unless an actual native failure occurs.",
            "Native source/options AX label availability is checked, never inferred from guessed offsets.",
            "No physical multi-gigabyte transfer, race/fault injection, exhaustive archive compatibility, Android or Windows acceptance.",
        ]
        self.a = self.sources / "a.bin"
        self.b = self.sources / "b.bin"
        self.a.write_bytes(b"abc")
        self.b.write_bytes(b"abd")
        self.tree = self.sources / "tree"
        (self.tree / "sub").mkdir(parents=True)
        (self.tree / "empty").mkdir()
        (self.tree / "notes.txt").write_bytes(b"hello\n")
        (self.tree / "sub" / "data.bin").write_bytes(b"\x00\x01")
        self.report["syntheticSources"] = [{"name": "a.bin", "bytes": 3, "sha256": A_SHA},
                                            {"name": "b.bin", "bytes": 3, "sha256": B_SHA},
                                            {"name": "tree", "files": 2, "logicalBytes": 8, "emptyDirectories": 1}]

    def budget(self):
        if shutil.disk_usage(self.output).free < 3 * 1024**3:
            raise AssertionError("Stopped at 3 GiB free-space floor")
        artifact_bytes, fixture_blocks = 0, 0
        for p in self.output.rglob("*"):
            info = p.lstat()
            if stat.S_ISLNK(info.st_mode):
                raise AssertionError("Unexpected symlink in private native run")
            if stat.S_ISREG(info.st_mode):
                if hasattr(self, "sources") and p.is_relative_to(self.sources):
                    fixture_blocks += info.st_blocks * 512
                artifact_bytes += info.st_blocks * 512 if p == getattr(self, "sparse", None) else info.st_size
        if fixture_blocks > 2 * 1024**2 or artifact_bytes > 128 * 1024**2:
            raise AssertionError("Synthetic fixture or artifact allocation budget exceeded")

    def start(self):
        subprocess.run(["/usr/bin/codesign", "--verify", "--strict", str(self.binary)],
                       check=True, capture_output=True, timeout=20)
        self.report["signatureVerified"] = True
        super().start()

    def files(self, allow_error=False):
        state = self.call("app.utilities.inspect")
        if state.get("selected") != self.tool:
            raise AssertionError("Selected utility changed")
        files = state.get("files")
        if not isinstance(files, dict) or files.get("tool") != self.tool:
            raise AssertionError("Candidate lacks bounded native file-workspace inspection")
        if files.get("has_error") and not allow_error:
            self.native.shot("file-operation-error")
            raise AssertionError("Native file operation failed; see owned screenshot")
        return state

    def ready(self, output=False):
        state = self.files()
        if state.get("running") or state["files"].get("running"):
            return None
        return state if not output or state["files"].get("has_result") else None

    def select(self, tool):
        if tool in self.seeded:
            if self.tool != tool:
                self.navigate(tool)
            return
        self.tool = tool
        self.seeded.add(tool)
        self.report["attemptedTools"].append(tool)
        self.call("app.utilities.open", {"id": tool, "input": "", "parameters": {}})
        self.wait(self.ready, "empty native file workspace")
        if self.call("app.utilities.inspect").get("tool_count", 0) < 278:
            raise AssertionError("Candidate predates the six native file tools")
        self.setup_initial_window()

    def navigate(self, tool):
        self.click("All utilities")
        self.wait(lambda: self.call("app.utilities.inspect").get("selected") is None, "catalogue")
        self.edit_labelled("Search tools", TOOLS[tool])
        self.click(TOOLS[tool], exact=True)
        self.tool = tool
        self.wait(self.ready, "native route navigation")

    def copy(self, label, expected, name):
        self.click(label, locate_only=True)
        self.clipboard = ClipboardGuard(expected)
        self.clipboard.ready()
        self.click(label)
        receipt = self.clipboard.finish()
        self.clipboard = None
        self.wait(self.ready, "native Copy completion")
        self.report.setdefault("clipboardChecks", []).append({"name": name, **receipt})
        self.mark(name)

    def open_picker(self, label, folder=False):
        # Empty-state prose also mentions Add files. Match the complete button
        # label so explanatory text can never become a candidate click target.
        self.click(label, exact=True)
        allowed = ("Open", "Choose") if folder else ("Open",)
        def recognized():
            actions = [action for action in allowed if self.ax.panel(action)]
            if len(actions) > 1:
                raise AssertionError("Ambiguous owned folder panel")
            return actions[0] if actions else None
        self.panel = self.wait(recognized, "owned source picker")

    def choose_owned(self, path, filename=None, folder=False, collision=False):
        if path.is_symlink() or not path.resolve().is_relative_to(self.output.resolve()):
            raise AssertionError("Native path outside the private synthetic run")
        self.panel_event("keymod", 5, "cmd+shift")
        self.wait(self.ax.go_to_folder, "Go to Folder")
        self.panel_event("keymod", 0, "cmd")
        self.panel_event("text", str(path))
        self.wait(lambda: self.ax.focused_value_equals(str(path)), "exact owned path")
        self.panel_event("keymod", 36, "")
        self.wait(lambda: self.ax.go_path_field() is None, "owned path accepted")
        self.wait(lambda: self.ax.panel_contains(self.panel, path.name,
                  selected=self.panel == "Open" and not folder), "owned file/folder displayed")
        if filename:
            self.wait(lambda: self.ax.panel_contains("Save", filename), "exact native export filename")
        if collision:
            if not filename or Path(filename).name != filename:
                raise AssertionError("Collision needs one exact synthetic filename")
            target = path / filename
            if (not target.resolve().is_relative_to(self.exports.resolve())
                    or target.is_symlink() or not target.is_file()
                    or target.stat().st_size > 65536):
                raise AssertionError("Collision target is not the owned small export")
            self.collision_target = (target, digest(target))
        self.panel_event("keymod", 36, "")
        if collision:
            # NSSavePanel may ask before returning an existing pathname. Only
            # this synthetic collision's Replace is allowed; backend must still
            # enforce no replacement. No user path can reach this branch.
            def completed_or_replace():
                if self.collision_panel():
                    return "replace"
                if not self.ax.panel("Save"):
                    return "closed"
                return None
            branch = self.wait(completed_or_replace, "collision panel or backend refusal")
            if branch == "replace":
                self.panel = "Replace"
                self.click_panel_button("Replace")
            self.wait(lambda: not self.ax.panel(self.panel), "collision panel dismissal")
            self.panel = None
            terminal = self.wait(lambda: (state if not state.get("running") and not state["files"]["running"] else None)
                                 if (state := self.files(allow_error=True)) else None, "collision terminal")
            target, original_sha = self.collision_target
            if target.is_symlink() or not target.is_file() or digest(target) != original_sha:
                raise AssertionError("Existing synthetic collision output changed")
            self.collision_target = None
            return terminal
        return self.close_panel()

    def collision_panel(self):
        """Strict local recognizer; do not broaden the shared panel guard.

        An outer Save sheet may contain a nested Replace alert. Requiring the
        alert's exact button set excludes that ancestor. Its static prose must
        identify this run's existing filename and the English replace warning.
        """
        if self.collision_target is None:
            return None
        target, original_sha = self.collision_target
        if target.is_symlink() or not target.is_file() or digest(target) != original_sha:
            raise AssertionError("Synthetic collision target changed before confirmation")
        self.owned()
        self.ax.clear()
        windows = self.ax.children(self.ax.app, "AXWindows")
        if len(windows) > 8:
            raise AssertionError("Owned collision window budget exceeded")
        candidates, found, seen = 0, [], set()
        for window in windows:
            for node in self.ax.nodes(window):
                if node in seen:
                    continue
                seen.add(node)
                if (self.ax.text(node, "AXRole") != "AXSheet"
                        and self.ax.text(node, "AXSubrole") != "AXDialog"):
                    continue
                candidates += 1
                if candidates > 8:
                    raise AssertionError("Owned collision dialog budget exceeded")
                owner = ct.c_int()
                if self.ax.ax.AXUIElementGetPid(node, ct.byref(owner)) != 0 or owner.value != self.process.pid:
                    raise AssertionError("Collision dialog owner is not the test candidate")
                nodes = list(self.ax.nodes(node))
                if len(nodes) >= 256:
                    raise AssertionError("Collision dialog node budget reached")
                labels = [self.ax.text(child, "AXTitle") for child in nodes
                          if self.ax.text(child, "AXRole") == "AXButton"]
                if sorted(labels) != ["Cancel", "Replace"]:
                    continue
                prose = " ".join(self.ax.text(child, key) for child in nodes
                                 if self.ax.text(child, "AXRole") == "AXStaticText"
                                 for key in ("AXValue", "AXTitle", "AXDescription"))
                if target.name in prose and "already exists" in prose.lower() and "replace" in prose.lower():
                    found.append(node)
        if len(found) > 1:
            raise AssertionError("Synthetic collision alert is not unique")
        return found[0] if found else None

    def panel_event(self, kind, *args):
        if self.panel == "Replace":
            if kind != "click" or not self.collision_panel():
                raise AssertionError("Exact owned synthetic collision alert required")
            self.native.event(kind, *args)  # Rechecks foreground and pointer-hit PID.
            return
        super().panel_event(kind, *args)

    def button_rect(self, label, panel=False):
        self.owned()
        roots = [self.collision_panel()] if panel else [w for w in self.ax.children(self.ax.app, "AXWindows")[:8]
                 if self.ax.text(w, "AXTitle") == self.native.window_title]
        matches = []
        self.ax.ax.AXValueGetValue.argtypes = [ct.c_void_p, ct.c_int, ct.c_void_p]
        self.ax.ax.AXValueGetValue.restype = ct.c_bool
        for root in roots:
            if not root:
                continue
            for node in self.ax.nodes(root):
                if self.ax.text(node, "AXRole") != "AXButton" or label not in (
                        self.ax.text(node, "AXTitle"), self.ax.text(node, "AXDescription")):
                    continue
                owner = ct.c_int()
                if self.ax.ax.AXUIElementGetPid(node, ct.byref(owner)) != 0 or owner.value != self.process.pid:
                    raise AssertionError("Button does not belong to the owned candidate")
                values = []
                for name, kind in (("AXPosition", 1), ("AXSize", 2)):
                    raw, pair = self.ax.attribute(node, name), (ct.c_double * 2)()
                    if not raw or not self.ax.ax.AXValueGetValue(raw, kind, ct.byref(pair)):
                        raise AssertionError("Owned button geometry unavailable")
                    values.extend(pair)
                if not all(math.isfinite(value) for value in values):
                    raise AssertionError("Button geometry is not finite")
                matches.append(tuple(values))
        if len(matches) != 1:
            raise AssertionError("Owned button is not unique: " + label)
        return matches[0]

    def click_panel_button(self, label):
        if label != "Replace" or self.panel != "Replace":
            raise AssertionError("Only the recognized synthetic collision dialog is supported")
        first, second = self.button_rect(label, True), self.button_rect(label, True)
        if first != second:
            raise AssertionError("Collision button moved; no input sent")
        x, y, width, height = first
        if width < 12 or height < 12:
            raise AssertionError("Invalid collision button geometry")
        self.panel_event("click", x + width / 2, y + height / 2)

    def click_go(self):
        self.click("Go to offset", locate_only=True)
        first, second = self.button_rect("Go"), self.button_rect("Go")
        if first != second:
            raise AssertionError("Go button moved")
        x, y, width, height = first
        b = self.native.window["bounds"]
        if not (b["X"] <= x and b["Y"] <= y and width >= 12 and height >= 12
                and x + width <= b["X"] + b["Width"] and y + height <= b["Y"] + b["Height"]):
            raise AssertionError("Go button is outside the owned viewport")
        self.native.event("click", x + width / 2, y + height / 2)

    def add(self, path, label="Add files", folder=False):
        self.open_picker(label, folder)
        self.choose_owned(path, folder=folder)
        self.wait(self.ready, "native source selection")

    def cancel_file_panel(self, before):
        self.panel_event("keymod", 53, "")
        after = self.close_panel()
        for key in ("selected_count", "has_result", "result_kind", "result_source", "result_rows", "hex"):
            if before["files"].get(key) != after["files"].get(key):
                raise AssertionError("Cancelled panel changed retained " + key)
        return after

    def save(self, label, filename, directory=None, cancel=True, expected=None):
        directory = directory or self.exports
        directory.mkdir(parents=True, exist_ok=True)
        target = directory / filename
        if target.exists():
            raise AssertionError("Unexpected existing export; use explicit collision scope")
        if cancel:
            before = self.wait(self.ready, "state before Save cancellation")
            self.open_panel(label, "Save")
            self.cancel_file_panel(before)
            if target.exists():
                raise AssertionError("Cancelled save wrote output")
            self.mark(self.tool + "-save-cancel")
        self.open_panel(label, "Save")
        self.choose_owned(directory, filename)
        if target.is_symlink() or not target.is_file() or target.stat().st_size > 2 * 1024**2:
            raise AssertionError("Missing/unbounded native synthetic export")
        data = target.read_bytes()
        if expected is not None and data != expected:
            raise AssertionError("Native saved bytes differ from independent expected bytes")
        self.report.setdefault("exports", []).append({"tool": self.tool, "path": str(target),
                                                       "bytes": len(data), "sha256": digest(target)})
        self.mark(self.tool + "-save-verified")
        return target

    def clear_hash(self):
        if self.files()["files"]["selected_count"]:
            self.click("Clear selection")
            self.click("Clear work")
            self.wait(lambda: self.ready() if self.files()["files"]["selected_count"] == 0 else None, "selection clear")

    def hash(self):
        self.select("file-hash")
        self.clear_hash()
        before = self.wait(self.ready, "empty hash")
        self.open_picker("Add files")
        self.cancel_file_panel(before)
        self.add(self.a)
        self.click("Hash files")
        self.wait(lambda: self.ready(True), "native SHA computation")
        self.copy("Copy SHA-256", A_SHA, "hash-literal-copy")
        self.save("Save SHA256SUMS (1 complete)", "SHA256SUMS", expected=(A_SHA + "  a.bin\n").encode())
        self.native.shot("hash-result")

    def compare(self):
        self.select("file-compare")
        self.add(self.a, "Choose File A")
        self.add(self.b, "Choose File B")
        self.click("Compare files")
        self.wait(lambda: self.ready(True), "native byte comparison")
        report = f"Different bytes\nA bytes: 3\nB bytes: 3\nDiffering bytes: 1\nFirst offset: 2\nSHA-256 A: {A_SHA}\nSHA-256 B: {B_SHA}"
        self.copy("Copy report", report, "compare-exact-copy")
        saved = json.loads(self.save("Save report", "comparison.json").read_bytes())
        expected = {"equal": False, "sizeA": 3, "sizeB": 3, "differingBytes": 1,
                    "firstDifference": 2, "sha256A": A_SHA, "sha256B": B_SHA}
        if any(saved.get(key) != value for key, value in expected.items()):
            raise AssertionError("Saved comparison differs from independent literal expectation")
        self.mark("compare-report-values")
        self.native.shot("compare-result")

    def metadata(self, folder):
        self.select("folder-inspector" if folder else "file-size-analyzer")
        self.add(self.tree, "Add folder", folder=True)
        self.click("Analyse selection")
        self.wait(lambda: self.ready(True), "native folder metadata")
        self.click("Largest files")
        self.copy("Copy summary", "Logical bytes: 8\nFiles: 2\nSkipped: 0\nErrors: 0", self.tool + "-copy-summary")
        source = self.files()["files"]["result_source"]
        destination = self.exports / ("folder" if folder else "size")
        report = json.loads(self.save("Save report", "file-report.json", destination).read_bytes())
        if report.get("summary", {}).get("totalBytes") != "8" or report["summary"].get("fileCount") != 2:
            raise AssertionError("Metadata report counts or exact byte string are wrong")
        for query, count in (("notes", 1), ("no-such-synthetic-name", 0), ("data", 1)):
            self.edit_labelled("Filter displayed rows", query)
            def filtered():
                state = self.ready(True)
                if not state:
                    return None
                info = state["files"]["filter"]
                if info["failed"]:
                    # Exercise real Retry only if a real failure occurred; never
                    # manufacture worker errors or mark recovery without success.
                    return "failed"
                return state if info["ready"] and info["visible_count"] == count else None
            state = self.wait(filtered, "native display filter")
            if state == "failed":
                self.click("Retry filter")
                state = self.wait(lambda: value if (value := filtered()) != "failed" else None, "native filter retry")
                self.mark(self.tool + "-actual-filter-retry")
            if state["files"]["result_source"] != source:
                raise AssertionError("Copy/Save/filter changed the retained dataset ticket")
        self.mark(self.tool + "-native-filter-after-copy-save")
        self.native.shot(self.tool + "-filtered-result")

    def hex(self):
        self.select("hex-viewer")
        self.sparse = self.sources / "sparse-over-512MiB.bin"
        with self.sparse.open("xb") as stream:
            stream.truncate(SPARSE_OFFSET + 16)
            stream.seek(SPARSE_OFFSET)
            stream.write(b"ABCDEFGHIJKLMNOP")
        self.budget()
        self.report["sparseFixture"] = {"logicalBytes": self.sparse.stat().st_size,
                                        "allocatedBytes": self.sparse.stat().st_blocks * 512, "readOffset": str(SPARSE_OFFSET)}
        self.add(self.sparse, "Choose file")
        self.edit_labelled("Go to offset", hex(SPARSE_OFFSET))
        self.click_go()
        state = self.wait(lambda: self.ready(True), "native sparse byte window")
        if state["files"]["hex"] != {"offset": str(SPARSE_OFFSET), "window_bytes": "16"}:
            raise AssertionError("Hex preview offset/window was truncated or whole-file sized")
        self.click("Save hex dump")
        self.click("Current page")
        expected = b"20000010  41 42 43 44 45 46 47 48 49 4a 4b 4c 4d 4e 4f 50  ABCDEFGHIJKLMNOP"
        self.save("Choose destination and save dump", "hex-dump.txt", expected=expected)
        self.mark("hex-large-sparse-page-exact")
        self.native.shot("hex-large-page")

    def check_zip(self, path):
        if path.stat().st_size > 65536:
            raise AssertionError("Synthetic ZIP unexpectedly large")
        with zipfile.ZipFile(path) as archive:
            if set(archive.namelist()) != {"a.bin", "b.bin"} or archive.testzip() is not None:
                raise AssertionError("ZIP names or CRCs differ")
            if archive.read("a.bin") != b"abc" or archive.read("b.bin") != b"abd":
                raise AssertionError("ZIP entry bytes differ")

    def zip(self):
        self.select("zip-create")
        self.add(self.a)
        self.add(self.b)
        made = self.save("Choose destination and create ZIP", "archive.zip")
        self.check_zip(made)
        original = made.read_bytes()
        self.open_panel("Choose destination and create ZIP", "Save")
        terminal = self.choose_owned(self.exports, "archive.zip", collision=True)
        if not terminal["files"]["has_error"] or made.read_bytes() != original:
            raise AssertionError("New-output collision was not rejected without modifying the existing ZIP")
        self.mark("zip-new-output-collision-keeps-existing")
        recovered = self.save("Choose destination and create ZIP", "archive.zip", self.exports / "retry", cancel=False)
        self.check_zip(recovered)
        self.click("Extract", exact=True)
        self.add(made, "Choose ZIP")
        self.click("Inspect ZIP contents")
        self.wait(lambda: self.ready(True), "native archive listing")
        if self.files()["files"]["result_rows"] != 2:
            raise AssertionError("Native listing count differs from synthetic archive")
        before = self.wait(self.ready, "archive before extraction cancel")
        self.open_panel("Extract 2 entries", "Save")
        self.cancel_file_panel(before)
        self.open_panel("Extract 2 entries", "Save")
        self.choose_owned(self.exports, "extracted-files")
        extracted = self.exports / "extracted-files"
        if extracted.is_symlink() or not extracted.is_dir():
            raise AssertionError("Native extraction folder missing")
        if {p.relative_to(extracted).as_posix() for p in extracted.rglob("*") if p.is_file()} != {"a.bin", "b.bin"}:
            raise AssertionError("Unexpected extraction members")
        if (extracted / "a.bin").read_bytes() != b"abc" or (extracted / "b.bin").read_bytes() != b"abd":
            raise AssertionError("Extracted bytes differ")
        self.mark("zip-native-list-extract-cancel-and-bytes")
        self.click("As ZIP")
        repacked = self.save("Save 2 selected entries as ZIP", "selected-files.zip", cancel=False)
        self.check_zip(repacked)
        self.mark("zip-native-repack")
        self.native.shot("zip-result")

    def paste(self):
        self.select("file-hash")
        self.clear_hash()
        self.click("Paste files", locate_only=True)
        self.file_clipboard = OwnedFileClipboard(self.a, self.output)
        self.file_clipboard.ready()
        try:
            self.click("Paste files")
            self.wait(lambda: self.ready() if self.files()["files"]["selected_count"] == 1 else None, "native file-list paste")
        finally:
            self.report["fileClipboard"] = self.file_clipboard.finish()
            self.file_clipboard = None
        self.click("Hash files")
        self.wait(lambda: self.ready(True), "pasted file checksum")
        self.copy("Copy SHA-256", A_SHA, "finder-compatible-file-paste-hash")

    def retention(self):
        self.select("file-hash")
        if not self.files()["files"]["has_result"]:
            self.add(self.a)
            self.click("Hash files")
            self.wait(lambda: self.ready(True), "retention baseline")
        before = self.files()["files"]
        self.navigate("file-compare")
        self.navigate("file-hash")
        after = self.files()["files"]
        for key in ("selected_count", "result_kind", "result_source", "result_rows"):
            if before[key] != after[key]:
                raise AssertionError("Native navigation lost retained " + key)
        self.copy("Copy SHA-256", A_SHA, "navigation-retains-exact-hash")
        self.mark("native-route-session-retention")

    def drop(self):
        self.select("file-hash")
        self.clear_hash()
        self.native.raise_window()
        print(json.dumps({"interactiveDrop": "Drag only this owned synthetic file into Polymath within 90 seconds", "source": str(self.a)}), flush=True)
        self.wait(lambda: self.ready() if self.files()["files"]["selected_count"] == 1 else None, "actual user file drop", 90)
        self.click("Hash files")
        self.wait(lambda: self.ready(True), "dropped file checksum")
        self.copy("Copy SHA-256", A_SHA, "actual-user-drop-hash")
        self.save("Save SHA256SUMS (1 complete)", "SHA256SUMS", self.exports / "drop", cancel=False,
                  expected=(A_SHA + "  a.bin\n").encode())
        self.mark("interactive-native-drop", "User performed real file drag; no generated drop event or Finder automation")

    def finish(self):
        if self.file_clipboard is not None:
            try:
                self.report["fileClipboard"] = self.file_clipboard.finish()
            except Exception:
                self.report.update(status="failed", fileClipboardFailure="Owned restoration failed; no prior clipboard content recorded")
            self.file_clipboard = None
        try:
            if (self.a.read_bytes() != b"abc" or self.b.read_bytes() != b"abd"
                    or (self.tree / "notes.txt").read_bytes() != b"hello\n"
                    or (self.tree / "sub" / "data.bin").read_bytes() != b"\x00\x01"
                    or not (self.tree / "empty").is_dir()):
                raise AssertionError("Synthetic source changed")
            if self.sparse is not None:
                if self.sparse.is_symlink() or self.sparse.stat().st_size != SPARSE_OFFSET + 16:
                    raise AssertionError("Sparse source changed")
                with self.sparse.open("rb") as stream:
                    stream.seek(SPARSE_OFFSET)
                    if stream.read(16) != b"ABCDEFGHIJKLMNOP":
                        raise AssertionError("Sparse tail changed")
        except (OSError, AssertionError):
            self.report.update(status="failed", sourceIntegrity="Synthetic source changed or became unavailable")
        # Keep only tiny physical fixtures; deleting our sparse path never walks
        # external trees. Receipt preserves exact logical/allocated size evidence.
        if self.sparse is not None and self.sparse.is_file() and not self.sparse.is_symlink():
            self.sparse.unlink()
        super().finish()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/file-tools-native")
    parser.add_argument("--only", default="hash", help="Comma-separated scopes: " + ",".join(SCOPES) + "; all excludes interactive drop")
    parser.add_argument("--timeout", type=int, default=600)
    parser.add_argument("--ack-idle", action="store_true", help="Operator confirms fresh idle-Mac authorization for this run")
    parser.add_argument("--interactive-drop", action="store_true", help="Explicitly allow the separate user-performed drop scope")
    args = parser.parse_args()
    scopes = list(SCOPES[:-1]) if args.only == "all" else args.only.split(",")
    if not scopes or len(scopes) != len(set(scopes)) or any(scope not in SCOPES for scope in scopes):
        parser.error("Unknown, duplicate or empty --only scope")
    if "drop" in scopes and not args.interactive_drop:
        parser.error("drop requires --interactive-drop and a user-performed synthetic file drag")
    if not args.ack_idle or sys.platform != "darwin" or not 60 <= args.timeout <= 600:
        parser.error("Requires macOS, fresh --ack-idle and --timeout 60–600")
    run = FileRun(args)
    def timeout(_signal, _frame):
        raise TimeoutError("Native file-workspace acceptance exceeded its wall-clock budget")
    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(args.timeout)
    try:
        run.start()
        for scope in scopes:
            if scope in ("size", "folder"):
                run.metadata(scope == "folder")
            else:
                getattr(run, scope)()
        run.report["status"] = "passed"
    except Exception as error:
        run.report.update(status="failed", error=str(error), nativePanel=run.panel)
        if run.ax is not None and run.panel:
            run.report["panelStructure"] = run.ax.structure_diagnostic()
    finally:
        run.finish()
    return 0 if run.report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
