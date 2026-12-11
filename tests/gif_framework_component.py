#!/usr/bin/env python3
"""Root-only cached-dependency checks of the actual current craft-gif source.

No Cargo, network, dependency fetches, app builds or cache cleanup. Compiles the
crate's own unit tests, then checks production and test targets with Clippy and
the workspace lint policy. A pass is scoped crate evidence, not package/native
acceptance. The root must hold the single-compiler slot before invoking this.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import tomllib

sys.dont_write_bytecode = True
from media_tools_component import current_gif_library
from image_tools_component import TARGET, matching_dependency, sha, artifact_size

ROOT = Path(__file__).resolve().parents[1]
FRAMEWORK = (ROOT / "../framework/craft-libs").resolve()
CRATE = FRAMEWORK / "crates/gif"
RESERVE = 3 * 1024**3
HEADROOM = 256 * 1024**2
MAX_ARTIFACTS = 384 * 1024**2
MAX_LOG = 8 * 1024**2


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-parent", type=Path,
                        default=ROOT / "artifacts/gif-framework-component")
    args = parser.parse_args()
    args.output_parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output_parent)).resolve()
    binary = output / "craft-gif-tests"
    owned_products = [binary, output / "production.rmeta", output / "tests.rmeta"]
    source_paths = [Path(__file__).resolve(), ROOT / "tests/media_tools_component.py",
                    ROOT / "tests/image_tools_component.py", FRAMEWORK / "Cargo.toml",
                    FRAMEWORK / "clippy.toml", CRATE / "Cargo.toml", ROOT / "rust-toolchain.toml"]
    source_paths += sorted((CRATE / "src").rglob("*.rs"))
    source_hashes = {str(path): sha(path) for path in source_paths}
    report = {
        "scope": __doc__.strip(), "status": "running", "steps": [],
        "sources": source_hashes, "free_before": shutil.disk_usage(ROOT).free,
        "policy": {"reserve_bytes": RESERVE, "headroom_bytes": HEADROOM,
                   "deadline_seconds": 600, "max_artifacts_bytes": MAX_ARTIFACTS},
    }
    child = None
    libraries = {}
    deadline = time.monotonic() + 600

    def guard():
        if time.monotonic() >= deadline:
            raise RuntimeError("600-second craft-gif check deadline reached")
        if shutil.disk_usage(ROOT).free < RESERVE:
            raise RuntimeError("Stopped at the 3 GiB storage reserve")
        if artifact_size(output) > MAX_ARTIFACTS:
            raise RuntimeError("Craft-gif evidence exceeded its 384 MiB budget")

    def run(command, label, env):
        nonlocal child
        guard()
        path = output / f"{label}.log"
        row = {"label": label, "command": [str(v) for v in command], "log": path.name}
        report["steps"].append(row)
        started = time.monotonic()
        with path.open("xb") as log:
            child = subprocess.Popen(command, cwd=CRATE, env=env, stdout=log,
                                     stderr=subprocess.STDOUT, start_new_session=True)
            while child.poll() is None:
                guard()
                if path.stat().st_size > MAX_LOG:
                    raise RuntimeError("Craft-gif diagnostic log exceeded 8 MiB")
                time.sleep(.2)
            row.update(exit_code=child.returncode,
                       elapsed_seconds=round(time.monotonic() - started, 3),
                       log_sha256=sha(path))
            child = None
        guard()
        if row["exit_code"]:
            raise RuntimeError(f"{label} failed; see {path}")

    try:
        if report["free_before"] < RESERVE + HEADROOM:
            raise RuntimeError("Need 3 GiB reserve plus 256 MiB bounded link headroom")
        anchor = current_gif_library()
        libraries = {name: matching_dependency(anchor, "craft_gif", name)
                     for name in ("image", "gif")}
        report["anchor"] = {"path": str(anchor), "sha256": sha(anchor),
                            "purpose": "Resolve current-path exact cached dependencies; source itself is freshly compiled"}
        report["libraries"] = {name: {"path": str(path), "sha256": sha(path)}
                               for name, path in libraries.items()}
        package = tomllib.loads((FRAMEWORK / "Cargo.toml").read_text())["workspace"]["package"]
        env = os.environ.copy()
        for key in ("CLIPPY_ARGS", "CLIPPY_DISABLE_DOCS_LINKS", "RUSTFLAGS",
                    "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
            env.pop(key, None)
        env.update(CARGO_MANIFEST_DIR=str(CRATE), CARGO_PKG_NAME="craft-gif",
                   CARGO_PKG_VERSION=package["version"], CLIPPY_CONF_DIR=str(FRAMEWORK),
                   RUST_BACKTRACE="0", PYTHONDONTWRITEBYTECODE="1",
                   RUSTUP_TOOLCHAIN=tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"])
        common = ["--edition=2024", "--crate-name", "craft_gif",
                  "--cfg", 'feature="frames"', "--check-cfg", 'cfg(feature, values("frames"))',
                  "--check-cfg", "cfg(craft_pdf_unicode_fixtures)",
                  "--check-cfg", "cfg(test)",
                  "--forbid", "unsafe_code", "-C", "debuginfo=0",
                  "-L", f"dependency={TARGET / 'deps'}"]
        for name, path in libraries.items():
            common += ["--extern", f"{name}={path}"]
        # Preserve native dependency resolution for the exact cached image
        # instance, without invoking any build scripts or modifying the cache.
        native = set()
        for path in (TARGET / "build").glob("*/output"):
            if path.stat().st_size > 1024**2:
                continue
            for line in path.read_text(errors="replace").splitlines():
                if line.startswith(("cargo:rustc-link-search=", "cargo::rustc-link-search=")):
                    search = line.split("=", 1)[1]
                    if search.startswith("native=") and Path(search[7:]).is_dir():
                        native.add(search)
        for search in sorted(native):
            common += ["-L", search]
        source = str(CRATE / "src/lib.rs")
        run(["rustc", "--version", "--verbose"], "rustc-version", env)
        run(["clippy-driver", "--version"], "clippy-version", env)
        run(["rustc", *common, "--test", source, "-C", "strip=debuginfo",
             "-o", str(binary)], "compile-tests", env)
        report["binary"] = {"bytes": binary.stat().st_size, "sha256": sha(binary)}
        run([str(binary), "--test-threads=1", "--nocapture"], "tests", env)
        lint = ["--deny", "clippy::cognitive_complexity", "--deny", "clippy::too_many_arguments",
                "--deny", "clippy::wildcard_imports", "--warn", "clippy::dbg_macro",
                "--warn", "clippy::todo", "--deny", "clippy::all", "-D", "warnings"]
        report["lint_scope"] = "Workspace Rust/Clippy policy plus -D warnings; current crate production and test targets, not dependencies"
        run(["clippy-driver", *common, *lint, "--crate-type", "lib", source,
             "--emit=metadata", "-o", str(owned_products[1])], "clippy-production", env)
        run(["clippy-driver", *common, *lint, "--test", source,
             "--emit=metadata", "-o", str(owned_products[2])], "clippy-tests", env)
        for path, expected in source_hashes.items():
            if sha(path) != expected:
                raise RuntimeError(f"Source changed during verification: {path}")
        for name, path in libraries.items():
            if sha(path) != report["libraries"][name]["sha256"]:
                raise RuntimeError(f"Cached dependency changed during verification: {name}")
        report["status"] = "passed"
    except (Exception, KeyboardInterrupt) as exc:
        report["status"] = "failed"
        report["error"] = str(exc) or type(exc).__name__
    finally:
        if child is not None and child.poll() is None:
            try:
                os.killpg(child.pid, signal.SIGTERM)
                child.wait(timeout=3)
            except (ProcessLookupError, subprocess.TimeoutExpired):
                if child.poll() is None:
                    os.killpg(child.pid, signal.SIGKILL)
                    child.wait(timeout=3)
        retired = []
        for path in owned_products:
            if path.is_file():
                retired.append({"path": path.name, "bytes": path.stat().st_size,
                                "sha256": sha(path)})
                path.unlink()
        report["retired_products"] = retired
        report["free_after"] = shutil.disk_usage(ROOT).free
        report["remaining_artifact_bytes"] = artifact_size(output)
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json"),
                          "error": report.get("error")}, indent=2))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
