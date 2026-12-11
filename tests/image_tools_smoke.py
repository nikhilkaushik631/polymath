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
    "blur-image", "edge-detection", "emboss-image", "pixel-art-maker", "sharpen-image",
    "sepia-filter", "duotone-generator", "colorize-image", "gamma-correction", "hue-shift",
    "vignette-effect", "film-grain", "photo-to-sketch", "halftone-generator",
}
CONVERSIONS = {
    "jpg-to-png": ("jpg", "png"), "jpg-to-webp": ("jpg", "webp"),
    "png-to-jpg": ("png", "jpg"), "png-to-webp": ("png", "webp"),
    "webp-to-jpg": ("webp", "jpg"), "webp-to-png": ("webp", "png"),
    "bmp-to-png": ("bmp", "png"), "avif-to-jpg": ("avif", "jpg"),
    "avif-to-png": ("avif", "png"),
}
# Corpus operation names are mathematical contracts, not necessarily UI IDs.
# Map every operation/parameter explicitly; never infer routing from '-to-'.
CORPUS_OPERATIONS = {
    "blur-image": ("blur-image", {"radius": "blur_radius"}),
    "edge-detection": ("edge-detection", {}),
    "emboss-image": ("emboss-image", {}),
    "pixel-art-maker": ("pixel-art-maker", {"block_size": "pixel_block_size"}),
    "sharpen-image": ("sharpen-image", {}),
    "grayscale-image": ("grayscale-image", {}),
    "invert-image": ("invert-image", {}),
    "threshold-image": ("threshold-image", {"cutoff": "threshold_cutoff"}),
    "posterize-image": ("posterize-image", {"levels": "posterize_levels"}),
    "solarize-image": ("solarize-image", {"cutoff": "solarize_cutoff"}),
    "sepia-image": ("sepia-filter", {}),
    "duotone-image": ("duotone-generator", {"shadows": "shadow_color", "highlights": "highlight_color"}),
    "colorize-image": ("colorize-image", {"color": "tint_color"}),
    "gamma-correction": ("gamma-correction", {"hundredths": "gamma_hundredths"}),
    "hue-shift-image": ("hue-shift", {"degrees": "hue_degrees"}),
    "vignette-image": ("vignette-effect", {"size": "vignette_size"}),
    "film-grain-image": ("film-grain", {"amount": "grain_amount", "seed": "grain_seed"}),
    "pencil-sketch-image": ("photo-to-sketch", {"line_strength": "sketch_strength"}),
    "halftone-image": ("halftone-generator", {"dot_size": "halftone_size"}),
}
CORPUS_COUNTS = {"spatial": 52, "tonal": 54}
MAX_ARTIFACT_BYTES = 30 * 1024 * 1024
MAX_CORPUS_PIXELS = 4096


def corpus_options(fixture):
    operation = fixture["operation"]
    require(operation in CORPUS_OPERATIONS, "Known corpus operation")
    tool, fields = CORPUS_OPERATIONS[operation]
    parameters = fixture["parameters"]
    require(isinstance(parameters, dict) and parameters.keys() <= fields.keys(),
            "All corpus parameters have explicit configuration mappings")
    require(type(fixture["strength"]) is int and 0 <= fixture["strength"] <= 100,
            "Bounded corpus strength")
    return tool, {"format": "png", "effect_strength": fixture["strength"],
                  **{fields[key]: value for key, value in parameters.items()}}


