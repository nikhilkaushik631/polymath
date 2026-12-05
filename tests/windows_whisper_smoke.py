#!/usr/bin/env python3
"""Verify offline Windows Whisper and its supervisor using public JFK audio."""

import argparse
import ctypes
from ctypes import wintypes
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time
import wave


ROOT = Path(__file__).resolve().parents[1]
RUNTIME = ROOT / ".toolchains" / "windows-speech"
SOURCE = ROOT.parent / "speech-engine" / "samples" / "jfk.wav"
SOURCE_SHA256 = "59dfb9a4acb36fe2a2affc14bacbee2920ff435cb13cc314a08c13f66ba7860e"
MODEL_SHA256 = "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb"
MODEL_BYTES = 190_085_487
EXPECTED = "ask not what your country can do for you"
TIMEOUT = 120


def fingerprint(path: Path) -> dict:
    with path.open("rb") as file:
        sha256 = hashlib.file_digest(file, "sha256").hexdigest()
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": sha256}


def owner_creation_ticks() -> int:
    kernel = ctypes.WinDLL("kernel32.dll", use_last_error=True)
    kernel.GetCurrentProcess.restype = wintypes.HANDLE
    times = [wintypes.FILETIME() for _ in range(4)]
    kernel.GetProcessTimes.argtypes = [wintypes.HANDLE] + [ctypes.POINTER(wintypes.FILETIME)] * 4
    kernel.GetProcessTimes.restype = wintypes.BOOL
    if not kernel.GetProcessTimes(kernel.GetCurrentProcess(), *(ctypes.byref(value) for value in times)):
        raise ctypes.WinError(ctypes.get_last_error())
    created = times[0]
    ticks_since_1601 = (created.dwHighDateTime << 32) | created.dwLowDateTime
    return ticks_since_1601 + 504_911_232_000_000_000  # .NET ticks use the year 1 epoch.


def diagnostics(path: Path) -> str:
    with path.open("rb") as file:
        file.seek(max(0, path.stat().st_size - 4000))
        return file.read().decode("utf-8", errors="replace").strip()


def run(mode: str, args: list[str], work: Path, env: dict, *, supervise: bool = False) -> float:
    stdout = work / f"{mode}.stdout.log"
    stderr = work / f"{mode}.stderr.log"
    started = time.monotonic()
    with stdout.open("wb") as output, stderr.open("wb") as errors, subprocess.Popen(
        args,
        cwd=Path(args[0]).parent,
        env=env,
        stdin=subprocess.PIPE if supervise else subprocess.DEVNULL,
        stdout=output,
        stderr=errors,
        creationflags=subprocess.CREATE_NO_WINDOW,
    ) as process:
        try:
            # The supervisor treats stdin EOF as cancellation. Keep it open until exit.
            code = process.wait(timeout=TIMEOUT + 5 if supervise else TIMEOUT)
        except subprocess.TimeoutExpired as error:
            if process.stdin is not None:
                process.stdin.close()
                try:
                    process.wait(timeout=4)
                except subprocess.TimeoutExpired:
                    process.kill()
            else:
                process.kill()
            process.wait(timeout=5)
            raise RuntimeError(f"{mode} timed out\n{diagnostics(stderr)}") from error
        except BaseException:
            process.kill()
            raise
    if code != 0:
        raise RuntimeError(f"{mode} exited with code {code}\n{diagnostics(stderr)}\n{diagnostics(stdout)}")
    return round(time.monotonic() - started, 3)


def transcript_at(path: Path) -> tuple[str, str]:
    if not path.is_file() or not 0 < path.stat().st_size <= 4 * 1024 * 1024:
        raise RuntimeError(f"Missing or invalid transcript from {path.name}")
    transcript = path.read_text(encoding="utf-8-sig").strip()
    normalized = " ".join(re.findall(r"[a-z]+", transcript.casefold()))
    if f" {EXPECTED} " not in f" {normalized} ":
        raise RuntimeError(f"Expected JFK phrase missing from {path.name}: {transcript[:500]!r}")
    return transcript, normalized


def check_source() -> tuple[dict, dict]:
    source = fingerprint(SOURCE)
    if source["sha256"] != SOURCE_SHA256:
        raise ValueError("The public speech-engine/samples/jfk.wav checksum differs from the fixture")
    with wave.open(str(SOURCE), "rb") as sample:
        fmt = sample.getparams()
        if (fmt.nchannels, fmt.sampwidth, fmt.framerate, fmt.comptype) != (1, 2, 16000, "NONE"):
            raise ValueError(f"The JFK fixture must be 16 kHz mono PCM16, found {fmt}")
        if fmt.nframes != 176000 or len(sample.readframes(fmt.nframes)) != 2 * fmt.nframes:
            raise ValueError("The JFK fixture does not contain 11 seconds of PCM audio")
    return source, {"sampleRateHz": fmt.framerate, "channels": 1, "bitsPerSample": 16, "frames": fmt.nframes}


