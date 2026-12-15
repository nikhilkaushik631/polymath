#!/usr/bin/env python3
"""Bounded native office-preview regression; originals remain read-only."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

from utilities_catalogue_smoke import Candidate, digest, require
from media_tools_native import stop_owned_group

ROOT = Path(__file__).resolve().parents[1]


def cpu_seconds(pid):
    value = subprocess.check_output(['ps', '-p', str(pid), '-o', 'time='], text=True).strip()
    total = 0.0
    for part in value.split(':'):
        total = total * 60 + float(part)
    return total


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--deck', type=Path, required=True)
    parser.add_argument('--pages', type=int, required=True)
    args = parser.parse_args()
    binary, deck = args.binary.resolve(strict=True), args.deck.resolve(strict=True)
    parent = ROOT / 'artifacts/office-preview-native'
    parent.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    original = digest(deck)
    report = {'status': 'running', 'binarySha256': digest(binary), 'sourceSha256': original,
              'checks': [], 'captures': []}
    proc = None
    try:
        endpoint = out / 'control.json'
        env = os.environ.copy()
        env.update(POLYMATH_NO_PREFS='1', POLYMATH_DATA_DIR=str(out / 'data'),
                   POLYMATH_CLIPBOARD_DIR=str(out / 'clips'))
        # Use the normal system font database for fidelity to the user's deck.
        env.pop('PDFCRAFT_SYSTEM_FONTS', None)
        with (out / 'app.log').open('w') as log:
            proc = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=out,
                                    env=env, stdout=log, stderr=log, start_new_session=True)
        deadline = time.monotonic() + 150
        candidate = Candidate(proc, endpoint, deadline)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() < deadline, 'Candidate starts')
            time.sleep(.1)
        candidate.call('app.window.show')
        subprocess.run(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to set frontmost to true'], check=True, timeout=5)
        started = time.monotonic()
        candidate.call('app.open', {'path': str(deck)})
        report['openAcknowledgedSeconds'] = round(time.monotonic() - started, 3)
        require(report['openAcknowledgedSeconds'] < 2, 'Open returns without waiting for conversion')
        candidate.call('app.open', {'path': str(deck)})
        state = candidate.call('app.inspect')
        require(state['officePreviews'].count(str(deck)) <= 1, 'Repeated Open is deduplicated')
        candidate.call('app.workspace', {'workspace': 'home'})
        response_times = []
        while True:
            tick = time.monotonic()
            state = candidate.call('app.inspect')
            response_times.append(time.monotonic() - tick)
            if not state['officePreviews']:
                break
            require(time.monotonic() - started < 60, 'Preview conversion finishes within one minute')
            time.sleep(.2)
        report['conversionSeconds'] = round(time.monotonic() - started, 3)
        report['slowestInspectSeconds'] = round(max(response_times), 3)
        require(max(response_times) < 2, 'Event loop stays responsive while rendering')
        require(state['workspace'] == 'home', 'Late completion does not steal workspace focus')
        tabs = [t for t in state['readerTabs']['tabs'] if t.get('path') == str(deck)]
        require(len(tabs) == 1, 'One Reader tab for the requested deck')
        candidate.call('app.open', {'path': str(deck)})
        doc = candidate.call('ui.state', {'workspace': 'reader'})
        (out / 'reader.json').write_text(json.dumps(doc, indent=2))
        require(len(doc['documents']) == 1 and doc['documents'][0]['pages'] == args.pages,
                'All slides are present in one document')
        candidate.call('app.window.show')
        until = time.monotonic() + 30
        while True:
            active = candidate.call('ui.state', {'workspace': 'reader'})['active']
            if active['raster_memory']['entries'] and active['pages_on_screen'] and not active['render_pending']:
                break
            require(time.monotonic() < until, 'Visible slide finishes rasterizing')
            time.sleep(.2)
        report['firstSlideReadySeconds'] = round(time.monotonic() - started, 3)
        shot = out / 'slide.png'
        candidate.response_timeout = 30
        candidate.call('ui.screenshot', {'path': str(shot)})
        report['captures'].append(str(shot))
        candidate.call('app.theme', {'dark': True})
        dark_shot = out / 'slide-dark.png'
        candidate.call('ui.screenshot', {'path': str(dark_shot)})
        report['captures'].append(str(dark_shot))
        # Check the same chrome at the Mac's supported narrow window size.
        subprocess.run(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to set size of window 1 to {{980, 700}}'], check=True, timeout=5)
        time.sleep(.5)
        compact_shot = out / 'slide-compact-dark.png'
        candidate.call('ui.screenshot', {'path': str(compact_shot)})
        report['captures'].append(str(compact_shot))
        # Measure the visible foreground app, not a window paused by occlusion.
        subprocess.run(['osascript', '-e', f'tell application "System Events" to tell (first application process whose unix id is {proc.pid}) to set frontmost to true'], check=True, timeout=5)
        time.sleep(2)
        samples = []
        performance = []
        for _ in range(6):
            front = int(subprocess.check_output(['osascript', '-e', 'tell application "System Events" to get unix id of first application process whose frontmost is true'], text=True))
            require(front == proc.pid, 'Candidate stays in front during idle CPU sampling')
            before, wall = cpu_seconds(proc.pid), time.monotonic()
            time.sleep(5)
            samples.append(round(100 * (cpu_seconds(proc.pid) - before) / (time.monotonic() - wall), 2))
            front_after = int(subprocess.check_output(['osascript', '-e', 'tell application "System Events" to get unix id of first application process whose frontmost is true'], text=True))
            require(front_after == proc.pid, 'Foreground CPU sample was not interrupted')
            performance.append(candidate.call('app.performance'))
            if len(samples) >= 2 and max(samples[-2:]) < 10:
                break
        report['idlePerformanceSamples'] = performance
        report['idleCpuSamplesPercent'] = samples
        report['idleCpuPercent'] = samples[-1]
        report['idleReachedSeconds'] = round(time.monotonic() - started, 3)
        if max(samples[-2:]) >= 10:
            subprocess.run(['sample', str(proc.pid), '2', '1', '-file', str(out / 'cpu.sample.txt')],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=10)
        require(max(samples[-2:]) < 10, 'Idle preview does not keep a CPU core busy')
        report['checks'] += ['Nonblocking open', 'Single deduplicated preview', 'Responsive event loop',
                             'Focus preserved', 'All slides opened', 'Idle CPU below 10%']
        invalid = out / 'invalid.pptx'
        invalid.write_bytes(b'not a powerpoint file')
        candidate.call('app.open', {'path': str(invalid)})
        until = time.monotonic() + 10
        while candidate.call('app.inspect')['officePreviews']:
            require(time.monotonic() < until, 'Failed conversion clears pending state')
            time.sleep(.1)
        require(digest(deck) == original, 'Original deck unchanged')
        report['checks'] += ['Invalid deck releases the worker', 'Original source unchanged']
        candidate.call('app.quit')
        proc.wait(timeout=15)
        report['status'] = 'passed'
    except Exception as error:
        report.update(status='failed', error=f'{type(error).__name__}: {error}')
        raise
    finally:
        if proc is not None and proc.poll() is None:
            stop_owned_group(proc, 5)
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(out / 'report.json', flush=True)


if __name__ == '__main__':
    main()
