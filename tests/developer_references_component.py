#!/usr/bin/env python3
"""Bounded checks of the actual Developer reference view and selected-file reader.

Uses cached Rust dependencies after a successful current local-tools Cargo test.
No app installation, OS input, remote requests or whole-file loading. Captures
require separate visual review; they do not establish native picker acceptance.
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import time

from business_documents_component import TARGET, latest, matching_dependency, sha

ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--capture', action='store_true')
    parser.add_argument('--core-rlib', type=Path, required=True,
                        help='Explicit current Cargo-built local-tools library')
    args = parser.parse_args()
    base = ROOT / 'artifacts/developer-references-component'
    base.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='run-', dir=base))
    sources = [ROOT / x for x in (
        'src/utilities_reference.rs', 'src/utilities_mime_file.rs', 'src/home_fonts.rs',
        'tests/developer_references_component.rs', 'tests/developer_references_component.py')]
    sources += sorted((ROOT / 'crates/local-tools/src').glob('*.rs'))
    sources += sorted((ROOT / 'crates/local-tools/data/developer-references').glob('*'))
    report = {'status': 'running', 'scope': __doc__, 'steps': [],
              'freeBefore': shutil.disk_usage(ROOT).free}
    executable = output / 'reference-tests'
    child = None
    start = time.monotonic()

    def run(command, name, env):
        nonlocal child
        log = output / f'{name}.log'
        step = {'name': name, 'command': [str(x) for x in command]}
        report['steps'].append(step)
        with log.open('xb') as stream:
            child = subprocess.Popen(command, cwd=ROOT, env=env, stdout=stream,
                                     stderr=subprocess.STDOUT, start_new_session=True)
            while child.poll() is None:
                if time.monotonic() - start > 300:
                    raise RuntimeError('300-second execution deadline')
                if shutil.disk_usage(ROOT).free < RESERVE:
                    raise RuntimeError('Stopped at 3 GiB free-space reserve')
                if log.stat().st_size > 8 * 1024**2:
                    raise RuntimeError('8 MiB per-step log limit')
                if sum(p.stat().st_size for p in output.rglob('*') if p.is_file()) > 384 * 1024**2:
                    raise RuntimeError('384 MiB test artifact limit')
                time.sleep(.25)
        step.update(exitCode=child.returncode, logSha256=sha(log))
        if child.returncode:
            raise RuntimeError(f'{name} failed; inspect {log}')

    try:
        if report['freeBefore'] < RESERVE + 512 * 1024**2:
            raise RuntimeError('Need 3 GiB reserve and 512 MiB link headroom')
        if any(Path(line.strip()).name in {'cargo', 'rustc'} for line in
               subprocess.check_output(['ps', '-axo', 'ucomm='], text=True).splitlines()):
            raise RuntimeError('Another compiler is active')
        report['sources'] = {str(p.relative_to(ROOT)): sha(p) for p in sources}
        core = args.core_rlib.resolve(strict=True)
        harness = latest('egui_kittest')
        deps = {'egui_kittest': harness, 'polymath_local_tools': core,
                'egui': matching_dependency(harness, 'egui_kittest', 'egui'),
                'serde_json': matching_dependency(core, 'polymath_local_tools', 'serde_json'),
                'rustix': matching_dependency(latest('polymath_app'), 'polymath_app', 'rustix')}
        report['dependencies'] = {k: {'path': str(v), 'sha256': sha(v)} for k, v in deps.items()}
        command = ['rustc', '--edition=2024', '--test', 'tests/developer_references_component.rs',
                   '-C', 'debuginfo=0', '-C', 'strip=symbols', '-L', f'dependency={TARGET / "deps"}']
        for name, library in deps.items():
            command += ['--extern', f'{name}={library}']
        command += ['-o', str(executable)]
        env = os.environ.copy()
        env.update(CARGO_MANIFEST_DIR=str(ROOT), RUST_BACKTRACE='0',
                   POLYMATH_REFERENCE_CAPTURE_DIR=str(output / 'captures'))
        run(command, 'compile', env)
        report['binary'] = {'sha256': sha(executable), 'bytes': executable.stat().st_size}
        run([str(executable), '--test-threads=1', '--nocapture'], 'tests', env)
        if args.capture:
            run([str(executable), 'reference_', '--ignored', '--test-threads=1', '--nocapture'],
                'captures', env)
        if report['sources'] != {str(p.relative_to(ROOT)): sha(p) for p in sources}:
            raise RuntimeError('Source changed during verification')
        report['status'] = 'passed_pending_visual_review' if args.capture else 'passed'
    except Exception as error:
        report.update(status='failed', error=str(error))
    finally:
        if child is not None and child.poll() is None:
            os.killpg(child.pid, signal.SIGTERM)
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                os.killpg(child.pid, signal.SIGKILL)
                child.wait(timeout=3)
        if executable.exists():
            report.setdefault('binary', {'sha256': sha(executable), 'bytes': executable.stat().st_size})
            executable.unlink()
            report['testBinaryRetired'] = True
        report['evidence'] = [{'path': str(p.relative_to(output)), 'sha256': sha(p),
                              'bytes': p.stat().st_size}
                             for p in output.rglob('*') if p.is_file()]
        report.update(seconds=round(time.monotonic() - start, 2), freeAfter=shutil.disk_usage(ROOT).free)
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'report': str(output / 'report.json'),
                          'error': report.get('error')}))
    return 0 if report['status'].startswith('passed') else 1


if __name__ == '__main__':
    raise SystemExit(main())
