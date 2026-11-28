#!/usr/bin/env python3
"""Focused egui acceptance with one owned process, fixtures and an optional local book."""
from pathlib import Path
import hashlib
import importlib.util
import json
import os
import subprocess
import struct
import time
import zipfile
import zlib

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath-verify.app/Contents/MacOS/Polymath"))
if not BINARY.is_file():
    raise SystemExit(f"Missing native test candidate: {BINARY}. Build dist/Polymath-verify.app or set POLYMATH_QA_BINARY to the verified new binary; no older build will be used.")
OUT = Path(os.environ.get('POLYMATH_QA_OUTPUT', ROOT / 'artifacts/android-epub-native'))
OUT.mkdir(parents=True, exist_ok=True)
HELPER = OUT / 'native-helper'
WINDOW_HELPER = Path(os.environ.get('POLYMATH_QA_WINDOW_HELPER', OUT / 'native-window'))
if not os.environ.get('POLYMATH_QA_WINDOW_HELPER'):
    window_source = ROOT / 'tests/native_window.swift'
    if not WINDOW_HELPER.is_file() or WINDOW_HELPER.stat().st_mtime < window_source.stat().st_mtime:
        subprocess.run(['/usr/bin/swiftc', str(window_source), '-o', str(WINDOW_HELPER)],
                       check=True, capture_output=True, timeout=60)
if not HELPER.is_file() or HELPER.stat().st_mtime < (ROOT / 'tests/native_ui_helper.py').stat().st_mtime:
    # Reuse the existing native capture implementation, including PID ownership
    # and permission checks, when running from a checkout without QA artifacts.
    from native_ui_helper import native_helper_source
    helper_source = OUT / 'native-helper.swift'
    helper_source.write_text(native_helper_source())
    HELPER = OUT / 'native-helper'
    subprocess.run(['/usr/bin/swiftc', '-O', str(helper_source), '-o', str(HELPER)],
                   check=True, capture_output=True, timeout=90)
spec = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)

book = OUT / 'Reader acceptance.epub'
entries = {
    'mimetype': 'application/epub+zip',
    'META-INF/container.xml': '<container><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>',
    'OPS/book.opf': '<package><metadata><title>A Local Reading Test</title><creator>Polymath QA</creator></metadata><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="two" href="two.xhtml" media-type="application/xhtml+xml"/><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="one"/><itemref idref="two"/></spine></package>',
    'OPS/nav.xhtml': '<html xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="one.xhtml#start">Opening chapter</a></li><li><a href="two.xhtml">Another chapter</a></li></ol></nav></body></html>',
    'OPS/one.xhtml': '<!DOCTYPE html><html><body><h1 id="start">Opening chapter</h1><p>This is a local EPUB book, displayed inside Polymath.</p><p>Words can be <strong>bold</strong> or <em>emphasized</em>. The book stays unchanged.</p><h2>Reading comfortably</h2><p>Use the chapter controls or the table of contents. Adjust text size to suit your screen.</p><ul><li>Local files only</li><li>No account required</li></ul></body></html>',
    'OPS/two.xhtml': '<html><body><h1>Another chapter</h1><p>Chapter navigation works inside the Reader tab.</p><p>Returning to the first chapter preserves the same book.</p></body></html>',
}
def png_chunk(kind, data):
    return struct.pack('>I', len(data)) + kind + data + struct.pack('>I', zlib.crc32(kind + data) & 0xffffffff)

pixels = (b'\x00' + bytes((31, 95, 137)) * 300) * 80
entries['OPS/figure.png'] = b'\x89PNG\r\n\x1a\n' + png_chunk(b'IHDR', struct.pack('>IIBBBBB', 300, 80, 8, 2, 0, 0, 0)) + png_chunk(b'IDAT', zlib.compress(pixels)) + png_chunk(b'IEND', b'')
entries['OPS/one.xhtml'] = entries['OPS/one.xhtml'].replace('</body>', '<img src="figure.png" alt="Local illustration"/><p>A local illustration.</p></body>')
# Long, wrapped contents and prose exercise the real scroll extent.
entries['OPS/one.xhtml'] = entries['OPS/one.xhtml'].replace('</body>', ''.join(
    f'<h2 id="note-{n}">Reading note {n}</h2><p>' +
    'A comfortable reading column keeps the text readable while the contents scroll independently. ' * 8 + '</p>'
    for n in range(1, 31)) + '</body>')
