#!/usr/bin/env python3
"""Verify the Windows Video workspace exports two local clips in order."""

from functools import partial
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
assert SPEC and SPEC.loader
bridge = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(bridge)


def sha256(path: Path) -> str:
    with path.open('rb') as file:
        return hashlib.file_digest(file, 'sha256').hexdigest()


def ffmpeg(program: str, *args: str) -> bytes:
    return subprocess.check_output(
        [program, '-nostdin', '-hide_banner', '-loglevel', 'error', *args], timeout=30
    )


def make_clips(program: str, directory: Path) -> list[Path]:
    clips = []
    for color, frequency in [('red', 220), ('blue', 330)]:
        clip = directory / f'{color} source.mp4'
        ffmpeg(program, '-f', 'lavfi', '-i', f'color=c={color}:s=320x180:r=24',
               '-f', 'lavfi', '-i', f'sine=frequency={frequency}:sample_rate=48000',
               '-t', '1', '-c:v', 'libx264', '-preset', 'ultrafast',
               '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-n', str(clip))
        clips.append(clip)
    return clips


def probe(program: str, path: Path) -> dict:
    return json.loads(subprocess.check_output(
        [program, '-v', 'error', '-show_streams', '-show_format', '-of', 'json', str(path)],
        timeout=20,
    ))


def rgb(program: str, path: Path, second: float) -> tuple[int, int, int]:
    pixel = ffmpeg(program, '-ss', str(second), '-i', str(path), '-frames:v', '1',
                   '-vf', 'scale=1:1', '-pix_fmt', 'rgb24', '-threads', '1',
                   '-f', 'rawvideo', 'pipe:1')
    assert len(pixel) == 3, f'Expected one RGB pixel, got {len(pixel)} bytes'
    red, green, blue = pixel
    return red, green, blue


def export_clips(binary: Path, directory: Path, clips: list[Path], output: Path) -> None:
    control_parent = None
    if os.name == 'nt':
        control_parent = Path(os.environ['LOCALAPPDATA']) / 'Polymath' / 'qa'
        control_parent.mkdir(parents=True, exist_ok=True)
    env = os.environ.copy()
    env.update(POLYMATH_NO_PREFS='1', PDFCRAFT_SYSTEM_FONTS='0',
               POLYMATH_DATA_DIR=str(directory / 'app data'))
    log_path = directory / 'app.log'
    with tempfile.TemporaryDirectory(prefix='video-control-', dir=control_parent) as private:
        endpoint = Path(private) / 'control.json'
        call = partial(bridge.request, endpoint)
        with log_path.open('wb') as log:
            app = subprocess.Popen([str(binary), '--control', str(endpoint)],
                                   stdout=log, stderr=log, env=env)
            try:
                deadline = time.monotonic() + 60
                while True:
                    assert app.poll() is None and time.monotonic() < deadline, log_path
                    try:
                        call('app.inspect')
                    except (FileNotFoundError, json.JSONDecodeError):
                        time.sleep(.2)
                    else:
                        break

                assert call('app.open', {'path': str(clips[0]), 'edit': True})['workspace'] == 'video'
                assert call('app.video.add', {'path': str(clips[1])})['workspace'] == 'video'
                deadline = time.monotonic() + 30
                while True:
                    state = call('app.video.inspect')
                    if len(state['clips']) == 2 and all(clip['ready'] for clip in state['clips']):
                        break
                    assert time.monotonic() < deadline, state
                    time.sleep(.2)
                assert [Path(clip['path']).resolve() for clip in state['clips']] == clips, state
                call('app.video.quality', {'preset': 'small'})
                call('app.video.output', {'path': str(output)})
                call('app.video.export')
                deadline = time.monotonic() + 120
                while True:
                    state = call('app.video.inspect')
                    if state['phase'] == 'Export complete' and not state['exporting']:
                        break
                    assert state['phase'] != 'Export failed', state
                    assert time.monotonic() < deadline, state
                    time.sleep(.3)
                assert output.is_file(), state
                if 'video' in call('app.inspect')['dirtyWorkspaces']:
                    call('app.video.close')
                call('app.quit')
                assert app.wait(timeout=15) == 0, log_path
            finally:
                if app.poll() is None:
                    app.kill()
                    app.wait(timeout=10)


def main() -> None:
    candidate = os.environ.get('POLYMATH_QA_BINARY')
    if not candidate or not Path(candidate).is_file():
        raise SystemExit('Set POLYMATH_QA_BINARY to the Windows executable under test')
    binary = Path(candidate).resolve()
    suffix = '.exe' if os.name == 'nt' else ''
    encoder = shutil.which(f'ffmpeg{suffix}')
    inspector = shutil.which(f'ffprobe{suffix}')
    if not encoder or not inspector:
        raise SystemExit('FFmpeg and FFprobe must be on PATH')
    root = ROOT / 'target/windows-video-qa'
    root.mkdir(parents=True, exist_ok=True)
    directory = Path(tempfile.mkdtemp(prefix='run with spaces ', dir=root)).resolve()
    print(f'Windows Video smoke artifacts: {directory}', flush=True)
    clips = make_clips(encoder, directory)
    source_hashes = {clip.name: sha256(clip) for clip in clips}
    executable_hash = sha256(binary)
    output = directory / 'ordered clips.mp4'
    export_clips(binary, directory, clips, output)

    info = probe(inspector, output)
    duration = float(info['format']['duration'])
    assert abs(duration - 2) < .15, info['format']
    assert any(stream['codec_type'] == 'video' and stream['codec_name'] == 'h264'
               for stream in info['streams']), info['streams']
    assert any(stream['codec_type'] == 'audio' for stream in info['streams']), info['streams']
    first, second = rgb(encoder, output, .25), rgb(encoder, output, 1.25)
    assert first[0] > max(first[1:]) + 80, first
    assert second[2] > max(second[:2]) + 80, second
    assert {clip.name: sha256(clip) for clip in clips} == source_hashes, 'A source clip changed'
    receipt_path = directory / 'receipt.json'
    receipt_path.write_text(json.dumps({
        'exeSHA256': executable_hash,
        'output': output.name,
        'outputSHA256': sha256(output),
        'outputBytes': output.stat().st_size,
        'durationSeconds': duration,
        'sourceSHA256': source_hashes,
        'samplesRGB': [first, second],
        'checks': ['H.264 video', 'audio stream', 'red then blue', 'unchanged sources'],
    }, indent=2) + '\n', encoding='utf-8')
    print(f'PASS: two-clip export with audio and unchanged sources. Receipt: {receipt_path}')


if __name__ == '__main__':
    main()
