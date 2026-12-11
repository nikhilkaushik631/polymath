#!/usr/bin/env python3
"""Bounded actual-source Media Tools component build, tests and optional captures.

Only the root may invoke this while holding the single-compiler slot. Uses
cached rlibs, no Cargo or installs. A pass is not packaged/native acceptance.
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

sys.dont_write_bytecode = True
from image_tools_component import latest, matching_dependency, fingerprint, sha, artifact_size, TARGET

ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3
MAX_ARTIFACTS = 768 * 1024**2


def current_gif_library():
    """Keep the current streaming API distinct from Lightcraft's legacy codec."""
    source = str((ROOT / '../framework/craft-libs/crates/gif/src/lib.rs').resolve())
    candidates = []
    for path in (TARGET / 'deps').glob('libcraft_gif-*.rlib'):
        depfile = path.with_name(path.name.removeprefix('lib')).with_suffix('.d')
        if (depfile.is_file() and source in depfile.read_text()
                and '"frames"' in fingerprint(path, 'craft_gif')['features']):
            candidates.append(path)
    if not candidates:
        raise RuntimeError('Build current craft-gif@0.1.0 with frames before component verification')
    return max(candidates, key=lambda path: path.stat().st_mtime)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", action="store_true")
    parser.add_argument("--bounded-storage", action="store_true", help="Component lane only: retain 2 GiB free, cap evidence at 256 MiB, require 384 MiB headroom; no full-app linking")
    parser.add_argument("--animation-only", action="store_true", help="Focused GIF debugging lane: animation regressions, oracle, bounded benchmark and optional captures; excludes older tools")
    parser.add_argument("--ui-only", action="store_true", help="Reuse prior independent output checks only when all engine inputs and libraries still match")
    parser.add_argument("--output-parent", type=Path, default=ROOT / "artifacts/media-tools-component")
    args = parser.parse_args()
    if args.animation_only and args.ui_only:
        parser.error("--animation-only and --ui-only are separate evidence lanes")
    reserve = 2 * 1024**3 if args.bounded_storage else RESERVE
    evidence_cap = 256 * 1024**2 if args.bounded_storage else MAX_ARTIFACTS
    headroom = (384 if args.bounded_storage else 512) * 1024**2
    sources = ["tests/media_tools_component.rs", "tests/media_tools_component.py", "tests/media_tools_smoke.py",
               "tests/media_audio_oracle.py", "tests/media_video_oracle.py", "tests/media_audio_lab_oracle.py", "tests/media_audio_finish_oracle.py", "tests/media_gif_oracle.py",
               "tests/image_tools_component.py", "src/external_tools.rs", "src/ui_kit.rs", "src/workspace.rs",
               "src/icons.rs", "src/icon_data.rs", "src/home_fonts.rs", "Cargo.toml", "Cargo.lock"]
    sources += sorted(str(p.relative_to(ROOT)) for p in (ROOT / "src").glob("media_tools*.rs"))
    sources += sorted(str(p.relative_to(ROOT)) for p in (ROOT / "src/media_tools_core").glob("*.rs"))
    sources += ['../framework/craft-libs/Cargo.toml', '../framework/craft-libs/crates/gif/Cargo.toml']
    sources += sorted('../framework/craft-libs/crates/gif/' + str(p.relative_to(ROOT / '../framework/craft-libs/crates/gif'))
                      for p in (ROOT / '../framework/craft-libs/crates/gif/src').rglob('*.rs'))
    args.output_parent.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output_parent)).resolve()
    report = {"scope": __doc__.strip(), "status": "running", "steps": [],
              "sources": {name: sha(ROOT / name) for name in sources}, "free_before": shutil.disk_usage(ROOT).free,
              "animation_only":args.animation_only,
              "storage_policy": {"reserve_bytes":reserve,"headroom_bytes":headroom,"max_artifact_bytes":evidence_cap,"scope":"Component binary and bounded synthetic fixtures only; no full-app build."}}
    binary = output / "media-component-tests"
    child = None
    deadline = time.monotonic() + 600

    def run(command, label, env):
        nonlocal child
        log_path = output / f"{label}.log"
        record = {"label": label, "command": [str(x) for x in command], "log": log_path.name}
        report["steps"].append(record)
        start = time.monotonic()
        with log_path.open("xb") as log:
            child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
            while child.poll() is None:
                if time.monotonic() > deadline:
                    raise RuntimeError("600-second component deadline reached")
                if shutil.disk_usage(ROOT).free < reserve:
                    raise RuntimeError(f"Stopped at the {reserve // 1024**3} GiB storage reserve")
                if log_path.stat().st_size > 16 * 1024**2 or artifact_size(output) > evidence_cap:
                    raise RuntimeError("Stopped at the bounded evidence budget")
                time.sleep(.2)
            record.update(exit_code=child.returncode, elapsed_seconds=round(time.monotonic()-start, 2), log_sha256=sha(log_path))
            child = None
        if record["exit_code"]:
            raise RuntimeError(f"{label} failed; inspect {log_path}")

    try:
        if report["free_before"] < reserve + headroom:
            raise RuntimeError(f"Need {reserve // 1024**3} GiB reserve plus {headroom // 1024**2} MiB component link headroom")
        crates = ["egui", "eframe", "egui_extras", "egui_kittest", "egui_shadcn", "craft",
                  "polymath_mobile_ui", "lightcraft_codecs", "rfd", "pollster", "image", "resvg", "getrandom", "rustix", "zip"]
        libraries = {name: latest(name) for name in crates}
        libraries['craft_gif'] = current_gif_library()
        # Match serde's exact instance used by existing app structures.
        anchor = latest("lightcraft_engine")
        for name in ("serde", "serde_json"):
            libraries[name] = matching_dependency(anchor, "lightcraft_engine", name)
        report["libraries"] = {name: {"path":str(path),"sha256":sha(path)} for name,path in libraries.items()}
        if args.ui_only:
            receipt_path = ROOT / "docs/testing/gif-tools-validation.json"
            receipt = json.loads(receipt_path.read_text())
            prior_path = ROOT / receipt["component"]["artifact"] / "report.json"
            if sha(prior_path) != receipt["component"]["reportSha256"]:
                raise RuntimeError("Prior engine receipt hash mismatch")
            prior = json.loads(prior_path.read_text())
            required_steps = {"smoke", "audio-oracle", "video-oracle", "audio-lab-oracle", "audio-finish-oracle", "gif-oracle", "generator-max-duration", "noise-max-duration", "animation-maximum-workflow"}
            # A later layout-only receipt points back to the immutable full
            # output run; do not treat its skipped output steps as new passes.
            for _ in range(4):
                if required_steps <= {s["label"] for s in prior["steps"] if s.get("exit_code") == 0}:
                    break
                inherited = prior.get("inherited_engine_evidence", {})
                if not inherited:
                    break
                prior_path = ROOT / inherited["artifact"]
                if sha(prior_path) != inherited["artifact_sha256"]:
                    raise RuntimeError("Inherited output report hash mismatch")
                prior = json.loads(prior_path.read_text())
            passed_steps = {step["label"] for step in prior["steps"] if step.get("exit_code") == 0}
            if not required_steps <= passed_steps:
                raise RuntimeError("Prior independent output checks did not all pass")
            engine_sources = ["src/media_tools_core.rs", "src/external_tools.rs", "tests/media_tools_component.rs",
                              "tests/media_tools_smoke.py", "tests/media_audio_oracle.py", "tests/media_video_oracle.py", "tests/media_audio_lab_oracle.py", "tests/media_audio_finish_oracle.py", "tests/media_gif_oracle.py", "Cargo.toml", "Cargo.lock"]
            engine_sources += sorted(str(p.relative_to(ROOT)) for p in (ROOT/"src/media_tools_core").glob("*.rs"))
            engine_sources += [name for name in sources if name.startswith('../framework/')]
            if any(name not in prior["sources"] for name in engine_sources):
                raise RuntimeError("New engine sources require the full output-check lane")
            expected = {name:prior["sources"][name] for name in engine_sources}
            if any(sha(ROOT/name) != value for name,value in expected.items()):
                raise RuntimeError("Engine input changed; use the full output-check lane")
            for name in ("serde", "serde_json", "image", "zip", "craft_gif", "lightcraft_codecs"):
                if report["libraries"][name]["sha256"] != prior["libraries"][name]["sha256"]:
                    raise RuntimeError("Engine dependency changed; use the full output-check lane")
            shutil.copyfile(receipt_path, output/"engine-receipt.json")
            report["inherited_engine_evidence"] = {"receipt":str(receipt_path.relative_to(ROOT)), "receipt_snapshot":"engine-receipt.json",
                "receipt_sha256":sha(receipt_path), "artifact":str(prior_path.relative_to(ROOT)),
                "artifact_sha256":sha(prior_path), "matched_sources":expected,
                "scope":"Prior Media output cases, GIF cases and generator benchmarks reused by exact engine/dependency hashes; not rerun in this UI-only pass"}
        command = ["rustc", "--edition=2024", "--test", "tests/media_tools_component.rs",
                   "-C", "debuginfo=0", "-C", "strip=debuginfo", "-L", f"dependency={TARGET/'deps'}"]
        for name,path in libraries.items():
            command += ["--extern", f"{name}={path}"]
        native = set()
        for path in (TARGET / "build").glob("*/output"):
            if path.stat().st_size > 1024**2:
                continue
            for line in path.read_text(errors="replace").splitlines():
                if line.startswith(("cargo:rustc-link-search=", "cargo::rustc-link-search=")):
                    search = line.split("=",1)[1]
                    if search.startswith("native=") and Path(search[7:]).is_dir():
                        native.add(search)
        for search in sorted(native):
            command += ["-L",search]
        command += ["-o",str(binary)]
        env = os.environ.copy()
        env.update(CARGO_MANIFEST_DIR=str(ROOT), RUST_BACKTRACE="0",
                   MEDIA_TOOL_CAPTURE_DIR=str(output/"captures"), PYTHONDONTWRITEBYTECODE="1")
        run(command,"compile",env)
        report["binary"] = {"bytes":binary.stat().st_size,"sha256":sha(binary)}
        run([str(binary),"animation" if args.animation_only else "media_tools","--test-threads=1","--nocapture"],"tests",env)
        if not args.ui_only:
            reserve_args = ["--reserve-gib", str(reserve // 1024**3)]
            if not args.animation_only:
                run([str(binary),"media_tools_core::generate::tests::generator_max_duration_square_benchmark","--exact","--ignored","--test-threads=1","--nocapture"],"generator-max-duration",env)
                run([str(binary),"media_tools_core::generate::tests::generator_max_duration_noise_benchmark","--exact","--ignored","--test-threads=1","--nocapture"],"noise-max-duration",env)
                run([sys.executable,"tests/media_tools_smoke.py","--binary",str(binary),"--output",str(output/"smoke")]+reserve_args,"smoke",env)
                run([sys.executable,"tests/media_audio_oracle.py","--binary",str(binary),"--output",str(output/"audio-oracle")]+reserve_args,"audio-oracle",env)
                run([sys.executable,"tests/media_video_oracle.py","--binary",str(binary),"--output",str(output/"video-oracle")]+reserve_args,"video-oracle",env)
                run([sys.executable,"tests/media_audio_lab_oracle.py","--binary",str(binary),"--output",str(output/"audio-lab-oracle")]+reserve_args,"audio-lab-oracle",env)
                run([sys.executable,"tests/media_audio_finish_oracle.py","--binary",str(binary),"--output",str(output/"audio-finish-oracle")]+reserve_args,"audio-finish-oracle",env)
            run([sys.executable,"tests/media_gif_oracle.py","--binary",str(binary),"--output",str(output/"gif-oracle")]+reserve_args,"gif-oracle",env)
            run([str(binary),"media_tools_core::animation::tests::animation_maximum_workflow_benchmark","--exact","--ignored","--test-threads=1","--nocapture"],"animation-maximum-workflow",env)
        if args.capture:
            if not args.animation_only:
                rows = []
                for profile in ("desktop-light", "narrow-dark"):
                    run([str(binary),"media_tools::tests::media_tool_layout_captures","--ignored","--test-threads=1","--nocapture"],"captures-"+profile,{**env,"MEDIA_TOOL_CAPTURE_PROFILE":profile})
                    rows.extend(json.loads((output/"captures"/f"manifest-{profile}.json").read_text())["captures"])
                names = [row["file"] for row in rows]
                captured_bytes = sum((output/"captures"/name).stat().st_size for name in names)
                if len(names) != 308 or len(set(names)) != len(names) or captured_bytes > 28*1024**2:
                    raise RuntimeError("Combined capture coverage or storage budget mismatch")
                (output/"captures/manifest.json").write_text(json.dumps({"scope":"Separate process per profile to bound GPU memory; synthetic component views, not native input acceptance","captures":rows,"bytes":captured_bytes},indent=2)+"\n")
                lab_rows = []
                for profile in ("desktop-light", "narrow-dark"):
                    run([str(binary),"media_tools::audio_lab_tests::media_audio_lab_layout_captures","--exact","--ignored","--test-threads=1","--nocapture"],"audio-lab-captures-"+profile,{**env,"MEDIA_TOOL_CAPTURE_PROFILE":profile,"MEDIA_AUDIO_LAB_CAPTURE_DIR":str(output/"audio-lab-captures")})
                    lab_rows.extend(json.loads((output/"audio-lab-captures"/f"audio-lab-manifest-{profile}.json").read_text())["captures"])
                lab_names = [row["file"] for row in lab_rows]
                lab_bytes = sum((output/"audio-lab-captures"/name).stat().st_size for name in lab_names)
                if len(lab_names) != 80 or len(set(lab_names)) != 80 or lab_bytes > 8*1024**2:
                    raise RuntimeError("Audio lab capture coverage or storage budget mismatch")
                (output/"audio-lab-captures/audio-lab-manifest.json").write_text(json.dumps({"captures":lab_rows,"bytes":lab_bytes},indent=2)+"\n")
                finish_rows = []
                for profile in ("desktop-light", "narrow-dark"):
                    run([str(binary),"media_tools::audio_finish_tests::media_audio_finish_layout_captures","--exact","--ignored","--test-threads=1","--nocapture"],"audio-finish-captures-"+profile,{**env,"MEDIA_TOOL_CAPTURE_PROFILE":profile,"MEDIA_AUDIO_FINISH_CAPTURE_DIR":str(output/"audio-finish-captures")})
                    finish_rows.extend(json.loads((output/"audio-finish-captures"/f"audio-finish-manifest-{profile}.json").read_text())["captures"])
                finish_names = [row["file"] for row in finish_rows]
                finish_bytes = sum((output/"audio-finish-captures"/name).stat().st_size for name in finish_names)
                if len(finish_names) != 38 or len(set(finish_names)) != 38 or finish_bytes > 5*1024**2:
                    raise RuntimeError("Audio finish capture coverage or storage budget mismatch")
                (output/"audio-finish-captures/manifest.json").write_text(json.dumps({"captures":finish_rows,"bytes":finish_bytes},indent=2)+"\n")
            animation_rows = []
            for profile in ("desktop-light", "narrow-dark"):
                run([str(binary),"media_tools::animation_tests::media_animation_layout_captures","--exact","--ignored","--test-threads=1","--nocapture"],"animation-captures-"+profile,{**env,"MEDIA_TOOL_CAPTURE_PROFILE":profile,"MEDIA_ANIMATION_CAPTURE_DIR":str(output/"animation-captures")})
                animation_rows.extend(json.loads((output/"animation-captures"/f"animation-manifest-{profile}.json").read_text())["captures"])
            animation_names = [row["file"] for row in animation_rows]
            animation_bytes = sum((output/"animation-captures"/name).stat().st_size for name in animation_names)
            if len(animation_names) != 60 or len(set(animation_names)) != 60 or animation_bytes > 8*1024**2:
                raise RuntimeError("Animation capture coverage or storage budget mismatch")
            (output/"animation-captures/manifest.json").write_text(json.dumps({"captures":animation_rows,"bytes":animation_bytes},indent=2)+"\n")
        if report["sources"] != {name:sha(ROOT/name) for name in sources}:
            raise RuntimeError("Source changed during run; receipt is not current")
        report["status"] = "passed_pending_visual_review" if args.capture else "passed"
        binary.unlink()
        report["binary_retired"] = "Own completed test executable removed; dependency cache untouched"
    except Exception as error:
        report["status"] = "failed"
        report["error"] = str(error)
    finally:
        if child is not None and child.poll() is None:
            os.killpg(child.pid,signal.SIGTERM)
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid,signal.SIGKILL)
                child.wait(timeout=3)
        report["free_after"] = shutil.disk_usage(ROOT).free
        report["evidence"] = [{"path":str(p.relative_to(output)),"bytes":p.stat().st_size,"sha256":sha(p)}
                              for p in output.rglob("*") if p.is_file() and p != binary]
        (output/"report.json").write_text(json.dumps(report,indent=2)+"\n")
        print(json.dumps({"status":report["status"],"report":str(output/"report.json"),"error":report.get("error")}))
    return 0 if report["status"].startswith("passed") else 1


if __name__ == "__main__":
    raise SystemExit(main())