entries['OPS/nav.xhtml'] = entries['OPS/nav.xhtml'].replace('</ol>', ''.join(
    f'<li><a href="one.xhtml#note-{n}">Reading note {n}: a longer title that wraps across lines</a></li>'
    for n in range(1, 31)) + '</ol>')
with zipfile.ZipFile(book, 'w', zipfile.ZIP_DEFLATED) as archive:
    for name, content in entries.items():
        archive.writestr(name, content)
before = hashlib.sha256(book.read_bytes()).hexdigest()
epub2 = OUT / 'EPUB 2 acceptance.epub'
legacy = dict(entries)
legacy['OPS/book.opf'] = legacy['OPS/book.opf'].replace('href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"', 'href="toc.ncx" media-type="application/x-dtbncx+xml"')
legacy['OPS/toc.ncx'] = '<ncx><navMap><navPoint><navLabel><text>Legacy opening</text></navLabel><content src="one.xhtml#start"/></navPoint><navPoint><navLabel><text>Legacy second</text></navLabel><content src="two.xhtml"/></navPoint></navMap></ncx>'
encrypted = OUT / 'Encrypted acceptance.epub'
protected = {**entries, 'META-INF/encryption.xml': '<encryption><EncryptedData><CipherData><CipherReference URI="OPS/one.xhtml"/></CipherData></EncryptedData></encryption>'}
for path, values in ((epub2, legacy), (encrypted, protected)):
    with zipfile.ZipFile(path, 'w', zipfile.ZIP_DEFLATED) as archive:
        for name, content in values.items():
            archive.writestr(name, content)
endpoint = OUT / f'control-{os.getpid()}.json'
report = {'checks': [], 'usbTransfers': 'Not tested: no phone connected',
          'binary': str(BINARY), 'binarySha256': hashlib.sha256(BINARY.read_bytes()).hexdigest()}

def helper(*args):
    result = subprocess.run([str(HELPER), *map(str, args)], capture_output=True, text=True, timeout=30)
    if result.returncode:
        raise RuntimeError(result.stdout + result.stderr)
    return json.loads(result.stdout)

