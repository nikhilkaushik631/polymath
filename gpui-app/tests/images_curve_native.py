#!/usr/bin/env python3
"""Native original point-curve editing, undo, autosave and source preservation."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-curve-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    fixture = output / "Synthetic curve.png"
    pixels = Image.new("RGB", (640, 480))
    pixels.putdata([(x * 255 // 639, y * 255 // 479, 96) for y in range(480) for x in range(640)])
    pixels.save(fixture)
    digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
    private = output / "private-library"
    previous = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def locate(label):
        app.raise_window()
        shot, _ = app.shot("curve-control-" + label)
        boxes = json.loads(app.call("ocr-phrase", str(shot), label))
        boxes = [box for box in boxes if box["x"] > .65]
        assert boxes, "Missing curve control in inspector: " + label
        # Section titles sit left of profile values and substrings such as Highlights.
        return sorted(boxes, key=lambda box: box["x"])[0]

    def press(label):
        box = locate(label)
        b = app.window["bounds"]
        app.event("click", b["X"] + (box["x"] + box["width"] / 2) * b["Width"], b["Y"] + (1 - box["y"] - box["height"] / 2) * b["Height"])

    def saved(label, predicate):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            try:
                state = json.loads((private / "library.json").read_text())
                photo = next(iter(state["catalog"]["photos"].values()))
                curve = photo["develop"]["curve"]["master"]
                if predicate(curve):
                    report["checks"].append({"name": label, "status": "passed", "curve": curve})
                    return curve
            except (FileNotFoundError, json.JSONDecodeError, StopIteration, KeyError):
                pass
            time.sleep(.15)
        raise AssertionError("Private curve did not reach: " + label)

    try:
        app.launch(["--light", "--workspace", "images", str(fixture)])
        app.expect("curve-photo-loaded", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(14)  # E: original Edit inspector.
        app.expect("original-edit-inspector", "Light", "Color")
        press("Light")
        press("Color")
        press("Curve")
        press("RGB")
        box = locate("RGB")
        b = app.window["bounds"]
        # Canvas is 200 logical points high immediately below the original 26-point channel row.
        x = b["X"] + b["Width"] - (48 + 250 / 2) * 1.25
        y = b["Y"] + (1 - box["y"] - box["height"] / 2) * b["Height"] + (13 + 8 + 70) * 1.25
        app.event("click", x, y)
        saved("native-rgb-curve-point-autosaved", lambda curve: len(curve) == 3)
        app.shot("original-curve-point")
        app.key(6, "cmd")
        saved("curve-gesture-is-one-undo-step", lambda curve: len(curve) == 0)
        app.key(6, "cmd+shift")
        saved("curve-redo-restores-point", lambda curve: len(curve) == 3)
        app.shot("original-curve-redone")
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
