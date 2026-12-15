#!/usr/bin/env python3
"""Verify a signed player's own renderer and silent playback through its local bridge."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
import wave

from utilities_catalogue_smoke import Candidate, digest, require
from media_tools_native import stop_owned_group

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    parent = ROOT / 'artifacts/media-player-native'
    parent.mkdir(exist_ok=True, parents=True)
    out = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    out.chmod(0o700)
    endpoint = out / 'control.json'
    for name in ('data', 'tmp', 'fixtures', 'captures'):
        (out / name).mkdir(mode=0o700)
    for name in ('First track.wav', 'Second track.wav'):
        with wave.open(str(out / 'fixtures' / name), 'wb') as wav:
            wav.setnchannels(1)
            wav.setsampwidth(2)
            wav.setframerate(16000)
            wav.writeframes(b'\0' * (16000 * 2 * 60))
    video = out / 'fixtures' / 'Video.mp4'
    subprocess.run(['/opt/homebrew/bin/ffmpeg', '-nostdin', '-v', 'error', '-y',
                    '-f', 'lavfi', '-i', 'testsrc2=size=640x360:rate=24', '-t', '6',
                    '-c:v', 'libx264', '-pix_fmt', 'yuv420p', str(video)], check=True)
    report = {'status': 'running', 'binarySha256': digest(binary), 'checks': [], 'captures': []}
    proc = None
    try:
        env = {'PATH': '/usr/bin:/bin:/usr/sbin:/sbin', 'LANG': 'en_US.UTF-8',
               'HOME': os.environ['HOME'], 'TMPDIR': str(out / 'tmp'),
               'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0',
               'POLYMATH_DATA_DIR': str(out / 'data'),
               'POLYMATH_CLIPBOARD_DIR': str(out / 'data/clips')}
        proc = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=out,
                                env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL, start_new_session=True)
        deadline = time.monotonic() + 180
        candidate = Candidate(proc, endpoint, deadline)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() < deadline, 'Candidate starts')
            time.sleep(.1)

        candidate.response_timeout = 30
        candidate.call('app.window.show')
        subprocess.run(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to set frontmost to true'], check=True, timeout=5)

        def resize(width, height):
            subprocess.run(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to set size of window 1 to {{{width}, {height}}}'], check=True, timeout=5)
            time.sleep(.4)

        until = time.monotonic() + 15
        while True:
            windows = subprocess.check_output(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to count windows'], text=True, timeout=5).strip()
            if windows != '0':
                break
            require(time.monotonic() < until, 'Native window is available for sizing')
            time.sleep(.2)
        resize(1350, 850)

        def wait(predicate):
            until = min(deadline, time.monotonic() + 15)
            while time.monotonic() < until:
                state = candidate.call('app.media.inspect')
                if predicate(state):
                    return state
                time.sleep(.1)
            raise AssertionError(f'Playback state did not reach expected condition: {state}')

        def capture(name):
            path = out / 'captures' / (name + '.png')
            candidate.call('ui.screenshot', {'path': str(path)})
            require(path.exists() and path.stat().st_size > 1000, 'Renderer capture saved')
            report['captures'].append({'path': str(path), 'sha256': digest(path)})

        candidate.call('app.open', {'path': str(out / 'fixtures/First track.wav')})
        wait(lambda s: s['state'] == 'playing' and s['position'] > 0 and s['queue']['ready'])
        report['checks'].append('Explicit audio open starts and advances without Play')
        candidate.call('app.media.volume', {'value': 0})
        candidate.call('app.media.pause')
        candidate.call('app.media.seek', {'seconds': 12})
        wait(lambda s: s['state'] == 'paused' and abs(s['position'] - 12) < .1)
        report['checks'].append('Pause and seek retain position')
        candidate.call('app.theme', {'dark': True})
        capture('audio-dark')
        candidate.call('app.theme', {'dark': False})
        capture('audio-light')
        resize(800, 600)
        capture('audio-compact-light')
        resize(1350, 850)
        candidate.call('app.media.next')
        wait(lambda s: s['state'] == 'playing' and s['path'].endswith('Second track.wav'))
        report['checks'].append('Next track starts playback')
        candidate.call('app.media.pause')
        candidate.call('app.open', {'path': str(video)})
        wait(lambda s: s['state'] == 'ready')
        report['checks'].append('Video waits for Play')
        candidate.call('app.media.play')
        # Request an actual rendered frame even if the window becomes occluded.
        capture('video-starting')
        wait(lambda s: s['state'] == 'playing' and s['position'] > .25 and s['frameTime'] is not None)
        candidate.call('app.media.pause')
        report['checks'].append('Video decodes visible frames after Play')
        capture('video-light')
        candidate.call('app.media.fullscreen', {'enabled': True})
        wait(lambda s: s['queue']['fullscreen'])
        capture('video-fullscreen')
        candidate.call('app.media.fullscreen', {'enabled': False})
        wait(lambda s: not s['queue']['fullscreen'])
        capture('video-returned')
        report['checks'].append('Fullscreen enters and exits through production playback action')
        candidate.call('app.quit')
        proc.wait(timeout=15)
        require(proc.returncode == 0, 'Clean app exit')
        report['status'] = 'passed'
    except Exception as error:
        report.update(status='failed', error=f'{type(error).__name__}: {error}')
    finally:
        stop_owned_group(proc, 5)
        endpoint.unlink(missing_ok=True)
        shutil.rmtree(out / 'fixtures')
        report['scope'] = 'Synthetic silent audio, local bridge actions and native renderer captures; physical keys and audible output not assessed.'
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'report': str(out / 'report.json')}))
    return 0 if report['status'] == 'passed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
