#!/usr/bin/env python3
"""Verify current tool scope against actual native components using cached rlibs.

Run only after the root releases the single-compiler slot. No Cargo, app install,
native input, captures or engine-output benchmarks. Tests cover scope and enabled
catalogue navigation, not full application or release acceptance. Own binaries
and link intermediates are removed on success and failure; receipts are retained.
"""
from __future__ import annotations

import argparse
import fcntl
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from image_tools_component import TARGET, artifact_size, fingerprint, latest, matching_dependency, sha

ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3
# Cached component links are small; the continuously monitored3GiB floor
# remains authoritative throughout compilation and test execution.
HEADROOM = 256 * 1024**2
MAX_ARTIFACTS = 896 * 1024**2
MAX_LOG = 16 * 1024**2
COMMON = ["egui", "eframe", "egui_extras", "egui_kittest", "egui_shadcn", "craft",
          "polymath_mobile_ui", "rfd", "pollster"]
TESTS = {
    "image": [("tool_scope_", 3),
              ("enabled_image_forms_keep_actions_reachable_and_preserve_sources", 1)],
    "media": [("tool_scope_", 3), ("media_catalog_ids_are_unique_and_each_native_route_opens", 1)],
    "business": [("rejected_business_tools_cannot_create_drafts_or_replace_current_work", 1),
                 ("business_component_document_library_cards_are_actionable_and_preserve_drafts", 1),
                 ("business_component_search_finds_specific_document_jobs", 1)],
    "pdf": [("rejected_pdf_tasks_are_hidden_and_direct_selection_is_disabled", 1)],
}
ENTRY = {"image": "tests/image_tools_component.rs", "media": "tests/media_tools_component.rs",
         "business": "tests/business_documents_component.rs", "pdf": "src/pdf_tool_catalogue.rs"}


def source_paths():
    paths = {"tests/tool_scope_component.py", "tests/image_tools_component.py",
             "tests/media_tools_component.py", "tests/business_documents_component.py",
             "tests/business_documents_writer.rs", "src/ui_kit.rs", "src/workspace.rs",
             "src/icons.rs", "src/icon_data.rs", "src/home_fonts.rs", "src/external_tools.rs",
             "Cargo.toml", "Cargo.lock", "docs/tool-scope/user-choices.json"}
    paths.update(ENTRY.values())
    for pattern in ("image_tools*.rs", "media_tools*.rs", "business_document*.rs"):
        paths.update(str(path.relative_to(ROOT)) for path in (ROOT / "src").glob(pattern))
    for folder in ("src/image_tools_core", "src/media_tools_core", "crates/local-tools/src"):
        paths.update(str(path.relative_to(ROOT)) for path in (ROOT / folder).rglob("*.rs"))
    return sorted(paths)


def compiler_processes():
    result = subprocess.run(["ps", "-axo", "pid=,comm="], capture_output=True, text=True,
                            check=True, timeout=5)
    return [line.strip() for line in result.stdout.splitlines()
            if line.strip() and Path(line.strip().split(None, 1)[1]).name in {"cargo", "rustc"}]


def native_search_paths():
    native = set()
    for path in (TARGET / "build").glob("*/output"):
        if path.stat().st_size > 1024**2:
            continue
        for line in path.read_text(errors="replace").splitlines():
            if line.startswith(("cargo:rustc-link-search=", "cargo::rustc-link-search=")):
                search = line.split("=", 1)[1]
                if search.startswith("native=") and Path(search[7:]).is_dir():
                    native.add(search)
    return sorted(native)


def dependency_library(crate, expected):
    """Resolve Cargo's dependency fingerprint, never the newest unrelated rlib."""
    matches = []
    for stamp in (TARGET / ".fingerprint").glob(f"*/lib-{crate}"):
        try:
            value = int.from_bytes(bytes.fromhex(stamp.read_text().strip()), "little")
        except ValueError:
            continue
        if value != expected:
            continue
        suffix = stamp.parent.name.rsplit("-", 1)[1]
        library = TARGET / "deps" / f"lib{crate}-{suffix}.rlib"
        if library.is_file():
            matches.append(library)
    if len(matches) != 1:
        raise RuntimeError(f"Expected one cached {crate} for Cargo fingerprint {expected}; found {len(matches)}")
    return matches[0]


