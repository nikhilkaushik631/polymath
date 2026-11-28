#!/usr/bin/env python3
"""Native Versions parity: private catalog, synthetic source, real UI actions only."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import shutil
import sys
import time

from PIL import Image
from parity_native import Native, native_helper_source


def main():
    checkout = Path(__file__).resolve().parents[2]
    output = checkout / "gpui-app/artifacts" / time.strftime("images-versions-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-current/Polymath-GPUI-QA.app/Contents/MacOS/Polymath-GPUI"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    resume = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else None
    if resume:
        retained = json.loads((resume / "library.json").read_text())
        source = Path(retained["source"])
        assert source.name == "Synthetic versions.png"
        assert resume.is_relative_to(checkout / "gpui-app/artifacts")
    else:
        source = output / "Synthetic versions.png"
        Image.new("RGB", (640, 480), (48, 96, 144)).save(source)
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    private = output / "private-library"
    if resume:
        shutil.copytree(resume, private)
    previous = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    if resume:
        report["resumed_private_catalog"] = str(resume)
    app = Native(binary, helper, output, report)

    def saved(label, predicate):
        deadline = time.monotonic() + 25
        while time.monotonic() < deadline:
            try:
                state = json.loads((private / "library.json").read_text())
                photo = next(iter(state["catalog"]["photos"].values()))
                if predicate(photo):
                    report["checks"].append({"name": label, "status": "passed"})
                    return photo
            except (FileNotFoundError, KeyError, StopIteration, json.JSONDecodeError):
                pass
            time.sleep(.15)
        raise AssertionError("Private version catalog did not reach " + label)

    def context(name):
        shot, _ = app.shot("version-context-locate")
        boxes = json.loads(app.call("ocr-phrase", str(shot), name))
        assert boxes, "Version row is not visible: " + name
        box = boxes[0]
        bounds = app.window["bounds"]
        app.event("rightclick", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"], bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])

    def versions():
        app.key(9, "shift")
        app.expect("versions-panel", "Create Version", "Named")

    def menu_word(label):
        # Vision can merge adjacent menu labels into one OCR line (Edit View).
        # Ask for the exact word bounds instead of clicking the merged line.
        shot, _ = app.shot("version-menu-locate")
        boxes = json.loads(app.call("ocr-phrase", str(shot), label))
        assert boxes, "Menu word is not visible: " + label
        box = boxes[0]
        bounds = app.window["bounds"]
        app.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"], bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])

    try:
        app.launch(["--light", "--workspace", "images"] + ([] if resume else [str(source)]))
        app.expect("version-photo-loaded", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        if resume:
            saved("continuation-starts-at-updated-version", lambda p: len(p["versions"]) == 2 and p["versions"][1]["name"] == "Mono proof" and p["develop"]["treatment"] == "color")
            # Undo history is session-only. Recreate the contrasting version via
            # UI, then make one Update transaction for immediate keyboard Undo.
            app.key(14)
            app.click_text("B&W", exact=True)
            saved("continuation-monochrome-look", lambda p: p["develop"]["treatment"] == "bw")
            versions()
            context("Mono proof")
            app.click_text("Update with Current Settings", exact=True)
            saved("continuation-version-recreated", lambda p: p["versions"][1]["settings"]["treatment"] == "bw")
            app.key(14)
            app.click_text("B&W", exact=True)
            saved("continuation-original-look", lambda p: p["develop"]["treatment"] == "color")
            versions()
        else:
            saved("dialog-cancel-baseline-saved", lambda p: not p["versions"])
            app.click_text("File", exact=True)
            app.click_text("New Smart Album...", exact=True)
            app.expect("smart-cancel-dialog-open", "New Smart Album", "Rating")
            app.text("Discard smart album")
            app.key(53)
            app.expect_absent("escape-discards-smart-dialog", "New Smart Album")
            app.click_text("File", exact=True)
            app.click_text("Create Preset...", exact=True)
            app.expect("preset-cancel-dialog-open", "Create Preset", "Preset name")
            app.text("Discard preset")
            app.key(53)
            app.expect_absent("escape-discards-preset-dialog", "Create Preset")
            state = json.loads((private / "library.json").read_text())
            assert not state["catalog"]["albums"]
            assert not state.get("presets", {}).get("user", [])
            report["checks"].append({"name": "escape-keeps-catalog-and-presets-unchanged", "status": "passed"})
            versions()
            app.click_text("Create Version", exact=True)
            saved("original-version-created", lambda p: len(p["versions"]) == 1 and p["versions"][0]["settings"]["treatment"] == "color")
            app.key(14)
            app.click_text("B&W", exact=True)
            saved("monochrome-edit-saved", lambda p: p["develop"]["treatment"] == "bw")
            versions()
            app.click_text("Create Version", exact=True)
            saved("second-version-captures-monochrome", lambda p: len(p["versions"]) == 2 and p["versions"][1]["settings"]["treatment"] == "bw")
            context("Version 2")
            app.click_text("Rename", exact=False)
            app.expect("rename-version-dialog", "Rename Version", "Version name", "Cancel", "Save")
            app.key(0, "cmd")
            app.text("Mono proof")
            app.key(36)
            saved("rename-enter-persists", lambda p: p["versions"][1]["name"] == "Mono proof")
            context("Mono proof")
            app.click_text("Rename", exact=False)
            app.key(0, "cmd")
            app.text("Discard this name")
            app.key(53)
            app.expect_absent("escape-cancels-rename", "Rename Version")
            saved("cancel-keeps-version-name", lambda p: p["versions"][1]["name"] == "Mono proof")
            app.click_text("Version 1", exact=True)
            saved("click-restores-original-look", lambda p: p["develop"]["treatment"] == "color")
        context("Mono proof")
        app.click_text("Update with Current Settings", exact=True)
        saved("update-captures-current-look", lambda p: p["versions"][1]["settings"]["treatment"] == "color")
        app.key(6, "cmd")
        saved("undo-restores-version-settings", lambda p: p["versions"][1]["settings"]["treatment"] == "bw")
        context("Mono proof")
        app.click_text("Set as Before", exact=True)
        menu_word("View")
        app.click_text("Settings to After", exact=False)
        saved("set-before-uses-version-look", lambda p: p["develop"]["treatment"] == "bw")
        context("Mono proof")
        app.click_text("Delete", exact=True)
        saved("delete-removes-only-chosen-version", lambda p: len(p["versions"]) == 1 and p["versions"][0]["name"] == "Version 1")
        app.key(6, "cmd")
        saved("undo-restores-deleted-version", lambda p: len(p["versions"]) == 2 and p["versions"][1]["name"] == "Mono proof")
        app.click_text("Auto (", exact=False)
        app.expect("auto-empty-state", "No automatic versions.")
        app.click_text("Named (2)", exact=True)
        app.expect("named-versions-restored", "Version 1", "Mono proof")
        app.shot("light-original-versions-column")
        app.launch(["--dark", "--workspace", "images"], size="960x760")
        app.expect("version-dark-library-reopened", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        versions()
        app.expect("dark-versions-persist", "Version 1", "Mono proof", "Named (2)")
        saved("restart-retains-named-version-settings", lambda p: len(p["versions"]) == 2 and p["versions"][1]["settings"]["treatment"] == "bw")
        app.shot("dark-original-versions-column")
        report["status"] = "passed"
    except Exception as error:
        report["status"] = "failed"
        report["errors"].append(str(error))
        try:
            app.shot("failure")
        except Exception:
            pass
    finally:
        app.stop()
        if previous is None:
            os.environ.pop("POLYMATH_GPUI_IMAGES_DIR", None)
        else:
            os.environ["POLYMATH_GPUI_IMAGES_DIR"] = previous
        report["source_unchanged"] = hashlib.sha256(source.read_bytes()).hexdigest() == digest
        if not report["source_unchanged"]:
            report["status"] = "failed"
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(output / "report.json", flush=True)
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main())
