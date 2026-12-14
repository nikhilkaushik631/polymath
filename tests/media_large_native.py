#!/usr/bin/env python3
"""Check large local media in an owned Mac candidate through its private bridge.

Original sparse fixtures cross 512 MiB with <1 MiB allocated each. The MP4 also
crosses 4 GiB to check 64-bit file offsets. No OS input,
window activation, user files or audible playback. Records sampled RSS, not an
OS-enforced memory limit. Codec sample accuracy is covered by component tests.
"""
from pathlib import Path
import argparse
import hashlib
import json
import os
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from utilities_catalogue_smoke import Candidate, digest, require
from media_tools_native import stop_owned_group

ROOT = Path(__file__).resolve().parents[1]
LENGTH = 513 * 1024**2
VIDEO_LENGTH = 5 * 1024**3


def fingerprint(path):
    metadata = path.stat()
    with path.open('rb') as file:
        head = file.read(65536)
        file.seek(max(0, metadata.st_size - 65536))
        tail = file.read(65536)
    return {'bytes': metadata.st_size, 'allocatedBytes': metadata.st_blocks * 512,
            'mtimeNs': metadata.st_mtime_ns,
            'headTailSha256': hashlib.sha256(head + tail).hexdigest()}


def fixtures(folder):
    video = folder / 'large-video.mp4'
    seed = ROOT / '../slides/crates/media/tests/fixtures/clip-h264.mp4'
    original = seed.read_bytes()
    with video.open('xb') as file:
        file.write(original)
        file.write(struct.pack('>I4sQ', 1, b'free', VIDEO_LENGTH - len(original)))
        file.truncate(VIDEO_LENGTH)
    # Real PCM extends beyond the former cap. A silent sparse payload allows
    # seeking near its tail without allocating a 513 MiB test recording.
    audio = folder / 'large-audio.wav'
    rate, channels, width = 48000, 2, 2
    payload = LENGTH - 44
    with audio.open('xb') as file:
        file.write(struct.pack('<4sI4s4sIHHIIHH4sI', b'RIFF', LENGTH - 8, b'WAVE',
                               b'fmt ', 16, 1, channels, rate, rate * channels * width,
                               channels * width, width * 8, b'data', payload))
        file.truncate(LENGTH)
        file.seek(LENGTH - 8)
        file.write(struct.pack('<hhhh', 8192, -8192, 8192, -8192))
    return [(audio, payload / (rate * channels * width)), (video, None)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    parent = ROOT / 'artifacts/media-large-native'
    parent.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    out.chmod(0o700)
    for name in ('app-data', 'tmp', 'fixtures'):
        (out / name).mkdir(mode=0o700)
    endpoint = out / 'control.json'
    report = {'status': 'running', 'scope': __doc__, 'checks': [],
              'binarySha256': digest(binary), 'scriptSha256': digest(Path(__file__)),
              'freeBefore': shutil.disk_usage(ROOT).free, 'peakSampledRssBytes': 0}
    proc = None
    started = time.monotonic()
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError('150-second deadline')))
    signal.alarm(150)
    try:
        require(report['freeBefore'] > 3 * 1024**3, '3 GiB storage reserve')
        cases = fixtures(out / 'fixtures')
        before = {path.name: fingerprint(path) for path, _ in cases}
        require(all(value['allocatedBytes'] < 1024**2 for value in before.values()), 'Sparse fixtures occupy <1 MiB each')
        report['fixtures'] = before
        env = {'PATH': '/usr/bin:/bin:/usr/sbin:/sbin', 'TMPDIR': str(out / 'tmp'),
               'LANG': 'en_US.UTF-8', 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0',
               'POLYMATH_DATA_DIR': str(out / 'app-data')}
        if 'HOME' in os.environ:
            env['HOME'] = os.environ['HOME']
        proc = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=out,
                                env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                stderr=subprocess.DEVNULL, start_new_session=True)
        candidate = Candidate(proc, endpoint, started + 140)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() - started < 30, 'Candidate starts')
            time.sleep(.1)
        candidate.record()

        def sample():
            value = int(subprocess.check_output(['ps', '-o', 'rss=', '-p', str(proc.pid)], text=True).strip()) * 1024
            report['peakSampledRssBytes'] = max(report['peakSampledRssBytes'], value)
            require(value < 1200 * 1024**2, 'Candidate stays below 1200 MiB sampled RSS')
            require(shutil.disk_usage(ROOT).free > 3 * 1024**3, '3 GiB storage reserve')

        def wait(check, label):
            deadline = min(started + 140, time.monotonic() + 15)
            state = None
            while time.monotonic() < deadline:
                state = candidate.call('app.media.inspect')
                sample()
                require(state.get('state') != 'error' and not state.get('error'), label + ': no decoder error')
                if check(state):
                    return state
                time.sleep(.1)
            raise AssertionError(label + ': timed out; last state ' + str(state))

        for path, expected_duration in cases:
            for method in ('app.open', 'app.preview'):
                candidate.call(method, {'path': str(path)})
                opening_state = 'playing' if path.suffix == '.wav' else 'ready'
                state = wait(lambda value: value['state'] == opening_state and value['queue']['ready'],
                             'Audio opens playing; video waits for Play')
                duration = state['duration']
                require(duration > 0, 'Positive duration')
                if expected_duration is not None:
                    require(abs(duration - expected_duration) < .01, 'Full long PCM duration retained')
                queued = candidate.call('app.media.queue')
                require(any(item['path'] == str(path) for item in queued['items']), 'Large media included in queue')
                candidate.call('app.media.volume', {'value': 0})
                candidate.call('app.media.play')
                wait(lambda value: value['state'] == 'playing' and value['position'] > 0, 'Playback advances')
                candidate.call('app.media.pause')
                target = max(0, duration - 1) if expected_duration else duration / 2
                candidate.call('app.media.seek', {'seconds': target})
                state = wait(lambda value: value['state'] == 'paused' and abs(value['position'] - target) < .05, 'Seek while paused')
                candidate.call('app.media.play')
                wait(lambda value: value['state'] == 'playing' and value['position'] > target, 'Resume after seek')
                candidate.call('app.media.pause')
                candidate.call('app.reader.close')
                report['checks'].append({'file': path.name, 'method': method, 'duration': duration,
                                         'seekSeconds': target, 'status': 'passed'})
        require({path.name: fingerprint(path) for path, _ in cases} == before, 'Source sizes, allocation, mtime and fingerprints unchanged')
        report['status'] = 'passed'
    except Exception as error:
        report.update(status='failed', error=f'{type(error).__name__}: {error}')
    finally:
        signal.alarm(0)
        stop_owned_group(proc, 5)
        endpoint.unlink(missing_ok=True)
        shutil.rmtree(out / 'fixtures')
        report['fixturesRetired'] = True
        report['seconds'] = round(time.monotonic() - started, 2)
        report['freeAfter'] = shutil.disk_usage(ROOT).free
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'report': str(out / 'report.json')}))
    return 0 if report['status'] == 'passed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
