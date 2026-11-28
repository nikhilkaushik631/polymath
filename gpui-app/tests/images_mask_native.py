#!/usr/bin/env python3
"""Native original masking controls; synthetic source and isolated catalog only."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
from PIL import Image
from parity_native import Native, native_helper_source


def main():
    checkout = Path(__file__).resolve().parents[2]
    output = checkout / "gpui-app/artifacts" / time.strftime("images-mask-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    fixture = output / "Synthetic mask.png"
    Image.new("RGB", (640, 480), (48, 96, 144)).save(fixture)
    digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
    private = output / "private-library"
    previous = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def saved(label, predicate):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            try:
                state = json.loads((private / "library.json").read_text())
                masks = next(iter(state["catalog"]["photos"].values()))["develop"]["masks"]
                if predicate(masks):
                    report["checks"].append({"name": label, "status": "passed"})
                    return masks
            except (FileNotFoundError, KeyError, StopIteration, json.JSONDecodeError):
                pass
            time.sleep(.15)
        raise AssertionError("Private masks did not reach: " + label)

    def locate(label, scroll=False):
        for _ in range(12 if scroll else 1):
            app.raise_window()
            shot, _ = app.shot("mask-find-" + label)
            boxes = [b for b in json.loads(app.call("ocr-phrase", str(shot), label)) if b["x"] > .65]
            if boxes:
                return sorted(boxes, key=lambda b: b["x"])[0]
            if scroll:
                b = app.window["bounds"]
                app.event("scroll", b["X"] + b["Width"] - 180, b["Y"] + b["Height"] * .6, 0, -220)
                time.sleep(.15)
        raise AssertionError("Missing masking control: " + label)

    def press_box(box):
        b = app.window["bounds"]
        app.click_window((box["x"] + box["width"] / 2) * b["Width"], (1 - box["y"] - box["height"] / 2) * b["Height"])

    def strokes(masks):
        return masks[0]["components"][0]["shape"].get("strokes", []) if masks else []

    try:
        app.launch(["--light", "--workspace", "images", str(fixture)])
        app.expect("mask-photo-loaded", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(46)  # M opens original Masking inspector.
        app.expect("original-mask-panel", "Create New Mask", "Brush", "Linear", "Radial")
        press_box(locate("Brush"))
        saved("new-brush-mask-autosaved", lambda masks: len(masks) == 1 and len(strokes(masks)) == 0)
        b = app.window["bounds"]
        app.event("drag", b["X"] + b["Width"] * .28, b["Y"] + b["Height"] * .40, b["X"] + b["Width"] * .45, b["Y"] + b["Height"] * .55)
        saved("native-brush-stroke-autosaved", lambda masks: len(strokes(masks)) == 1 and len(strokes(masks)[0]["points"]) > 1)
        app.shot("original-mask-brush-overlay")
        app.key(6, "cmd")
        saved("brush-stroke-one-step-undo", lambda masks: len(masks) == 1 and len(strokes(masks)) == 0)
        app.key(6, "cmd+shift")
        saved("brush-stroke-redo", lambda masks: len(strokes(masks)) == 1)
        exposure = locate("Exposure", scroll=True)
        shot, _ = app.shot("mask-numeric-exposure")
        # Vision can read the first zero as a lowercase o; both locate the visibly
        # rendered 0.00 control, still constrained to the Exposure row.
        values = []
        for spelling in ("0.00", "o.00"):
            values.extend(json.loads(app.call("ocr-phrase", str(shot), spelling)))
        values = [b for b in values if b["x"] > .7 and abs(b["y"] - exposure["y"]) < .04]
        assert values, "Exposure numeric field is not visible"
        press_box(values[0]); app.key(0, "cmd"); app.text("1.25"); app.key(36)
        saved("mask-local-exposure-exact-entry", lambda masks: abs(masks[0]["adjust"]["exposure"] - 1.25) < .001)
        app.shot("original-mask-local-adjustment")
        app.key(6, "cmd")
        saved("mask-adjustment-undo-retains-stroke", lambda masks: masks[0]["adjust"]["exposure"] == 0 and len(strokes(masks)) == 1)
        app.launch(["--dark", "--workspace", "images", str(fixture)])
        app.expect("mask-dark-reopen", "1 photo")
        saved("mask-stroke-retained-on-reopen", lambda masks: len(strokes(masks)) == 1)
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
        report["fixtures_unchanged"] = hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
        if not report["fixtures_unchanged"]:
            report["status"] = "failed"
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(output / "report.json", flush=True)


if __name__ == "__main__":
    main()
