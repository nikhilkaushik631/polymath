#!/usr/bin/env python3
"""Native Before/After layouts and original-source preservation, synthetic files only."""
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
    output = checkout / "gpui-app/artifacts" / time.strftime("images-compare-native-%Y%m%d-%H%M%S")
    output.mkdir()
    binary = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else checkout / "gpui-app/artifacts/native-test-app/Polymath GPUI QA.app/Contents/MacOS/polymath-gpui"
    helper = output / "helper"
    (output / "helper.swift").write_text(native_helper_source())
    subprocess.run(["/usr/bin/swiftc", "-O", str(output / "helper.swift"), "-o", str(helper)], check=True, capture_output=True)
    fixture = output / "Synthetic comparison.png"
    Image.new("RGB", (640, 480), (48, 96, 144)).save(fixture)
    digest = hashlib.sha256(fixture.read_bytes()).hexdigest()
    private = output / "private-library"
    previous = os.environ.get("POLYMATH_GPUI_IMAGES_DIR")
    os.environ["POLYMATH_GPUI_IMAGES_DIR"] = str(private)
    report = {"synthetic_only": True, "checks": [], "processes": [], "errors": []}
    app = Native(binary, helper, output, report)

    def pixels(label, blue=True, gray=True):
        deadline = time.monotonic() + 20
        while time.monotonic() < deadline:
            shot, _ = app.shot(label)
            raster = Image.open(shot).convert("RGB")
            w, h = raster.size
            stage = raster.crop((int(w * .02), int(h * .18), int(w * .70), int(h * .70)))
            counts = {"blue": 0, "gray": 0}
            for r, g, b in stage.getdata():
                if b > r + 40 and g > r + 15:
                    counts["blue"] += 1
                if max(r, g, b) - min(r, g, b) < 4 and 60 < r < 120:
                    counts["gray"] += 1
            if (counts["blue"] > 5000 if blue else counts["blue"] < 2000) and (counts["gray"] > 5000 if gray else counts["gray"] < 2000):
                report["checks"].append({"name": label, "status": "passed", "pixels": counts, "screenshot": str(shot)})
                return
            time.sleep(.2)
        raise AssertionError(f"{label}: expected blue={blue}, gray={gray}; {counts}")

    try:
        app.launch(["--light", "--workspace", "images", str(fixture)])
        app.expect("compare-photo-loaded", "1 photo")
        app.click_window(app.window["bounds"]["Width"] * .4, app.window["bounds"]["Height"] * .4)
        app.key(14)
        app.click_text("B&W", exact=True)
        pixels("edited-after-is-monochrome", blue=False)
        app.key(16)
        pixels("original-y-side-by-side")
        app.key(16, "shift")
        pixels("original-shift-y-split")
        app.key(16, "alt")
        pixels("original-option-y-top-bottom")
        app.key(16, "alt+shift")
        pixels("original-option-shift-y-split-top-bottom")
        app.key(42)
        pixels("original-backslash", gray=False)
        app.key(42)
        pixels("original-backslash-restores-after", blue=False)
        deadline = time.monotonic() + 12
        while time.monotonic() < deadline:
            try:
                state = json.loads((private / "library.json").read_text())
                photo = next(iter(state["catalog"]["photos"].values()))
                if photo["develop"]["treatment"] == "bw":
                    break
            except (FileNotFoundError, KeyError, json.JSONDecodeError):
                pass
            time.sleep(.15)
        # View switching must not replace the retained edited settings.
        assert photo["develop"]["treatment"] == "bw"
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
