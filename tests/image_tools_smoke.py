#!/usr/bin/env python3
"""Exercise the owned Mac candidate's real image queue/export worker.

Uses generated fixtures and an independently installed Pillow decoder. No OS
input, user files, network services or dependency installation. This is not a
file-picker, keyboard, Android or signed-package acceptance test.
"""
from pathlib import Path
import argparse
import io
import json
import os
import signal
import subprocess
import tempfile
import time
import zipfile

from PIL import Image
from image_tools_fixtures import generate, ORIENTED, pixels, png, COLORS
from utilities_catalogue_smoke import Candidate, CheckFailure, digest, require

ROOT = Path(__file__).resolve().parent.parent
IDS = {
    "image-convert", "batch-convert", "jpg-to-png", "jpg-to-webp", "png-to-jpg",
    "png-to-webp", "webp-to-jpg", "webp-to-png", "bmp-to-png", "avif-to-jpg",
    "avif-to-png", "image-resize", "batch-resize", "image-crop", "batch-crop",
    "image-rotate", "batch-rotate", "image-flip", "image-watermark",
    "image-metadata", "image-dimensions", "remove-metadata",
    "grayscale-image", "invert-image", "threshold-image", "posterize-image", "solarize-image",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--capture", action="store_true")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    base = ROOT / "artifacts/image-tools-native"
    base.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix="run-", dir=base))
    out.chmod(0o700)
    fixtures = out / "fixtures"
    manifest = generate(fixtures, with_pillow=True)
    large = fixtures / "watermark.png"
    large.write_bytes(png(256, 128, bytes([40, 70, 100, 255]) * (256 * 128)))
    effect_path = ROOT / "docs/testing/image-effects-fixtures.json"
    effect_fixtures = json.loads(effect_path.read_text())
    (fixtures / "effects.png").write_bytes(png(*effect_fixtures["size"],
        bytes(channel for pixel in effect_fixtures["source"] for channel in pixel)))
    original_hashes = {str(p.relative_to(fixtures)): digest(p) for p in fixtures.rglob("*") if p.is_file()}
    for name in ["app-data", "tmp", "outputs"]:
        (out / name).mkdir(mode=0o700)
    endpoint = out / "control.json"
    started = time.monotonic()
    report = {"status": "running", "scope": __doc__, "binarySha256": digest(binary),
              "scriptSha256": digest(Path(__file__)), "fixtureGenerator": manifest["generator_sha256"], "effectFixturesSha256": digest(effect_path),
              "pillow": Image.__version__, "cases": [], "captures": []}
    proc = None
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError("Bounded test deadline")))
    signal.alarm(240)
    try:
        env = {"PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "TMPDIR": str(out / "tmp"),
               "LANG": "en_US.UTF-8", "POLYMATH_NO_PREFS": "1", "PDFCRAFT_SYSTEM_FONTS": "0",
               "POLYMATH_DATA_DIR": str(out / "app-data")}
        if "HOME" in os.environ:
            env["HOME"] = os.environ["HOME"]
        proc = subprocess.Popen([str(binary), "--control", str(endpoint)], cwd=out, env=env,
                                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        candidate = Candidate(proc, endpoint, started + 230)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() < started + 30, "Candidate startup")
            time.sleep(.1)
        candidate.record()
        tools = candidate.call("app.image_tools.list")["tools"]
        require({tool["id"] for tool in tools} == IDS and len(tools) == 27, "Exact image task registry")

        def wait():
            until = time.monotonic() + 20
            while True:
                state = candidate.call("app.image_tools.inspect")["state"]
                if not state["busy"]:
                    return state
                require(time.monotonic() < until, "Image task deadline")
                time.sleep(.04)

        def prepare(tool, names, options=None):
            candidate.call("app.image_tools.clear")
            candidate.call("app.image_tools.open", {"id": tool})
            candidate.call("app.image_tools.configure", {
                "width": 3, "height": 2, "x": 0, "y": 0, "fit": True,
                "percent_mode": False, "percent": 100, "convert_resize": False,
                "straighten": False, "degrees": 0, "rotation": 0, "rotate_flip": 0,
                "vertical": False, "crop_ratio": 0, "ratio_width": 1, "ratio_height": 1,
                "watermark": "Polymath", "watermark_size": 12, "watermark_margin": 4,
                "watermark_position": 4, "watermark_color": [255, 255, 255, 255],
                "threshold_cutoff": 128, "solarize_cutoff": 128, "posterize_levels": 4,
                "quality": 95, "webp_lossless": True, "jpeg_background": [255, 255, 255], "archive": False,
                **(options or {}),
            })
            candidate.call("app.image_tools.add", {"paths": [str(fixtures / name) for name in names]})

        def exported(tool, names, suffix="png", options=None, preview=False):
            prepare(tool, names, options)
            case_dir = out / "outputs" / f"{len(report['cases']):03}-{tool}"
            case_dir.mkdir()
            archive = bool(options and options.get("archive"))
            target = case_dir / ("result.zip" if archive else f"result.{suffix}") if len(names) == 1 or archive else case_dir
            if preview:
                candidate.call("app.image_tools.preview")
                state = wait()
                require(state["preview"] and not state.get("notice"), "Preview generation")
            candidate.call("app.image_tools.export", {"path": str(target)})
            state = wait()
            require(not state.get("notice") and all(row.get("output") and row["status"].startswith("Saved") for row in state["queue"]), "Image export completed")
            files = sorted(case_dir.iterdir())
            require(len(files) == (1 if archive else len(names)), "Published file count")
            return files

        def image_check(path, size=None, expected=None, fmt=None, tolerance=2):
            with Image.open(path) as result:
                result.load()
                if fmt:
                    require(result.format == fmt, "Actual output format")
                if size:
                    require(result.size == tuple(size), "Output dimensions")
                rgba = result.convert("RGBA").tobytes()
                if expected is not None:
                    require(len(rgba) == len(expected) and all(abs(a - b) <= tolerance for a, b in zip(rgba, expected)), "Output pixel geometry")
                return rgba

        for tool in sorted(IDS):
            report["activeCase"] = tool
            source, suffix, options, size = "pattern.png", "png", {"format": "png"}, (3, 2)
            if "-to-" in tool:
                src, dst = tool.split("-to-")
                source = {"jpg": "codec-atlas.jpg", "webp": "codec-atlas.webp", "avif": "codec-atlas.avif", "bmp": "bmp-bottom-up.bmp", "png": "pattern.png"}[src]
                suffix, options = dst, {"format": dst}
                size = (48, 32) if src in {"jpg", "webp", "avif"} else (3, 2)
            if tool in {"image-resize", "batch-resize"}:
                options.update(width=6, height=4)
                size = (6, 4)
            if tool == "image-crop":
                options.update(x=1, width=2, height=2)
                size = (2, 2)
            if tool == "batch-crop":
                size = (2, 2)
            if tool in {"image-rotate", "batch-rotate"}:
                size = (2, 3)
            if tool == "image-watermark":
                source, size = "watermark.png", (256, 128)
            if tool in {"image-metadata", "image-dimensions", "remove-metadata"}:
                source, size = "metadata.png", (2, 3)
                if tool != "remove-metadata":
                    suffix = "json"
            names = [source, "same-b/photo.png"] if tool.startswith("batch-") else [source]
            files = exported(tool, names, suffix, options, preview=True)
            if suffix == "json":
                value = json.loads(files[0].read_text())
                require((value["oriented_width"], value["oriented_height"]) == size, "Report orientation")
                require(value["aspect_ratio"] == "2:3", "Report aspect ratio")
                if tool == "image-metadata":
                    require("PolymathFixture" in json.dumps(value["details"]), "Actual camera metadata")
            else:
                for index, file in enumerate(files):
                    # Batch filenames sort by source stem: pattern precedes photo.
                    actual_size = size if index == 0 else {"batch-convert": (2, 3), "batch-resize": (2, 4), "batch-crop": (2, 2), "batch-rotate": (3, 2)}[tool]
                    image_check(file, actual_size, fmt={"png": "PNG", "jpg": "JPEG", "webp": "WEBP"}[suffix])
                if "-to-" in tool:
                    with Image.open(files[0]) as converted:
                        rgb = converted.convert("RGB")
                        cell_size = 16 if source.startswith("codec-atlas") else 1
                        tolerance = 35 if suffix == "jpg" or source.endswith(("jpg", "avif")) else 2
                        for y, row in enumerate(ORIENTED[1]):
                            for x, cell in enumerate(row):
                                actual = rgb.getpixel((x * cell_size + cell_size // 2, y * cell_size + cell_size // 2))
                                require(all(abs(a - b) <= tolerance for a, b in zip(actual, COLORS[cell][:3])), "Conversion preserves source colors")
                if tool == "image-crop":
                    image_check(files[0], expected=pixels(["BC", "EF"]))
                if tool in {"image-rotate", "batch-rotate"}:
                    image_check(files[0], expected=pixels(ORIENTED[6]))
                if tool == "image-flip":
                    image_check(files[0], expected=pixels(ORIENTED[2]))
                if tool == "image-watermark":
                    rgba = image_check(files[0])
                    changed = [i // 4 for i in range(0, len(rgba), 4)
                               if any(abs(rgba[i + c] - value) > 16 for c, value in enumerate([40, 70, 100]))]
                    require(len(changed) > 10 and all(i % 256 > 128 and i // 256 > 64 for i in changed),
                            "Visible watermark remains in chosen bottom-right position")
                    require(all(rgba[i] == 255 for i in range(3, len(rgba), 4)), "Watermark preserves opaque source alpha")
                if tool == "remove-metadata":
                    with Image.open(files[0]) as im:
                        require(not im.getexif() and not im.info.get("xmp") and "Comment" not in im.info, "Metadata removed")
            report["cases"].append({"id": tool, "status": "passed", "outputs": [{"path": str(p.relative_to(out)), "sha256": digest(p)} for p in files]})

        for index, fixture in enumerate(effect_fixtures["cases"]):
            report["activeCase"] = f"effect-pixels-{index}-{fixture['id']}"
            files = exported(fixture["id"], ["effects.png"],
                             options={"format": "png", **fixture["options"]}, preview=True)
            expected = bytes(channel for pixel in fixture["expected"] for channel in pixel)
            image_check(files[0], effect_fixtures["size"], expected, fmt="PNG", tolerance=0)
            report["cases"].append({"id": report["activeCase"], "status": "passed",
                                    "options": fixture["options"], "allRgbaBytesExact": True})

        # Each invalid multi-field update must fail without replacing the valid
        # threshold draft. A subsequent real export proves rollback, not merely
        # an error string from the protocol.
        invalid_options = [{"posterize_levels": 1}, {"posterize_levels": 257},
                           {"threshold_cutoff": -1}, {"solarize_cutoff": 256}]
        for index, invalid in enumerate(invalid_options):
            prepare("threshold-image", ["effects.png"], {"format": "png", "threshold_cutoff": 128})
            rejected = False
            try:
                candidate.call("app.image_tools.configure", {"format": "jpeg", **invalid})
            except CheckFailure as error:
                require(str(error) == "Candidate rejected control request", "Expected validation refusal")
                rejected = True
            require(rejected, "Invalid effect option accepted")
            target = out / "outputs" / f"atomic-effects-{index}.png"
            candidate.call("app.image_tools.export", {"path": str(target)})
            state = wait()
            require(state["queue"][0].get("output"), "Valid draft survives rejected effect configuration")
            expected = bytes(c for pixel in effect_fixtures["cases"][2]["expected"] for c in pixel)
            image_check(target, effect_fixtures["size"], expected, fmt="PNG", tolerance=0)
            report["cases"].append({"id": f"reject-effect-config-{index}", "status": "passed"})

        for n, rows in ORIENTED.items():
            report["activeCase"] = f"orientation-{n}"
            files = exported("image-convert", [f"orientation-{n}.png"], options={"format": "png"})
            image_check(files[0], (len(rows[0]), len(rows)), pixels(rows))
            report["cases"].append({"id": f"orientation-{n}", "status": "passed"})
        report["activeCase"] = "bmp-top-down"
        files = exported("bmp-to-png", ["bmp-top-down.bmp"], options={"format": "png"})
        image_check(files[0], (3, 2), pixels(ORIENTED[1]))
        report["cases"].append({"id": "bmp-top-down", "status": "passed"})
        files = exported("image-resize", ["pattern.png"], options={"format": "png", "percent_mode": True, "percent": 200})
        image_check(files[0], (6, 4))
        report["cases"].append({"id": "resize-percent", "status": "passed"})
        files = exported("batch-convert", ["same-a/photo.png", "same-b/photo.png"], options={"format": "png", "archive": True})
        with zipfile.ZipFile(files[0]) as archive:
            require(len(archive.namelist()) == 2 and len(set(archive.namelist())) == 2, "ZIP unique names")
            for name in archive.namelist():
                with Image.open(io.BytesIO(archive.read(name))) as image:
                    require(image.format == "PNG" and image.size in {(3, 2), (2, 3)}, "ZIP reopen")
        report["cases"].append({"id": "batch-zip-collision", "status": "passed"})
        report["activeCase"] = "alpha-resample"
        files = exported("image-resize", ["alpha-edge.png"], options={"format": "png", "width": 1, "height": 1, "fit": False})
        image_check(files[0], (1, 1), bytes([255, 0, 0, 64]))
        report["cases"].append({"id": "alpha-resample", "status": "passed"})
        for fmt, suffix in [("avif", "avif"), ("webp", "webp")]:
            report["activeCase"] = f"lossy-{fmt}"
            files = exported("image-convert", ["codec-atlas.webp"], suffix=suffix,
                             options={"format": fmt, "quality": 65, "webp_lossless": False}, preview=True)
            image_check(files[0], (48, 32), fmt=fmt.upper())
            report["cases"].append({"id": f"lossy-{fmt}", "status": "passed"})
        report["activeCase"] = "destination-collision"
        files = exported("image-convert", ["pattern.png"], options={"format": "png"})
        before = digest(files[0])
        candidate.call("app.image_tools.export", {"path": str(files[0])})
        state = wait()
        require(digest(files[0]) == before and not state["queue"][0]["status"].startswith("Saved"), "Existing destination preserved")
        report["cases"].append({"id": "destination-collision", "status": "passed"})
        report["activeCase"] = "partial-batch"
        prepare("batch-convert", ["pattern.png", "truncated.png", "same-b/photo.png"], {"format": "png"})
        target = out / "outputs/partial-batch"
        target.mkdir()
        candidate.call("app.image_tools.export", {"path": str(target)})
        state = wait()
        require([bool(row["output"]) for row in state["queue"]] == [True, False, True], "Partial batch keeps valid outputs")
        require(len(list(target.iterdir())) == 2, "Partial batch contains no staging files")
        report["cases"].append({"id": "partial-batch", "status": "passed"})
        for source in ["truncated.png", "oversized-header.png", "wrong-extension.jpg"]:
            report["activeCase"] = f"reject-{source}"
            prepare("jpg-to-png" if source.endswith("jpg") else "image-convert", [source], {"format": "png"})
            target = out / "outputs" / f"reject-{source}.png"
            candidate.call("app.image_tools.export", {"path": str(target)})
            state = wait()
            require(not target.exists() and not state["queue"][0].get("output"), "Invalid image refusal")
            report["cases"].append({"id": f"reject-{source}", "status": "passed"})
        require(all(digest(fixtures / name) == sha for name, sha in original_hashes.items()), "All sources unchanged")
        require(sum(p.stat().st_size for p in out.rglob("*") if p.is_file()) < 30 * 1024 * 1024, "Artifact budget")
        if args.capture:
            candidate.call("app.image_tools.clear")
            candidate.call("app.image_tools.browse")
            candidate.call("app.theme", {"dark": False})
            candidate.call("app.window.show")
            target = out / "image-tools-library-light.png"
            candidate.call("ui.screenshot", {"path": str(target)})
            require(target.exists(), "Own-frame capture")
            report["captures"].append({"path": str(target.relative_to(out)), "sha256": digest(target), "review": "pending"})
        report.update(status="passed", registryCount=len(tools), sourcesUnchanged=True)
    except Exception as error:
        report.update(status="failed", error=f"{type(error).__name__}: {error}")
    finally:
        signal.alarm(0)
        if proc is not None and proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=2)
        endpoint.unlink(missing_ok=True)
        report["seconds"] = round(time.monotonic() - started, 2)
        (out / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(out / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
