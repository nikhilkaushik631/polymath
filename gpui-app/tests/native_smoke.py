#!/usr/bin/env python3
"""Capture the actual GPUI Mac window with synthetic, read-only fixtures.

No HTTP server, application installation, global preference changes, or access
to user documents. Only processes launched by this script are stopped.
Screenshot capture uses the existing macOS permission state; failures are
reported rather than changing privacy settings.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys
import time
import zlib


APP = Path(__file__).resolve().parents[1]
WORKSPACE = APP.parent.parent

SWIFT = r'''
import AppKit
import CoreGraphics
import Foundation
import Vision
import ImageIO

if CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "chart" {
    guard let source = CGImageSourceCreateWithURL(URL(fileURLWithPath: CommandLine.arguments[2]) as CFURL, nil),
          let image = CGImageSourceCreateImageAtIndex(source, 0, nil) else { exit(4) }
    let width = image.width, height = image.height
    var pixels = [UInt8](repeating: 0, count: width * height * 4)
    let drawn = pixels.withUnsafeMutableBytes { data -> Bool in
        guard let context = CGContext(data: data.baseAddress, width: width, height: height,
            bitsPerComponent: 8, bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else { return false }
        context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
        return true
    }
    guard drawn else { exit(5) }
    let colors = [[42, 95, 126], [44, 105, 113], [161, 85, 64], [142, 104, 49]]
    var counts = [Int](repeating: 0, count: 4)
    var left = width, right = 0, top = height, bottom = 0
    for y in 0..<height {
        var rowCounts = [Int](repeating: 0, count: 4)
        var rowLeft = width, rowRight = 0
        for x in 0..<width {
            let offset = (y * width + x) * 4
            for (index, color) in colors.enumerated() {
                if (0..<3).allSatisfy({ abs(Int(pixels[offset + $0]) - color[$0]) <= 8 }) {
                    rowCounts[index] += 1
                    rowLeft = min(rowLeft, x); rowRight = max(rowRight, x)
                    break
                }
            }
        }
        // Exclude small toolbar badges using the same workspace accent.
        if rowCounts.reduce(0, +) > width / 10 {
            for index in 0..<4 { counts[index] += rowCounts[index] }
            left = min(left, rowLeft); right = max(right, rowRight)
            top = min(top, y); bottom = max(bottom, y)
        }
    }
    let record: [String: Any] = ["quadrant_pixels": counts, "left_margin": left,
        "right_margin": width - 1 - right, "top_margin": top, "bottom_margin": height - 1 - bottom]
    print(String(decoding: try JSONSerialization.data(withJSONObject: record), as: UTF8.self))
    exit(0)
}

if CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "ocr" {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .fast
    request.recognitionLanguages = ["en-US"]
    request.usesCPUOnly = true
    request.usesLanguageCorrection = false
    try VNImageRequestHandler(url: URL(fileURLWithPath: CommandLine.arguments[2])).perform([request])
    let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
    print(String(decoding: try JSONSerialization.data(withJSONObject: lines), as: UTF8.self))
    exit(0)
}

guard CommandLine.arguments.count >= 2,
      let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])
if CommandLine.arguments.count == 4 && CommandLine.arguments[2] == "key" {
    guard CGPreflightPostEventAccess() else {
        print("{\"status\":\"skipped\",\"reason\":\"Existing macOS event-posting permission unavailable\"}")
        exit(0)
    }
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.2))
    let source = CGEventSource(stateID: .hidSystemState)
    guard let code = UInt16(CommandLine.arguments[3]),
          let down = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: true),
          let up = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: false) else { exit(3) }
    if var character: UniChar = [UInt16(43): UniChar(44), UInt16(13): UniChar(119), UInt16(18): UniChar(49)][code] {
        down.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
        up.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
    }
    down.flags = .maskCommand
    up.flags = .maskCommand
    down.postToPid(pid)
    Thread.sleep(forTimeInterval: 0.05)
    up.postToPid(pid)
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
    print("{\"status\":\"posted\"}")
    exit(0)
}
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
    as? [[String: Any]] ?? []
let own = windows.filter {
    ($0[kCGWindowOwnerPID as String] as? Int) == Int(pid)
        && ($0[kCGWindowLayer as String] as? Int) == 0
}
for window in own {
    guard let number = window[kCGWindowNumber as String],
          let bounds = window[kCGWindowBounds as String] else { continue }
    let record: [String: Any] = ["id": number, "bounds": bounds]
    let bytes = try JSONSerialization.data(withJSONObject: record)
    print(String(decoding: bytes, as: UTF8.self))
}
'''


def write_fixture_png(path: Path) -> None:
    """A deliberately synthetic color chart, without third-party packages."""
    width, height = 720, 480
    colors = [(42, 95, 126), (44, 105, 113), (161, 85, 64), (142, 104, 49)]
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            if 16 < x < width - 16 and 16 < y < height - 16:
                color = colors[(x >= width // 2) + 2 * (y >= height // 2)]
            else:
                color = (245, 245, 245)
            raw.extend(color)

    def chunk(name: bytes, value: bytes) -> bytes:
        return struct.pack('!I', len(value)) + name + value + struct.pack('!I', zlib.crc32(name + value))

    path.write_bytes(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('!2I5B', width, height, 8, 2, 0, 0, 0))
                     + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE / 'reader/target/debug/polymath-gpui')
    parser.add_argument('--output', type=Path)
    parser.add_argument('--case', action='append', help='Capture only a named case; repeat to select several.')
    parser.add_argument('--skip-keyboard', action='store_true', help='Capture rendering cases without posting keyboard events.')
    args = parser.parse_args()
    if sys.platform != 'darwin':
        raise SystemExit('This screenshot smoke check requires macOS.')
    binary = args.binary.resolve()
    if not binary.is_file():
        raise SystemExit(f'Build the GPUI binary first: {binary}')
    output = (args.output or APP / 'artifacts' / ('native-qa-' + time.strftime('%Y%m%d-%H%M%S'))).resolve()
    output.mkdir(parents=True, exist_ok=False)
    source = output / 'synthetic-source.rs'
    source.write_text('// Synthetic GPUI Reader fixture. No user data.\n'
                      'pub fn local_preview() {\n'
                      + ''.join(f'    let row_{i:04d} = "Local document line {i}";\n' for i in range(1, 1201))
                      + '}\n')
    image = output / 'synthetic-image.png'
    write_fixture_png(image)
    hashes = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in [source, image]}
    helper_source = output / 'window-info.swift'
    helper_source.write_text(SWIFT)
    helper = output / 'window-info'
    subprocess.run(['/usr/bin/swiftc', '-O', str(helper_source), '-o', str(helper)], check=True, timeout=90,
                   capture_output=True)
    cases = [
        ('home-light', ['--light'], None),
        ('home-dark', ['--dark'], None),
        ('settings-light', ['--light', '--settings'], None),
        ('settings-dark', ['--dark', '--settings'], None),
        ('source-light', ['--light', str(source)], None),
        ('source-dark', ['--dark', str(source)], None),
        ('image-light', ['--light', str(image)], None),
        ('image-dark', ['--dark', str(image)], None),
        ('home-narrow', ['--light'], '640x600'),
        ('source-narrow', ['--dark', str(source)], '640x600'),
    ]
    if args.case:
        missing = set(args.case) - {case[0] for case in cases}
        if missing:
            raise SystemExit(f'Unknown cases: {sorted(missing)}')
        cases = [case for case in cases if case[0] in args.case]
    report = {'binary': str(binary), 'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
              'synthetic_only': True, 'checks': [], 'keyboard_checks': [],
              'scope': 'Actual Mac window screenshots plus local OCR content assertions; manual visual review still required; no feature-parity claim.'}

    def capture(name: str, window: dict, expected: str) -> dict:
        screenshot = output / (name + '.png')
        subprocess.run(['/usr/sbin/screencapture', '-x', '-o', '-l', str(window['id']), str(screenshot)],
                       check=True, capture_output=True, timeout=15)
        if not screenshot.is_file() or screenshot.stat().st_size < 1024:
            raise RuntimeError(f'{name}: screenshot missing or empty; check macOS capture permission.')
        result = subprocess.run([str(helper), 'ocr', str(screenshot)], check=True,
                                capture_output=True, text=True, timeout=25)
        lines = json.loads(result.stdout)
        assert expected.lower() in ' '.join(lines).lower(), f'{name}: expected {expected!r} in screenshot, found {lines}'
        image_check = {}
        if name.startswith('image'):
            result = subprocess.run([str(helper), 'chart', str(screenshot)], check=True,
                                    capture_output=True, text=True, timeout=15)
            chart = json.loads(result.stdout)
            counts = chart['quadrant_pixels']
            assert min(counts) > 1000 and max(counts) / min(counts) < 1.1, f'{name}: chart quadrants clipped: {chart}'
            assert all(chart[key] > 5 for key in ['left_margin', 'right_margin', 'top_margin', 'bottom_margin']), f'{name}: chart touches window edge: {chart}'
            image_check = {'image_fit': chart}
        print(f'Captured and verified {name}: {screenshot}', flush=True)
        return {'screenshot': str(screenshot), 'ocr_lines': lines, 'expected_text': expected, **image_check}

    try:
        for name, launch_args, size in cases:
            env = os.environ.copy()
            env['POLYMATH_GPUI_NO_PREFS'] = '1'
            if size:
                env['POLYMATH_GPUI_WINDOW_SIZE'] = size
            else:
                env.pop('POLYMATH_GPUI_WINDOW_SIZE', None)
            with (output / (name + '.log')).open('w') as log:
                process = subprocess.Popen([str(binary), *launch_args], stdout=log, stderr=log, env=env)
                check = {'name': name, 'pid': process.pid, 'arguments': launch_args, 'requested_size': size}
                report['checks'].append(check)
                try:
                    deadline = time.monotonic() + 30
                    window = None
                    while time.monotonic() < deadline:
                        if process.poll() is not None:
                            raise RuntimeError(f'{name} exited before a window opened; inspect {name}.log')
                        result = subprocess.run([str(helper), str(process.pid)], capture_output=True,
                                                check=True, text=True, timeout=10)
                        windows = [json.loads(line) for line in result.stdout.splitlines() if line.startswith('{')]
                        if windows:
                            window = max(windows, key=lambda w: w['bounds']['Width'] * w['bounds']['Height'])
                            break
                        time.sleep(.25)
                    if window is None:
                        raise RuntimeError(f'No window found for own PID {process.pid}.')
                    time.sleep(1.5)
                    if size and window['bounds']['Width'] > 660:
                        raise RuntimeError(f'{name}: requested narrow window but got {window["bounds"]}.')
                    expected = ('Your tools' if name.startswith('home') else 'Appearance' if name.startswith('settings')
                                else 'Fit to window' if name.startswith('image') else 'synthetic-source.rs')
                    check.update(status='captured', window=window, **capture(name, window, expected))
                    if name == 'source-light' and not args.skip_keyboard:
                        # Cmd-comma opens Settings and returns to the current document;
                        # Cmd-W closes that tab; Cmd-1 returns Home. Events target this PID.
                        for step, code, expected in [('keyboard-settings', 43, 'Appearance'),
                                                     ('keyboard-reader', 43, 'synthetic-source.rs'),
                                                     ('keyboard-close-tab', 13, 'Open a document'),
                                                     ('keyboard-home', 18, 'Your tools')]:
                            result = subprocess.run([str(helper), str(process.pid), 'key', str(code)],
                                                    check=True, capture_output=True, text=True, timeout=10)
                            event = json.loads(result.stdout)
                            if event['status'] == 'skipped':
                                report['keyboard_checks'].append(event)
                                break
                            time.sleep(.5)
                            report['keyboard_checks'].append({'name': step, 'status': 'passed',
                                                              **capture(step, window, expected)})
                finally:
                    if process.poll() is None:
                        process.terminate()
                        try:
                            process.wait(timeout=5)
                        except subprocess.TimeoutExpired:
                            process.kill()
                            process.wait(timeout=5)
                    check['process_stopped'] = process.poll() is not None
                    check['exit_code'] = process.returncode
        for path, expected in hashes.items():
            assert hashlib.sha256(Path(path).read_bytes()).hexdigest() == expected, f'Fixture changed: {path}'
        report['fixtures_unchanged'] = True
        report['status'] = 'captured'
    except BaseException as error:
        report.update(status='failed', error=str(error))
        raise
    finally:
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(f'Report: {output / "report.json"}', flush=True)


if __name__ == '__main__':
    main()