def production_graph(core):
    """Use one app graph and require its exact eframe-enabled test harness."""
    candidates = sorted((TARGET / ".fingerprint").glob("*/lib-polymath_app.json"),
                        key=lambda path: path.stat().st_mtime, reverse=True)
    rejected = []
    for anchor in candidates:
        dependencies = {row[1]: row[3] for row in json.loads(anchor.read_text())["deps"]}
        try:
            if dependency_library("polymath_local_tools", dependencies["polymath_local_tools"]) != core:
                continue
            harnesses = []
            for library in (TARGET / "deps").glob("libegui_kittest-*.rlib"):
                metadata = fingerprint(library, "egui_kittest")
                if not {"eframe", "wgpu"} <= set(json.loads(metadata["features"])):
                    continue
                harness_deps = {row[1]: row[3] for row in metadata["deps"]}
                # These types cross the component/harness API. Merely sharing
                # a crate version is insufficient when Cargo features differ.
                if all(harness_deps.get(name) == dependencies.get(name)
                       for name in ("egui", "eframe", "serde", "image")):
                    harnesses.append(library)
            if not harnesses:
                raise RuntimeError("No cached eframe+wgpu egui_kittest matches the app's egui/eframe/serde/image graph")
            harness = max(harnesses, key=lambda path: path.stat().st_mtime)
            return dependencies, harness, anchor
        except (KeyError, RuntimeError) as error:
            rejected.append(f"{anchor.parent.name}: {error}")
    raise RuntimeError("No complete app/test cached graph matches the requested local-tools rlib. "
                       + "; ".join(rejected[:3]))


