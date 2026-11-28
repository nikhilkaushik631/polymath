#!/usr/bin/env python3
"""Isolated Voicebox metadata/sample upgrade to 0.7, without speech inference.

Requires explicit runtime binaries; never opens the user's voice database or audio.
Only API metadata and generated tone samples are seeded. Qwen profile preservation
covers the profile identity used by trained packs, not trained weights or inference.
"""
import argparse
import hashlib
import io
import json
import math
import os
from pathlib import Path
import signal
import socket
import struct
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
import uuid
import wave


def check(condition, message):
    if not condition:
        raise RuntimeError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def generated_tone():
    output = io.BytesIO()
    with wave.open(output, "wb") as audio:
        audio.setparams((1, 2, 24000, 5 * 24000, "NONE", "not compressed"))
        audio.writeframes(b"".join(struct.pack("<h", int(2200 * math.sin(2 * math.pi * 440 * n / 24000)))
                                   for n in range(5 * 24000)))
    return output.getvalue()


class Runtime:
    def __init__(self, binary, scratch, env, log_path):
        self.binary, self.scratch, self.env = binary, scratch, env
        self.log_path = log_path
        self.process = None
        self.log = None
        self.opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            self.base = f"http://127.0.0.1:{listener.getsockname()[1]}"
        self.startup_seconds = None

    def request(self, path, body=None, method="GET", timeout=30):
        payload = None if body is None else json.dumps(body).encode()
        request = urllib.request.Request(self.base + path, data=payload, method=method,
                                         headers={"Content-Type": "application/json"})
        with self.opener.open(request, timeout=timeout) as response:
            content = response.read(16 * 1024 * 1024 + 1)
        check(len(content) <= 16 * 1024 * 1024, "Unexpectedly large metadata response")
        return json.loads(content)

    def start(self):
        self.log = self.log_path.open("w")
        started = time.monotonic()
        port = self.base.rsplit(":", 1)[1]
        try:
            self.process = subprocess.Popen(
                [str(self.binary), "--host", "127.0.0.1", "--port", port,
                 "--data-dir", str(self.scratch / "data"), "--parent-pid", str(os.getpid())],
                cwd=self.scratch, env=self.env, stdout=self.log, stderr=self.log, start_new_session=True)
            while time.monotonic() - started < 180:
                check(self.process.poll() is None, f"Runtime exited during startup; see {self.log_path}")
                try:
                    schema = self.request("/openapi.json", timeout=3)
                    self.startup_seconds = round(time.monotonic() - started, 3)
                    return schema
                except (OSError, urllib.error.URLError):
                    time.sleep(0.3)
            raise TimeoutError(f"Runtime startup exceeded 180 seconds; see {self.log_path}")
        except BaseException:
            self.stop()
            raise

    def stop(self):
        if self.process is not None and self.process.poll() is None:
            try:
                self.request("/shutdown", method="POST", timeout=2)
            except Exception:
                pass
            try:
                self.process.wait(timeout=8)
            except subprocess.TimeoutExpired:
                # Only this test-owned process group; never stop another runtime.
                os.killpg(self.process.pid, signal.SIGTERM)
                try:
                    self.process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    os.killpg(self.process.pid, signal.SIGKILL)
                    self.process.wait(timeout=5)
        # A frozen one-file runtime may have a bootloader child in the same
        # session. Do not leave it behind even when the leading PID has exited.
        if self.process is not None:
            def owned_group_alive():
                try:
                    os.killpg(self.process.pid, 0)
                    return True
                except ProcessLookupError:
                    return False

            for sig in (signal.SIGTERM, signal.SIGKILL):
                if not owned_group_alive():
                    break
                try:
                    os.killpg(self.process.pid, sig)
                except ProcessLookupError:
                    break
                deadline = time.monotonic() + 3
                while owned_group_alive() and time.monotonic() < deadline:
                    time.sleep(0.1)
            check(not owned_group_alive(), "Test-owned runtime child processes remain after shutdown")
        if self.log is not None:
            self.log.close()
            self.log = None

    def add_sample(self, profile_id, tone, reference):
        boundary = "polymath-upgrade-" + uuid.uuid4().hex
        body = (f'--{boundary}\r\nContent-Disposition: form-data; name="reference_text"\r\n\r\n{reference}\r\n'
                f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="synthetic-tone.wav"\r\n'
                'Content-Type: audio/wav\r\n\r\n').encode()
        body += tone + f"\r\n--{boundary}--\r\n".encode()
        request = urllib.request.Request(self.base + f"/profiles/{profile_id}/samples", data=body, method="POST",
                                         headers={"Content-Type": f"multipart/form-data; boundary={boundary}"})
        with self.opener.open(request, timeout=120) as response:
            return json.load(response)


