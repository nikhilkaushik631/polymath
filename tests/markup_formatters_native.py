#!/usr/bin/env python3
"""Prepare/run bounded native Mac HTML/CSS file and clipboard acceptance.

Uses an existing candidate binary; never builds. API selects a route and seeds
explicitly reported initial options/placeholder text only. Actual Open, Format/
Minify, Copy, Save, cancellation and reopen use guarded native controls. All
source/export files are synthetic and confined to this run's private directory.
No labelled-editor AX editing is assumed. Importing this module or using --help
does not launch an app, capture a screen or send native input.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import signal
import sys

from developer_ids_time_native import Run as GuardedRun
from utilities_native import ROOT, HELPERS, digest


# Independently authored exact expectations, grounded in the agreed protected-
# text/custom-property contract. No production formatter is called for goldens.
CASES = (
    {
        "id": "html-formatter", "family": "html", "language": "HTML",
        "mode": "Beautify", "action": "Format HTML", "extension": "html",
        "input": "\ufeff<p>Native é 😀</p> \r\n",
        "expected": "\ufeff<p>Native é 😀</p> \r\n",
    },
    {
        "id": "html-minifier", "family": "html", "language": "HTML",
        "mode": "Minify", "action": "Minify HTML", "extension": "html",
        "input": "\ufeff<pre>Native é\r\n 😀</pre><style>a { color: teal; }</style> tail  ",
        "expected": "\ufeff<pre>Native é\r\n 😀</pre><style>a{color:teal}</style> tail  ",
    },
    {
        "id": "css-formatter", "family": "css", "language": "CSS",
        "mode": "Beautify", "action": "Format CSS", "extension": "css",
        "input": "\ufeffa{--line: Native é\r\n 😀;}",
        "expected": "\ufeffa {\n  --line: Native é\r\n 😀;\n}\n",
    },
    {
        "id": "css-minifier", "family": "css", "language": "CSS",
        "mode": "Minify", "action": "Minify CSS", "extension": "css",
        "input": "\ufeffa { --line: Native é\r\n 😀; color: teal; }",
        "expected": "\ufeffa{--line: Native é\r\n 😀;color:teal}",
    },
)


class MarkupRun(GuardedRun):
    def __init__(self, args):
        super().__init__(args)
        self.report.update(
            harness="markup-formatters-native",
            harnessSha256=digest(Path(__file__).resolve()),
            sharedGuardSha256=digest(ROOT / "tests/developer_ids_time_native.py"),
            sourcePolicy="Synthetic UTF-8 bytes only; no HTML rendering, script execution or resource loading",
            timeoutSeconds=args.timeout,
        )
        self.report["limitations"] = [
            "Initial language/mode/indent/comments are API seeded; native option editing is not claimed.",
            "No AX-labelled editor editing: source arrives through the real Open panel.",
            "One initial activation; native input retains foreground/process/window ownership guards and aborts on focus changes.",
            "Only app.utilities.open/inspect and initial app.window.show are API allowed; no API execution, export or import.",
            "Clipboard snapshots stay in RAM; unrelated updates are preserved; identical first updates cannot be attributed.",
            "Cancellation compares exposed selected/output/extension/error/unsaved state, then reruns native transformation; API does not expose raw source bytes.",
            "Four focused Mac routes do not establish complete syntax, Android, Windows, IME or accessibility acceptance.",
            "Requires existing native permissions and recognized English file panels; unfamiliar dialogs stop the run.",
        ]

    def verify_result(self, case, stage):
        state = self.wait(lambda: self.ready(True), stage)
        if state.get("output") != case["expected"] or state.get("extension") != case["extension"]:
            raise AssertionError(f"{case['id']} {stage}: output bytes/extension differ from independent expectation")
        return state

    def open_import_panel(self):
        before = self.wait(self.ready, "state before native Open")
        # Whole-word phrase bounds allow adjacent action labels in one OCR row;
        # inherited uniqueness, stable geometry and foreground guards still apply.
        self.click("Open")

        def destination():
            self.owned()
            # Check AppKit first on every pass: never send a main-window click
            # above a native panel that appeared asynchronously.
            if self.ax.panel("Open"):
                return "native-panel"
            if not before.get("unsaved"):
                return None
            windows = [window for window in self.ax.children(self.ax.app, "AXWindows")[:8]
                       if self.ax.text(window, "AXTitle") == self.native.window_title]
            if len(windows) > 1:
                raise AssertionError("Owned main AX window is not unique")
            if not windows:
                return None
            matches = [node for node in self.ax.nodes(windows[0])
                       if self.ax.text(node, "AXRole") == "AXButton"
                       and self.ax.text(node, "AXTitle") == "Choose replacement file"]
            if len(matches) > 1:
                raise AssertionError("Replacement confirmation is not unique")
            return "inline-confirmation" if matches else None

        branch = self.wait(destination, "owned Open panel or replacement confirmation", 10)
        if branch == "inline-confirmation":
            # The existing native click still requires unique visible OCR and
            # stable owned geometry; AX only confirms which workflow is present.
            self.open_panel("Choose replacement file", "Open")
        else:
            self.panel = "Open"
            self.wait(lambda: self.ax.panel("Open"), "recognized owned Open panel")
        self.report.setdefault("importBranches", []).append({
            "tool": self.tool, "inspectedUnsaved": bool(before.get("unsaved")), "branch": branch,
        })

    def import_file(self, source):
        self.open_import_panel()
        return self.choose_path(source)

    def route(self, case):
        self.budget()
        source = self.output / (case["id"] + "-source.data")
        destination = self.output / (case["id"] + "." + case["extension"])
        if source.exists() or destination.exists():
            raise AssertionError("Synthetic path unexpectedly exists; no overwrite permitted")
        source_bytes = case["input"].encode("utf-8")
        expected_bytes = case["expected"].encode("utf-8")
        if not source_bytes.startswith(b"\xef\xbb\xbf") or b"\r\n" not in source_bytes:
            raise AssertionError("Native fixture must exercise BOM and protected CRLF")
        source.write_bytes(source_bytes)
        self.report.setdefault("syntheticSources", []).append({
            "tool": case["id"], "path": str(source), "bytes": len(source_bytes),
            "sha256": digest(source), "expectedBytes": len(expected_bytes),
        })
        self.seed(case["id"], "NATIVE_SOURCE_PLACEHOLDER", {
            "language": case["language"], "mode": case["mode"],
            "indent": "2", "comments": "Preserve",
        })
        self.import_file(source)
        self.click(case["action"])
        self.verify_result(case, "native Open and transformation")
        self.mark(case["id"] + "-open-transform", "Native Open of arbitrary-extension UTF-8 file, followed by actual Format/Minify button")
        if source.is_symlink() or source.read_bytes() != source_bytes:
            raise AssertionError("Source file was changed by Open/transformation")
        self.copy("Copy result", case["expected"], case["id"] + "-exact-copy")

        before = self.verify_result(case, "before Save cancellation")
        self.open_panel("Save result", "Save")
        self.cancel_panel(before)
        if destination.exists():
            raise AssertionError("Cancelled Save wrote an export")
        self.click(case["action"])
        self.verify_result(case, "after Save cancellation rerun")
        self.mark(case["id"] + "-save-cancel", "Exposed draft/result state retained; native rerun remains exact")

        self.open_panel("Save result", "Save")
        # Host suggests {route}.{output.extension}; Go to Folder changes only
        # the destination directory, then guards verify that exact filename.
        self.choose_path(self.output, destination.name)
        if (destination.is_symlink() or not destination.is_file()
                or destination.stat().st_size != len(expected_bytes)
                or destination.read_bytes() != expected_bytes):
            raise AssertionError("Native Save did not preserve complete exact UTF-8 bytes")
        self.report.setdefault("exports", []).append({
            "tool": case["id"], "path": str(destination), "bytes": len(expected_bytes),
            "sha256": digest(destination), "bomPreserved": True, "protectedCRLFPreserved": True,
        })
        self.mark(case["id"] + "-save-exact-bytes")

        before = self.verify_result(case, "before Open cancellation")
        self.open_import_panel()
        self.cancel_panel(before)
        self.mark(case["id"] + "-open-cancel", "Exposed draft/result state retained")
        self.import_file(destination)
        self.click(case["action"])
        self.verify_result(case, "saved-file native reopen and rerun")
        if destination.read_bytes() != expected_bytes or source.read_bytes() != source_bytes:
            raise AssertionError("Reopen modified a synthetic source/export")
        self.mark(case["id"] + "-native-reopen", "Real Open panel imports saved bytes; same native transform is idempotent")
        self.native.shot(case["id"] + "-result")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/markup-formatters-verification/native")
    parser.add_argument("--only", choices=("html", "css", "all"), default="all")
    parser.add_argument("--timeout", type=int, default=600, help="Wall-clock budget, 60–900 seconds")
    args = parser.parse_args()
    if sys.platform != "darwin":
        parser.error("Native acceptance requires macOS")
    if not 60 <= args.timeout <= 900:
        parser.error("--timeout must be between 60 and 900 seconds")
    run = MarkupRun(args)

    def timeout(_signal, _frame):
        raise TimeoutError("Native markup acceptance exceeded its wall-clock budget")

    signal.signal(signal.SIGALRM, timeout)
    signal.alarm(args.timeout)
    try:
        run.start()
        for case in CASES:
            if args.only in ("all", case["family"]):
                run.route(case)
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