def load_corpora(fixtures):
    """Stage tiny original source PNGs; do not derive expected output from app."""
    corpora = {}
    for name, count in CORPUS_COUNTS.items():
        path = ROOT / "docs/testing" / f"image-{name}-fixtures.json"
        require(path.stat().st_size < 2 * 1024 * 1024, "Corpus JSON budget")
        corpus = json.loads(path.read_text())
        require(len(corpus["cases"]) == count, "Exact independent corpus count")
        require(0 < len(corpus["sources"]) <= 32, "Bounded corpus source count")
        require(len({case["case"] for case in corpus["cases"]}) == count, "Unique corpus cases")
        source_files = {}
        for index, (source_name, source) in enumerate(corpus["sources"].items()):
            width, height = source["width"], source["height"]
            require(type(width) is int and type(height) is int and 1 <= width <= 128
                    and 1 <= height <= 128 and width * height <= MAX_CORPUS_PIXELS,
                    "Bounded synthetic corpus dimensions")
            require(len(source["pixels"]) == width * height and all(
                len(pixel) == 4 and all(type(c) is int and 0 <= c <= 255 for c in pixel)
                for pixel in source["pixels"]), "Valid synthetic source RGBA")
            rgba = bytes(c for pixel in source["pixels"] for c in pixel)
            filename = f"{name}-source-{index:02}.png"
            target = fixtures / filename
            target.write_bytes(png(width, height, rgba))
            with Image.open(target) as decoded:
                require(decoded.format == "PNG" and decoded.size == (width, height)
                        and decoded.convert("RGBA").tobytes() == rgba, "Exact synthetic source reopen")
            source_files[source_name] = filename
        for case in corpus["cases"]:
            require(case["source"] in source_files, "Known corpus source")
            source = corpus["sources"][case["source"]]
            require(len(case["expected"]) == source["width"] * source["height"] and all(
                len(pixel) == 4 and all(type(c) is int and 0 <= c <= 255 for c in pixel)
                for pixel in case["expected"]), "Valid expected corpus RGBA")
            require(type(case["tolerance"]) is int and 0 <= case["tolerance"] <= 1,
                    "Bounded independent corpus tolerance")
            corpus_options(case)
        corpora[name] = {"data": corpus, "path": path, "sources": source_files}
    return corpora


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
    corpora = load_corpora(fixtures)
    original_hashes = {str(p.relative_to(fixtures)): digest(p) for p in fixtures.rglob("*") if p.is_file()}
    for name in ["app-data", "tmp", "outputs"]:
        (out / name).mkdir(mode=0o700)
    endpoint = out / "control.json"
    started = time.monotonic()
    report = {"status": "running", "scope": __doc__, "binarySha256": digest(binary),
              "scriptSha256": digest(Path(__file__)), "fixtureGenerator": manifest["generator_sha256"], "effectFixturesSha256": digest(effect_path),
              "independentCorpora": {name: {"sha256": digest(value["path"]), "cases": len(value["data"]["cases"])} for name, value in corpora.items()},
              "sourceSha256": original_hashes, "artifactLimitBytes": MAX_ARTIFACT_BYTES,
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
        require({tool["id"] for tool in tools} == IDS and len(tools) == 41, "Exact image task registry")

        def budget():
            total = sum(p.stat().st_size for p in out.rglob("*") if p.is_file())
            require(total < MAX_ARTIFACT_BYTES, "Artifact budget")
            return total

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
                "blur_radius": 6, "pixel_block_size": 12, "effect_strength": 100,
                "gamma_hundredths": 100, "hue_degrees": 90, "vignette_size": 60,
                "grain_amount": 25, "grain_seed": 1, "sketch_strength": 5, "halftone_size": 10,
                "shadow_color": [17, 17, 17], "highlight_color": [255, 216, 77],
                "tint_color": [40, 117, 138],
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
            budget()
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
            if tool in CONVERSIONS:
                src, dst = CONVERSIONS[tool]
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
                if tool in CONVERSIONS:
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

        for corpus_name, entry in corpora.items():
            corpus = entry["data"]
            for fixture in corpus["cases"]:
                case_id = f"{corpus_name}-pixels-{fixture['case']}"
                report["activeCase"] = case_id
                source = corpus["sources"][fixture["source"]]
                filename = entry["sources"][fixture["source"]]
                source_path = fixtures / filename
                before = digest(source_path)
                require(before == original_hashes[filename], "Corpus source unchanged before execution")
                tool, options = corpus_options(fixture)
                receipt = {"id": case_id, "status": "running", "tool": tool,
                           "corpusCase": fixture["case"], "options": options,
                           "source": str(source_path.relative_to(out)), "sourceSha256Before": before,
                           "alphaTolerance": 0, "rgbTolerance": fixture["tolerance"] + 1}
                report["cases"].append(receipt)
                files = exported(tool, [filename], options=options, preview=True)
                actual = image_check(files[0], (source["width"], source["height"]), fmt="PNG")
                expected = bytes(c for pixel in fixture["expected"] for c in pixel)
                require(len(actual) == len(expected), "Corpus output RGBA length")
                require(actual[3::4] == expected[3::4], "Corpus output alpha exact")
                rgb_differences = [abs(a-b) for index, (a, b) in enumerate(zip(actual, expected)) if index % 4 != 3]
                require(all(delta <= receipt["rgbTolerance"] for delta in rgb_differences),
                        "Corpus output RGB within independent tolerance plus one codec byte")
                after = digest(source_path)
                require(after == before, "Corpus source unchanged after export")
                receipt.update(status="passed", sourceSha256After=after, alphaExact=True,
                               maximumRgbDifference=max(rgb_differences, default=0),
                               outputs=[{"path": str(p.relative_to(out)), "sha256": digest(p)} for p in files])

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
        budget()
        if args.capture:
            candidate.call("app.image_tools.clear")
            candidate.call("app.image_tools.browse")
            candidate.call("app.window.show")
            for dark in [False, True]:
                candidate.call("app.theme", {"dark": dark})
                target = out / f"image-tools-library-{'dark' if dark else 'light'}.png"
                candidate.call("ui.screenshot", {"path": str(target)})
                require(target.exists(), "Own-frame capture")
                report["captures"].append({"path": str(target.relative_to(out)), "sha256": digest(target), "review": "pending"})
        report.update(status="passed", registryCount=len(tools), sourcesUnchanged=True,
                      artifactBytes=budget())
    except Exception as error:
        for case in report["cases"]:
            if case.get("status") == "running":
                case["status"] = "failed"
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
