#!/usr/bin/env python3
"""Exercise Polymath's Video workspace with synthetic local media."""
from __future__ import annotations

from functools import cache
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'target' / 'video-editor-qa'
OUT.mkdir(parents=True, exist_ok=True)
spec = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging' / 'agent_bridge.py')
assert spec and spec.loader
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)


@cache
def media_tool(name: str) -> str:
    program = shutil.which(name)
    if program is None and sys.platform == 'darwin':
        program = shutil.which(f'/opt/homebrew/bin/{name}')
    if program is None:
        raise SystemExit(f'{name} was not found. Install FFmpeg and put its tools on PATH.')
    return program


def ffmpeg(*args: str) -> bytes:
    result = subprocess.run(
        [media_tool('ffmpeg'), '-hide_banner', '-loglevel', 'error', *args],
        capture_output=True, check=True, timeout=60,
    )
    return result.stdout


def probe(path: Path) -> dict:
    result = subprocess.run(
        [media_tool('ffprobe'), '-v', 'error', '-show_streams', '-show_format', '-of', 'json', str(path)],
        capture_output=True, check=True, timeout=20,
    )
    return json.loads(result.stdout)


def rgb(path: Path, second: float) -> tuple[int, int, int]:
    pixel = ffmpeg('-ss', str(second), '-i', str(path), '-frames:v', '1', '-vf', 'scale=1:1',
                   '-pix_fmt', 'rgb24', '-f', 'rawvideo', 'pipe:1')
    assert len(pixel) == 3, len(pixel)
    return tuple(pixel)


def bright_text_pixels(path: Path, second: float) -> int:
    frame = ffmpeg('-ss', str(second), '-i', str(path), '-frames:v', '1',
                   '-vf', 'scale=480:270', '-pix_fmt', 'rgb24', '-f', 'rawvideo', 'pipe:1')
    return sum(1 for red, green, blue in zip(frame[0::3], frame[1::3], frame[2::3])
               if red > 220 and green > 220 and blue > 220)


