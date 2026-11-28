#!/usr/bin/env python3
"""Opt-in native Images catalog retention test; uses synthetic photos/private catalog only."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-workspace-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    first, second = output / "First blue photo.png", output / "Second orange photo.png"
    Image.new("RGB", (640, 480), (48, 96, 144)).save(first)
    Image.new("RGB", (640, 480), (144, 96, 48)).save(second)
    hashes = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in [first, second]}
    private_library = output / "private-library"
    previous_override = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private_library)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def phrase(text):
        app.raise_window()
        shot, _ = app.shot("phrase-locate")
        boxes = json.loads(app.call("ocr-phrase", str(shot), text))
        assert boxes, f"Missing phrase: {text}"
        box = sorted(boxes, key=lambda box: -box["y"])[0]
        bounds = app.window["bounds"]
        app.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"], bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])

    def save(name):
        phrase("File")
        app.click_text("Save adjustments", exact=True)
        app.expect(name, "Adjustments saved locally")
        return json.loads((private_library / "library.json").read_text())

    def photo(snapshot, filename):
        return next(photo for photo in snapshot["catalog"]["photos"].values() if photo["file_name"] == filename)

    try:
        app.launch(["--light", "--workspace", "images", str(first)])
        app.expect("first-open", "1 photo")
        # Original E shortcut after focusing the displayed photo.
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(14)
        app.expect("first-inspector", "Exposure", "Contrast")
        app.click_text("B&W", exact=True)
        first_save = save("first-adjustment-saved")
        first_develop = photo(first_save, first.name)["develop"]

        app.click_text("Import", exact=True)
        time.sleep(.5)
        app.key(5, "cmd+shift")
        time.sleep(.3)
        app.text(str(second)); app.key(36)
        time.sleep(.5); app.key(36)
        app.expect("second-import-keeps-first", "2 photos")
        combined = save("combined-library-saved")
        assert len(combined["catalog"]["photos"]) == 2
        assert photo(combined, first.name)["develop"] == first_develop
        report["checks"].append({"name": "multi-photo-import-preserves-first-adjustment", "status": "passed"})

        app.launch(["--dark", "--workspace", "images"])
        app.expect("library-reopened", "2 photos")
        reopened = save("reopened-library-saved")
        assert len(reopened["catalog"]["photos"]) == 2
        assert photo(reopened, first.name)["develop"] == first_develop
        report["checks"].append({"name": "private-catalog-reopen-preserves-all-photos-and-edits", "status": "passed"})

        app.launch(["--light", "--workspace", "images", str(first)])
        app.expect("existing-photo-opens-without-duplicate", "2 photos")
        saved = save("existing-photo-saved")
        assert len(saved["catalog"]["photos"]) == 2
        assert photo(saved, first.name)["develop"] == first_develop
        report["checks"].append({"name": "open-existing-photo-reuses-catalog-entry", "status": "passed"})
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
        if previous_override is None:
            os.environ.pop("POLYMATH_GPUI_IMAGES_DIR", None)
        else:
            os.environ["POLYMATH_GPUI_IMAGES_DIR"] = previous_override
        report["fixtures_unchanged"] = all(hashlib.sha256(Path(path).read_bytes()).hexdigest() == digest for path, digest in hashes.items())
        if not report["fixtures_unchanged"]:
            report["status"] = "failed"
        (output / "report.json").write_text(json.dumps(report, indent=2))
        print(output / "report.json", flush=True)


if __name__ == "__main__":
    main()