def check_transcription(whisper: Path, model: Path, helper: Path) -> dict:
    qa = Path(os.environ["LOCALAPPDATA"]) / "Polymath" / "qa"
    qa.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="whisper smoke ", dir=qa) as directory:
        work = Path(directory)
        profile = work / "test profile"
        dictation = profile / "dictation"
        dictation.mkdir(parents=True)
        env = {**os.environ, "POLYMATH_DATA_DIR": str(profile)}
        direct_audio = work / "public JFK sample.wav"
        shutil.copyfile(SOURCE, direct_audio)
        direct_prefix = work / "direct transcript"
        direct_seconds = run("direct", [
            str(whisper), "-m", str(model), "-f", str(direct_audio), "-l", "en",
            "-ng", "-t", "4", "-nt", "-np", "-otxt", "-of", str(direct_prefix),
        ], work, env)
        direct, direct_normalized = transcript_at(direct_prefix.with_suffix(".txt"))
        if fingerprint(direct_audio)["sha256"] != SOURCE_SHA256:
            raise RuntimeError("Direct Whisper modified its copy of the public sample")

        pid = os.getpid()
        stem = dictation / f"polymath-dictation-{pid}-{time.time_ns()}"
        audio = stem.with_suffix(".wav")
        marker = stem.with_suffix(".job")
        prefix = stem.with_suffix(".transcript")
        transcript = prefix.with_suffix(".transcript.txt")
        marker_bytes = f"polymath-in-app-dictation-v1\n{owner_creation_ticks()}".encode("utf-8")
        marker.write_bytes(marker_bytes)
        shutil.copyfile(SOURCE, audio)
        supervisor_seconds = run("supervisor", [
            str(helper), "--transcribe", str(pid), str(whisper), str(model), str(audio),
            str(prefix), "en", "--timeout", str(TIMEOUT),
        ], work, env, supervise=True)
        if audio.exists():
            raise RuntimeError("The supervisor did not remove its completed WAV")
        if marker.read_bytes() != marker_bytes:
            raise RuntimeError("The supervisor journal changed before transcript consumption")
        supervised, supervised_normalized = transcript_at(transcript)
        transcript.unlink()
        marker.unlink()
        if any(dictation.iterdir()):
            raise RuntimeError("Dictation artifacts remained after owner cleanup")

        result = {
            "direct": {"seconds": direct_seconds, "transcript": direct, "normalizedTranscript": direct_normalized},
            "supervisor": {
                "seconds": supervisor_seconds, "transcript": supervised,
                "normalizedTranscript": supervised_normalized,
                "removedOwnedWav": True, "retainedJournalUntilConsumption": True,
            },
            "ownerCleanupRemovedTranscriptAndJournal": True,
        }
    if work.exists():
        raise RuntimeError("Private QA directory remained after test cleanup")
    return {**result, "isolatedProfileRemoved": True}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--whisper", type=Path, default=RUNTIME / "bin" / "whisper-cli.exe")
    parser.add_argument("--model", type=Path, default=RUNTIME / "models" / "ggml-small-q5_1.bin")
    parser.add_argument("--helper", type=Path, required=True, help="Built PolymathWindowsSpeech.exe")
    parser.add_argument("--preflight", action="store_true", help="Verify inputs without running an executable")
    parser.add_argument("--receipt", type=Path, help="Write a new JSON receipt at this path")
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("This smoke test requires Windows")
    try:
        whisper, model, helper = (path.resolve(strict=True) for path in (args.whisper, args.model, args.helper))
        source, wav = check_source()
        model_info = fingerprint(model)
        if model_info["bytes"] != MODEL_BYTES or model_info["sha256"] != MODEL_SHA256:
            raise ValueError("Whisper model differs from the pinned multilingual small-q5_1 model")
        receipt = {
            "status": "preflight" if args.preflight else "pass",
            "whisper": fingerprint(whisper), "model": model_info, "helper": fingerprint(helper),
            "source": source, "wav": wav,
        }
        if not args.preflight:
            try:
                receipt.update(check_transcription(whisper, model, helper))
            finally:
                if fingerprint(SOURCE)["sha256"] != source["sha256"]:
                    raise RuntimeError("The original public sample changed during the smoke test")
            receipt["sourceUnchanged"] = True
        output = json.dumps(receipt, indent=2) + "\n"
        if args.receipt:
            with args.receipt.open("x", encoding="utf-8") as file:
                file.write(output)
        print(output, end="")
    except (KeyError, OSError, ValueError, RuntimeError, wave.Error, subprocess.SubprocessError) as error:
        raise SystemExit(f"Whisper smoke failed: {error}") from error


if __name__ == "__main__":
    main()
