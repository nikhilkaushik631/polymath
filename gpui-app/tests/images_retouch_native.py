#!/usr/bin/env python3
"""Opt-in original Images retouch/history/autosave checks on one synthetic photo."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-retouch-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    fixture = output / "Synthetic retouch photo.png"
    Image.new("RGB", (640, 480), (48, 96, 144)).save(fixture)
    digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
    library = output / "private-library"
    old_override = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(library)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def saved(label, predicate):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            try:
                snapshot = json.loads((library / "library.json").read_text())
                photo = next(iter(snapshot["catalog"]["photos"].values()))
                if predicate(photo):
                    report["checks"].append({"name": label, "status": "passed", "history": [step["label"] for step in photo["history"]]})
                    return photo
            except (FileNotFoundError, json.JSONDecodeError, StopIteration):
                pass
            time.sleep(.15)
        raise AssertionError(f"Catalog was not automatically saved: {label}")

    def photo_center():
        app.raise_window()
        shot, _ = app.shot("retouch-photo-locate")
        image = Image.open(shot).convert("RGB")
        bounds = app.window["bounds"]
        scale = image.width / bounds["Width"]
        region = (0, int(175 * scale), int((bounds["Width"] - 375) * scale), int((bounds["Height"] - 210) * scale))
        crop = image.crop(region)
        mask = Image.new("1", crop.size)
        mask.putdata([abs(r-g) < 3 and abs(g-b) < 3 and 75 < r < 110 for r, g, b in crop.get_flattened_data()])
        found = mask.getbbox()
        assert found, "No rendered monochrome photo inside the canvas"
        return (bounds["X"] + (region[0] + (found[0] + found[2]) / 2) / scale,
                bounds["Y"] + (region[1] + (found[1] + found[3]) / 2) / scale)

    try:
        app.launch(["--light", "--workspace", "images", str(fixture)])
        app.expect("retouch-open", "1 photo")
        saved("initial-import-autosaved", lambda photo: photo["file_name"] == fixture.name)
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(14)  # E
        app.expect("retouch-edit", "Exposure", "Contrast")
        app.click_text("B&W", exact=True)
        saved("adjustment-autosaved-without-save-command", lambda photo: photo["develop"]["treatment"] == "bw")
        app.key(4)  # H
        app.expect("retouch-remove", "Find Dust Spots", "Content-Aware")
        app.click_text("Clone", exact=True)
        x, y = photo_center()
        app.event("drag", x - 20, y, x + 20, y + 10)
        saved("clone-stroke-autosaved", lambda photo: len(photo["develop"]["spots"]) == 1)
        app.raise_window()
        bounds = app.window["bounds"]
        app.event("scroll", bounds["X"] + bounds["Width"] - 180, bounds["Y"] + bounds["Height"] * .6, 0, -400)
        app.expect("retouch-stroke", "Clone spot 1", "Refresh Source")
        app.click_text("Window", exact=True)
        app.click_text("History", exact=True)
        app.expect("retouch-history", "History", "Treatment", "Remove")
        app.click_text("Treatment", exact=False)  # Vision may include the adjacent clock icon.
        saved("history-restore-autosaved", lambda photo: len(photo["develop"]["spots"]) == 0)
        app.key(6, "cmd")  # Undo the history restoration.
        saved("history-restore-undo-preserves-stroke", lambda photo: len(photo["develop"]["spots"]) == 1)
        app.shot("retouch-undo-history")
        app.launch(["--dark", "--workspace", "images", str(fixture)])
        app.expect("retouch-reopened", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(4)
        app.raise_window()
        bounds = app.window["bounds"]
        app.event("scroll", bounds["X"] + bounds["Width"] - 180, bounds["Y"] + bounds["Height"] * .6, 0, -400)
        app.expect("retouch-reopened-stroke", "Clone spot 1", "Threshold")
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
        if old_override is None:
            os.environ.pop("POLYMATH_GPUI_IMAGES_DIR", None)
        else:
            os.environ["POLYMATH_GPUI_IMAGES_DIR"] = old_override
        report["fixtures_unchanged"] = hashlib.sha256(fixture.read_bytes()).hexdigest() == digest
        if not report["fixtures_unchanged"]:
            report["status"] = "failed"
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(output / "report.json", flush=True)


if __name__ == "__main__":
    main()
