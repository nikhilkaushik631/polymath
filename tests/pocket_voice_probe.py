#!/usr/bin/env python3
"""Opt-in Pocket TTS runtime probe; never changes Polymath's voices or plays audio."""
import argparse
import array
import hashlib
import http.client
import json
import math
from pathlib import Path
import socket
import struct
import subprocess
import sys
import time
import urllib.parse


# Original, fixed text: safe to keep with reproducible benchmark receipts.
TEXT = (
    "The afternoon train arrived beside a quiet garden. Maya opened her notebook "
    "and checked the meeting time: quarter past three. There were twelve drawings, "
    "two photographs, and a letter from her brother. She read the letter slowly, "
    "then smiled. Could they finish the project before Friday? Perhaps they could. "
    "Outside, the rain had stopped, and sunlight reached the far end of the platform. "
    "She packed everything carefully, closed the blue bag, and walked toward the exit."
)


def exact(response, count):
    data = response.read(count)
    if len(data) != count:
        raise ValueError("Truncated WAV stream")
    return data


def pcm_header(response):
    header = exact(response, 12)
    if header[:4] != b"RIFF" or header[8:] != b"WAVE":
        raise ValueError("Expected RIFF/WAVE stream")
    fmt = None
    consumed = 12
    while consumed < 65536:
        tag, size = struct.unpack("<4sI", exact(response, 8))
        consumed += 8
        if tag == b"data":
            if fmt is None or fmt[0] != 1 or fmt[1] != 1 or fmt[5] != 16:
                raise ValueError("Expected mono 16-bit PCM")
            return fmt[2]
        if size > 65536 - consumed:
            raise ValueError("Oversized WAV header")
        payload = exact(response, size + size % 2)
        consumed += len(payload)
        if tag == b"fmt ":
            if size < 16:
                raise ValueError("Invalid WAV format")
            fmt = struct.unpack("<HHIIHH", payload[:16])
    raise ValueError("Missing WAV data")


def rss_mib(process):
    result = subprocess.check_output(
        ["ps", "-o", "rss=", "-p", str(process.pid)], text=True
    )
    return round(int(result.strip()) / 1024, 2)


def request(port, text, abort=False):
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=20)
    started = time.monotonic()
    try:
        connection.request("POST", "/tts", urllib.parse.urlencode({"text": text}),
                           {"Content-Type": "application/x-www-form-urlencoded"})
        response = connection.getresponse()
        if response.status != 200:
            raise RuntimeError(f"TTS returned HTTP {response.status}")
        rate = pcm_header(response)
        first = exact(response, rate // 10 * 2)
        first_time = time.monotonic() - started
        if abort:
            # Explicit shutdown prevents the HTTP client retaining a live response.
            if connection.sock:
                connection.sock.shutdown(socket.SHUT_RDWR)
            response.close()
            return {"first_100ms_pcm_seconds": round(first_time, 4)}
        data = bytearray(first)
        while True:
            if time.monotonic() - started > 30:
                raise TimeoutError("Generation exceeded 30 seconds")
            block = response.read(4096)
            if not block:
                break
            data.extend(block)
            if len(data) > rate * 2 * 120:
                raise ValueError("Audio exceeded two-minute probe limit")
        elapsed = time.monotonic() - started
        samples = array.array("h", data)
        if sys.byteorder != "little":
            samples.byteswap()
        rms = math.sqrt(sum(float(x) ** 2 for x in samples) / max(1, len(samples))) / 32768
        if rms < 0.001:
            raise ValueError("Generation was effectively silent")
        return {
            "first_100ms_pcm_seconds": round(first_time, 4),
            "complete_seconds": round(elapsed, 4),
            "audio_seconds": round(len(samples) / rate, 4),
            "sample_rate": rate,
            "rms": round(rms, 6),
            "pcm_sha256": hashlib.sha256(data).hexdigest(),
        }
    finally:
        connection.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True, help="New results directory")
    parser.add_argument("--voice", default="alba", help="Preset or permitted local voice embedding")
    parser.add_argument("--language", default="english_18m_2026-10")
    parser.add_argument("--trials", type=int, default=8, choices=range(2, 21))
    args = parser.parse_args()
    binary = args.binary.expanduser().resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=False)
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    receipt = {
        "status": "started", "voice": args.voice, "language": args.language,
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "text": TEXT, "trials": [],
        "scope": "Isolated runtime; PCM availability, not audible onset or app integration",
    }
    with (args.output / "engine.log").open("w") as log:
        started = time.monotonic()
        process = subprocess.Popen(
            [str(binary), "serve", "--host", "127.0.0.1", "--port", str(port),
             "--language", args.language, "--default-voice", args.voice],
            stdout=log, stderr=log,
        )
        try:
            while True:
                connection = http.client.HTTPConnection("127.0.0.1", port, timeout=1)
                try:
                    connection.request("GET", "/health")
                    response = connection.getresponse()
                    if response.status == 200:
                        response.read()
                        break
                except (OSError, http.client.HTTPException):
                    pass
                finally:
                    connection.close()
                if process.poll() is not None or time.monotonic() - started > 45:
                    raise RuntimeError("Engine did not become ready within 45 seconds")
                time.sleep(0.02)
            receipt["ready_seconds"] = round(time.monotonic() - started, 4)
            receipt["ready_rss_mib"] = rss_mib(process)
            for _ in range(args.trials):
                row = request(port, TEXT)
                row["rss_mib"] = rss_mib(process)
                receipt["trials"].append(row)
                print(json.dumps(row), flush=True)
            receipt["cancelled_request"] = request(port, TEXT * 20, abort=True)
            receipt["request_after_cancel"] = request(port, TEXT)
            receipt["final_rss_mib"] = rss_mib(process)
            receipt["status"] = "completed"
        except Exception as error:
            receipt["status"] = "failed"
            receipt["error"] = str(error)
            raise
        finally:
            stopped = time.monotonic()
            process.terminate()
            try:
                process.wait(timeout=5)
                receipt["forced_kill"] = False
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
                receipt["forced_kill"] = True
            receipt["shutdown_seconds"] = round(time.monotonic() - stopped, 4)
            receipt["child_reaped"] = process.poll() is not None
            (args.output / "results.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()