with (OUT / 'app.log').open('w') as log:
    process = subprocess.Popen([str(BINARY), '--control', str(endpoint)], stdout=log, stderr=log,
                               env={**os.environ, 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0'})
    report['pid'] = process.pid
    def call(method, params=None):
        return bridge.request(endpoint, method, params)

    def wait(predicate, seconds=20):
        until = time.monotonic() + seconds
        while time.monotonic() < until:
            if process.poll() is not None:
                raise AssertionError('Test app exited unexpectedly')
            if predicate():
                return
            time.sleep(.15)
        raise AssertionError('Timed out waiting for app state')

    def shot(name):
        path = OUT / f'{name}.png'
        window = helper(process.pid, 'capture-window', path)
        return path, window

    def click(label):
        path, window = shot('control-locate')
        rects = helper('ocr-phrase', path, label)
        if not rects:
            raise AssertionError(f'Cannot locate {label}')
        box = sorted(rects, key=lambda r: -r['y'])[0]
        bounds = window['bounds']
        x = bounds['X'] + (box['x'] + box['width'] / 2) * bounds['Width']
        y = bounds['Y'] + (1 - box['y'] - box['height'] / 2) * bounds['Height']
        report.setdefault('clicks', []).append({'label': label, 'x': x, 'y': y, 'window': window, 'box': box})
        result = helper(process.pid, 'click', x, y)
        assert result.get('status') == 'posted', result
        time.sleep(.3)

    def key(code, modifiers=''):
        result = helper(process.pid, 'keymod', code, modifiers, 'direct')
        assert result.get('status') == 'posted', result
        time.sleep(.25)

    def point_event(kind, x_fraction, y_fraction, *args):
        _, window = shot('control-locate')
        b = window['bounds']
        result = helper(process.pid, kind, b['X'] + b['Width'] * x_fraction,
                        b['Y'] + b['Height'] * y_fraction, *args)
        assert result.get('status') == 'posted', result
        time.sleep(.3)

    def epub_state():
        return call('app.inspect')['epubPreview']

    try:
        wait(endpoint.is_file, 45)
        # Scope window geometry changes to the test-owned PID. Finder can restore
        # fullscreen geometry even when application preferences are isolated.
        subprocess.run([str(WINDOW_HELPER), str(process.pid)], check=True, timeout=15)
        time.sleep(1)
        call('app.workspace', {'workspace': 'android'})
        assert call('app.inspect')['workspace'] == 'android'
        shot('android-light')
        click('Refresh devices')
        time.sleep(1)
        path, _ = shot('android-disconnected')
        words = helper('ocr', path)
        if 'No phone found' not in str(words):
            report.setdefault('problems', []).append('Android disconnected message is not readable in the light theme')
        else:
            report['checks'].append('Android workspace discovers devices and explains disconnected state')
        call('app.theme', {'dark': True})
        shot('android-dark')
        call('app.theme', {'dark': False})
        call('app.open', {'path': str(book)})
        wait(lambda: not call('app.inspect').get('epubPreview', {}).get('loading', True))
        state = call('document.inspect', {'workspace': 'reader'})
        assert not state['error'] and state['chapterCount'] == 2 and state['chapter'] == 1, state
        shot('epub-light')
        click('Next')
        wait(lambda: call('app.inspect')['epubPreview']['chapter'] == 2)
        shot('epub-second-chapter')
        # Chapter navigation reveals the active contents entry; return the long
        # list to its first row before testing mouse activation there.
        point_event('click', .94, .5)
        key(97)  # F6: contents
        key(115)  # Home: first contents entry
        click('Opening chapter')
        wait(lambda: call('app.inspect')['epubPreview']['chapter'] == 1)
        report['checks'].append('EPUB opens read-only; Next and table of contents navigate chapters')
        call('app.theme', {'dark': True})
        shot('epub-dark')
        tabs = call('app.reader.tabs')['tabs']
        assert any(tab['kind'] == 'EPUB' and tab['path'] == str(book) for tab in tabs), tabs
        assert hashlib.sha256(book.read_bytes()).hexdigest() == before
        report['checks'].append('EPUB tab identity, dark theme and original file preservation')
        # Focus the reading gutter, then exercise actual native key events.
        point_event('click', .94, .5)
        wait(lambda: epub_state()['keyboardFocus'] == 'reading')
        initial_pages = epub_state()['pageCount']
        assert initial_pages > 1 and epub_state()['page'] == 1, epub_state()
        for _ in range(3):
            key(24)  # + / =
        wait(lambda: epub_state()['zoom'] > 1.25 and epub_state()['pageCount'] > initial_pages)
        report['pagination'] = {'pagesAt100Percent': initial_pages,
                                'pagesAt130Percent': epub_state()['pageCount']}
        shot('epub-zoomed-text')
        key(27)  # Minus
        wait(lambda: 1.15 < epub_state()['zoom'] < 1.25)
        key(29)  # 0: fit
        wait(lambda: abs(epub_state()['zoom'] - 1) < .01 and epub_state()['pageCount'] == initial_pages)
        report['checks'].append('Zoom keys enlarge and reduce text; fit restores zoom and reflowed page count')
        key(3)  # F: fullscreen reading
        wait(lambda: epub_state()['fullscreen'] and not epub_state()['contentsVisible'])
        time.sleep(1)
        fullscreen_shot, _ = shot('epub-fullscreen-text')
        headings = helper('ocr-phrase', fullscreen_shot, 'Opening chapter')
        assert headings and min(box['x'] for box in headings) < .07, headings
        lines = helper('ocr-rects', fullscreen_shot)
        assert any(box['x'] < .07 and box['width'] > .8 and box['y'] > .1 for box in lines), lines
        # The prose surface must span a wide viewport at every text zoom,
        # rather than remaining a centered 760-point column.
        key(24)
        wait(lambda: epub_state()['zoom'] > 1.05)
        zoomed_shot, _ = shot('epub-fullscreen-zoomed')
        zoomed_headings = helper('ocr-phrase', zoomed_shot, 'Opening chapter')
        assert zoomed_headings and min(box['x'] for box in zoomed_headings) < .07, zoomed_headings
        zoomed_lines = helper('ocr-rects', zoomed_shot)
        assert any(box['x'] < .07 and box['width'] > .8 and box['y'] > .1 for box in zoomed_lines), zoomed_lines
        key(29)
        wait(lambda: abs(epub_state()['zoom'] - 1) < .01)
        report['checks'].append('Prose fills the wide reading viewport with small margins before and after zoom')
        key(53)  # Esc
        wait(lambda: not epub_state()['fullscreen'] and epub_state()['contentsVisible'])
        time.sleep(1)
        key(3)
        wait(lambda: epub_state()['fullscreen'])
        time.sleep(1)
        call('app.workspace', {'workspace': 'home'})
        wait(lambda: call('app.inspect')['workspace'] == 'home')
        call('app.open', {'path': str(book)})
        wait(lambda: not epub_state()['fullscreen'] and epub_state()['contentsVisible'])
        time.sleep(1)
        # Restore deterministic capture coordinates after native fullscreen
        # transitions before continuing mouse-driven acceptance.
        subprocess.run([str(WINDOW_HELPER), str(process.pid)], check=True, timeout=15)
        time.sleep(1)
        point_event('click', .94, .5)
        report['checks'].append('Fullscreen hides reading chrome and contents; Escape and workspace changes restore the previous layout')
        key(119)  # End
        wait(lambda: epub_state()['scrollMax'] > 0 and epub_state()['scrollY'] >= epub_state()['scrollMax'] - 2)
        assert epub_state()['page'] == epub_state()['pageCount'], epub_state()
        report['pagination']['pageAtEnd'] = epub_state()['page']
        key(115)  # Home
        wait(lambda: epub_state()['scrollY'] < 2)
        assert epub_state()['page'] == 1, epub_state()
        key(121)  # Page Down
        wait(lambda: epub_state()['scrollY'] > 100)
        key(116)  # Page Up
        wait(lambda: epub_state()['scrollY'] < 2)
        key(49)  # Space
        wait(lambda: epub_state()['scrollY'] > 100)
        key(49, 'shift')
        wait(lambda: epub_state()['scrollY'] < 2)
        key(125)  # Down
        wait(lambda: epub_state()['scrollY'] > 20)
        key(126)  # Up
        wait(lambda: epub_state()['scrollY'] < 2)
        point_event('scroll', .8, .6, 0, -500)
        wait(lambda: epub_state()['scrollY'] > 50)
        key(115)
        wait(lambda: epub_state()['scrollY'] < 2)
        point_event('scroll', .98, .6, 0, -500)
        wait(lambda: epub_state()['scrollY'] > 50)
        report['checks'].append('Native pixel scrolling works over both prose and the outer reading margin')
        key(115)
        wait(lambda: epub_state()['scrollY'] < 2)
        point_event('scroll', .8, .6, 0, -12, '', 'line')
        wait(lambda: epub_state()['scrollY'] > 20)
        report['checks'].append('Native line-based mouse-wheel scrolling moves the reading page')
        point_event('click', .94, .5)
        key(115)
        key(124)  # Right: next section
        wait(lambda: epub_state()['chapter'] == 2 and not epub_state()['loading'])
        key(123)  # Left: previous section
        wait(lambda: epub_state()['chapter'] == 1 and not epub_state()['loading'])
        key(8)  # C: contents
        wait(lambda: not epub_state()['contentsVisible'])
        key(8)
        wait(lambda: epub_state()['contentsVisible'])
        report['checks'].append('Reading keys scroll, reach section boundaries, change sections and toggle contents; wheel scroll works')
        key(97)  # F6: contents
        wait(lambda: epub_state()['keyboardFocus'] == 'contents')
        key(119)  # End: last wrapped contents row
        wait(lambda: epub_state()['contentsScrollY'] > 100)
        shot('epub-contents-keyboard')
        key(36)  # Enter: last anchor
        wait(lambda: epub_state()['keyboardFocus'] == 'reading' and epub_state()['scrollY'] > 1000)
        key(97)
        key(115)
        key(125)  # Down: second entry
        key(36)
        wait(lambda: epub_state()['chapter'] == 2 and not epub_state()['loading'])
        key(123)
        wait(lambda: epub_state()['chapter'] == 1 and not epub_state()['loading'])
        report['checks'].append('F6, arrows, Home/End and Enter navigate wrapped contents and reveal focused rows')
        point_event('click', .94, .5)
        key(115)
        wait(lambda: epub_state()['scrollY'] < 2)
        point_event('scroll', .08, .6, 0, -500)
        wait(lambda: epub_state()['contentsScrollY'] > 50)
        assert epub_state()['scrollY'] < 2, epub_state()
        point_event('click', .94, .5)
        call('app.settings', {'page': 'appearance'})
        key(121)
        assert epub_state()['scrollY'] < 2, epub_state()
        call('app.settings', {'visible': False})
        report['checks'].append('Contents scroll independently; Settings blocks reading shortcuts')
        point_event('click', .94, .5)
        key(48, 'shift')  # Shift+Tab can leave reading area
        wait(lambda: epub_state()['keyboardFocus'] != 'reading')
        report['checks'].append('Keyboard focus can leave the reading area without a trap')

        call('app.open', {'path': str(epub2)})
        wait(lambda: not call('app.inspect').get('epubPreview', {}).get('loading', True))
        assert not call('app.inspect')['epubPreview']['error']
        click('Legacy second')
        wait(lambda: call('app.inspect')['epubPreview']['chapter'] == 2)
        report['checks'].append('EPUB 2 NCX contents navigate the original spine')
        call('app.open', {'path': str(encrypted)})
        wait(lambda: not call('app.inspect').get('epubPreview', {}).get('loading', True))
        assert 'encrypted' in call('app.inspect')['epubPreview']['error'].lower()
        shot('epub-encrypted-error')
        report['checks'].append('Encrypted chapters are rejected with an explanation')
        call('app.open', {'path': str(book)})
        assert not call('app.inspect')['epubPreview']['error']
        assert call('app.inspect')['epubPreview']['chapter'] == 1
        report['checks'].append('Returning to a previous EPUB tab preserves the book state')
        call('app.reader.split', {'path': str(epub2)})
        time.sleep(.4)
        split_shot, _ = shot('epub-split-narrow')
        assert helper('ocr-phrase', split_shot, 'View'), 'Narrow pane must expose compact viewing controls'
        before_chapter = epub_state()['chapter']
        point_event('click', .94, .5)
        key(123)
        time.sleep(.3)
        assert epub_state()['chapter'] == before_chapter, epub_state()
        shot('epub-split-keyboard')
        call('app.reader.split', {'enabled': False})
        report['checks'].append('Narrow split panes render; secondary reading keys leave the primary book unchanged')

        call('app.workspace', {'workspace': 'home'})
        call('app.settings', {'page': 'files'})
        click('Browse Android files')
        wait(lambda: call('app.inspect')['workspace'] == 'android')
        shot('android-from-settings')
        report['checks'].append('Settings opens the embedded Android workspace')
        sample = os.environ.get('POLYMATH_EPUB_SAMPLE')
        if sample:
            sample_path = Path(sample)
            original = hashlib.sha256(sample_path.read_bytes()).hexdigest()
            call('app.open', {'path': str(sample_path)})
            wait(lambda: not epub_state()['loading'])
            assert not epub_state()['error'], epub_state()
            call('app.theme', {'dark': True})
            shot('epub-real-cover-dark')
            point_event('click', .94, .5)
            for _ in range(10):
                key(24)
            wait(lambda: epub_state()['zoom'] > 1.95 and epub_state()['scrollMax'] > 20)
            shot('epub-real-cover-zoomed')
            click('Fit to page')
            wait(lambda: abs(epub_state()['zoom'] - 1) < .01 and epub_state()['scrollMax'] < 2)
            shot('epub-real-cover-fitted')
            click('Fullscreen')
            wait(lambda: epub_state()['fullscreen'])
            time.sleep(1)
            shot('epub-real-cover-fullscreen')
            key(53)
            wait(lambda: not epub_state()['fullscreen'])
            time.sleep(1)
            subprocess.run([str(WINDOW_HELPER), str(process.pid)], check=True, timeout=15)
            time.sleep(1)
            point_event('click', .94, .5)
            key(97)
            key(115)
            report['checks'].append('Supplied cover zooms, scrolls, fits completely and enters/exits fullscreen with toolbar controls')
            # Use the contents list to reach prose without modifying the book.
            click("New Job")
            wait(lambda: not epub_state()['loading'])
            shot('epub-real-text-dark')
            call('app.theme', {'dark': False})
            shot('epub-real-text-light')
            assert hashlib.sha256(sample_path.read_bytes()).hexdigest() == original
            report['checks'].append('Supplied EPUB cover and prose render in both themes; original hash unchanged')
        if report.get('problems'):
            raise AssertionError('; '.join(report['problems']))
        report['status'] = 'passed'
    except Exception as error:
        report['status'] = 'failed'
        report['error'] = str(error)
        if process.poll() is None:
            report['failedState'] = call('app.inspect')
            shot('failure')
        raise
    finally:
        if process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        endpoint.unlink(missing_ok=True)
        (OUT / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps(report, indent=2))
