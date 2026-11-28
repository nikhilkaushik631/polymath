#!/usr/bin/env python3
"""Check the explicitly supplied local runtime with synthetic audio and no TTS weights."""
import argparse
import hashlib
import io
import json
import math
import os
from pathlib import Path
import socket
import signal
import sqlite3
import struct
import subprocess
import tempfile
import time
import urllib.error
import urllib.request
import uuid
import wave


def stop_owned_group(process):
    """Reap only the session created by this test, including a one-file child."""
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(process.pid, sig)
        except ProcessLookupError:
            break
        deadline = time.monotonic() + 5
        while time.monotonic() < deadline:
            process.poll()
            try:
                os.killpg(process.pid, 0)
            except ProcessLookupError:
                return
            time.sleep(.1)
    process.wait(timeout=5)
    try:
        os.killpg(process.pid, 0)
    except ProcessLookupError:
        return
    raise RuntimeError("Test-owned runtime process group remains alive")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--lean", action="store_true", help="Require the Polymath selected-engine runtime and frozen import check")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    with binary.open("rb") as stream:
        report = {"binary": str(binary), "sha256": hashlib.file_digest(stream, "sha256").hexdigest(), "checks": []}
    process = None
    with tempfile.TemporaryDirectory(prefix="polymath-voice-runtime-") as directory:
        scratch = Path(directory)
        data = scratch / "data"
        data.mkdir()
        model_cache = scratch / "models"
        env = dict(os.environ, HOME=str(scratch), TMPDIR=str(scratch), HF_HOME=str(model_cache),
                   HF_HUB_CACHE=str(model_cache / "hub"), VOICEBOX_MODELS_DIR=str(model_cache / "hub"),
                   TORCH_HOME=str(model_cache / "torch"), XDG_CACHE_HOME=str(scratch / "cache"),
                   HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1", HF_HUB_DISABLE_TELEMETRY="1",
                   VOICEBOX_CLOUD_ENABLED="0", VOICEBOX_MCP_ENABLED="0", PYTHONDONTWRITEBYTECODE="1")
        with socket.socket() as listener:
            listener.bind(("127.0.0.1", 0))
            port = listener.getsockname()[1]
        base = f"http://127.0.0.1:{port}"
        opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))

        def request(path, body=None, method="GET", raw=False):
            payload = None if body is None else json.dumps(body).encode()
            req = urllib.request.Request(base + path, data=payload, method=method,
                                         headers={"Content-Type": "application/json"})
            with opener.open(req, timeout=180 if raw else 30) as response:
                content = response.read(16 * 1024 * 1024)
            return content if raw else json.loads(content)

        started = time.monotonic()
        try:
            if args.lean:
                with (output / "imports.log").open("w") as import_log:
                    imports = subprocess.Popen([str(binary), "--polymath-check-imports"],
                                               cwd=scratch, env=env, stdout=import_log,
                                               stderr=subprocess.STDOUT, start_new_session=True)
                    try:
                        code = imports.wait(timeout=240)
                        if code != 0:
                            raise RuntimeError(f"Frozen import check exited {code}; see imports.log")
                    finally:
                        stop_owned_group(imports)
                lines = (output / "imports.log").read_text().splitlines()
                receipts = [line.removeprefix("POLYMATH_IMPORT_CHECK=") for line in lines
                            if line.startswith("POLYMATH_IMPORT_CHECK=")]
                if len(receipts) != 1:
                    raise RuntimeError("Frozen dependency import check did not produce one receipt")
                report["imports"] = json.loads(receipts[0])
                if report["imports"].get("status") != "passed" or report["imports"].get("model_files") != []:
                    raise RuntimeError("Frozen dependency import check failed")
                report["checks"].append("retained frozen engine imports; excluded packages absent; no model files")
            started = time.monotonic()
            with (output / "server.log").open("w") as log:
                process = subprocess.Popen([str(binary), "--host", "127.0.0.1", "--port", str(port),
                                            "--data-dir", str(data), "--parent-pid", str(os.getpid())],
                                           cwd=scratch, env=env, stdout=log, stderr=log, start_new_session=True)
                while True:
                    if process.poll() is not None:
                        raise RuntimeError(f"Runtime exited with {process.returncode}; see server.log")
                    try:
                        report["server"] = request("/")
                        break
                    except (OSError, urllib.error.URLError):
                        if time.monotonic() - started > 180:
                            raise TimeoutError("Runtime startup exceeded 180 seconds")
                        time.sleep(.5)
                report["startup_seconds"] = round(time.monotonic() - started, 3)
                schema = request("/openapi.json")
                assert schema["info"]["version"].startswith("0.7"), schema["info"]
                try:
                    request("/mcp/", {"jsonrpc": "2.0", "id": 1, "method": "initialize"}, "POST")
                except urllib.error.HTTPError as error:
                    assert error.code == 404, error
                else:
                    raise AssertionError("Bundled voice runtime exposed an agent endpoint")
                report["checks"].append("independent MCP agent endpoint disabled")
                report["models"] = request("/models/status")
                if args.lean:
                    statuses = report["models"]["models"]
                    available = {item["engine"] for item in statuses if item["available"]}
                    expected = {"qwen", "qwen_custom_voice", "qwen_voice_design", "luxtts", "chatterbox", "omnivoice"}
                    assert available == expected, (available, expected)
                    for engine in ("kokoro", "tada", "chatterbox_turbo"):
                        matches = [item for item in statuses if item["engine"] == engine]
                        assert matches and all(not item["available"] and "not included" in item["unavailable_reason"] for item in matches), matches
                    forbidden = ("/transcribe", "/llm", "/capture", "/captures", "/channels",
                                 "/cloud", "/settings", "/speak", "/mcp", "/v1")
                    backend_tools = ("/backend/cuda", "/backend/rocm", "/backend/download-cuda", "/backend/download-rocm")
                    for path in schema["paths"]:
                        assert not any(path == prefix or path.startswith(prefix + '/') for prefix in forbidden), path
                        assert not path.startswith(backend_tools), path
                    report["checks"].append("six retained engine capabilities; three omitted engines unavailable; unused routes absent")
                designed = request("/profiles", {"name": "Synthetic designed voice", "language": "en",
                    "voice_type": "designed", "default_engine": "qwen_voice_design",
                    "design_prompt": "A calm, clear adult narrator."}, "POST")
                profile_id = designed["id"]
                edited = request(f"/profiles/{profile_id}", {"name": designed["name"], "language": "en",
                    "voice_type": "designed", "default_engine": "qwen_voice_design",
                    "design_prompt": "A warm, measured adult narrator."}, "PUT")
                assert edited["design_prompt"] == "A warm, measured adult narrator."
                omni = request("/profiles", {"name": "Synthetic OmniVoice", "language": "en",
                    "voice_type": "cloned", "default_engine": "omnivoice"}, "POST")
                assert omni["default_engine"] == "omnivoice"
                report["checks"].append("designed profile create/edit and OmniVoice profile creation")
                if args.lean:
                    history_before = request("/history")
                    tasks_before = request("/tasks/active")
                    for engine in ("kokoro", "tada", "chatterbox_turbo"):
                        try:
                            request("/generate", {"profile_id": omni["id"], "text": "Must not synthesize.",
                                    "language": "en", "engine": engine, "personality": False}, "POST")
                        except urllib.error.HTTPError as error:
                            detail = json.loads(error.read(65536))["detail"]
                            assert error.code == 400 and "not included" in detail and engine in detail, (error.code, detail)
                        else:
                            raise AssertionError(f"Omitted engine {engine} accepted generation")
                    assert request("/history") == history_before, "Rejected generation created history"
                    assert request("/tasks/active") == tasks_before, "Rejected generation changed active tasks"
                    report["checks"].append("omitted engines rejected before generation; no history created or remapping")

                # Exercise the frozen librosa/numba audio path, including resampling,
                # using a generated tone rather than any person's recording.
                tone = io.BytesIO()
                with wave.open(tone, "wb") as wav:
                    wav.setparams((1, 2, 22050, 5 * 22050, "NONE", "not compressed"))
                    wav.writeframes(b"".join(struct.pack("<h", int(2400 * math.sin(2 * math.pi * 440 * i / 22050)))
                                             for i in range(5 * 22050)))
                boundary = "polymath-synthetic-" + uuid.uuid4().hex
                multipart = (f"--{boundary}\r\nContent-Disposition: form-data; name=\"reference_text\"\r\n\r\nSynthetic tone fixture.\r\n"
                             f"--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"tone.wav\"\r\nContent-Type: audio/wav\r\n\r\n").encode()
                multipart += tone.getvalue() + f"\r\n--{boundary}--\r\n".encode()
                upload = urllib.request.Request(base + f"/profiles/{omni['id']}/samples", data=multipart,
                    headers={"Content-Type": f"multipart/form-data; boundary={boundary}"}, method="POST")
                with opener.open(upload, timeout=120) as response:
                    sample = json.load(response)
                assert sample["profile_id"] == omni["id"]
                report["checks"].append("synthetic sample upload and frozen audio preprocessing")

                # Seed only the temporary runtime's database; synthesis is intentionally absent.
                audio = data / "fixture.wav"
                with wave.open(str(audio), "wb") as wav:
                    wav.setparams((1, 2, 24000, 24000, "NONE", "not compressed"))
                    wav.writeframes(b"\x00\x00" * 24000)
                generation_ids = [str(uuid.uuid4()), str(uuid.uuid4())]
                with sqlite3.connect(data / "voicebox.db") as db:
                    for index, generation_id in enumerate(generation_ids):
                        db.execute("INSERT INTO generations (id,profile_id,text,language,audio_path,duration,engine,status,is_favorited,source,created_at) VALUES (?,?,?,?,?,?,?,?,?,?,?)",
                                   (generation_id, profile_id, f"Chapter {index + 1}.", "en", str(audio), 1.0,
                                    "qwen_voice_design", "completed", 0, "manual", "2026-01-01 00:00:00"))
                story = request("/stories", {"name": "Synthetic audiobook"}, "POST")
                story_id = story["id"]
                for generation_id in generation_ids:
                    request(f"/stories/{story_id}/items", {"generation_id": generation_id}, "POST")
                reordered = request(f"/stories/{story_id}/items/reorder", {"generation_ids": generation_ids[::-1]}, "PUT")
                assert [item["generation_id"] for item in reordered] == generation_ids[::-1]
                report["checks"].append("story assembly and reorder")
                report["exports"] = {}
                for extension in ("wav", "mp3", "m4b"):
                    content = request(f"/stories/{story_id}/export-audio?format={extension}&chapters=auto", raw=True)
                    exported = scratch / f"book.{extension}"
                    exported.write_bytes(content)
                    probe = json.loads(subprocess.check_output(["ffprobe", "-v", "error", "-show_format", "-show_chapters", "-of", "json", str(exported)], text=True, timeout=30))
                    assert float(probe["format"]["duration"]) >= 1.9
                    if extension == "m4b":
                        assert len(probe["chapters"]) == 2, probe
                    report["exports"][extension] = {"bytes": len(content), "duration": probe["format"]["duration"], "chapters": len(probe.get("chapters", []))}
                request(f"/stories/{story_id}", method="DELETE")
                request(f"/profiles/{profile_id}", method="DELETE")
                request(f"/profiles/{omni['id']}", method="DELETE")
                report["checks"].append("WAV/MP3/M4B export; M4B chapter round trip")
                report["model_files"] = [str(p.relative_to(model_cache)) for p in model_cache.rglob("*") if p.is_file()]
                assert not report["model_files"], report["model_files"]
                report["status"] = "passed"
        except BaseException as error:
            report["status"] = "failed"
            report["error"] = str(error)
            raise
        finally:
            if process is not None and process.poll() is None:
                try:
                    request("/shutdown", method="POST")
                except Exception:
                    pass
                try:
                    process.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    pass
            if process is not None:
                stop_owned_group(process)
            report["exit_code"] = process.returncode if process else None
            (output / "result.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