def snapshot(runtime, profile_id, data):
    profile = runtime.request(f"/profiles/{profile_id}")
    samples = runtime.request(f"/profiles/{profile_id}/samples")
    fields = ("id", "name", "description", "language", "voice_type", "default_engine",
              "design_prompt", "preset_engine", "preset_voice_id", "personality", "effects_chain")
    result = {"profile": {field: profile.get(field) for field in fields}, "samples": []}
    for sample in sorted(samples, key=lambda item: item["id"]):
        stored = Path(sample["audio_path"])
        if not stored.is_absolute():
            stored = data / stored
        stored = stored.resolve(strict=True)
        check(stored.is_relative_to(data.resolve()), "Runtime sample unexpectedly escaped isolated test data")
        result["samples"].append({"id": sample["id"], "profile_id": sample["profile_id"],
                                  "reference_text": sample["reference_text"], "audio_path": sample["audio_path"],
                                  "sha256": digest(stored), "bytes": stored.stat().st_size})
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous-binary", type=Path, required=True)
    parser.add_argument("--previous-version", default="0.6.1", help="Exact expected source runtime version (default: 0.6.1)")
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    check(os.name == "posix", "This local runtime test requires POSIX owned-process cleanup")
    previous, candidate = args.previous_binary.resolve(strict=True), args.binary.resolve(strict=True)
    check(previous != candidate, "Previous and candidate binaries must be different files")
    for binary in (previous, candidate):
        check(binary.is_file() and os.access(binary, os.X_OK), f"Runtime is not executable: {binary}")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    report = {"status": "running", "previous_binary": str(previous), "binary": str(candidate),
              "expected_previous_version": args.previous_version,
              "previous_sha256": digest(previous), "sha256": digest(candidate), "checks": [],
              "not_covered": ["Speech inference, trained weights, voice likeness and latency.",
                              "User libraries: only isolated synthetic profiles and generated tone audio are read."]}
    try:
        with tempfile.TemporaryDirectory(prefix="polymath-voice-upgrade-") as temporary:
            scratch = Path(temporary)
            data, models, home, tmp = (scratch / name for name in ("data", "models", "home", "tmp"))
            for directory in (data, models, home, tmp):
                directory.mkdir()
            env = {key: value for key, value in os.environ.items() if key in ("PATH", "LANG", "LC_ALL", "SYSTEMROOT")}
            env.update(HOME=str(home), TMPDIR=str(tmp), TMP=str(tmp), TEMP=str(tmp),
                       XDG_CACHE_HOME=str(scratch / "cache"), XDG_CONFIG_HOME=str(scratch / "config"),
                       XDG_DATA_HOME=str(scratch / "xdg-data"), HF_HOME=str(models),
                       HF_HUB_CACHE=str(models / "hub"), HUGGINGFACE_HUB_CACHE=str(models / "hub"),
                       HF_DATASETS_CACHE=str(models / "datasets"), TORCH_HOME=str(models / "torch"),
                       VOICEBOX_MODELS_DIR=str(models / "hub"), VOICEBOX_DATA_DIR=str(data),
                       HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1", HF_HUB_DISABLE_TELEMETRY="1",
                       VOICEBOX_CLOUD_ENABLED="0", VOICEBOX_MCP_ENABLED="0",
                       PYTHONDONTWRITEBYTECODE="1", DO_NOT_TRACK="1",
                       NUMBA_CACHE_DIR=str(scratch / "numba"))
            source = scratch / "synthetic-source.wav"
            source.write_bytes(generated_tone())
            original_sha256 = digest(source)
            old = Runtime(previous, scratch, env, output / "previous.log")
            baseline = {}
            try:
                schema = old.start()
                report["previous_version"] = schema["info"]["version"]
                check(report["previous_version"] == args.previous_version,
                      f"Expected previous runtime {args.previous_version}, got {report['previous_version']}")
                report["previous_startup_seconds"] = old.startup_seconds
                for engine, language in (("luxtts", "en"), ("qwen", "ja")):
                    profile = old.request("/profiles", {"name": f"Synthetic upgrade {engine}", "language": language,
                        "description": "Generated metadata fixture; no person's voice", "voice_type": "cloned",
                        "default_engine": engine}, "POST")
                    check(profile.get("default_engine") == engine and profile["language"] == language,
                          "Previous runtime did not store requested engine/language")
                    reference = f"Synthetic {engine} reference words; generated tone only."
                    sample = old.add_sample(profile["id"], source.read_bytes(), reference)
                    check(sample["reference_text"] == reference, "Previous runtime changed reference text")
                    baseline[profile["id"]] = snapshot(old, profile["id"], data)
                report["checks"].append(f"{args.previous_version} API-created LuxTTS and Qwen clone profiles with generated reference samples")
                properties = schema.get("components", {}).get("schemas", {}).get("VoiceProfileCreate", {}).get("properties", {})
                if "design_prompt" in properties:
                    try:
                        designed = old.request("/profiles", {"name": "Synthetic legacy designed voice", "language": "en",
                            "voice_type": "designed", "design_prompt": "A clear and measured adult narrator."}, "POST")
                        baseline[designed["id"]] = snapshot(old, designed["id"], data)
                        report["checks"].append("legacy designed-profile metadata seeded without generation")
                    except urllib.error.HTTPError as error:
                        if error.code not in (400, 422):
                            raise
                        report["not_covered"].append(f"Previous runtime rejected designed-profile creation ({error.code}).")
                else:
                    report["not_covered"].append("Previous runtime schema does not advertise designed profiles.")
            finally:
                old.stop()
                report["previous_exit_code"] = old.process.returncode if old.process else None
            check(old.process is not None and old.process.poll() is not None, "Previous runtime is still running")
            check(not [path for path in models.rglob("*") if path.is_file()], "Previous runtime unexpectedly created model files")
            check(digest(source) == original_sha256, "Previous runtime changed the source tone")
            report["before"] = baseline
            new = Runtime(candidate, scratch, env, output / "candidate.log")
            try:
                schema = new.start()
                report["version"] = schema["info"]["version"]
                check(report["version"].startswith("0.7"), "Candidate runtime is not Voicebox 0.7")
                report["startup_seconds"] = new.startup_seconds
                listed_ids = {profile["id"] for profile in new.request("/profiles")}
                check(listed_ids == set(baseline), "Upgrade lost or unexpectedly added profiles")
                report["after"] = {}
                for profile_id, before in baseline.items():
                    after = snapshot(new, profile_id, data)
                    check(after == before, f"Upgrade changed profile metadata or sample bytes: {profile_id}")
                    report["after"][profile_id] = after
                check(digest(source) == original_sha256, "Upgrade changed the original source tone")
                report["checks"].append("profile IDs, engines, languages, descriptions, sample IDs, reference text and stored audio bytes preserved")
            finally:
                new.stop()
                report["exit_code"] = new.process.returncode if new.process else None
            report["model_files"] = [str(path.relative_to(models)) for path in models.rglob("*") if path.is_file()]
            check(not report["model_files"], "Upgrade unexpectedly created model files")
            report["source_sha256"] = original_sha256
            report["checks"].append("model caches empty; both owned runtimes stopped; source audio unchanged")
            report["status"] = "passed"
    except BaseException as error:
        report.update(status="failed", error=str(error))
        raise
    finally:
        (output / "result.json").write_text(json.dumps(report, indent=2) + "\n")
        print("Evidence:", output / "result.json", flush=True)


if __name__ == "__main__":
    main()
