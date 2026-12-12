"""Bounded collector regression: scratch metadata may refresh, notices may not."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
COLLECTOR = ROOT / 'packaging/copy_licenses.py'
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output', type=Path, required=True, help='New receipt path; existing files are preserved')
REPORT = parser.parse_args().output.resolve()
if REPORT.exists():
    raise SystemExit('Receipt already exists; choose a new --output path.')
REPORT.parent.mkdir(parents=True, exist_ok=True)
started = time.monotonic()
checks = []

def run_collector(destination):
    if time.monotonic() - started > 150:
        raise AssertionError('Probe exceeded its overall deadline.')
    completed = subprocess.run([sys.executable, str(COLLECTOR), str(destination)],
                               cwd=ROOT, capture_output=True, timeout=45)
    if len(completed.stdout) + len(completed.stderr) > 32_768:
        raise AssertionError('Collector diagnostic exceeded its output budget.')
    return completed

with tempfile.TemporaryDirectory(prefix='license-refresh-', dir=REPORT.parent) as temporary:
    base = Path(temporary)
    os.chmod(base, 0o700)
    out = base / 'notices'
    out.mkdir()
    manifest = out / 'markup-dependencies.json'
    manifest.write_text('{"cargoLockSha256":"stale-generated-lock-hash"}\n')
    result = run_collector(out)
    assert result.returncode == 0, result.stderr.decode('utf-8', errors='replace')[-2048:]
    generated = json.loads(manifest.read_text())
    lock_sha = hashlib.sha256((ROOT / 'Cargo.lock').read_bytes()).hexdigest()
    assert generated['cargoLockSha256'] == lock_sha
    structured = json.loads((out / 'structured-formatter-dependencies.json').read_text())
    assert structured['cargoLockSha256'] == lock_sha
    assert set(structured['roots']) == {'yaml-rust2', 'sqlparser'}
    total_bytes = sum(p.stat().st_size for p in out.rglob('*') if p.is_file())
    assert total_bytes <= 32_000_000, total_bytes
    checks.append({'name':'stale generated manifest refreshes through full collector',
                   'passed':True,'cargoLockSha256':lock_sha,'scratchNoticeBytes':total_bytes,
                   'structuredCollectorPreserved':True})

    # This supplied MPL text is not copied by an earlier general collector pass.
    selectors = next(p for p in generated['packages'] if p['name'] == 'selectors')
    license_entry = next(f for f in selectors['files'] if Path(f['path']).name == 'LICENSE-MPL-2.0.txt')
    notice = out / license_entry['path']
    original = notice.read_bytes()
    assert hashlib.sha256(original).hexdigest() == license_entry['sha256']
    altered = original + b'\nSynthetic immutable-notice conflict.\n'
    notice.write_bytes(altered)
    result = run_collector(out)
    assert result.returncode != 0
    assert b'Conflicting existing bundled notice:' in result.stderr
    assert notice.read_bytes() == altered
    checks.append({'name':'altered actual MPL license is rejected and preserved', 'passed':True})
    notice.write_bytes(original)

    # A malicious metadata link must not change its target or become accepted.
    sentinel = base / 'untouched-sentinel.json'
    sentinel.write_text('{"sentinel":"unchanged"}\n')
    sentinel_bytes = sentinel.read_bytes()
    manifest.unlink()
    manifest.symlink_to(sentinel)
    result = run_collector(out)
    assert result.returncode != 0
    assert b'bounded regular file, not a symlink' in result.stderr
    assert manifest.is_symlink() and sentinel.read_bytes() == sentinel_bytes
    assert not list(out.glob('.markup-dependencies-*.tmp'))
    checks.append({'name':'symlink manifest rejected without changing linked file','passed':True})
    manifest.unlink()

    # Exercise invalid target kinds through the complete collector too.
    for kind in ('directory', 'oversized'):
        if kind == 'directory':
            manifest.mkdir()
        else:
            with manifest.open('wb') as stream:
                stream.truncate(2_000_001)
        result = run_collector(out)
        assert result.returncode != 0
        assert b'bounded regular file, not a symlink' in result.stderr
        if kind == 'directory':
            assert manifest.is_dir()
            manifest.rmdir()
        else:
            assert manifest.stat().st_size == 2_000_001
            manifest.unlink()
        assert not list(out.glob('.markup-dependencies-*.tmp'))
        checks.append({'name': f'{kind} manifest destination rejected', 'passed': True})
    scratch = str(base)

assert not Path(scratch).exists()
receipt = {'status':'passed','collectorSha256':hashlib.sha256(COLLECTOR.read_bytes()).hexdigest(),
           'checks':checks,'scratchRemoved':True,'elapsedSeconds':round(time.monotonic()-started,3),
           'scope':'Full local collector into owned scratch for refresh, license conflict, symlink, directory and size guards. No Cargo, app, GUI, downloads or real bundle changes.'}
REPORT.write_text(json.dumps(receipt,indent=2)+'\n')
print(json.dumps({'status':receipt['status'],'checks':len(checks),'report':str(REPORT),
                  'scratchRemoved':True,'elapsedSeconds':receipt['elapsedSeconds']}))