def libraries_for(suite, core, graph):
    if suite == "pdf":
        return {"polymath_local_tools": core, "serde_json": matching_dependency(core, "polymath_local_tools", "serde_json")}
    crates = list(COMMON)
    if suite == "image":
        crates += ["lightcraft_engine", "lightcraft_codecs", "lightcraft_meta",
                   "lightcraft_raster", "lightcraft_geom", "image", "resvg", "getrandom", "zip", "rustix"]
    elif suite == "media":
        crates += ["lightcraft_codecs", "image", "resvg", "getrandom", "rustix", "zip"]
    else:
        crates += ["wordcraft_doc", "wordcraft_engine", "wordcraft_ui_egui", "pdfcraft_render", "lightcraft_engine"]
    dependencies, harness, _ = graph
    libraries = {name: harness if name == "egui_kittest" else dependency_library(name, dependencies[name])
                 for name in crates}
    libraries["polymath_local_tools"] = core
    if suite == "media":
        libraries["craft_gif"] = dependency_library("craft_gif", dependencies["craft_gif"])
        if "frames" not in json.loads(fingerprint(libraries["craft_gif"], "craft_gif")["features"]):
            raise RuntimeError("App's cached craft_gif lacks the required frames feature")
    for name in ("serde", "serde_json"):
        libraries[name] = dependency_library(name, dependencies[name])
    for name, required in (("resvg", "text"), ("rustix", "fs")):
        if name in libraries and required not in json.loads(fingerprint(libraries[name], name)["features"]):
            raise RuntimeError(f"App's cached {name} lacks the required {required} feature")
    return libraries


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--suite", action="append", choices=list(TESTS), help="Repeat to select suites; default image, media, business")
    parser.add_argument("--with-pdf", action="store_true", help="Also test the actual standalone PDF catalogue")
    parser.add_argument("--core-rlib", type=Path, help="Current polymath_local_tools rlib; scope hash is checked before components")
    parser.add_argument("--output-parent", type=Path, default=ROOT / "artifacts/tool-scope-component")
    args = parser.parse_args()
    suites = list(dict.fromkeys(args.suite or ["image", "media", "business"]))
    if args.with_pdf and "pdf" not in suites:
        suites.append("pdf")
    args.output_parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output_parent)).resolve()
    build = output / "build"
    build.mkdir()
    report = {"scope": __doc__.strip(), "status": "running", "steps": [], "suites": suites,
              "output": str(output), "sources": {}, "retired": [], "libraries": {},
              "free_before": shutil.disk_usage(output).free,
              "storage_policy": {"reserve_bytes": RESERVE, "link_headroom_bytes": HEADROOM,
                                 "max_artifact_bytes": MAX_ARTIFACTS, "max_log_bytes": MAX_LOG}}
    child = None
    deadline = time.monotonic() + 900
    lock = None

    def stop_child():
        nonlocal child
        if child is not None and child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait(timeout=3)
        child = None

    def retire_build():
        for path in sorted(build.rglob("*")):
            if path.is_file():
                report["retired"].append({"path": str(path.relative_to(output)),
                                          "bytes": path.stat().st_size, "sha256": sha(path)})
        shutil.rmtree(build)
        build.mkdir()

    def reserve(headroom=0):
        if min(shutil.disk_usage(ROOT).free, shutil.disk_usage(output).free) < RESERVE + headroom:
            raise RuntimeError("Stopped at the 3 GiB storage reserve (plus compile headroom when linking)")

    def run(command, label, env, expected_tests=None):
        nonlocal child
        reserve()
        log = output / f"{label}.log"
        record = {"label": label, "command": [str(item) for item in command], "log": log.name}
        report["steps"].append(record)
        started = time.monotonic()
        try:
            with log.open("xb") as sink:
                child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=sink,
                                         stderr=subprocess.STDOUT, start_new_session=True)
                while child.poll() is None:
                    reserve()
                    if time.monotonic() >= deadline:
                        raise RuntimeError("900-second scope component deadline reached")
                    if log.stat().st_size > MAX_LOG or artifact_size(output) > MAX_ARTIFACTS:
                        raise RuntimeError("Stopped at the log/artifact budget")
                    time.sleep(0.2)
                record["exit_code"] = child.returncode
                child = None
            reserve()
            if record["exit_code"]:
                raise RuntimeError(f"{label} failed; inspect {log}")
            if expected_tests is not None:
                passed = re.search(r"test result: ok\. (\d+) passed; 0 failed", log.read_text())
                if passed is None or int(passed[1]) != expected_tests:
                    raise RuntimeError(f"{label}: expected {expected_tests} passing tests; zero-match passes are invalid")
                record["passed_tests"] = int(passed[1])
        finally:
            stop_child()
            record["elapsed_seconds"] = round(time.monotonic() - started, 2)
            if log.exists():
                record["log_sha256"] = sha(log)

    def compile_source(source, binary, libraries, label, env, test=True):
        reserve(HEADROOM)
        active = compiler_processes()
        if active:
            raise RuntimeError(f"Single-compiler slot occupied: {active}")
        command = ["rustc", "--edition=2024", str(source)]
        if test:
            command.append("--test")
        command += ["-C", "debuginfo=0", "-C", "strip=debuginfo", "-L", f"dependency={TARGET / 'deps'}"]
        for name, path in libraries.items():
            command += ["--extern", f"{name}={path}"]
        for search in native_search_paths():
            command += ["-L", search]
        command += ["-o", str(binary)]
        run(command, label, env)

    def interrupted(signum, _frame):
        raise InterruptedError(f"Interrupted by signal {signum}")

    previous_term = signal.signal(signal.SIGTERM, interrupted)
    try:
        lock = (ROOT / "artifacts/.tool-scope-compiler.lock").open("a+")
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        reserve(HEADROOM)
        report["sources"] = {name: sha(ROOT / name) for name in source_paths()}
        core = args.core_rlib.resolve() if args.core_rlib else latest("polymath_local_tools")
        report["core_rlib"] = {"path": str(core), "sha256": sha(core)}
        graph = production_graph(core) if any(suite != "pdf" for suite in suites) else None
        if graph is not None:
            report["dependency_graph"] = {"app_fingerprint": str(graph[2]), "sha256": sha(graph[2]),
                                           "egui_kittest": str(graph[1]), "resolution": "Exact Cargo dependency fingerprints"}
        env = {**os.environ, "CARGO_MANIFEST_DIR": str(ROOT), "RUST_BACKTRACE": "0",
               "PYTHONDONTWRITEBYTECODE": "1"}
        # Compile against the exported API, never substitute a copied scope implementation.
        choices = sha(ROOT / "docs/tool-scope/user-choices.json")
        probe = build / "scope_probe.rs"
        probe.write_text('fn main() { assert_eq!(polymath_local_tools::tool_scope::SOURCE_SHA256, '
                         + json.dumps(choices) + '); }\n')
        binary = build / "scope-probe"
        compile_source(probe, binary, {"polymath_local_tools": core}, "scope-probe-compile", env, test=False)
        run([str(binary)], "scope-probe", env)
        retire_build()
        for suite in suites:
            libraries = libraries_for(suite, core, graph)
            report["libraries"][suite] = {name: {"path": str(path), "sha256": sha(path)}
                                           for name, path in libraries.items()}
            binary = build / f"{suite}-scope-tests"
            compile_source(ROOT / ENTRY[suite], binary, libraries, f"{suite}-compile", env)
            for index, (test_filter, expected) in enumerate(TESTS[suite]):
                run([str(binary), test_filter, "--test-threads=1", "--nocapture"],
                    f"{suite}-tests-{index + 1}", env, expected_tests=expected)
            retire_build()
        if report["sources"] != {name: sha(ROOT / name) for name in report["sources"]}:
            raise RuntimeError("Source changed during verification; receipt is not current")
        for libraries in report["libraries"].values():
            if any(sha(item["path"]) != item["sha256"] for item in libraries.values()):
                raise RuntimeError("Cached library changed during verification")
        report["status"] = "passed"
    except (Exception, KeyboardInterrupt) as error:
        report["status"] = "failed"
        report["error"] = str(error) or type(error).__name__
    finally:
        stop_child()
        retire_build()
        build.rmdir()
        signal.signal(signal.SIGTERM, previous_term)
        if lock is not None:
            lock.close()
        report["free_after"] = shutil.disk_usage(output).free
        report["binary_cleanup"] = "Own generated binaries, probe source and link intermediates removed; shared cache untouched"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json"),
                          "error": report.get("error")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
