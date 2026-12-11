#!/usr/bin/env python3
"""Render all eight Design tools in the real Mac app without global input.

Typed fixture dispatch, actual native WebView readiness and owned-window capture
only. This does not verify clicks, keyboard, file pickers or every option. Existing
capture/AX permissions are used; no permissions or global settings are changed.
"""
from pathlib import Path
import argparse
import json
import io
import re
import os
import signal
import subprocess
import tempfile
import time

from PIL import Image, ImageCms
from utilities_catalogue_smoke import Candidate, check_output, digest, require
from utilities_design_native import records

ROOT = Path(__file__).resolve().parent.parent
HELPERS = ROOT / "artifacts/mobile-shell-native"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    helper, activation = HELPERS / "mobile-native-helper", HELPERS / "activate-owned"
    require(all(p.is_file() and os.access(p, os.X_OK) for p in [binary, helper, activation]), "Existing helpers/candidate required")
    base = ROOT / "artifacts/utilities-design-render"
    base.mkdir(exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=base))
    for name in ["app-data", "tmp"]:
        (out / name).mkdir(mode=0o700)
    endpoint = out / "control.json"
    start = time.monotonic()
    report = {"status": "running", "scope": __doc__, "binarySha256": digest(binary),
              "scriptSha256": digest(Path(__file__)), "checks": [], "captures": [],
              "nativeInputPosted": False}
    proc = None
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError("Render test deadline")))
    signal.alarm(240)
    try:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "HOME": os.environ["HOME"],
               "TMPDIR": str(out / "tmp"), "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1",
               "PDFCRAFT_SYSTEM_FONTS": "0", "POLYMATH_DATA_DIR": str(out / "app-data")}
        proc = subprocess.Popen([str(binary), "--control", str(endpoint)], cwd=out, env=env,
                                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() < start + 30, "Candidate startup")
            time.sleep(.1)
        app = Candidate(proc, endpoint, start + 230)
        registry = app.call("app.utilities.list")["tools"]
        defaults = {t["id"]: {f["key"]: f["default"] for f in t["fields"]} for t in registry}
        app.call("app.workspace", {"workspace": "utilities"})
        app.call("app.window.show")
        # Workspace activation returns before AppKit necessarily publishes the
        # new window title. Retry only that explicit startup observation; do not
        # weaken ownership or foreground guards for an unrelated failure.
        for attempt in range(3):
            time.sleep(.4)
            resized = subprocess.run([str(activation), str(proc.pid), "Polymath — Utilities", "--size", "1280", "900"],
                                     capture_output=True, text=True, timeout=10)
            report["resize"] = json.loads(resized.stdout)
            report.setdefault("resizeAttempts", []).append(report["resize"])
            if resized.returncode == 0 and report["resize"]["status"] == "ready":
                break
            require(report["resize"].get("reason") == "Expected one exact owned window title"
                    and not report["resize"].get("ownedWindowTitles"), "Owned viewport resize")
        require(resized.returncode == 0 and report["resize"]["status"] == "ready", "Owned viewport resize")
        for dark in [False, True]:
            app.call("app.theme", {"dark": dark})
            for tool, fixture in records().items():
                key = tool + ("-dark" if dark else "-light")
                report["activeCase"] = key
                state = app.run(tool, fixture["case"]["input"], fixture["parameters"], defaults, app.deadline)
                check_output(fixture, state, lambda *_: require(False, "Unexpected roundtrip"))
                until = time.monotonic() + 15
                while True:
                    state = app.call("app.utilities.inspect")
                    native = app.call("app.utilities.preview.inspect")
                    preview = state.get("design_preview") or {}
                    ready = preview.get("visible") and (tool == "palette-generator" or
                        (native.get("native", {}).get("ready") and native["native"].get("visible")))
                    report["lastPreviewObservation"] = {"id": key, "design": preview, "native": native}
                    if ready:
                        break
                    if time.monotonic() >= until:
                        failure_shot = out / (key + "-readiness-failure.png")
                        subprocess.run([str(helper), str(proc.pid), "capture-window", str(failure_shot), "Polymath — Utilities"],
                                       capture_output=True, text=True, timeout=20)
                    require(time.monotonic() < until, "Design preview readiness: " + key)
                    time.sleep(.1)
                time.sleep(.3)
                shot = out / (key + ".png")
                capture = subprocess.run([str(helper), str(proc.pid), "capture-window", str(shot), "Polymath — Utilities"],
                                         capture_output=True, text=True, timeout=20)
                require(capture.returncode == 0 and shot.is_file(), "Own-window capture: " + key)
                item = {"id": key, "status": "passed", "outputMatches": True, "nativePreview": native}
                if tool == "css-blob-generator":
                    # Compare the displayed extent to the exact validated CSS
                    # dimensions, after normalizing the capture's embedded ICC
                    # profile. macOS captures use the display profile, not sRGB.
                    css = state["output"]
                    expected_width = float(re.search(r"width: ([0-9.]+)px", css)[1])
                    expected_height = float(re.search(r"height: ([0-9.]+)px", css)[1])
                    color = re.search(r"background: #([0-9a-f]{6})", css)[1]
                    expected_rgb = tuple(int(color[i:i+2], 16) for i in (0, 2, 4))
                    # Navigation completion may precede the first compositor frame.
                    # Wait for actual pixels, preserving every blank observation.
                    paint_until = time.monotonic() + 8
                    attempt = 0
                    while True:
                        with Image.open(shot) as im:
                            rgb = ImageCms.profileToProfile(im,
                                ImageCms.ImageCmsProfile(io.BytesIO(im.info["icc_profile"])),
                                ImageCms.createProfile("sRGB"), outputMode="RGB") if im.info.get("icc_profile") else im.convert("RGB")
                            mask = Image.new("1", rgb.size)
                            mask.putdata([all(abs(c - e) <= 2 for c, e in zip(pixel, expected_rgb))
                                          for pixel in rgb.get_flattened_data()])
                            box = mask.getbbox()
                        report.setdefault("paintObservations", []).append({"id": key,
                            "path": str(shot.relative_to(out)), "sha256": digest(shot),
                            "blobPixelBounds": box})
                        if box is not None:
                            break
                        require(time.monotonic() < paint_until, "Blob did not paint within eight seconds")
                        time.sleep(.2)
                        attempt += 1
                        shot = out / (key + "-paint-" + str(attempt) + ".png")
                        capture = subprocess.run([str(helper), str(proc.pid), "capture-window", str(shot), "Polymath — Utilities"],
                                                 capture_output=True, text=True, timeout=20)
                        require(capture.returncode == 0 and shot.is_file(), "Own-window paint capture: " + key)
                    width, height = box[2] - box[0], box[3] - box[1]
                    require(min(width, height) >= 40 and abs(width / height - expected_width / expected_height) <= .03, "Whole blob aspect ratio")
                    item["blobPixelBounds"] = box
                report["captures"].append({"path": str(shot.relative_to(out)), "sha256": digest(shot), "review": "pending"})
                report["checks"].append(item)
                app.call("app.utilities.reset", {"id": tool})
                until = time.monotonic() + 5
                while app.call("app.utilities.preview.inspect").get("native", {}).get("visible"):
                    require(time.monotonic() < until, "Reset hides native preview")
                    time.sleep(.1)
                require(sum(p.stat().st_size for p in out.rglob("*") if p.is_file()) < 80 * 1024**2, "Capture artifact budget")
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
    finally:
        signal.alarm(0)
        if proc is not None and proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill(); proc.wait(timeout=2)
        endpoint.unlink(missing_ok=True)
        report["seconds"] = round(time.monotonic() - start, 2)
        (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(out / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
