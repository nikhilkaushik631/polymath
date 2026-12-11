#!/usr/bin/env python3
"""Independent bounded audio verification using generated PCM and signal math.

No reference code or Rust-computed golden outputs. WAV sample widths/values are
parsed directly; timing effects are checked with duration, zero crossings and a
DFT projection, not filter strings. FFprobe and PNG decoding are independent of
the application. This lane does not assert physical audibility or package parity.
Only the parent runner may execute this after allocating the single build slot.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import traceback

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3
CAP = 96 * 1024**2
spec = importlib.util.spec_from_file_location("media_qa_helpers", ROOT / "tests/media_tools_smoke.py")
helpers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(helpers)


def chunk(name, data):
    return name + struct.pack("<I", len(data)) + data + b"\0" * (len(data) % 2)


def write_wave(path, rate, seconds, values, encoding="pcm16", tags=None):
    """Original fixture writer; interleaved sample functions return amplitude."""
    bits, kind = {"pcm16": (16, 1), "pcm24": (24, 1), "float32": (32, 3)}[encoding]
    width, channels = bits // 8, len(values)
    pcm = bytearray()
    for i in range(round(rate * seconds)):
        for function in values:
            value = function(i / rate)
            if kind == 3:
                pcm.extend(struct.pack("<f", value))
            else:
                number = max(-(1 << (bits - 1)), min((1 << (bits - 1)) - 1, round(value * (1 << (bits - 1)))))
                pcm.extend(number.to_bytes(width, "little", signed=True))
    fmt = struct.pack("<HHIIHH", kind, channels, rate, rate * channels * width, channels * width, bits)
    body = b"WAVE" + chunk(b"fmt ", fmt) + chunk(b"data", pcm)
    if tags:
        body += chunk(b"LIST", b"INFO" + b"".join(chunk(key.encode(), value.encode() + b"\0") for key, value in tags.items()))
    path.write_bytes(b"RIFF" + struct.pack("<I", len(body)) + body)


def fixtures(directory):
    directory.mkdir()
    paths = {}
    def make(name, rate, seconds, functions, **kwargs):
        paths[name] = directory / (name + ".wav")
        write_wave(paths[name], rate, seconds, functions, **kwargs)
    stereo = [lambda t: .25, lambda t: -.125]
    make("stereo", 44100, 1, stereo)
    make("source24", 44100, 1, stereo, encoding="pcm24")
    make("sourcefloat", 44100, 1, stereo, encoding="float32")
    make("mono", 48000, 1, [lambda t: .25])
    make("tone", 48000, 4, [lambda t: .25 * math.sin(2 * math.pi * 440 * t)])
    make("dc4", 48000, 4, [lambda t: .25])
    make("long", 8000, 120, [lambda t: 12000 / 32768])
    make("clip", 44100, 1, [lambda t: .75, lambda t: -.5])
    make("stats", 44100, 1, [lambda t: .25, lambda t: .5 if t < .5 else 0])
    make("silence", 8000, 1, [lambda t: 0, lambda t: 0])
    make("overrange", 8000, 1, [lambda t: 1.25, lambda t: -1.5], encoding="float32")
    make("tags", 8000, 1, [lambda t: 0], tags={"INAM": "Synthetic <title> & only", "IART": "QA generated artist", "ICMT": "x" * 3000})
    return paths


def wave_samples(path):
    """RIFF parser independent of FFmpeg's probe and application's encoder."""
    raw = path.read_bytes()
    assert raw[:4] == b"RIFF" and raw[8:12] == b"WAVE", path
    offset, found = 12, {}
    while offset + 8 <= len(raw):
        name, size = raw[offset:offset + 4], struct.unpack_from("<I", raw, offset + 4)[0]
        assert offset + 8 + size <= len(raw), (path, name, size)
        found[name] = raw[offset + 8:offset + 8 + size]
        offset += 8 + size + size % 2
    fmt, data = found[b"fmt "], found[b"data"]
    kind, channels, rate, byte_rate, align, bits = struct.unpack_from("<HHIIHH", fmt)
    if kind == 65534:
        assert len(fmt) >= 40
        kind = struct.unpack_from("<I", fmt, 24)[0]
    assert kind in (1, 3) and bits in (16, 24, 32), (path, kind, bits)
    width = bits // 8
    assert align == width * channels and byte_rate == rate * align
    assert len(data) % align == 0
    if kind == 3:
        assert bits == 32
        samples = [x[0] for x in struct.iter_unpack("<f", data)]
    else:
        samples = [int.from_bytes(data[i:i + width], "little", signed=True) / (1 << (bits - 1)) for i in range(0, len(data), width)]
    assert all(math.isfinite(value) for value in samples), path
    return {"kind": kind, "bits": bits, "channels": channels, "rate": rate,
            "duration": len(data) / byte_rate, "samples": samples}


def jobs(sources, output):
    plan = []
    def add(name, source="stereo", **options):
        extension = "png" if options.get("tool") == "waveform-export" else "wav"
        job = {"id": name, "tool": "audio-process", "sources": [str(sources[source])], "output": str(output / f"{name}.{extension}"), **options}
        plan.append(job)
    for encoding in ("pcm16", "pcm24", "float32"):
        add("depth-" + encoding, wav_encoding=encoding)
        add("boost-" + encoding, "clip", wav_encoding=encoding, audio_gain=2)
    add("decode24", "source24")
    add("decodefloat", "sourcefloat")
    for rate in (8000, 48000, 96000):
        add("rate-" + str(rate), output_sample_rate=rate)
    add("mix", channels="mono")
    add("swap", channel_routing="swap_stereo")
    add("left", channel_routing="left", channels="mono")
    add("right", channel_routing="right", channels="mono")
    add("duplicate", "mono")
    for kind, settings in (("speed", (.25, 1, 4)), ("tempo", (.25, .5, 1, 2, 4)), ("pitch", (-12, 0, .5, 12))):
        for value in settings:
            add(f"{kind}-{value}", "tone", channels="mono", transform={"kind": kind, "semitones" if kind == "pitch" else "factor": value})
    add("speed-fades", "dc4", channels="mono", transform={"kind": "speed", "factor": 2}, fade_in=.5, fade_out=.5)
    add("transformed-preview", "long", action="preview", channels="mono", transform={"kind": "speed", "factor": 2}, fade_in=45, fade_out=15)
    for source in ("stats", "silence", "overrange"):
        add("measure-" + source, source, action="waveform")
    add("metadata", "tags", action="probe")
    for name, width, height in (("wave-image", 480, 160), ("wave-minimum", 320, 128)):
        add(name, "stats", tool="waveform-export", waveform_options={"width": width, "height": height, "foreground": [201, 33, 99], "background": [12, 24, 48]})
    invalid = [
        ("speed-low", {"transform": {"kind": "speed", "factor": .24}}),
        ("speed-high", {"transform": {"kind": "speed", "factor": 4.01}}),
        ("tempo-low", {"transform": {"kind": "tempo", "factor": .24}}),
        ("pitch-high", {"transform": {"kind": "pitch", "semitones": 12.5}}),
        ("pitch-off-step", {"transform": {"kind": "pitch", "semitones": .25}}),
        ("rate-low", {"output_sample_rate": 7999}),
        ("rate-high", {"output_sample_rate": 192001}),
        ("swap-mono", {"channel_routing": "swap_stereo", "channels": "mono"}),
        ("result-fades", {"transform": {"kind": "speed", "factor": 4}, "fade_in": .2, "fade_out": .2}),
    ]
    for name, options in invalid:
        add("invalid-" + name, error=True, **options)
    add("invalid-right-mono", "mono", channel_routing="right", error=True)
    for name, width, height in (("width", 319, 128), ("height", 320, 1025)):
        add("invalid-wave-" + name, "stats", tool="waveform-export", waveform_options={"width": width, "height": height, "foreground": [201, 33, 99], "background": [12, 24, 48]}, error=True)
    add("collision", error=True)
    add("cancelled", cancel=True, error=True)
    add("source-alias", output=str(sources["stereo"]), error=True)
    add("wave-collision", "stats", tool="waveform-export", error=True)
    assert len(plan) <= 64
    return plan


def constant_check(info, expected, tolerance):
    assert info["channels"] == len(expected)
    for channel, value in enumerate(expected):
        actual = info["samples"][channel::len(expected)]
        assert actual and max(abs(sample - value) for sample in actual) <= tolerance, (channel, value, min(actual), max(actual))


def dominant_frequency(info, expected):
    samples, rate = info["samples"][::info["channels"]], info["rate"]
    start = int(len(samples) * .25)
    segment = samples[start:min(start + rate, int(len(samples) * .8))]
    stride = max(1, rate // 12000)
    segment, rate = segment[::stride], rate / stride
    assert len(segment) > 100
    crossings = [i - a / (b - a) for i, (a, b) in enumerate(zip(segment, segment[1:])) if a <= 0 < b]
    assert len(crossings) >= 4
    estimated = rate * (len(crossings) - 1) / (crossings[-1] - crossings[0])
    assert abs(estimated - expected) / expected < .012, (estimated, expected)
    real = sum(value * math.cos(2 * math.pi * expected * i / rate) for i, value in enumerate(segment))
    imag = sum(value * math.sin(2 * math.pi * expected * i / rate) for i, value in enumerate(segment))
    amplitude = 2 * math.hypot(real, imag) / len(segment)
    assert .17 < amplitude < .31, (expected, amplitude)
    return {"estimated_hz": estimated, "expected_hz": expected, "projection_amplitude": amplitude}


def verify(sources, output, plan, outcomes, checks):
    results = {row["id"]: row for row in outcomes}
    waves = {}
    for job in plan:
        name = job["id"]
        if not job.get("error") and job.get("action", "export") not in ("waveform", "probe") and job["tool"] != "waveform-export":
            waves[name] = wave_samples(Path(job["output"]))
    for encoding, bits, kind in (("pcm16", 16, 1), ("pcm24", 24, 1), ("float32", 32, 3)):
        info = waves["depth-" + encoding]
        assert (info["bits"], info["kind"], info["rate"], info["duration"]) == (bits, kind, 44100, 1)
        constant_check(info, [.25, -.125], 1 / (1 << 23))
        boosted = waves["boost-" + encoding]
        constant_check(boosted, [1.5 if kind == 3 else 1 - 1 / (1 << (bits - 1)), -1], 1 / (1 << (bits - 1)))
    for name in ("decode24", "decodefloat"):
        constant_check(waves[name], [.25, -.125], 1 / 32768)
    checks.append("Direct RIFF headers/complete samples: PCM16,PCM24,FLOAT32 output and input, source-rate preservation; integer clipping versus float headroom")
    for rate in (8000, 48000, 96000):
        info = waves["rate-" + str(rate)]
        assert info["rate"] == rate and abs(info["duration"] - 1) <= 1 / rate
        constant_check(info, [.25, -.125], 2 / 32768)
    for name, expected in (("mix", [.0625]), ("swap", [-.125, .25]), ("left", [.25]), ("right", [-.125]), ("duplicate", [.25, .25])):
        constant_check(waves[name], expected, 1 / 32768)
    checks.append("Resampling8k/48k/96k preserves1-second DC and five channel routes preserve independent amplitudes/order")
    frequency_receipts = {}
    for job in plan:
        transform = job.get("transform", {})
        name = job["id"]
        if name not in waves or not name.startswith(("speed-", "tempo-", "pitch-")) or name == "speed-fades":
            continue
        kind = transform["kind"]
        value = transform.get("factor", transform.get("semitones"))
        duration = 4 if kind == "pitch" else 4 / value
        frequency = 440 * (2 ** (value / 12) if kind == "pitch" else value if kind == "speed" else 1)
        info = waves[name]
        # Windowed tempo processing has a small bounded tail difference.
        tolerance = .002 if kind == "speed" else max(.08, duration * .015)
        assert abs(info["duration"] - duration) <= tolerance, (name, info["duration"], duration, tolerance)
        frequency_receipts[name] = dominant_frequency(info, frequency)
        if (kind in ("speed", "tempo") and value == 1) or (kind == "pitch" and value == 0):
            assert info["samples"] == wave_samples(sources["tone"])["samples"], name
    checks.append({"timing_and_pitch": frequency_receipts})
    for name, expected_duration, amplitude, points in (
        ("speed-fades", 2, .25, ((.125, .25), (1, 1), (1.875, .25))),
        ("transformed-preview", 30, 12000 / 32768, ((10, 10 / 45), (27, 27 / 45), (29.75, 29.75 / 45))),
    ):
        info = waves[name]
        assert abs(info["duration"] - expected_duration) < .002
        for second, factor in points:
            actual = info["samples"][round(second * info["rate"])]
            assert abs(actual - amplitude * factor) < 3 / 32768, (name, second, actual, amplitude * factor)
    checks.append("Fades use transformed output time;30-second preview preserves full60-second transform/fade graph")
    for source, peak, rms in (("stats", .5, math.sqrt(.09375)), ("overrange", 1.5, math.sqrt((1.25 ** 2 + 1.5 ** 2) / 2))):
        result = results["measure-" + source]["result"]
        assert abs(result["peak_dbfs"] - 20 * math.log10(peak)) < .002, result
        assert abs(result["rms_dbfs"] - 20 * math.log10(rms)) < .002, result
        assert 0 < len(result["peaks"]) <= 512 and all(0 <= n <= 1 for n in result["peaks"])
    silent = results["measure-silence"]["result"]
    assert silent["peak_dbfs"] is None and silent["rms_dbfs"] is None and not any(silent["peaks"])
    metadata = results["metadata"]["result"]
    assert metadata["tags"]["title"] == "Synthetic <title> & only" and metadata["tags"]["artist"] == "QA generated artist", metadata
    assert metadata["metadata_truncated"] and len(metadata["tags"]["comment"].encode()) <= 2048, metadata
    stream = metadata["streams"][0]
    assert stream["sample_format"] == "s16" and stream["bits_per_sample"] == 16, stream
    checks.append("Whole-stream peak/RMS include both channels; silent metrics are null; float overrange retains positive dBFS; bounded tags/precision reported")
    for name, width, height in (("wave-image", 480, 160), ("wave-minimum", 320, 128)):
        path = output / (name + ".png")
        info = helpers.ffprobe(path)["streams"][0]
        assert (info["width"], info["height"]) == (width, height)
        raw = helpers.ffmpeg("-i", str(path), "-frames:v", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1")
        assert len(raw) == width * height * 3
        pixels = [raw[i:i + 3] for i in range(0, len(raw), 3)]
        foreground, background = bytes([201, 33, 99]), bytes([12, 24, 48])
        assert all(pixels[index] == background for index in (0, width - 1, width * (height - 1), width * height - 1))
        assert foreground in pixels and set(pixels) <= {foreground, background}
    checks.append("Independent PNG decode: exact requested dimensions, foreground/background RGB and clean corner margins")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--reserve-gib", type=int, choices=(2,3), default=3, help="Explicit reserve for bounded component tests; default3GiB")
    args = parser.parse_args()
    reserve = args.reserve_gib * 1024**3
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    report = {"status": "running", "scope": __doc__.strip(), "checks": [], "free_before": shutil.disk_usage(ROOT).free}
    report["reserve_bytes"] = reserve
    try:
        assert report["free_before"] >= reserve + CAP, "Configured reserve plus96MiB evidence budget"
        sources = fixtures(output / "sources")
        source_hashes = {name: helpers.digest(path) for name, path in sources.items()}
        plan = jobs(sources, output)
        sentinels = [output / "collision.wav", output / "wave-collision.png"]
        for path in sentinels:
            path.write_bytes(b"Existing synthetic destination must not change.\n")
        sentinel_hashes = {str(path): helpers.digest(path) for path in sentinels}
        request, response = output / "requests.json", output / "responses.json"
        request.write_text(json.dumps(plan, indent=2) + "\n")
        env = {**os.environ, "POLYMATH_MEDIA_TOOLS_REQUEST": str(request), "POLYMATH_MEDIA_TOOLS_RESPONSE": str(response)}
        with (output / "exchange.log").open("xb") as log:
            completed = subprocess.run([str(args.binary.resolve()), "media_tools_qa_requests", "--ignored", "--test-threads=1", "--nocapture"], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=180)
        assert completed.returncode == 0, "Actual Rust exchange failed: see exchange.log"
        outcomes = json.loads(response.read_text())
        assert len(outcomes) == len(plan)
        for job, result in zip(plan, outcomes):
            assert job["id"] == result["id"] and result["ok"] != job.get("error", False), (job, result)
            if job.get("error") and job["id"] not in ("collision", "wave-collision", "source-alias"):
                assert not Path(job["output"]).exists(), job["id"]
            if job.get("cancel"):
                assert "cancel" in result["error"].lower() and result["elapsed_ms"] < 2000, result
        verify(sources, output, plan, outcomes, report["checks"])
        assert source_hashes == {name: helpers.digest(path) for name, path in sources.items()}
        assert sentinel_hashes == {str(path): helpers.digest(path) for path in sentinels}
        assert not [path for path in output.rglob("*") if path.is_dir() and path.name.startswith(".polymath")]
        assert sum(path.stat().st_size for path in output.rglob("*") if path.is_file()) <= CAP
        assert shutil.disk_usage(ROOT).free >= reserve
        report.update(status="passed", jobs=len(plan), source_hashes=source_hashes)
        report["checks"].append("Invalid transforms/rates/routes/fades/PNG bounds rejected; collision/cancel/source alias protect bytes and retire staging")
    except Exception as error:
        report.update(status="failed", error=f"{type(error).__name__}: {error}", traceback=traceback.format_exc())
    finally:
        report["free_after"] = shutil.disk_usage(ROOT).free
        report["evidence"] = [{"path": str(path.relative_to(output)), "sha256": helpers.digest(path), "bytes": path.stat().st_size} for path in output.rglob("*") if path.is_file()]
        destination = output / "audio-oracle-report.json"
        destination.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(destination), "error": report.get("error")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
