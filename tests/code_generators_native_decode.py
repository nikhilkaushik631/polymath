#!/usr/bin/env python3
"""Independently scan native Save-panel exports; no app launch or network.

Requires test-only zxing-cpp 3.2.2, Pillow and an existing rsvg-convert.
Pass six successful utilities_files_native.py reports and a fresh output path.
"""
import argparse
import importlib.metadata
import json
import re
from pathlib import Path
import shutil
import subprocess
import sys

from utilities_files_native import CODE_CASES, digest, validate_code_svg


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--report', type=Path, action='append', required=True)
    parser.add_argument('--decoder-dir', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if len(args.report) != 6:
        parser.error('Supply exactly six native reports')
    sys.path.insert(0, str(args.decoder_dir.resolve(strict=True)))
    import zxingcpp
    from PIL import Image
    if importlib.metadata.version('zxing-cpp') != '3.2.2':
        raise RuntimeError('Expected test decoder zxing-cpp 3.2.2')
    renderer = shutil.which('rsvg-convert')
    if not renderer or shutil.disk_usage(args.output.parent).free < 3 * 1024**3:
        raise RuntimeError('Need rsvg-convert and 3 GiB free')
    args.output.mkdir(exist_ok=False)
    result = {'status': 'running', 'checks': [], 'decoderSha256': digest(Path(zxingcpp.__file__)),
              'renderer': renderer, 'rendererSha256': digest(Path(renderer)),
              'scope': 'PNG saved by native panels; SVG saved by native panels rendered independently with librsvg; ZXing decoded bytes versus synthetic goldens'}
    seen = set()
    try:
        for report_path in args.report:
            report_path = report_path.resolve(strict=True)
            if report_path.stat().st_size > 2 * 1024**2:
                raise RuntimeError('Report exceeds fixture budget')
            report = json.loads(report_path.read_text())
            tool = report['tool']
            if report['status'] != 'passed' or tool not in CODE_CASES or tool in seen:
                raise RuntimeError('Expected six distinct successful generator runs')
            seen.add(tool)
            candidate_sha = report.get('binarySha256', '')
            if not re.fullmatch(r'[0-9a-f]{64}', candidate_sha):
                raise RuntimeError('Missing candidate checksum')
            if result.setdefault('candidateBinarySha256', candidate_sha) != candidate_sha:
                raise RuntimeError('Reports belong to different candidates')
            artifact_path = Path(report['generatedArtifact']['path']).resolve(strict=True)
            if artifact_path.parent != report_path.parent or artifact_path.stat().st_size > 4 * 1024**2:
                raise RuntimeError('Unexpected artifact path or size')
            if digest(artifact_path) != report['generatedArtifact']['sha256']:
                raise RuntimeError('Generated artifact checksum changed')
            artifact = json.loads(artifact_path.read_text())
            if not (0 < artifact['width'] <= 1024 and 0 < artifact['height'] <= 1024):
                raise RuntimeError('Synthetic image dimensions exceed budget')
            formats = set()
            for item in report['codeExports']:
                kind = item['format']
                if kind not in ('png', 'svg') or kind in formats:
                    raise RuntimeError('Unexpected or duplicate export format')
                formats.add(kind)
                path = Path(item['path']).resolve(strict=True)
                if path.parent != report_path.parent or path.stat().st_size > 8 * 1024**2 or digest(path) != item['sha256']:
                    raise RuntimeError('Export path, size or checksum changed')
                image_path = path
                if kind == 'svg':
                    validate_code_svg(path.read_bytes(), artifact)
                    image_path = args.output / f'{tool}-svg.png'
                    subprocess.run([renderer, str(path), '--output', str(image_path)], check=True,
                                   timeout=20, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                if image_path.stat().st_size > 8 * 1024**2:
                    raise RuntimeError('Raster exceeds fixture budget')
                with Image.open(image_path) as image:
                    if image.size != (artifact['width'], artifact['height']):
                        raise RuntimeError('Export dimensions changed')
                    codes = zxingcpp.read_barcodes(image.convert('RGB'))
                expected = CODE_CASES[tool]['payload'].encode('utf-8')
                accepted = [expected, b'0' + expected] if tool == 'upc-barcode' else [expected]
                matches = [code for code in codes if code.bytes in accepted]
                formats_expected = {'QR': zxingcpp.BarcodeFormat.QRCode,
                                    'Code128': zxingcpp.BarcodeFormat.Code128,
                                    'EAN13': zxingcpp.BarcodeFormat.EAN13,
                                    'UPCA': zxingcpp.BarcodeFormat.UPCA}
                expected_format = formats_expected[CODE_CASES[tool]['symbology']]
                if len(codes) != 1 or len(matches) != 1:
                    raise RuntimeError(f'Independent scan differs: {tool} {kind}')
                canonical_upc = (tool == 'upc-barcode'
                    and matches[0].format == zxingcpp.BarcodeFormat.EAN13
                    and matches[0].bytes == b'0' + expected)
                if not (matches[0].format == expected_format and matches[0].bytes == expected) and not canonical_upc:
                    raise RuntimeError(f'Unexpected symbology: {tool} {kind}')
                result['checks'].append({'tool': tool, 'export': kind, 'status': 'passed',
                    'nativeReportSha256': digest(report_path), 'imageSha256': digest(image_path),
                    'decodedFormat': str(matches[0].format)})
            if formats != {'png', 'svg'}:
                raise RuntimeError('Both exports required')
        result['status'] = 'passed'
    except Exception as error:
        result.update(status='failed', error=str(error))
    (args.output / 'report.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps({'status': result['status'], 'checks': len(result['checks']),
                      'report': str(args.output / 'report.json'), 'error': result.get('error')}))
    return 0 if result['status'] == 'passed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
