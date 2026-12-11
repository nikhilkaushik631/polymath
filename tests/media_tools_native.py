#!/usr/bin/env python3
"""Run Media tool exports through an owned Mac app and capture its renderer.

Authenticated local bridge only. No OS input, native picker acceptance, user
files, app installation, network or Android claims.
"""
from pathlib import Path
import argparse
import json
import os
import shutil
import signal
import stat
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
from utilities_catalogue_smoke import Candidate, digest, require

ROOT = Path(__file__).resolve().parents[1]
RESERVE = int(2.5 * 1024**3)
CAP = 96 * 1024**2


def artifact_bytes(folder):
    total = 0
    for path in folder.rglob('*'):
        try:
            metadata = path.stat()
        except FileNotFoundError:
            # Workers atomically publish and retire private preview/staging files.
            continue
        if stat.S_ISREG(metadata.st_mode):
            total += metadata.st_size
    return total


def stop_owned_group(process, timeout):
    if process is None:
        return
    # Every caller launches a new session: this PGID cannot include the user's app.
    # Signal even if the leader exited, because its media child may remain alive.
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=timeout)
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait(timeout=2)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--activation-helper', type=Path,
                        help='Optional existing helper to raise only the owned candidate once')
    parser.add_argument('--no-captures', action='store_true',
                        help='Check host workflows without raising the app or claiming visual acceptance')
    args = parser.parse_args()
    if args.no_captures and args.activation_helper:
        parser.error('--no-captures does not activate or raise a window')
    binary = args.binary.resolve(strict=True)
    parent = ROOT / 'artifacts/media-tools-native'
    parent.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    out.chmod(0o700)
    for name in ('app-data', 'tmp'):
        (out / name).mkdir(mode=0o700)
    endpoint = out / 'control.json'
    report = {'status': 'running', 'scope': __doc__, 'binarySha256': digest(binary),
              'scriptSha256': digest(Path(__file__)),
              'smokeSha256': digest(ROOT / 'tests/media_tools_smoke.py'),
              'freeBefore': shutil.disk_usage(ROOT).free, 'captures': [],
              'visualRequested': not args.no_captures}
    proc = worker = None
    started = time.monotonic()
    signal.signal(signal.SIGALRM, lambda *_: (_ for _ in ()).throw(TimeoutError('240-second native deadline')))
    signal.alarm(240)
    try:
        require(report['freeBefore'] >= RESERVE + CAP, '2.5 GiB reserve plus evidence headroom')
        env = {'PATH': '/usr/bin:/bin:/usr/sbin:/sbin', 'TMPDIR': str(out / 'tmp'),
               'LANG': 'en_US.UTF-8', 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0',
               'POLYMATH_DATA_DIR': str(out / 'app-data')}
        if 'HOME' in os.environ:
            env['HOME'] = os.environ['HOME']
        proc = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=out,
                                env=env, stdin=subprocess.DEVNULL,
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                                start_new_session=True)
        candidate = Candidate(proc, endpoint, started + 230)
        while not endpoint.exists():
            require(proc.poll() is None and time.monotonic() - started < 30, 'Owned candidate starts')
            time.sleep(.1)
        candidate.record()
        # Show only our authenticated candidate once. A background/occluded
        # macOS window may not render the frames needed by ui.screenshot.
        if not args.no_captures:
            candidate.call('app.window.show')
            report['ownedWindowShown'] = True
        if args.activation_helper:
            helper = args.activation_helper.resolve(strict=True)
            require(helper.is_file() and os.access(helper, os.X_OK), 'Existing activation helper')
            candidate.call('app.workspace', {'workspace': 'video'})
            activated = subprocess.run([str(helper), str(proc.pid), 'Polymath — Video'],
                                       capture_output=True, text=True, timeout=10)
            report['activation'] = {'helperSha256': digest(helper),
                                    'exitCode': activated.returncode,
                                    'result': json.loads(activated.stdout)}
            require(activated.returncode == 0 and report['activation']['result']['status'] == 'ready',
                    'Owned candidate must be foreground and unobscured')
        # Fail before exports if this session cannot capture a rendered frame.
        if not args.no_captures:
            startup = out / 'startup.png'
            candidate.call('ui.screenshot', {'path': str(startup)})
            require(startup.is_file(), 'Owned candidate renders before workflows')
            report['startupCaptureSha256'] = digest(startup)
        with (out / 'smoke.log').open('xb') as log:
            worker = subprocess.Popen([sys.executable, str(ROOT / 'tests/media_tools_smoke.py'),
                                       '--endpoint', str(endpoint), '--output', str(out / 'smoke'),
                                       *(['--no-captures'] if args.no_captures else [])],
                                      cwd=ROOT, env={**os.environ, 'POLYMATH_MEDIA_QA_TMPDIR': str(out / 'tmp')},
                                      stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
            while worker.poll() is None:
                require(proc.poll() is None, 'Owned app remains live')
                require(time.monotonic() - started < 210, 'Native export deadline')
                require(shutil.disk_usage(ROOT).free >= RESERVE, '2.5 GiB storage reserve')
                require(artifact_bytes(out) <= CAP, '96 MiB evidence cap')
                time.sleep(.1)
            require(worker.returncode == 0, 'Native media checks pass; see smoke.log/smoke-report.json')
        report['checks'] = json.loads((out / 'smoke/smoke-report.json').read_text())
        for dark in (() if args.no_captures else (False, True)):
            candidate.call('app.theme', {'dark': dark})
            candidate.call('app.media_tools.browse')
            path = out / f"media-library-{'dark' if dark else 'light'}.png"
            candidate.call('ui.screenshot', {'path': str(path)})
            require(path.is_file(), 'Actual app dashboard captured')
            report['captures'].append({'path': path.name, 'sha256': digest(path), 'review': 'pending'})
        report['status'] = ('passed_host_workflows_visual_not_run' if args.no_captures
                            else 'passed_pending_visual_review')
    except Exception as error:
        report.update(status='failed', error=f'{type(error).__name__}: {error}')
    finally:
        signal.alarm(0)
        stop_owned_group(worker, 3)
        stop_owned_group(proc, 5)
        endpoint.unlink(missing_ok=True)
        report['seconds'] = round(time.monotonic() - started, 2)
        report['freeAfter'] = shutil.disk_usage(ROOT).free
        report['artifactBytes'] = artifact_bytes(out)
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'report': str(out / 'report.json')}))
    return 0 if report['status'].startswith('passed') else 1


if __name__ == '__main__':
    raise SystemExit(main())
