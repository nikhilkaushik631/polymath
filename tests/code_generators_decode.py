#!/usr/bin/env python3
"""Decode actual native PNG/SVG exports using independent ZXing-C++.

Requires a separately installed, pinned test-only zxing-cpp 3.2.2 and Pillow.
No network, clipboard, camera, document access or app installation occurs here.
Uses current cached Rust libraries; all source/dependency hashes are recorded.
"""
from __future__ import annotations

import argparse
import importlib.metadata
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time

from business_documents_component import TARGET, latest, matching_dependency, sha

ROOT = Path(__file__).resolve().parents[1]
RESERVE = 3 * 1024**3


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--core-rlib', type=Path, required=True)
    parser.add_argument('--decoder-dir', type=Path, required=True)
    parser.add_argument('--fixture', type=Path,
                        default=ROOT / 'docs/testing/utilities-code-generators.json')
    args = parser.parse_args()
    fixture = args.fixture.resolve(strict=True)
    decoder_dir = args.decoder_dir.resolve(strict=True)
    sys.path.insert(0, str(decoder_dir))
    import zxingcpp
    from PIL import Image, ImageOps
    if importlib.metadata.version('zxing-cpp') != '3.2.2':
        raise SystemExit('Use pinned test decoder zxing-cpp 3.2.2')
    base = ROOT / 'artifacts/code-generators-decode'
    base.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix='run-', dir=base))
    executable = output / 'export-fixtures'
    start = time.monotonic()
    child = None
    report = {'status': 'running', 'steps': [], 'checks': [],
              'freeBefore': shutil.disk_usage(ROOT).free,
              'decoder': {'name': 'zxing-cpp', 'version': '3.2.2',
                          'binarySha256': sha(Path(zxingcpp.__file__))}}
    sources = [ROOT / p for p in ('tests/code_generators_exports.rs',
        'tests/code_generators_decode.py', 'src/utilities_code_export.rs')]
    sources.append(fixture)
    sources += sorted((ROOT / 'crates/local-tools/src').glob('*.rs'))

    def run(command, name):
        nonlocal child
        log = output / f'{name}.log'
        with log.open('xb') as stream:
            child = subprocess.Popen([str(x) for x in command], cwd=ROOT,
                stdout=stream, stderr=subprocess.STDOUT, start_new_session=True)
            while child.poll() is None:
                if time.monotonic() - start > 300:
                    raise RuntimeError('Five-minute deadline')
                if shutil.disk_usage(ROOT).free < RESERVE:
                    raise RuntimeError('Three GiB disk reserve')
                if log.stat().st_size > 8 * 1024**2:
                    raise RuntimeError('Eight MiB log bound')
                if sum(p.stat().st_size for p in output.rglob('*') if p.is_file()) > 384 * 1024**2:
                    raise RuntimeError('384 MiB artifact bound')
                time.sleep(.25)
        report['steps'].append({'name': name, 'exitCode': child.returncode,
                               'logSha256': sha(log)})
        if child.returncode:
            raise RuntimeError(f'{name} failed: {log}')

    try:
        if report['freeBefore'] < RESERVE + 512 * 1024**2:
            raise RuntimeError('Need 3 GiB reserve and 512 MiB compilation headroom')
        if any(Path(p.strip()).name in ('cargo', 'rustc') for p in
               subprocess.check_output(['ps', '-axo', 'ucomm='], text=True).splitlines()):
            raise RuntimeError('Another compiler is active')
        report['sourceHashes'] = {str(p.relative_to(ROOT)): sha(p) for p in sources}
        core = args.core_rlib.resolve(strict=True)
        host = latest('polymath_app')
        deps = {'polymath_local_tools': core,
                'serde_json': matching_dependency(core, 'polymath_local_tools', 'serde_json')}
        for name in ('resvg', 'image', 'roxmltree'):
            deps[name] = matching_dependency(host, 'polymath_app', name)
        report['dependencies'] = {name: {'path': str(p), 'sha256': sha(p)} for name, p in deps.items()}
        command = ['rustc', '--edition=2024', 'tests/code_generators_exports.rs',
                   '-C', 'debuginfo=0', '-C', 'strip=symbols', '-L', f'dependency={TARGET / "deps"}']
        for name, library in deps.items():
            command += ['--extern', f'{name}={library}']
        command += ['-o', executable]
        run(command, 'compile')
        run([executable, fixture, output / 'exports'], 'export')
        cases = json.loads(fixture.read_text())['cases']
        exports = json.loads((output / 'exports/exports.json').read_text())
        for record in exports:
            index = record['case']
            expected = cases[index]['expected']['fields']['/payload']
            params = cases[index]['parameters']
            for kind in ('png', 'svg'):
                path = output / 'exports' / f'{index:03}{"-svg" if kind == "svg" else ""}.png'
                with Image.open(path) as source:
                    image = source.convert('RGB')
                    if image.size != (record['width'], record['height']):
                        raise RuntimeError(f'Case {index}: {kind} dimensions differ')
                    # Zero quiet zone is an explicitly supported styling option;
                    # test its data with a documented external white scan margin.
                    padding = 32 if params.get('quiet_zone') == '0' else 0
                    if padding:
                        image = ImageOps.expand(image, padding, 'white')
                    decoded = zxingcpp.read_barcodes(image)
                matches = [x for x in decoded if x.bytes == expected.encode('utf-8')]
                # ZXing reports UPC-A canonically as EAN-13 with its leading 0.
                if not matches and cases[index]['id'] == 'upc-barcode' and params.get('format', 'UPCA') == 'UPCA':
                    matches = [x for x in decoded if x.text == '0' + expected]
                if len(matches) != 1:
                    raise RuntimeError(f'Case {index} {kind}: independent decode differs or is missing')
                if cases[index]['id'] in ('qr-generator', 'wifi-qr', 'vcard-qr'):
                    code = matches[0]
                    if code.ec_level != params.get('ecc', 'M'):
                        raise RuntimeError(f'Case {index}: encoded correction level differs')
                    version = int(code.extra['Version'])
                    quiet = int(params.get('quiet_zone', '4'))
                    scale = int(params.get('scale', '16'))
                    expected_side = (17 + 4 * version + 2 * quiet) * scale
                    if (record['width'], record['height']) != (expected_side, expected_side):
                        raise RuntimeError(f'Case {index}: module scale or margin dimensions differ')
                    with Image.open(path) as source:
                        rgb = source.convert('RGB')
                        foreground = tuple(bytes.fromhex(params.get('foreground', '#111111')[1:]))
                        background = tuple(bytes.fromhex(params.get('background', '#ffffff')[1:]))
                        center = (quiet + 3) * scale + scale // 2
                        if rgb.getpixel((center, center)) != foreground:
                            raise RuntimeError(f'Case {index}: finder foreground color differs')
                        if quiet and rgb.getpixel((0, 0)) != background:
                            raise RuntimeError(f'Case {index}: margin background color differs')
                report['checks'].append({'case': index, 'name': cases[index]['name'],
                    'format': str(matches[0].format), 'export': kind, 'status': 'passed',
                    'correctionLevel': matches[0].ec_level,
                    'externalScanMarginPixels': padding, 'imageSha256': sha(path)})
        if report['sourceHashes'] != {str(p.relative_to(ROOT)): sha(p) for p in sources}:
            raise RuntimeError('Source changed during verification')
        report['status'] = 'passed'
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
            report['retiredTestExecutable'] = {'bytes': executable.stat().st_size, 'sha256': sha(executable)}
            executable.unlink()
        report.update(seconds=round(time.monotonic() - start, 2), freeAfter=shutil.disk_usage(ROOT).free)
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'status': report['status'], 'checks': len(report['checks']),
                          'error': report.get('error'), 'report': str(output / 'report.json')}))
    return 0 if report['status'] == 'passed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
