#!/usr/bin/env python3
"""Bounded standalone compilation/testing of actual Image Tools sources.

Uses only cached rlibs; never runs Cargo, installs an app, or sends OS input.
Compiled dependencies and all evidence hashes are recorded for review. A pass
does not establish host navigation, native file panels, or release acceptance.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
TARGET = (ROOT / "../../reader/target/debug").resolve()
RESERVE = 3 * 1024 ** 3
MAX_LOG = 16 * 1024 ** 2
MAX_ARTIFACTS = 896 * 1024 ** 2
SOURCES = ["tests/image_tools_component.rs", "tests/image_tools_component.py",
           "src/image_tools.rs", "src/image_tools_config.rs", "src/image_tools_presentation.rs",
           "src/image_tools_export.rs", "src/image_tools_tests.rs", "src/image_tools_core.rs",
           "src/image_tools_core/effects.rs", "src/image_tools_core/spatial.rs",
           "src/image_tools_core/tests.rs", "src/image_tools_core/spatial_tests.rs",
           "src/image_tools_core/watermark.rs", "src/image_tools_core/tonal.rs",
           "src/image_tools_core/tonal_tests.rs", "tests/image_tonal_oracle.py",
           "docs/testing/image-tonal-fixtures.json", "src/ui_kit.rs", "src/workspace.rs",
           "src/icons.rs", "src/icon_data.rs", "src/home_fonts.rs",
           "tests/image_spatial_oracle.py", "docs/testing/image-spatial-fixtures.json"]


def sha(path):
    digest = hashlib.sha256()
    with Path(path).open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def latest(crate):
    candidates = list((TARGET / "deps").glob(f"lib{crate}-*.rlib"))
    if not candidates:
        raise RuntimeError(f"No cached {crate} rlib; run the bounded Cargo check separately")
    required = {"resvg": "text", "rustix": "fs"}.get(crate)
    if required:
        candidates = [path for path in candidates if f'"{required}"' in fingerprint(path, crate)["features"]]
        if not candidates:
            raise RuntimeError(f"No cached {crate} with {required} support")
    return max(candidates, key=lambda path: path.stat().st_mtime)


def fingerprint(path, crate):
    suffix = path.stem.rsplit("-", 1)[1]
    candidates = list((TARGET / ".fingerprint").glob(f"*-{suffix}/lib-{crate}.json"))
    if len(candidates) != 1:
        raise RuntimeError(f"Ambiguous fingerprint for {path.name}")
    return json.loads(candidates[0].read_text())


def matching_dependency(parent, parent_name, dependency):
    entries = [row for row in fingerprint(parent, parent_name)["deps"] if row[1] == dependency]
    if len(entries) != 1:
        raise RuntimeError(f"Cannot resolve {dependency} from {parent_name}")
    expected = entries[0][3]
    matches = []
    for path in (TARGET / ".fingerprint").glob(f"*/lib-{dependency}"):
        try:
            actual = int.from_bytes(bytes.fromhex(path.read_text().strip()), "little")
        except ValueError:
            continue
        if actual == expected:
            suffix = path.parent.name.rsplit("-", 1)[1]
            library = TARGET / "deps" / f"lib{dependency}-{suffix}.rlib"
            if library.is_file():
                matches.append(library)
    if len(matches) != 1:
        raise RuntimeError(f"Cannot uniquely resolve cached {dependency} fingerprint")
    return matches[0]


def artifact_size(directory):
    return sum(path.stat().st_size for path in directory.rglob("*") if path.is_file())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", action="store_true", help="Render new effect controls and original/result states in light and narrow dark")
    parser.add_argument("--capture-set", choices=["spatial", "tonal"], default="spatial", help="Which effects to render")
    parser.add_argument("--output-parent", type=Path, default=ROOT / "artifacts/image-tools-component")
    args = parser.parse_args()
    args.output_parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output_parent)).resolve()
    report = {"scope": __doc__.strip(), "status": "running", "output": str(output),
              "sources": {name: sha(ROOT / name) for name in SOURCES}, "steps": [],
              "free_before": shutil.disk_usage(ROOT).free}
    deadline = time.monotonic() + 300
    executable = output / "component-tests"
    child = None

    def run(command, label, env, allow_failure=False):
        nonlocal child
        log_path = output / f"{label}.log"
        record = {"label": label, "command": [str(item) for item in command], "log": log_path.name}
        report["steps"].append(record)
        start = time.monotonic()
        with log_path.open("xb") as log:
            child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                                     start_new_session=True)
            while child.poll() is None:
                if time.monotonic() >= deadline:
                    raise RuntimeError("300-second overall deadline reached")
                if shutil.disk_usage(ROOT).free < RESERVE:
                    raise RuntimeError("Stopped at the 3 GiB storage reserve")
                if log_path.stat().st_size > MAX_LOG or artifact_size(output) > MAX_ARTIFACTS:
                    raise RuntimeError("Stopped at the log/artifact budget")
                time.sleep(0.5)
            record.update(exit_code=child.returncode, elapsed_seconds=round(time.monotonic()-start, 2),
                          log_sha256=sha(log_path))
            child = None
        if record["exit_code"] != 0 and not allow_failure:
            raise RuntimeError(f"{label} failed; inspect {log_path}")

    try:
        if report["free_before"] < RESERVE + 512 * 1024 ** 2:
            raise RuntimeError("Need 3 GiB reserve plus 512 MiB bounded link headroom")
        crates = ["egui", "eframe", "egui_extras", "egui_kittest", "egui_shadcn", "craft", "polymath_mobile_ui",
                  "lightcraft_engine", "lightcraft_codecs", "lightcraft_meta", "lightcraft_raster",
                  "lightcraft_geom", "rfd", "pollster", "image", "resvg", "getrandom", "zip", "rustix"]
        libraries = {name: latest(name) for name in crates}
        for name in ("serde", "serde_json"):
            libraries[name] = matching_dependency(libraries["lightcraft_engine"], "lightcraft_engine", name)
        report["libraries"] = {name: {"path": str(path), "sha256": sha(path)} for name, path in libraries.items()}
        command = ["rustc", "--edition=2024", "--test", "tests/image_tools_component.rs",
                   "-C", "debuginfo=0", "-C", "strip=debuginfo", "-L", f"dependency={TARGET/'deps'}"]
        for name, path in libraries.items():
            command += ["--extern", f"{name}={path}"]
        native = set()
        for path in (TARGET / "build").glob("*/output"):
            if path.stat().st_size > 1024 * 1024:
                continue
            for line in path.read_text(errors="replace").splitlines():
                if line.startswith(("cargo:rustc-link-search=", "cargo::rustc-link-search=")):
                    search = line.split("=", 1)[1]
                    if search.startswith("native=") and Path(search[7:]).is_dir():
                        native.add(search)
        for search in sorted(native):
            command += ["-L", search]
        command += ["-o", str(executable)]
        env = os.environ.copy()
        env["CARGO_MANIFEST_DIR"] = str(ROOT)
        env["RUST_BACKTRACE"] = "0"
        env["POLYMATH_IMAGE_TOOLS_CAPTURE_DIR"] = str(output / "captures")
        run(command, "compile", env)
        report["binary"] = {"sha256": sha(executable), "bytes": executable.stat().st_size}
        run([str(executable), "image_tools", "--test-threads=1", "--nocapture"], "tests", env, allow_failure=True)
        if args.capture:
            run([str(executable), f"rendered_image_{args.capture_set}_forms_and_previews", "--ignored", "--test-threads=1", "--nocapture"], "capture", env, allow_failure=True)
        if report["sources"] != {name: sha(ROOT / name) for name in SOURCES}:
            raise RuntimeError("Source changed during the run; evidence is not current")
        report["status"] = "passed_pending_visual_review" if args.capture else "passed"
        failures = [step["label"] for step in report["steps"] if step.get("exit_code") != 0]
        if failures:
            report["status"] = "failed"
            report["error"] = f"Failed stages: {', '.join(failures)}"
        report["evidence"] = [{"path": str(path.relative_to(output)), "bytes": path.stat().st_size, "sha256": sha(path)}
                              for path in output.rglob("*") if path.is_file() and path != executable]
        if not failures:
            executable.unlink()
            report["binary_retired"] = "Own completed test executable removed; dependency cache and app untouched"
    except Exception as error:
        report["status"] = "failed"
        report["error"] = str(error)
    finally:
        if child is not None and child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait(timeout=3)
        report["free_after"] = shutil.disk_usage(ROOT).free
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json"), "error": report.get("error")}))
    return 0 if report["status"].startswith("passed") else 1


if __name__ == "__main__":
    raise SystemExit(main())
