#!/usr/bin/env python3
"""Focused native portrait Reader/Images acceptance. Never compiles or installs.

Uses an explicit candidate, synthetic local files and existing PID-guarded input
helpers. Desktop pointer evidence is not Android Touch/IME/device acceptance.
Narration discovery is tested without synthesis or model/network activity.
"""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import os
import stat
import subprocess
import time
import zipfile

from native_ui_helper import Native
from mobile_redesign_native import filter_phrase_boxes
from mobile_shell_native import fixture_pdf, fixture_png

ROOT = Path(__file__).resolve().parents[1]


def fixtures(directory):
    directory.mkdir()
    pdf = directory / 'A long descriptive reading filename that must fit the portrait file controls.pdf'
    fixture_pdf(pdf)
    image = directory / 'Portrait image.png'
    fixture_png(image)
    text = directory / 'A long descriptive plain text reading filename.txt'
    text.write_text('Morning light makes reading easy.\n' + 'A peaceful garden welcomes every reader.\n' * 50)
    book = directory / 'A long descriptive book filename for portrait reading.epub'
    paragraphs = '<p>Quiet mornings bring clear thoughts. Reading is a pleasure in a peaceful garden.</p>' * 80
    entries = {
        'mimetype': 'application/epub+zip',
        'META-INF/container.xml': '<container><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>',
        'OPS/book.opf': '<package><metadata><title>Portrait reading</title><creator>Polymath QA</creator></metadata><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="two" href="two.xhtml" media-type="application/xhtml+xml"/><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="one"/><itemref idref="two"/></spine></package>',
        'OPS/nav.xhtml': '<html xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="one.xhtml">Opening chapter</a></li><li><a href="two.xhtml">Another chapter</a></li></ol></nav></body></html>',
        'OPS/one.xhtml': '<html><body><h1>Opening chapter</h1>' + paragraphs + '</body></html>',
        'OPS/two.xhtml': '<html><body><h1>Another chapter</h1>' + paragraphs + '</body></html>',
    }
    with zipfile.ZipFile(book, 'w', zipfile.ZIP_DEFLATED) as archive:
        for name, content in entries.items():
            archive.writestr(name, content, compress_type=zipfile.ZIP_STORED if name == 'mimetype' else zipfile.ZIP_DEFLATED)
    office = directory / 'Converted office reading sample.docx'
    with zipfile.ZipFile(office, 'w', zipfile.ZIP_DEFLATED) as archive:
        archive.writestr('[Content_Types].xml', '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
        archive.writestr('_rels/.rels', '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
        archive.writestr('word/document.xml', '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:sz w:val="36"/></w:rPr><w:t>Morning light makes reading easy.</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720"/></w:sectPr></w:body></w:document>')
    return pdf, book, text, image, office


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--widths', default='320,360,390,412', help='Selected portrait widths; default covers all four')
    parser.add_argument('--skip-pdf', action='store_true', help='Focused EPUB/source/images review; report explicitly omits PDF checks')
    parser.add_argument('--helper', type=Path, default=ROOT / 'artifacts/mobile-shell-native-verified/mobile-native-helper')
    parser.add_argument('--window-helper', type=Path, default=ROOT / 'artifacts/mobile-shell-native-verified/mobile-window')
    args = parser.parse_args()
    widths = [int(value) for value in args.widths.split(',')]
    if not widths or len(widths) != len(set(widths)) or any(width not in (320, 360, 390, 412) for width in widths):
        parser.error('Widths must be a non-repeating subset of 320,360,390,412')
    binary, helper, window_helper = [path.resolve(strict=True) for path in (args.binary, args.helper, args.window_helper)]
    assert all(os.access(path, os.X_OK) for path in (binary, helper, window_helper))
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    assert not (output / 'report.json').exists(), 'Preserve previous evidence; choose a new output directory'
    pdf, book, text, picture, office = fixtures(output / 'fixtures')
    hashes = {str(path): hashlib.sha256(path.read_bytes()).hexdigest() for path in (pdf, book, text, picture, office)}
    spec = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    endpoint = output / f'control-{os.getpid()}.json'
    report = {'status': 'running', 'checks': [], 'phases': [], 'binary': str(binary),
              'binarySha256': hashlib.sha256(binary.read_bytes()).hexdigest(), 'widths': widths,
              'deviceTested': False, 'pdfChecksIncluded': not args.skip_pdf, 'fixtureSha256Before': hashes,
              'limitations': ['Desktop mobile preview uses guarded native mouse input, not Android touch hardware.',
                              'Read aloud discovery is checked without running synthesis or downloading a model.',
                              'Android provider export and device audio remain phone checks.']}

    def call(method, params=None):
        return bridge.request(endpoint, method, params)

    def state():
        return call('app.inspect')

    def active_path():
        tabs = state()['readerTabs']
        return next((tab.get('path') for tab in tabs['tabs'] if tab['id'] == tabs['active']), None)

    def save():
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')

    class Phone(Native):
        def _activate(self, raise_window):
            if endpoint.exists():
                call('app.window.show')
                time.sleep(.15)

        def shot(self, name):
            current = state()['workspace']
            self.window_title = 'Polymath — ' + {'tools': 'PDF Tools'}.get(current, current.title())
            return super().shot(name)

        def phrase(self, path, label, body=False):
            rows = json.loads(self.call('ocr-rects', str(path)))
            precise = json.loads(self.call('ocr-phrase', str(path), label))
            boxes = filter_phrase_boxes(rows, precise, label)
            if body:
                height = self.window['bounds']['Height']
                boxes = [box for box in boxes if 220 < (1 - box['y'] - box['height'] / 2) * height < height - 64]
            if not boxes:
                raise AssertionError(f'Cannot locate whole visible label: {label}')
            return max(boxes, key=lambda box: box['y'])

        def point(self, box):
            bounds = self.window['bounds']
            return (bounds['X'] + (box['x'] + box['width'] / 2) * bounds['Width'],
                    bounds['Y'] + (1 - box['y'] - box['height'] / 2) * bounds['Height'])

        def click_text(self, label, *, body=False, kind='click'):
            for attempt in range(2):
                self.raise_window()
                path, _ = self.shot('control-locate')
                point = self.point(self.phrase(path, label, body))
                try:
                    self.event(kind, *point)
                    return
                except RuntimeError as error:
                    if not self._refused_main_window_input(error, attempt):
                        raise

        def escape(self):
            self.event('keymod', 53, '', 'direct')

        def scroll(self, pixels):
            assert abs(pixels) <= 2000
            bounds = self.window['bounds']
            self.event('scroll', bounds['X'] + bounds['Width'] * .7, bounds['Y'] + bounds['Height'] * .7, 0, pixels, '', 'pixel')

        def reveal(self, name, label, up=False):
            for attempt in range(8):
                path, _ = self.shot(f'{name}-{attempt}')
                try:
                    box = self.phrase(path, label)
                    return path, box
                except AssertionError:
                    if attempt == 7:
                        raise
                    self.scroll(160 if up else -160)

        def visible_labels(self, name, labels):
            path, _ = self.shot(name)
            boxes = {label: self.phrase(path, label) for label in labels}
            for label, box in boxes.items():
                assert 0 <= box['x'] < box['x'] + box['width'] <= 1, (label, box)
                assert 0 <= box['y'] < box['y'] + box['height'] <= 1, (label, box)
            report['checks'].append({'name': name, 'status': 'passed', 'screenshot': str(path), 'labelBounds': boxes})
            return path

    native = Phone(binary, helper, output, report)
    env = {**os.environ, 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0', 'POLYMATH_DATA_DIR': str(output / 'app-data')}
    with (output / 'app.log').open('w') as log:
        process = subprocess.Popen([str(binary), '--mobile-preview', '--control', str(endpoint)], env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report['pid'] = process.pid

        def wait(predicate, timeout=40):
            deadline = time.monotonic() + timeout
            while not predicate():
                assert process.poll() is None, 'Candidate exited'
                assert time.monotonic() < deadline, 'Timed out waiting for application state'
                time.sleep(.15)

        def open_reader(path):
            call('app.open', {'path': str(path)})
            wait(lambda: state()['workspace'] == 'reader' and active_path() == str(path))

        def file_actions(name, read_label):
            filename = Path(active_path()).name
            native.click_text('Read aloud')
            # A bounded phone sheet intentionally truncates a long filename.
            native.expect(name + '-open', 'File actions', filename[:24])
            assert active_path() and Path(active_path()).name == filename
            native.reveal(name + '-read-action', read_label)
            native.visible_labels(name + '-read-label', [read_label])
            native.reveal(name + '-voice', 'Preview Raphael')
            native.visible_labels(name + '-voice-label', ['Preview Raphael'])
            native.escape()
            native.expect_absent(name + '-dismissed', 'File actions', timeout=3)

        try:
            wait(endpoint.is_file, 60)
            assert stat.S_IMODE(endpoint.stat().st_mode) == 0o600
            for width in widths:
                dark = width in (360, 412)
                height = {320: 640, 360: 760, 390: 844, 412: 850}[width]
                name = f"{'dark' if dark else 'light'}-{width}x{height}"
                call('app.theme', {'dark': dark})
                subprocess.run([str(window_helper), str(process.pid), str(width), str(height)], check=True, capture_output=True, timeout=20)
                time.sleep(.5)
                if not args.skip_pdf:
                    open_reader(pdf)
                    native.expect(name + '-pdf', 'Phone reading sample', 'Edit', 'Read aloud')
                    bounds = native.window['bounds']
                    assert abs(bounds['Width'] - width) <= 8 and abs(bounds['Height'] - height) <= 35, bounds
                    native.visible_labels(name + '-header', ['Edit', 'Read aloud', 'Select'])
                    file_actions(name + '-pdf-actions', 'Read page aloud')
                    assert active_path() == str(pdf)
                    native.click_text('Select')
                    native.click_text('reading', body=True)
                    native.expect(name + '-pdf-selected', 'Copy', 'Highlight', 'Done')
                    native.visible_labels(name + '-selection-actions', ['Copy', 'Highlight', 'Done'])
                    native.click_text('Read aloud')
                    native.reveal(name + '-pdf-selected-actions', 'Read selection')
                    native.visible_labels(name + '-pdf-read-selection', ['Read selection', 'Copy selection'])
                    native.escape()
                    native.click_text('Done')
                    native.expect_absent(name + '-pdf-selection-done', 'Highlight', timeout=3)
                    if width in (320, 412):
                        call('app.workspace', {'workspace': 'tools'})
                        native.scroll(1600)
                        native.expect(name + '-pdf-tools', 'Export a PDF')
                        native.click_text('Export a PDF')
                        native.visible_labels(name + '-export-catalog', ['Microsoft Word', 'Back'])
                        native.click_text('Back')
                        call('engine.execute', {'workspace': 'reader', 'command': 'export.image', 'params': {}})
                        native.expect(name + '-export-image', 'Export to Image', 'Cancel')
                        native.visible_labels(name + '-export-footer', ['Cancel', 'Export'])
                        native.escape()
                        native.expect_absent(name + '-export-cancelled', 'Export to Image', timeout=3)

                open_reader(book)
                wait(lambda: state()['epubPreview'] and not state()['epubPreview']['loading'] and state()['epubPreview'].get('paperWidth'))
                native.shot(name + '-book-loaded')
                info = state()['epubPreview']
                if info['selectionEnabled']:
                    native.click_text('Scroll')
                for _ in range(8):
                    if state()['epubPreview']['scrollY'] < 1:
                        break
                    native.scroll(1600)
                assert state()['epubPreview']['scrollY'] < 1, 'Cannot return to the opening page with bounded scrolling'
                assert info['pageCount'] > 1 and 1.40 < info['paperHeight'] / info['paperWidth'] < 1.43, info
                assert info['paperWidth'] <= width - 16 + 1, info  # Subpixel layout rounding
                native.expect(name + '-epub-paper', 'Opening chapter', 'Quiet mornings', 'Select')
                file_actions(name + '-book-actions', 'Read chapter aloud')
                native.scroll(-520)
                wait(lambda: state()['epubPreview']['scrollY'] > 100)
                native.shot(name + '-book-scrolled')
                native.click_text('Select')
                native.click_text('mornings', body=True, kind='doubleclick')
                wait(lambda: bool(state()['epubPreview']['selectedText'].strip()))
                selected = state()['epubPreview']['selectedText']
                assert selected.strip() == 'mornings', selected
                native.click_text('Read aloud')
                native.reveal(name + '-epub-read-selection', 'Read selection')
                native.visible_labels(name + '-epub-selection-actions', ['Read selection', 'Copy selection'])
                native.escape()
                native.click_text('View')
                native.expect(name + '-book-view', 'Reading view', 'Text size')
                native.click_text('Text size', kind='doubleclick')
                time.sleep(.3)
                assert state()['epubPreview']['selectedText'] == selected, 'Modal text replaced document selection'
                before = state()['epubPreview']
                locate, _ = native.shot(name + '-font-locate')
                box = native.phrase(locate, 'Text size')
                bounds = native.window['bounds']
                left = bounds['X'] + box['x'] * bounds['Width']
                bottom = bounds['Y'] + (1 - box['y']) * bounds['Height']
                fraction = .28 if before['textSize'] > 22 else .78
                native.event('click', left + max(24, (min(width - 48, 440) - 100) * fraction), bottom + 32)
                native.escape()
                wait(lambda: state()['epubPreview']['textSize'] != before['textSize'])
                after = state()['epubPreview']
                assert after['chapter'] == before['chapter'] and after['scrollY'] > 0
                assert after['paperWidth'] == before['paperWidth']
                native.shot(name + '-book-reflowed')

                open_reader(text)
                native.expect(name + '-source', 'Morning light', 'Read aloud')
                native.click_text('Read aloud')
                tree = call('ui.accessTree')
                if any(node.get('name') == 'Scroll text' for node in tree['nodes']):
                    native.reveal(name + '-source-scroll-mode', 'Scroll text', up=True)
                    native.click_text('Scroll text')
                    native.click_text('Read aloud')
                native.reveal(name + '-source-select', 'Select text', up=True)
                native.click_text('Select text')
                native.click_text('Morning', kind='doubleclick')
                native.click_text('Read aloud')
                native.reveal(name + '-source-read-selection', 'Read selection')
                native.visible_labels(name + '-source-actions', ['Read selection', 'Copy selection'])
                native.escape()

                if width == 390:
                    open_reader(office)
                    native.expect(name + '-office-preview', 'Morning light', 'Edit', 'Select')
                    native.click_text('Select')
                    native.click_text('Morning')
                    native.expect(name + '-office-selected', 'Copy', 'Highlight', 'Done')
                    native.click_text('Read aloud')
                    native.reveal(name + '-office-read-selection', 'Read selection')
                    native.escape()

                call('app.open', {'path': str(picture), 'edit': True})
                wait(lambda: state()['workspace'] == 'images')
                _, rows = native.shot(name + '-images')
                if 'welcome' in ' '.join(row['text'] for row in rows).lower():
                    native.click_text('Skip')
                photo = call('document.inspect', {'workspace': 'images'})['photo']
                call('engine.execute', {'workspace': 'images', 'command': 'app.settings', 'params': {'tab': 'interface'}})
                native.expect(name + '-images-settings', 'Settings')
                native.visible_labels(name + '-images-close', ['Close'])
                controls = call('ui.widgets', {'workspace': 'images', 'filter': 'dialogOk'})
                close = next(control for control in controls if control['id'] == 'button:dialogOk')['rect']
                assert close[2] >= 48 and close[3] >= 48 and close[0] >= 0 and close[0] + close[2] <= width + 1, close
                native.escape()
                wait(lambda: not call('ui.widgets', {'workspace': 'images', 'filter': 'settingsFilter'}), 5)
                assert call('document.inspect', {'workspace': 'images'})['photo'] == photo
                report['phases'].append(name)
                save()
                print(json.dumps({'phase': name, 'checks': len(report['checks'])}), flush=True)
            after = {path: hashlib.sha256(Path(path).read_bytes()).hexdigest() for path in hashes}
            assert after == hashes, 'Source fixtures were modified'
            report['fixtureSha256After'] = after
            report['status'] = 'passed'
        except Exception as error:
            report.update(status='failed', error=str(error))
            if process.poll() is None and endpoint.exists():
                try:
                    report['failedState'] = state()
                    native.shot('failure')
                except Exception as capture_error:
                    report['failureCaptureError'] = str(capture_error)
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
            save()
            print(json.dumps({'status': report['status'], 'report': str(output / 'report.json')}), flush=True)


if __name__ == '__main__':
    main()
