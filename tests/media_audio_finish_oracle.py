#!/usr/bin/env python3
"""Independent reverse/silence/noise verification; parent-controlled execution only.

Original PCM fixtures, direct RIFF parsing, retained-frame expectations and an
independent averaged periodogram. No reference output or production filter/PRNG
is used to construct expected noise. No audible playback or package acceptance.
"""
from __future__ import annotations
import argparse
import cmath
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
RESERVE, CAP = 3 * 1024**3, 24 * 1024**2
spec = importlib.util.spec_from_file_location("finish_audio_helpers", ROOT / "tests/media_audio_oracle.py")
audio = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audio)
helpers = audio.helpers
SEEDS = (0, 1, 2**64 - 1)


def fixtures(directory):
    directory.mkdir()
    paths = {}
    def make(name, rate, count, functions, encoding="pcm16"):
        paths[name] = directory / (name + ".wav")
        audio.write_wave(paths[name], rate, count / rate,
                         [lambda t, f=f: f(round(t * rate)) for f in functions], encoding=encoding)
    for depth, scale in (("pcm16", 32768), ("pcm24", 8388608)):
        make(depth, 11025, 11027, [lambda i, s=scale: ((137 * i) % (s - 1) - s // 2) / s,
                                  lambda i, s=scale: (s // 3 - (83 * i) % (s // 2)) / s], depth)
    make("float32", 8000, 8003, [lambda i: (-1.5, .25, 1.25, -.0625, .5)[i % 5],
                                lambda i: (.75, -.125, -.5)[i % 3]], "float32")
    make("eight-channels", 8000, 803, [lambda i, c=c: ((i * (13 + c) + c * 97) % 6000 - 3000) / 32768 for c in range(8)])
    make("high-rate", 192000, 9601, [lambda i: ((i * 31) % 16000 - 8000) / 32768])
    make("long", 8000, 320000, [lambda i: (.25 if i < 160000 else -.5) + (i % 61) / 32768])
    for name, rate in (("runs", 8000), ("runs-odd-rate", 11025)):
        minimum = math.ceil(rate * .1)
        segments = [(minimum, 0), (160, .25), (minimum - 1, 0), (80, -.375),
                    (minimum, 0), (81, .5), (minimum + 1, 0), (163, -.25), (minimum, 0)]
        values = [value for count, value in segments for _ in range(count)]
        make(name, rate, len(values), [lambda i, v=values: v[i], lambda i, v=values: -v[i] / 2])
    make("right-only", 8000, 2400, [lambda i: 0, lambda i: .25 if 800 <= i < 1600 else 0])
    make("antiphase", 8000, 2400, [lambda i: .25 if 800 <= i < 1600 else 0,
                                  lambda i: -.25 if 800 <= i < 1600 else 0])
    threshold = 10**(-40 / 20)
    bits = struct.unpack("<I", struct.pack("<f", threshold))[0]
    below = struct.unpack("<f", struct.pack("<I", bits))[0]
    if below >= threshold:
        below = struct.unpack("<f", struct.pack("<I", bits - 1))[0]
    above = struct.unpack("<f", struct.pack("<I", bits + 1))[0]
    assert below < threshold < above
    make("threshold", 8000, 1601, [lambda i: above if i == 800 else below], "float32")
    make("silent", 8000, 1600, [lambda i: 0])
    make("silent-short", 8000, 16, [lambda i: 0])
    make("nonfinite", 8000, 1000, [lambda i: float("nan") if i == 500 else .25], "float32")
    make("trim-long", 8000, 360000, [lambda i: 0 if i < 24000 or 160000 <= i < 200000 else (.25 if i < 160000 else -.5)])
    return paths


def jobs(sources, directory):
    plan = []
    def finish(name, source="runs", reverse=False, **options):
        plan.append({"id": name, "tool": "reverse-audio" if reverse else "remove-silence",
                     "sources": [str(sources[source])], "output": str(directory / (name + ".wav")), **options})
    def noise(name, color="white", seed=1, duration=8, volume=100, **options):
        plan.append({"id": name, "tool": "generate-audio", "sources": [],
                     "output": str(directory / (name + ".wav")), "duration_seconds": duration,
                     "volume_percent": volume,
                     "generator": {"kind": "noise", "noise_color": color, "noise_seed": seed}, **options})
    for depth in ("pcm16", "pcm24", "float32"):
        finish("reverse-" + depth, depth, True, wav_encoding=depth)
        finish("double-" + depth, depth, True, wav_encoding=depth,
               sources=[str(directory / ("reverse-" + depth + ".wav"))])
    for name in ("eight-channels", "high-rate", "long"):
        finish("reverse-" + name, name, True)
    finish("reverse-preview", "long", True, action="preview")
    for pad in (0, 10, 1000):
        finish("silence-padding-" + str(pad), silence_options={"threshold_dbfs": -40, "minimum_ms": 100, "padding_ms": pad})
    for source in ("runs-odd-rate", "right-only", "antiphase", "threshold"):
        finish("silence-" + source, source, wav_encoding="float32" if source == "threshold" else "pcm16",
               silence_options={"threshold_dbfs": -40, "minimum_ms": 100, "padding_ms": 0 if source == "threshold" else 10})
    finish("silence-long", "trim-long", silence_options={"minimum_ms": 100, "padding_ms": 0})
    finish("silence-preview", "trim-long", action="preview", silence_options={"minimum_ms": 100, "padding_ms": 0})
    for source in ("silent", "silent-short", "nonfinite"):
        finish("invalid-silence-" + source, source, error=True)
    finish("invalid-reverse-nonfinite", "nonfinite", True, wav_encoding="float32", error=True)
    for color in ("white", "pink", "brown"):
        for seed in SEEDS:
            noise(f"noise-{color}-{seed}", color, seed)
    noise("noise-repeat", "pink")
    noise("noise-low-level", volume=10)
    noise("noise-long", "brown", duration=40)
    noise("noise-preview", "brown", duration=40, action="preview", preview_seconds=30)
    for name, settings in [
        ("threshold-low", {"threshold_dbfs": -81}), ("threshold-high", {"threshold_dbfs": -9}),
        ("threshold-step", {"threshold_dbfs": -40.5}), ("threshold-nan", {"threshold_dbfs": "NaN"}),
        ("minimum-low", {"minimum_ms": 9}), ("minimum-high", {"minimum_ms": 10001}),
        ("padding-high", {"padding_ms": 1001}),
    ]:
        finish("invalid-" + name, silence_options=settings, error=True)
    finish("missing-stream", stream_index=99, error=True)
    for reverse, name in ((True, "reverse"), (False, "silence")):
        finish(name + "-cancel", reverse=reverse, cancel=True, error=True)
        finish(name + "-collision", reverse=reverse, error=True)
        finish(name + "-source-alias", reverse=reverse, output=str(sources["runs"]), error=True)
    finish("finish-mid-cancel", "long", True, cancel_after_ms=1, error=True)
    noise("noise-cancel", cancel=True, error=True)
    noise("noise-collision", error=True)
    noise("noise-invalid-volume", volume=0, error=True)
    noise("noise-invalid-duration", duration=301, error=True)
    assert len(plan) <= 64, len(plan)
    return plan


def frames(info):
    channels = info["channels"]
    return [tuple(info["samples"][i:i + channels]) for i in range(0, len(info["samples"]), channels)]


def assert_samples(info, expected, tolerance=0):
    actual = frames(info)
    assert len(actual) == len(expected), (len(actual), len(expected))
    assert all(len(a) == len(b) and all(abs(x - y) <= tolerance for x, y in zip(a, b)) for a, b in zip(actual, expected))


def retained_frames(info, options):
    """Declarative quiet-run ranges derived solely from original input samples."""
    data = frames(info)
    threshold = 10 ** (options.get("threshold_dbfs", -40) / 20)
    quiet = [max(map(abs, row)) < threshold for row in data]
    minimum = math.ceil(info["rate"] * options.get("minimum_ms", 250) / 1000)
    padding = math.ceil(info["rate"] * options.get("padding_ms", 50) / 1000)
    cuts, start = [], None
    for index in range(len(data) + 1):
        silent = index < len(data) and quiet[index]
        if silent and start is None:
            start = index
        if not silent and start is not None:
            if index - start >= minimum:
                a = start + padding if start else 0
                b = index - padding if index < len(data) else len(data)
                if a < b:
                    cuts.append((a, b))
            start = None
    return [row for index, row in enumerate(data) if not any(a <= index < b for a, b in cuts)], cuts


def fft(values):
    """Original small radix-two transform for analysis, unrelated to synthesis."""
    data = [complex(x) for x in values]
    n, target = len(data), 0
    for index in range(1, n):
        bit = n >> 1
        while target & bit:
            target ^= bit
            bit >>= 1
        target ^= bit
        if index < target:
            data[index], data[target] = data[target], data[index]
    width = 2
    while width <= n:
        step = cmath.exp(-2j * math.pi / width)
        for start in range(0, n, width):
            phase = 1 + 0j
            for offset in range(width // 2):
                even = data[start + offset]
                odd = phase * data[start + offset + width // 2]
                data[start + offset], data[start + offset + width // 2] = even + odd, even - odd
                phase *= step
        width *= 2
    return data


def spectral_slope(samples, rate):
    size, count = 8192, 16
    powers = [0.0] * (size // 2 + 1)
    window = [.5 - .5 * math.cos(2 * math.pi * i / (size - 1)) for i in range(size)]
    for block in range(count):
        start = round(.02 * rate + block * (len(samples) - size - .04 * rate) / (count - 1))
        transformed = fft([samples[start + i] * window[i] for i in range(size)])
        for i in range(len(powers)):
            powers[i] += abs(transformed[i]) ** 2 / count
    xs, ys = [], []
    for lower in (125, 250, 500, 1000, 2000):
        band = [powers[k] for k in range(1, len(powers)) if lower <= k * rate / size < lower * 2]
        assert band and sum(band) > 0
        xs.append(math.log2(lower * math.sqrt(2)))
        ys.append(10 * math.log10(sum(band) / len(band)))
    mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
    slope = sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sum((x - mx) ** 2 for x in xs)
    return slope, ys


def verify(sources, directory, plan, outcomes, checks):
    by_name = {j["id"]: j for j in plan}
    results = {r["id"]: r["result"] for r in outcomes if r["ok"]}
    for depth in ("pcm16", "pcm24", "float32"):
        original = audio.wave_samples(sources[depth])
        reverse = audio.wave_samples(directory / ("reverse-" + depth + ".wav"))
        double = audio.wave_samples(directory / ("double-" + depth + ".wav"))
        for result in (reverse, double):
            assert all(result[key] == original[key] for key in ("rate", "channels", "bits", "kind", "duration"))
        assert_samples(reverse, list(reversed(frames(original))))
        assert_samples(double, frames(original))
    for name in ("eight-channels", "high-rate", "long"):
        original = audio.wave_samples(sources[name])
        reverse = audio.wave_samples(directory / ("reverse-" + name + ".wav"))
        assert reverse["channels"] == original["channels"] and reverse["rate"] == original["rate"]
        assert_samples(reverse, list(reversed(frames(original))))
    long = audio.wave_samples(directory / "reverse-long.wav")
    preview = audio.wave_samples(directory / "reverse-preview.wav")
    assert preview["duration"] == 30
    assert_samples(preview, frames(long)[:30 * long["rate"]])
    checks.append("Exact sample-frame/channel reversal and double identity across PCM16/24/Float32, finite headroom, odd lengths, eight channels, 192 kHz and tail-first 30-second preview")
    for name, job in by_name.items():
        if not name.startswith("silence-") or job.get("error"):
            continue
        original = audio.wave_samples(Path(job["sources"][0]))
        wanted, cuts = retained_frames(original, job.get("silence_options", {}))
        actual = audio.wave_samples(Path(job["output"]))
        full_count = len(wanted)
        if job.get("action") == "preview":
            wanted = wanted[:30 * original["rate"]]
        assert_samples(actual, wanted)
        assert actual["channels"] == original["channels"] and actual["rate"] == original["rate"]
        tags = results[name]["info"]["tags"]
        assert abs(float(tags["removed_seconds"]) - (len(frames(original)) - full_count) / original["rate"]) < 1e-6
        assert abs(float(tags["full_output_duration_seconds"]) - full_count / original["rate"]) < 1e-6
        assert int(tags["removed_regions"]) == len(cuts)
    # Concrete landmark in the boundary fixture: exactly one representable
    # above-threshold frame survives between two below-threshold runs.
    assert len(frames(audio.wave_samples(directory / "silence-threshold.wav"))) == 1
    assert audio.wave_samples(directory / "silence-padding-1000.wav")["samples"] == audio.wave_samples(sources["runs"])["samples"]
    checks.append("Exact retained sample order without gain/fades; minimum run ±1 frame, ceil-rounded 11025 Hz padding, leading/interior/trailing cuts, antiphase and one active channel, adjacent-float threshold, overlapping padding and processed preview")
    measurements = {}
    for color, target in (("white", 0), ("pink", -3), ("brown", -6)):
        for seed in SEEDS:
            name = f"noise-{color}-{seed}"
            data = audio.wave_samples(directory / (name + ".wav"))
            assert (data["rate"], data["channels"], data["kind"], data["bits"], data["duration"]) == (48000, 1, 1, 16, 8)
            samples = data["samples"]
            assert samples[0] == samples[-1] == 0
            middle = samples[960:-960]
            rms = math.sqrt(sum(x * x for x in middle) / len(middle))
            mean = sum(middle) / len(middle)
            clipped = sum(abs(x) >= 32767 / 32768 for x in middle) / len(middle)
            slope, bands = spectral_slope(samples, 48000)
            assert abs(rms - .16) <= .04 and abs(mean) < .04 and clipped < 1e-4, (name, rms, mean, clipped)
            assert abs(slope - target) <= 1, (name, slope, target, bands)
            measurements[name] = {"rms": rms, "mean": mean, "clipped_fraction": clipped, "slope_db_per_octave": slope, "octave_mean_power_db": bands}
        assert len({helpers.digest(directory / f"noise-{color}-{seed}.wav") for seed in SEEDS}) == 3
    assert helpers.digest(directory / "noise-repeat.wav") == helpers.digest(directory / "noise-pink-1.wav")
    high = audio.wave_samples(directory / "noise-white-1.wav")["samples"]
    low = audio.wave_samples(directory / "noise-low-level.wav")["samples"]
    assert len(high) == len(low) and max(abs(b - .1 * a) for a, b in zip(high, low)) < 2 / 32768
    full = audio.wave_samples(directory / "noise-long.wav")
    preview = audio.wave_samples(directory / "noise-preview.wav")
    assert full["duration"] == 40 and preview["duration"] == 30
    assert preview["samples"] == full["samples"][:30 * 48000]
    checks.append({"independent_noise_periodogram_125_to_4000_hz": measurements})
    checks.append("Three noise colors × three u64 seeds: deterministic repeat/distinct seeds, exact preview prefix, 48 kHz PCM16 headers, linear volume, RMS/DC/clipping and independent PSD slopes")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--reserve-gib", type=int, choices=(2, 3), default=3)
    args = parser.parse_args()
    reserve = args.reserve_gib * 1024**3
    output = args.output.resolve(); output.mkdir(parents=True, exist_ok=False)
    report = {"status": "running", "scope": __doc__.strip(), "checks": [], "free_before": shutil.disk_usage(ROOT).free, "reserve_bytes": reserve}
    try:
        assert report["free_before"] >= reserve + CAP, "Need the declared reserve plus 24 MiB evidence budget"
        sources = fixtures(output / "sources")
        hashes = {name: helpers.digest(p) for name, p in sources.items()}
        plan = jobs(sources, output)
        sentinels = [output / (name + "-collision.wav") for name in ("reverse", "silence", "noise")]
        for p in sentinels: p.write_bytes(b"Synthetic existing output must not change.\n")
        old_destinations = {str(p): helpers.digest(p) for p in sentinels}
        request, response = output / "requests.json", output / "responses.json"
        request.write_text(json.dumps(plan, indent=2, allow_nan=False) + "\n")
        env = {**os.environ, "POLYMATH_MEDIA_TOOLS_REQUEST": str(request), "POLYMATH_MEDIA_TOOLS_RESPONSE": str(response)}
        with (output / "exchange.log").open("xb") as log:
            process = subprocess.run([str(args.binary.resolve()), "media_tools_qa_requests", "--ignored", "--test-threads=1", "--nocapture"], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=180)
        assert process.returncode == 0, "Rust exchange failed; see exchange.log"
        outcomes = json.loads(response.read_text()); assert len(outcomes) == len(plan)
        exceptions = {p.name for p in sentinels} | {p.name for p in sources.values()}
        for job, result in zip(plan, outcomes):
            assert job["id"] == result["id"] and result["ok"] != job.get("error", False), (job, result)
            if job.get("error") and Path(job["output"]).name not in exceptions:
                assert not Path(job["output"]).exists(), job
            if job.get("cancel") or job.get("cancel_after_ms"):
                assert "cancel" in result["error"].lower() and result["elapsed_ms"] < 2000, result
        verify(sources, output, plan, outcomes, report["checks"])
        assert hashes == {name: helpers.digest(p) for name, p in sources.items()}
        assert old_destinations == {str(p): helpers.digest(p) for p in sentinels}
        assert not [p for p in output.rglob("*") if p.is_dir() and p.name.startswith(".polymath")]
        assert sum(p.stat().st_size for p in output.rglob("*") if p.is_file()) <= CAP
        assert shutil.disk_usage(ROOT).free >= reserve
        report.update(status="passed", jobs=len(plan), source_hashes=hashes)
        report["checks"].append("All-quiet, nonfinite and invalid settings reject; source and sentinel hashes unchanged; cancellation and no-clobber publication retire staging")
    except Exception as error:
        report.update(status="failed", error=f"{type(error).__name__}: {error}", traceback=traceback.format_exc())
    finally:
        report["free_after"] = shutil.disk_usage(ROOT).free
        report["evidence"] = [{"path": str(p.relative_to(output)), "sha256": helpers.digest(p), "bytes": p.stat().st_size} for p in output.rglob("*") if p.is_file()]
        destination = output / "audio-finish-oracle-report.json"
        destination.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(destination), "error": report.get("error")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
