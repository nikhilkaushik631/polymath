#!/usr/bin/env python3
"""Capture scoped native tool libraries using an isolated candidate; no global input."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import time
from utilities_catalogue_smoke import Candidate, digest, require

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    parent = ROOT / 'artifacts/tool-scope-render'
    parent.mkdir(exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    for name in ('tmp', 'data'):
        (output / name).mkdir(mode=0o700)
    endpoint = output / 'control.json'
    report = {'status': 'running', 'binary': str(binary), 'binarySha256': digest(binary),
              'scope': 'Rendered current native libraries; no mouse/keyboard, picker or release acceptance.',
              'captures': []}
    process = None
    previous = signal.getsignal(signal.SIGALRM)
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError('Render deadline')))
    signal.alarm(150)
    try:
        env = {key: os.environ[key] for key in ('HOME',) if key in os.environ}
        env.update(PATH='/usr/bin:/bin:/usr/sbin:/sbin', LANG='en_US.UTF-8',
                   TMPDIR=str(output / 'tmp'), POLYMATH_NO_PREFS='1',
                   PDFCRAFT_SYSTEM_FONTS='0', POLYMATH_DATA_DIR=str(output / 'data'))
        start = time.monotonic()
        process = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=output,
                                   env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        while not endpoint.exists():
            require(process.poll() is None and time.monotonic() - start < 40, 'Candidate startup')
            time.sleep(.1)
        app = Candidate(process, endpoint, start + 140)
        app.response_timeout = 30
        app.call('app.window.show')
        for dark in (False, True):
            app.call('app.theme', {'dark': dark})
            for surface, method, params in (
                ('utilities', 'app.utilities.browse', {}),
                ('images', 'app.image_tools.browse', {}),
                ('media', 'app.media_tools.browse', {}),
                ('pdf', 'app.workspace', {'workspace': 'tools'}),
            ):
                report['activeStep'] = surface + ':open'
                app.call(method, params)
                report['activeStep'] = surface + ':capture'
                app.call('app.window.show')
                time.sleep(.25)
                path = output / f'{surface}-{"dark" if dark else "light"}.png'
                app.call('ui.screenshot', {'path': str(path)})
                require(path.is_file() and path.stat().st_size > 1000, 'Missing library capture')
                report['captures'].append({'path': str(path), 'sha256': digest(path)})
        require(digest(binary) == report['binarySha256'], 'Candidate changed during capture')
        report['status'] = 'captured_pending_review'
    except Exception as error:
        report.update(status='failed', error=type(error).__name__ + ': ' + str(error))
    finally:
        signal.alarm(0)
        signal.signal(signal.SIGALRM, previous)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if endpoint.exists() and process is not None:
            try:
                if json.loads(endpoint.read_text()).get('pid') == process.pid:
                    endpoint.unlink()
            except (ValueError, OSError):
                pass
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'report': str(output / 'report.json')}))
    return 0 if report['status'] == 'captured_pending_review' else 1


if __name__ == '__main__':
    raise SystemExit(main())
