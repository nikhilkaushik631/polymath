#!/usr/bin/env python3
"""Independent Audio lab WAV/DFT/time/PNG checks, executed only by the root runner.

Original synthetic inputs and analytical observations, never Rust-generated
expected samples. No physical playback, reference-output parity, package or UI
acceptance. Exact contracts/tolerances: docs/testing/audio-lab-contract.md.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import subprocess
import sys
import traceback

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
RESERVE, CAP = 3 * 1024**3, 96 * 1024**2
spec = importlib.util.spec_from_file_location("audio_fixture_helpers", ROOT / "tests/media_audio_oracle.py")
audio = importlib.util.module_from_spec(spec)
spec.loader.exec_module(audio)
helpers = audio.helpers
RATE = 48000


def fixtures(directory):
    directory.mkdir()
    paths = {}
    def make(name, rate, duration, functions, encoding="pcm16"):
        paths[name] = directory / (name + ".wav")
        audio.write_wave(paths[name], rate, duration, functions, encoding=encoding)
    sine = lambda frequency, level=.25: lambda t: level * math.sin(2 * math.pi * frequency * t)
    make("stereo", 44100, 1, [lambda t: .25, lambda t: -.125])
    make("silence", 8000, 1, [lambda t: 0, lambda t: 0])
    make("overrange", 8000, 1, [lambda t: 1.25, lambda t: -.625], "float32")
    make("impulse", 8000, 1, [lambda t: 1 if round(t * 8000) == 4000 else .125], "float32")
    make("nonfinite", 8000, 1, [lambda t: float("nan") if t > .5 else .25], "float32")
    make("infinite", 8000, 1, [lambda t: float("inf") if t > .5 else .25], "float32")
    make("late-peak", 8000, 40, [lambda t: .125 if t < 35 else .5])
    make("tone", 48000, 2, [sine(1500)])
    make("antiphase", 48000, 2, [sine(1500), sine(1500, -.25)])
    make("two-tones", 48000, 2, [sine(1500), sine(6000)])
    make("chirp", 48000, 2, [lambda t: .25 * math.sin(2 * math.pi * (1000 * t + 1000 * t * t))])
    make("short", 8000, .01, [sine(1000)])
    return paths


def jobs(sources, directory):
    result = []
    def generator(name, kind="tone", duration=1, volume=30, **fields):
        outer = {key: fields.pop(key) for key in tuple(fields) if key in ("action", "preview_seconds", "error", "cancel", "cancel_after_ms", "output")}
        result.append({"id": name, "tool": "generate-audio", "sources": [],
                       "output": str(directory / (name + ".wav")),
                       "duration_seconds": duration, "volume_percent": volume,
                       "generator": {"kind": kind, **fields}, **outer})
    def source_job(name, source="stereo", spectrogram=False, **fields):
        result.append({"id": name, "tool": "audio-spectrogram" if spectrogram else "normalize-audio",
                       "sources": [str(sources[source])],
                       "output": str(directory / (name + (".png" if spectrogram else ".wav"))), **fields})
    for name, frequency in (("tone-a4", 440), ("tone-c4", 261.63), ("tone-low", 1), ("tone-high", 22000)):
        generator(name, frequency_hz=frequency)
    generator("tone-repeat", frequency_hz=440)
    generator("tone-level-low", volume=1)
    generator("tone-level-high", volume=100)
    for waveform in ("square", "sawtooth", "triangle"):
        generator(waveform, frequency_hz=100, waveform=waveform)
        generator(waveform + "-high", frequency_hz=17000, waveform=waveform)
    generator("binaural", "binaural", frequency_hz=440, beat_hz=10)
    generator("binaural-fractional", "binaural", frequency_hz=22000, beat_hz=1.5)
    for name, first, last in (("sweep-up", 100, 300), ("sweep-down", 300, 100), ("sweep-flat", 440, 440)):
        generator(name, "sweep", duration=2, from_hz=first, to_hz=last)
    for bpm, meter, duration in ((30, 2, 5), (120, 3, 4), (260, 4, 3), (260, 5, 3), (260, 6, 3), (260, 7, 3)):
        generator(f"metro-{bpm}-{meter}", "metronome", duration=duration, tempo_bpm=bpm, meter=meter)
    generator("dtmf-all", "dtmf", sequence="123A456B789C*0#D")
    generator("dtmf-mixed", "dtmf", sequence="a -9#d")
    generator("dtmf-pause", "dtmf", sequence=" -.")
    generator("dtmf-max", "dtmf", sequence="1" * 1024, action="summary")
    generator("duration-max", duration=300, action="summary")
    generator("duration-fractional", duration=1.00001)
    generator("sweep-long", "sweep", duration=40, from_hz=100, to_hz=500)
    generator("sweep-preview", "sweep", duration=40, from_hz=100, to_hz=500, action="preview", preview_seconds=30)
    invalid = [
        ("frequency-low", {"frequency_hz": .99}), ("frequency-high", {"frequency_hz": 22000.1}),
        ("frequency-nan", {"frequency_hz": "NaN"}), ("frequency-infinite", {"frequency_hz": "Infinity"}),
        ("duration-low", {"duration": .99}), ("duration-high", {"duration": 300.01}),
        ("duration-nan", {"duration": "NaN"}), ("volume-low", {"volume": 0}),
        ("volume-high", {"volume": 101}),
        ("beat-low", {"kind": "binaural", "beat_hz": .5}),
        ("beat-high", {"kind": "binaural", "beat_hz": 40.5}),
        ("beat-step", {"kind": "binaural", "beat_hz": 1.25}),
        ("sweep-high", {"kind": "sweep", "to_hz": 22001}),
        ("tempo-low", {"kind": "metronome", "tempo_bpm": 29}),
        ("tempo-high", {"kind": "metronome", "tempo_bpm": 261}),
        ("meter-low", {"kind": "metronome", "meter": 1}),
        ("meter-high", {"kind": "metronome", "meter": 8}),
        ("dtmf-empty", {"kind": "dtmf", "sequence": ""}),
        ("dtmf-long", {"kind": "dtmf", "sequence": "1" * 1025}),
        ("dtmf-unicode", {"kind": "dtmf", "sequence": "1☎2"}),
        ("preview-high", {"action": "preview", "preview_seconds": 30.1}),
        ("preview-zero", {"action": "preview", "preview_seconds": 0}),
    ]
    for name, options in invalid:
        generator("invalid-" + name, error=True, **options)
    for kind in ("tone", "binaural", "dtmf", "sweep", "metronome"):
        generator("cancel-" + kind, kind, cancel=True, error=True)
    generator("cancel-mid-generator", duration=300, frequency_hz=1, waveform="square", cancel_after_ms=1, error=True)
    generator("generator-collision", error=True)
    for depth in ("pcm16", "pcm24", "float32"):
        for target in (-12, -1, 0):
            source_job(f"normalize-{depth}-{target}", wav_encoding=depth, target_dbfs=target)
    source_job("normalize-overrange", "overrange", wav_encoding="float32")
    source_job("normalize-silence", "silence")
    source_job("normalize-impulse", "impulse", wav_encoding="float32")
    source_job("normalize-late-full", "late-peak")
    source_job("normalize-late-preview", "late-peak", action="preview")
    for name, value in (("low", -12.5), ("high", .5), ("step", -.25), ("nan", "NaN"), ("infinite", "Infinity")):
        source_job("invalid-normalize-" + name, target_dbfs=value, error=True)
    for name in ("nonfinite", "infinite"):
        source_job("invalid-normalize-" + name + "-pcm", name, error=True)
    source_job("normalize-collision", error=True)
    source_job("normalize-source-alias", output=str(sources["stereo"]), error=True)
    source_job("normalize-cancel", cancel=True, error=True)
    source_job("normalize-missing-track", stream_index=99, error=True)
    for axis in ("linear", "logarithmic"):
        for quality in ("fast", "balanced", "fine"):
            source_job(f"spectrum-{axis}-{quality}", "tone", spectrogram=True,
                       spectrogram_options={"axis": axis, "quality": quality})
    for name in ("antiphase", "two-tones", "chirp", "silence", "short"):
        source_job("spectrum-" + name, name, spectrogram=True, spectrogram_options={"axis": "linear"})
    for floor in (-140, -30):
        source_job(f"spectrum-floor{floor}", "tone", spectrogram=True,
                   spectrogram_options={"axis": "linear", "noise_floor_db": floor})
    source_job("spectrum-preview", "tone", spectrogram=True, action="preview", spectrogram_options={"axis": "linear"})
    for name, floor in (("low", -141), ("high", -29), ("nan", "NaN")):
        source_job("invalid-spectrum-" + name, "tone", spectrogram=True,
                   spectrogram_options={"noise_floor_db": floor}, error=True)
    source_job("spectrum-collision", "tone", spectrogram=True, error=True)
    source_job("spectrum-alias", "tone", spectrogram=True, output=str(sources["tone"]), error=True)
    source_job("spectrum-cancel", "tone", spectrogram=True, cancel=True, error=True)
    source_job("spectrum-missing-track", "tone", spectrogram=True, stream_index=99, error=True)
    assert len(result) <= 128, len(result)
    return result


def channel(info, index=0):
    return info["samples"][index::info["channels"]]


def projection(values, rate, frequency, start=.1, end=.9):
    """Coherent quadrature at absolute sample positions, no FFT implementation."""
    begin, finish = round(start * rate), min(len(values), round(end * rate))
    assert finish > begin
    angle = 2 * math.pi * frequency / rate
    # Direct trig avoids recurrence drift; only a few known frequencies are used.
    cosine = sum(values[i] * math.cos(angle * i) for i in range(begin, finish))
    sine = sum(values[i] * math.sin(angle * i) for i in range(begin, finish))
    return 2 * cosine / (finish - begin), 2 * sine / (finish - begin)


def amplitude(values, rate, frequency, start=.1, end=.9):
    return math.hypot(*projection(values, rate, frequency, start, end))


def crossing_frequency(values, rate, start, end):
    begin, finish = round(start * rate), min(len(values), round(end * rate))
    crossings = [i - values[i] / (values[i + 1] - values[i])
                 for i in range(begin, finish - 1) if values[i] <= 0 < values[i + 1]]
    assert len(crossings) >= 3, (start, end, len(crossings))
    return rate * (len(crossings) - 1) / (crossings[-1] - crossings[0]), (crossings[0] + crossings[-1]) / (2 * rate)


def wav_check(path, channels, seconds):
    info = audio.wave_samples(path)
    assert (info["kind"], info["bits"], info["rate"], info["channels"]) == (1, 16, RATE, channels), (path, info.keys())
    assert len(info["samples"]) == round(seconds * RATE) * channels, path
    assert max(map(abs, info["samples"]), default=0) <= 32767 / 32768
    return info


def verify_generators(directory, plan, outcomes, checks):
    expected = {job["id"]: job for job in plan}
    response = {row["id"]: row["result"] for row in outcomes if row["ok"]}
    volume = .3 * 32767 / 32768
    for name, frequency in (("tone-a4", 440), ("tone-c4", 261.63), ("tone-low", 1), ("tone-high", 22000)):
        values = channel(wav_check(directory / (name + ".wav"), 1, 1))
        assert values[0] == values[-1] == 0
        # C4 is not coherent in this interval; the finite-window leakage bound is explicit.
        tolerance = .0015 if frequency == 261.63 else .0001
        assert abs(amplitude(values, RATE, frequency, 0, 1) - volume) < (.004 if frequency > 1 else .0001), name
        if frequency == 261.63:
            measured, _ = crossing_frequency(values, RATE, .1, .9)
            assert abs(measured - frequency) < .05, (name, measured)
        if frequency in (440, 22000):
            assert abs(amplitude(values, RATE, frequency) - volume) < tolerance, name
    assert helpers.digest(directory / "tone-a4.wav") == helpers.digest(directory / "tone-repeat.wav")
    for name, level in (("tone-level-low", .01), ("tone-level-high", 1)):
        values = channel(wav_check(directory / (name + ".wav"), 1, 1))
        assert abs(amplitude(values, RATE, 440) - level * 32767 / 32768) < 2 / 32768
    for waveform in ("square", "sawtooth", "triangle"):
        values = channel(wav_check(directory / (waveform + ".wav"), 1, 1))
        assert abs(sum(values[4800:43200]) / 38400) < 2 / 32768
        for harmonic in (1, 2, 3, 5):
            weight = 1 - harmonic / 65
            if waveform == "square":
                coefficient = 4 / (math.pi * harmonic) if harmonic % 2 else 0
            elif waveform == "sawtooth":
                coefficient = 2 / (math.pi * harmonic)
            else:
                coefficient = 8 / (math.pi**2 * harmonic**2) if harmonic % 2 else 0
            assert abs(amplitude(values, RATE, 100 * harmonic) - volume * weight * coefficient) < .0001, (waveform, harmonic)
        high = channel(wav_check(directory / (waveform + "-high.wav"), 1, 1))
        coefficient = {"square": 4 / math.pi, "sawtooth": 2 / math.pi, "triangle": 8 / math.pi**2}[waveform]
        assert abs(amplitude(high, RATE, 17000) - volume * .5 * coefficient) < .0001
        for folded in (3000, 10000, 14000):
            assert amplitude(high, RATE, folded) < .0001, (waveform, folded)
    checks.append("Generator RIFF/PCM16/48k/channel/frame counts; deterministic replay, levels and independent harmonic/alias/DC checks")
    for name, first, second in (("binaural", 440, 450), ("binaural-fractional", 22000, 22001.5)):
        info = wav_check(directory / (name + ".wav"), 2, 1)
        for index, frequency in enumerate((first, second)):
            values = channel(info, index)
            assert abs(amplitude(values, RATE, frequency) - volume) < .001, (name, index)
        assert channel(info, 0) != channel(info, 1)
    for name, first, last in (("sweep-up", 100, 300), ("sweep-down", 300, 100), ("sweep-flat", 440, 440)):
        values = channel(wav_check(directory / (name + ".wav"), 1, 2))
        for center in (.2, 1, 1.8):
            actual, effective_time = crossing_frequency(values, RATE, center - .06, center + .06)
            target = first + (last - first) * effective_time / 2
            assert abs(actual - target) < .08, (name, center, actual, target)
        assert max(abs(a - b) for a, b in zip(values, values[1:])) < .03
    full = wav_check(directory / "sweep-long.wav", 1, 40)
    preview = wav_check(directory / "sweep-preview.wav", 1, 30)
    assert preview["samples"] == full["samples"][:30 * RATE]
    assert response["duration-max"]["frames"] == 300 * RATE
    assert response["dtmf-max"]["frames"] == 1024 * 8640
    wav_check(directory / "duration-fractional.wav", 1, 1.00001)
    checks.append("Separate binaural channels, fractional frequency; ascending/descending/equal sweep frequency and full-timing preview prefix")
    keypad = {symbol: (row, col) for row, keys in zip((697, 770, 852, 941), ("123A", "456B", "789C", "*0#D")) for symbol, col in zip(keys, (1209, 1336, 1477, 1633))}
    for name in ("dtmf-all", "dtmf-mixed", "dtmf-pause"):
        sequence = expected[name]["generator"]["sequence"]
        values = channel(wav_check(directory / (name + ".wav"), 1, len(sequence) * .18))
        for index, char in enumerate(sequence.upper()):
            block = values[index * 8640:(index + 1) * 8640]
            if char not in keypad:
                assert not any(block), (name, index)
                continue
            assert block[0] == 0 and not any(block[5760:]), (name, index)
            frequencies = keypad[char]
            powers = {f: amplitude(block, RATE, f, .015, .105) for f in (697, 770, 852, 941, 1209, 1336, 1477, 1633)}
            assert set(sorted(powers, key=powers.get, reverse=True)[:2]) == set(frequencies), (name, char, powers)
            assert all(abs(powers[f] - volume / 2) < .006 for f in frequencies), (name, char, powers)
    checks.append("All16 DTMF pairs, sequence/case/punctuation, exact trailing gaps and all-pause silence")
    for job in plan:
        if not job["id"].startswith("metro-"):
            continue
        bpm, meter = job["generator"]["tempo_bpm"], job["generator"]["meter"]
        values = channel(wav_check(Path(job["output"]), 1, job["duration_seconds"]))
        onsets = [round(k * 60 * RATE / bpm) for k in range(math.ceil(job["duration_seconds"] * bpm / 60))]
        for k, onset in enumerate(onsets):
            next_onset = onsets[k + 1] if k + 1 < len(onsets) else len(values)
            assert values[onset] == 0 and abs(values[min(onset + 1, len(values) - 1)]) > 0
            assert not any(values[min(onset + 1440, len(values)):next_onset]), (job["id"], k)
            if onset + 1440 > len(values):
                continue
            block = values[onset:onset + 1440]
            accent = k % meter == 0
            frequency = 1500 if accent else 1000
            assert amplitude(block, RATE, frequency, .001, .025) > 3 * amplitude(block, RATE, 1000 if accent else 1500, .001, .025)
            assert .1 < max(map(abs, block)) < .27 if accent else .055 < max(map(abs, block)) < .17
    checks.append("Sample-clock metronome onset, silent intervals, 30/120/260BPM and every meter2–7 accent cycle")


def verify_normalize(directory, checks):
    for depth, bits in (("pcm16", 16), ("pcm24", 24), ("float32", 32)):
        for target in (-12, -1, 0):
            info = audio.wave_samples(directory / f"normalize-{depth}-{target}.wav")
            assert (info["rate"], info["channels"], info["bits"], info["kind"]) == (44100, 2, bits, 3 if depth == "float32" else 1)
            assert info["duration"] == 1
            peak = 10 ** (target / 20)
            tolerance = 2 / 2**(bits - 1) if bits < 32 else 1e-6
            audio.constant_check(info, [peak, -peak / 2], tolerance)
    info = audio.wave_samples(directory / "normalize-overrange.wav")
    audio.constant_check(info, [10**(-1 / 20), -10**(-1 / 20) / 2], 1e-6)
    silent = audio.wave_samples(directory / "normalize-silence.wav")
    assert silent["rate"] == 8000 and silent["channels"] == 2 and not any(silent["samples"])
    impulse = audio.wave_samples(directory / "normalize-impulse.wav")
    values = channel(impulse)
    assert abs(values[4000] - 10**(-1 / 20)) < 1e-6
    assert abs(values[3999] - .125 * 10**(-1 / 20)) < 1e-6
    full = audio.wave_samples(directory / "normalize-late-full.wav")
    preview = audio.wave_samples(directory / "normalize-late-preview.wav")
    assert full["duration"] == 40 and preview["duration"] == 30
    assert preview["samples"] == full["samples"][:30 * 8000]
    assert abs(preview["samples"][0] - .25 * 10**(-1 / 20)) <= 2 / 32768
    checks.append("Common stereo peak gain/ratio, target endpoints, every WAV precision, finite float headroom, impulse, silence and full-source preview gain")


def png_pixels(path):
    info = helpers.ffprobe(path)["streams"][0]
    assert (info["width"], info["height"]) == (1536, 768), (path, info)
    raw = helpers.ffmpeg("-i", str(path), "-frames:v", "1", "-pix_fmt", "rgb24", "-f", "rawvideo", "pipe:1")
    assert len(raw) == 1536 * 768 * 3
    return raw


def pixel(raw, x, y):
    offset = 3 * (y * 1536 + x)
    return raw[offset:offset + 3]


def frequency_row(frequency, axis, nyquist=24000):
    fraction = frequency / nyquist if axis == "linear" else math.log(frequency / 20) / math.log(nyquist / 20)
    return 704 - 680 * fraction


def ridge(raw, x, expected_y, radius=5):
    rows = range(max(24, int(expected_y) - radius), min(704, int(expected_y) + radius + 1))
    return max((sum(pixel(raw, x, y)), y) for y in rows)


def verify_spectrogram(directory, outcomes, checks):
    results = {row["id"]: row["result"] for row in outcomes if row["ok"]}
    for axis in ("linear", "logarithmic"):
        for quality, size in (("fast", 1024), ("balanced", 2048), ("fine", 4096)):
            name = f"spectrum-{axis}-{quality}"
            raw = png_pixels(directory / (name + ".png"))
            tags = results[name]["info"]["tags"]
            assert int(tags["fft_size"]) == size and int(tags["source_sample_rate"]) == 48000
            assert int(tags["source_channels"]) == 1 and abs(float(tags["source_duration_seconds"]) - 2) < .001
            assert abs(float(tags["strongest_frequency_hz"]) - 1500) <= 48000 / size
            assert 1 <= int(tags["analysis_windows"]) <= 1424
            expected_y = frequency_row(1500, axis)
            for x in (250, 790, 1300):
                intensity, actual_y = ridge(raw, x, expected_y)
                assert intensity > 400 and abs(actual_y - expected_y) <= 5, (name, x, intensity, actual_y, expected_y)
                assert sum(pixel(raw, x, round(frequency_row(10000, axis)))) < intensity - 100
    for name in ("antiphase", "two-tones"):
        raw = png_pixels(directory / ("spectrum-" + name + ".png"))
        assert ridge(raw, 790, frequency_row(1500, "linear"))[0] > 400
        if name == "two-tones":
            assert ridge(raw, 790, frequency_row(6000, "linear"))[0] > 400
    chirp = png_pixels(directory / "spectrum-chirp.png")
    previous = 705
    for fraction in (.15, .5, .85):
        x = 80 + round(1423 * fraction)
        # Window center: first half-window through last half-window of source.
        time = 2048 / 96000 + fraction * (2 - 2048 / 48000)
        intensity, y = ridge(chirp, x, frequency_row(1000 + 2000 * time, "linear"), radius=5)
        assert intensity > 350 and y < previous, (fraction, intensity, y, previous)
        previous = y
    silent = png_pixels(directory / "spectrum-silence.png")
    assert "strongest_frequency_hz" not in results["spectrum-silence"]["info"]["tags"]
    assert all(pixel(silent, x, y) == bytes((12, 18, 32)) for x in (111, 477, 881, 1399) for y in (79, 233, 511, 677))
    lower = png_pixels(directory / "spectrum-floor-140.png")
    higher = png_pixels(directory / "spectrum-floor-30.png")
    assert ridge(lower, 790, frequency_row(1500, "linear"))[0] > ridge(higher, 790, frequency_row(1500, "linear"))[0] + 40
    assert png_pixels(directory / "spectrum-preview.png") == png_pixels(directory / "spectrum-linear-balanced.png")
    png_pixels(directory / "spectrum-short.png")
    checks.append("Decoded spectrogram dimensions/linear-log ridge placement, FFT frequency tags, time chirp direction, power-channel antiphase retention, silence/floor and preview equivalence")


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
        hashes = {name: helpers.digest(path) for name, path in sources.items()}
        plan = jobs(sources, output)
        sentinels = [output / "generator-collision.wav", output / "normalize-collision.wav", output / "spectrum-collision.png"]
        for path in sentinels:
            path.write_bytes(b"Existing destination must remain byte-identical.\n")
        sentinel_hashes = {str(path): helpers.digest(path) for path in sentinels}
        request, response = output / "requests.json", output / "responses.json"
        request.write_text(json.dumps(plan, indent=2, allow_nan=False) + "\n")
        env = {**os.environ, "POLYMATH_MEDIA_TOOLS_REQUEST": str(request), "POLYMATH_MEDIA_TOOLS_RESPONSE": str(response)}
        with (output / "exchange.log").open("xb") as log:
            completed = subprocess.run([str(args.binary.resolve()), "media_tools_qa_requests", "--ignored", "--test-threads=1", "--nocapture"], env=env, stdout=log, stderr=subprocess.STDOUT, timeout=240)
        assert completed.returncode == 0, "Actual Rust exchange failed: see exchange.log"
        outcomes = json.loads(response.read_text())
        assert len(outcomes) == len(plan)
        for job, result in zip(plan, outcomes):
            assert result["id"] == job["id"] and result["ok"] != job.get("error", False), (job, result)
            if job.get("error") and job["id"] not in ("generator-collision", "normalize-collision", "spectrum-collision", "normalize-source-alias", "spectrum-alias"):
                assert not Path(job["output"]).exists(), job["id"]
            if job.get("cancel") or job.get("cancel_after_ms"):
                assert "cancel" in result["error"].lower() and result["elapsed_ms"] < 2000, result
        verify_generators(output, plan, outcomes, report["checks"])
        verify_normalize(output, report["checks"])
        verify_spectrogram(output, outcomes, report["checks"])
        assert hashes == {name: helpers.digest(path) for name, path in sources.items()}
        assert sentinel_hashes == {str(path): helpers.digest(path) for path in sentinels}
        assert not [path for path in output.rglob("*") if path.is_dir() and path.name.startswith(".polymath")]
        assert sum(path.stat().st_size for path in output.rglob("*") if path.is_file()) <= CAP
        assert shutil.disk_usage(ROOT).free >= reserve
        report.update(status="passed", jobs=len(plan), source_hashes=hashes)
        report["checks"].append("Typed invalid values/nonfinite PCM rejected; cancellation/collision/source alias protect bytes; staging retired")
    except Exception as error:
        report.update(status="failed", error=f"{type(error).__name__}: {error}", traceback=traceback.format_exc())
    finally:
        report["free_after"] = shutil.disk_usage(ROOT).free
        report["evidence"] = [{"path": str(path.relative_to(output)), "sha256": helpers.digest(path), "bytes": path.stat().st_size} for path in output.rglob("*") if path.is_file()]
        destination = output / "audio-lab-oracle-report.json"
        destination.write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(destination), "error": report.get("error")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