def rms(path: Path, second: float) -> float:
    pcm = ffmpeg('-ss', str(second), '-i', str(path), '-t', '0.2', '-map', '0:a:0',
                 '-ac', '1', '-ar', '16000', '-f', 's16le', 'pipe:1')
    samples = struct.unpack('<' + 'h' * (len(pcm) // 2), pcm)
    return (sum(sample * sample for sample in samples) / len(samples)) ** .5


def rss_mib(pid: int) -> float:
    if os.name == 'nt':
        working_set = subprocess.check_output(
            ['powershell.exe', '-NoProfile', '-NonInteractive', '-Command',
             f'(Get-Process -Id {int(pid)} -ErrorAction Stop).WorkingSet64'],
            text=True, timeout=10, creationflags=subprocess.CREATE_NO_WINDOW,
        )
        return int(working_set.strip()) / (1024 * 1024)
    result = subprocess.run(['ps', '-o', 'rss=', '-p', str(pid)],
                            capture_output=True, text=True, check=True)
    return int(result.stdout.strip()) / 1024


def main() -> None:
    candidate = os.environ.get('POLYMATH_QA_BINARY') or os.environ.get('POLYMATH_TEST_BINARY')
    if candidate:
        binary = Path(candidate).resolve()
    elif sys.platform == 'darwin':
        binary = ROOT / 'dist' / 'Polymath.app' / 'Contents' / 'MacOS' / 'Polymath'
    else:
        raise SystemExit('Set POLYMATH_QA_BINARY or POLYMATH_TEST_BINARY to the candidate executable')
    if not binary.is_file():
        raise SystemExit(f'Polymath executable not found: {binary}')
    media_tool('ffmpeg')
    media_tool('ffprobe')
    red = OUT / 'red-source.mp4'
    blue = OUT / 'blue-source.mp4'
    soundtrack = OUT / 'soundtrack.wav'
    output = OUT / 'ordered-trimmed-muted-small.mp4'
    mixed = OUT / 'ordered-trimmed-mixed.mp4'
    audio_only = OUT / 'split-audio-only.m4a'
    effects = OUT / 'transition-and-title.mp4'
    for path in (red, blue, soundtrack, output, mixed, audio_only, effects):
        path.unlink(missing_ok=True)
    for color, frequency, path in [('red', '220', red), ('blue', '330', blue)]:
        ffmpeg('-f', 'lavfi', '-i', f'color=c={color}:s=960x540:r=24',
               '-f', 'lavfi', '-i', f'sine=frequency={frequency}:sample_rate=48000',
               '-t', '2', '-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p',
               '-c:a', 'aac', '-y', str(path))
    ffmpeg('-f', 'lavfi', '-i', 'sine=frequency=880:sample_rate=48000',
           '-t', '2', '-c:a', 'pcm_s16le', '-y', str(soundtrack))
    originals = {path: hashlib.sha256(path.read_bytes()).hexdigest()
                 for path in (red, blue, soundtrack)}

    control_parent = None
    if os.name == 'nt':
        control_parent = Path(os.environ['LOCALAPPDATA']) / 'Polymath' / 'qa'
        control_parent.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.update(POLYMATH_NO_PREFS='1', PDFCRAFT_SYSTEM_FONTS='0')
    with (tempfile.TemporaryDirectory(prefix='video-e2e-control-', dir=control_parent) as control,
          (OUT / 'app.log').open('w') as log):
        endpoint = Path(control) / 'control.json'
        if os.name == 'nt':
            env['POLYMATH_DATA_DIR'] = str(Path(control) / 'app-data')
        app = subprocess.Popen([str(binary), '--control', str(endpoint)],
                               stdout=log, stderr=log, env=env)
        try:
            deadline = time.monotonic() + 60
            while not endpoint.is_file():
                assert app.poll() is None and time.monotonic() < deadline, 'Polymath did not start'
                time.sleep(.2)
            baseline_rss = rss_mib(app.pid)

            def call(method: str, params: dict | None = None):
                return bridge.request(endpoint, method, params)

            assert call('app.open', {'path': str(red)})['workspace'] == 'reader'
            assert call('app.open', {'path': str(red), 'edit': True})['workspace'] == 'video'
            assert call('app.video.add', {'path': str(blue)})['workspace'] == 'video'
            deadline = time.monotonic() + 30
            while True:
                state = call('app.video.inspect')
                if all(clip['ready'] for clip in state['clips']):
                    break
                assert time.monotonic() < deadline, state
                time.sleep(.2)
            assert [Path(clip['path']) for clip in state['clips']] == [red, blue]
            call('app.video.trim', {'index': 0, 'start': .25, 'end': 1.75})
            call('app.video.trim', {'index': 1, 'start': .5, 'end': 2.0})
            state = call('app.video.move', {'from': 1, 'to': 0})
            assert [Path(clip['path']) for clip in state['clips']] == [blue, red]
            assert abs(state['timelineSeconds'] - 3) < .02, state
            call('app.video.audio', {'path': str(soundtrack)})
            deadline = time.monotonic() + 20
            while not call('app.video.inspect')['audio']['ready']:
                assert time.monotonic() < deadline, call('app.video.inspect')
                time.sleep(.2)
            call('app.video.audio.options', {'start': .5, 'gain': .8})
            call('app.video.mute', {'original': True})
            call('app.video.quality', {'preset': 'small'})
            call('app.video.output', {'path': str(output)})
            assert call('app.video.inspect')['audioMode'] == 'strip original'
            call('app.video.seek', {'seconds': 0.0})
            state = call('app.video.play')
            assert state['playback'] in ('preparing', 'playing'), state
            deadline = time.monotonic() + 40
            while True:
                state = call('app.video.inspect')
                if state['playback'] == 'playing' and state['playheadSeconds'] > .15:
                    break
                assert state['playback'] != 'error' and time.monotonic() < deadline, state
                time.sleep(.05)
            preview = next(Path(tempfile.gettempdir()).glob(f'polymath-preview-{app.pid}-*/preview.mp4'))
            assert rms(preview, .15) < 100, 'Preview ignored mute source audio'
            assert rms(preview, .9) > 300, 'Preview omitted added soundtrack'
            state = call('app.video.pause')
            assert state['playback'] == 'paused', state
            paused_at = state['playheadSeconds']
            time.sleep(.25)
            assert abs(call('app.video.inspect')['playheadSeconds'] - paused_at) < .08
            time.sleep(.8)
            call('ui.screenshot', {'path': str(OUT / 'timeline.png')})
            call('app.video.export')
            deadline = time.monotonic() + 120
            while True:
                state = call('app.video.inspect')
                if state['phase'] == 'Export complete':
                    break
                assert state['phase'] != 'Export failed', state
                assert time.monotonic() < deadline, state
                time.sleep(.3)
            assert output.is_file(), state
            deadline = time.monotonic() + 5
            while str(output) not in call('app.inspect')['recent']:
                assert time.monotonic() < deadline, 'Export not added to Home Recent'
                time.sleep(.2)
            info = probe(output)
            assert abs(float(info['format']['duration']) - 3) < .15, info['format']
            video = next(stream for stream in info['streams'] if stream['codec_type'] == 'video')
            assert video['codec_name'] == 'h264'
            assert video['width'] <= 854 and video['height'] <= 854, video
            first, second = rgb(output, .4), rgb(output, 2.0)
            assert first[2] > first[0] + 80, first
            assert second[0] > second[2] + 80, second
            assert rms(output, .15) < 100, 'Original clip audio was not stripped'
            assert rms(output, .9) > 300, 'Added soundtrack did not play'
            assert all(hashlib.sha256(path.read_bytes()).hexdigest() == digest
                       for path, digest in originals.items()), 'A source file changed'
            call('app.video.mute', {'original': False})
            call('app.video.output', {'path': str(mixed)})
            call('app.video.export')
            deadline = time.monotonic() + 120
            while True:
                state = call('app.video.inspect')
                if state['phase'] == 'Export complete' and not state['exporting']:
                    break
                assert state['phase'] != 'Export failed', state
                assert time.monotonic() < deadline, state
                time.sleep(.3)
            assert mixed.is_file()
            assert abs(float(probe(mixed)['format']['duration']) - 3) < .15
            assert rms(mixed, .15) > 300, 'Original clip sound was not preserved in mix mode'
            state = call('app.video.transition', {'index': 0, 'kind': 'dissolve', 'duration': .5})
            assert abs(state['timelineSeconds'] - 2.5) < .03, state
            state = call('app.video.text.add', {'text': 'A native title', 'start': .1, 'end': .9})
            assert state['texts'][0]['text'] == 'A native title', state
            call('app.video.seek', {'seconds': .5})
            time.sleep(.6)
            call('ui.screenshot', {'path': str(OUT / 'text-panel.png')})
            call('app.video.output', {'path': str(effects)})
            call('app.video.export')
            deadline = time.monotonic() + 120
            while True:
                state = call('app.video.inspect')
                if state['phase'] == 'Export complete' and not state['exporting']:
                    break
                assert state['phase'] != 'Export failed', state
                assert time.monotonic() < deadline, state
                time.sleep(.3)
            assert effects.is_file(), state
            assert abs(float(probe(effects)['format']['duration']) - 2.5) < .15, probe(effects)
            blend = rgb(effects, 1.25)
            assert blend[0] > 40 and blend[2] > 40, blend
            assert bright_text_pixels(effects, .5) > 100, 'Timed title did not render'
            call('app.video.seek', {'seconds': 1.0})
            call('app.video.play')
            deadline = time.monotonic() + 40
            while call('app.video.inspect')['playback'] != 'playing':
                state = call('app.video.inspect')
                assert state['playback'] != 'error' and time.monotonic() < deadline, state
                time.sleep(.05)
            call('app.video.pause')
            opened_rss = rss_mib(app.pid)
            call('app.video.transition', {'index': 0, 'kind': 'cut', 'duration': .5})
            first_id = state['clips'][0]['id']
            call('app.video.select', {'kind': 'video', 'id': first_id})
            call('app.video.seek', {'seconds': .75})
            state = call('app.video.split')
            assert state['clipCount'] == 3, state
            assert len(state['audioClips']) == 4, state
            assert abs(sum(clip['duration'] for clip in state['clips']) - 3) < .02, state
            source_audio = next(track for track in state['audioClips'] if track['original'] and track['start'] == 0)
            call('app.video.select', {'kind': 'audio', 'id': source_audio['id']})
            call('app.video.seek', {'seconds': .4})
            state = call('app.video.split')
            assert len(state['audioClips']) == 5, state
            assert state['selectedAudio'] is not None
            state = call('app.video.delete')
            assert len(state['audioClips']) == 4, state
            for clip_id in [clip['id'] for clip in state['clips']]:
                call('app.video.select', {'kind': 'video', 'id': clip_id})
                state = call('app.video.delete')
            assert state['clipCount'] == 0 and len(state['audioClips']) == 4, state
            assert state['audioMode'] == 'audio only', state
            call('app.video.seek', {'seconds': 0.0})
            call('app.video.play')
            deadline = time.monotonic() + 40
            while call('app.video.inspect')['playback'] != 'playing':
                state = call('app.video.inspect')
                assert state['playback'] != 'error' and time.monotonic() < deadline, state
                time.sleep(.05)
            call('app.video.pause')
            call('app.video.output', {'path': str(audio_only)})
            call('app.video.export')
            deadline = time.monotonic() + 120
            while True:
                state = call('app.video.inspect')
                if state['phase'] == 'Export complete' and not state['exporting']:
                    break
                assert state['phase'] != 'Export failed', state
                assert time.monotonic() < deadline, state
                time.sleep(.3)
            streams = probe(audio_only)['streams']
            assert any(stream['codec_type'] == 'audio' for stream in streams), streams
            assert not any(stream['codec_type'] == 'video' for stream in streams), streams
            assert rms(audio_only, .15) > 300, 'Audio was lost after removing all video'
            state = call('app.video.close')
            assert state['clipCount'] == 0 and state['audioClips'] == [] and state['output'] is None, state
            assert state['transitions'] == [] and state['texts'] == [], state
            preview_dirs = lambda: list(Path(tempfile.gettempdir()).glob(f'polymath-preview-{app.pid}-*'))
            deadline = time.monotonic() + 5
            while preview_dirs() and time.monotonic() < deadline:
                time.sleep(.1)
            assert not preview_dirs(), preview_dirs()
            call('app.video.add', {'path': str(red)})
            deadline = time.monotonic() + 20
            while not call('app.video.inspect')['clips'][0]['ready']:
                assert time.monotonic() < deadline, call('app.video.inspect')
                time.sleep(.2)
            call('app.video.seek', {'seconds': .6})
            time.sleep(.8)
            call('ui.screenshot', {'path': str(OUT / 'before-close.png')})
            before_close_rss = rss_mib(app.pid)
            state = call('app.video.close')
            assert state['clipCount'] == 0 and state['audioClips'] == [] and state['texts'] == [], state
            time.sleep(1)
            closed_rss = rss_mib(app.pid)
            closed_samples = [closed_rss]
            for _ in range(2):
                call('app.video.add', {'path': str(red)})
                deadline = time.monotonic() + 20
                while not call('app.video.inspect')['clips'][0]['ready']:
                    assert time.monotonic() < deadline, call('app.video.inspect')
                    time.sleep(.2)
                call('app.video.seek', {'seconds': .6})
                time.sleep(.5)
                state = call('app.video.close')
                assert state['clipCount'] == 0 and state['audioClips'] == [], state
                time.sleep(.6)
                closed_samples.append(rss_mib(app.pid))
            assert closed_samples[-1] - closed_samples[0] < 80, closed_samples
            assert all(hashlib.sha256(path.read_bytes()).hexdigest() == digest
                       for path, digest in originals.items()), 'A source file changed'
            print('PASS: trim, reorder, transition, timed title, split, delete, close/reset, MP4 and audio-only M4A exports, Recent and unchanged sources')
            print(f'Memory RSS: start {baseline_rss:.1f} MiB, after video work {opened_rss:.1f} MiB, '
                  f'before close {before_close_rss:.1f} MiB, after close {closed_rss:.1f} MiB; '
                  f'close delta {closed_rss - before_close_rss:+.1f} MiB; '
                  f'repeated-close RSS {[round(sample, 1) for sample in closed_samples]} MiB')
        finally:
            if app.poll() is None:
                try:
                    bridge.request(endpoint, 'app.quit')
                    app.wait(timeout=8)
                except (OSError, RuntimeError, json.JSONDecodeError, subprocess.TimeoutExpired):
                    app.terminate()
                    app.wait(timeout=8)


if __name__ == '__main__':
    main()
