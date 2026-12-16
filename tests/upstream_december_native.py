#!/usr/bin/env python3
"""Focused December upstream checks on one owned native candidate.

Set POLYMATH_QA_BINARY to an already-built executable. Uses authenticated loopback
control and app-injected pointer events only: no global keyboard/mouse events,
user documents, clipboard writes or installed-app teardown. The owned candidate
window is shown for renderer captures and may take focus while it runs.
The existing OCR helper reads renderer captures; it is never used for native input.
"""
from pathlib import Path
import json
import os
import shutil
import subprocess
import tempfile
import time

from PIL import Image, ImageChops
from media_tools_native import stop_owned_group
from utilities_files_native import Accessibility
from utilities_catalogue_smoke import Candidate, CheckFailure, digest, require

ROOT = Path(__file__).resolve().parents[1]


def main():
    value = os.environ.get('POLYMATH_QA_BINARY')
    require(bool(value), 'Set POLYMATH_QA_BINARY to the intended candidate')
    binary = Path(value).resolve(strict=True)
    helper = Path(os.environ.get('POLYMATH_QA_OCR_HELPER', ROOT / 'artifacts/mobile-shell-native/mobile-native-helper'))
    require(binary.is_file() and os.access(binary, os.X_OK), 'Candidate is executable')
    require(helper.is_file() and os.access(helper, os.X_OK), 'Existing renderer OCR helper is available')
    parent = ROOT / 'artifacts/upstream-december-native'
    parent.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(prefix='run-', dir=parent))
    out.chmod(0o700)
    for name in ('data', 'tmp', 'fixtures', 'captures'):
        (out / name).mkdir(mode=0o700)
    endpoint = out / 'control.json'
    report = {'status': 'running', 'binarySha256': digest(binary), 'checks': [], 'captures': [],
              'limits': ['App-injected pointer events, not physical keyboard/mouse acceptance.',
                         'Four focused cases; no exhaustive upgrade, Android or Windows acceptance.',
                         'Header Paste Special is covered separately by the Sheets regression suite.']}
    process = None
    log = (out / 'app.log').open('w')
    try:
        env = {'PATH': '/usr/bin:/bin:/usr/sbin:/sbin', 'LANG': 'en_US.UTF-8', 'HOME': os.environ['HOME'],
               'TMPDIR': str(out / 'tmp'), 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0',
               'POLYMATH_DATA_DIR': str(out / 'data'), 'POLYMATH_CLIPBOARD_DIR': str(out / 'data/clips')}
        process = subprocess.Popen([str(binary), '--control', str(endpoint)], cwd=out, env=env,
                                   stdin=subprocess.DEVNULL, stdout=log, stderr=log, start_new_session=True)
        deadline = time.monotonic() + 480  # Total run, including renderer/OCR and save/reopen.
        candidate = Candidate(process, endpoint, deadline)
        candidate.response_timeout = 30
        while not endpoint.exists():
            require(process.poll() is None and time.monotonic() < deadline, 'Candidate starts')
            time.sleep(.1)
        call = candidate.call
        call('app.window.show')

        def ui(workspace, method, params=None):
            return call(method, {'workspace': workspace, **(params or {})})

        def execute(workspace, command, params=None):
            return ui(workspace, 'engine.execute', {'command': command, 'params': params or {}})

        def shot(name):
            time.sleep(.3)  # Settle dialog fade/hover before comparing renderer pixels.
            path = out / 'captures' / f'{name}.png'
            call('ui.screenshot', {'path': str(path)})
            require(path.is_file() and path.stat().st_size > 1000, 'Renderer saved capture')
            # Capture available accessibility evidence alongside every image.
            # Some pinned editor bridges expose inspection but not accessTree.
            try:
                accessibility = {'status': 'available', 'tree': call('ui.accessTree')}
            except CheckFailure as error:
                if str(error) != 'Candidate rejected control request: ui.accessTree':
                    raise
                accessibility = {'status': 'unavailable', 'error': str(error)}
                reader = None
                try:
                    reader = Accessibility(process.pid)
                    nodes = []
                    for window in reader.children(reader.app, 'AXWindows')[:4]:
                        for node in reader.nodes(window):
                            nodes.append({key: reader.text(node, key) for key in
                                          ('AXRole', 'AXSubrole', 'AXTitle', 'AXDescription')})
                    accessibility = {'status': 'available' if nodes else 'empty',
                                     'source': 'owned-process-macos-AX', 'nodes': nodes}
                except RuntimeError as ax_error:
                    accessibility['nativeError'] = str(ax_error)
                finally:
                    if reader is not None:
                        reader.close()
            tree_path = path.with_suffix('.accessibility.json')
            tree_path.write_text(json.dumps(accessibility, indent=2) + '\n')
            report['captures'].append({'name': name, 'path': str(path), 'sha256': digest(path),
                                       'accessibility': str(tree_path)})
            return path

        def phrase_box(capture, phrase):
            result = subprocess.run([str(helper), 'ocr-phrase', str(capture), phrase],
                                    check=True, capture_output=True, text=True, timeout=15)
            matches = json.loads(result.stdout)
            require(len(matches) == 1, f'One visible {phrase} action')
            return matches[0]

        def click_phrase(workspace, capture, phrase):
            # OCR is local on the app's own capture. ui.click queues input only into
            # this authenticated candidate, irrespective of which desktop app has focus.
            box = phrase_box(capture, phrase)
            width, height = ui(workspace, 'ui.inspect')['window']
            x = (box['x'] + box['width'] / 2) * width
            y = (1 - box['y'] - box['height'] / 2) * height
            ui(workspace, 'ui.click', {'x': x, 'y': y})
            time.sleep(.25)

        execute('slides', 'file.new')
        ui('slides', 'ui.resize', {'width': 1200, 'height': 800})
        execute('slides', 'slide.new', {'layout': 'blank'})
        slide = ui('slides', 'document.inspect')['selection']['slide']
        shape = execute('slides', 'insert.textBox', {'rect': [50, 30, 600, 90], 'text': 'Juniper beta Juniper'})['id']
        execute('slides', 'edit.select', {'ids': [shape]})
        original = out / 'fixtures/find-original.pptx'
        execute('slides', 'file.saveAs', {'path': str(original)})
        original_hash = digest(original)
        for dark in (False, True):
            mode = 'dark' if dark else 'light'
            call('app.theme', {'dark': dark})
            before = execute('slides', 'slide.inspect', {'index': slide})
            ui('slides', 'ui.dialog.open', {'id': 'find', 'fields': {'text': 'Juniper', 'matchCase': '0', 'wholeWords': '0'}})
            start = shot(f'find-{mode}-open')
            click_phrase('slides', start, 'Find Next')
            selected = ui('slides', 'document.inspect')['selection']
            require(selected['slide'] == slide and selected['shapes'] == [shape] and selected['text'] is None,
                    'Find navigates without entering text editing')
            highlighted = shot(f'find-{mode}-highlight')
            rect = ui('slides', 'ui.inspect')['slideRect']
            scale = ui('slides', 'ui.inspect')['canvasScale']
            # Compare before/after Find with the SAME dialog open and the SAME shape
            # selected. Closing a dialog changes its dim layer and is not evidence
            # of a highlight, so the closed capture is inspected separately below.
            with Image.open(highlighted) as a, Image.open(start) as b:
                require(a.size == b.size, 'Find keeps viewport dimensions')
                width, height = ui('slides', 'ui.inspect')['window']
                sx, sy = a.width / width, a.height / height
                # The match is at the slide's upper-left. Exclude the dialog, whose
                # leftmost content label identifies its left edge plus padding.
                dialog_left = min(phrase_box(path, 'Find what:')['x'] for path in (start, highlighted)) * a.width
                right = min((rect[0] + 190 * scale) * sx, dialog_left - 24 * sx)
                crop = (int((rect[0] + 50 * scale) * sx), int((rect[1] + 30 * scale) * sy),
                        int(right), int((rect[1] + 120 * scale) * sy))
                require(crop[2] - crop[0] > 30 and crop[3] > crop[1], 'Find fixture is outside the dialog')
                diff = ImageChops.difference(a.convert('RGB').crop(crop), b.convert('RGB').crop(crop))
                changed = sum(max(pixel) > 15 for pixel in diff.getdata())
                require(changed > 20, 'Find paints a highlight outside the unchanged dialog')
            ui('slides', 'ui.dialog.close')
            require(ui('slides', 'ui.inspect')['dialog'] is None, 'Find closes')
            shot(f'find-{mode}-closed')
            require(execute('slides', 'slide.inspect', {'index': slide}) == before, 'Finding leaves engine document unchanged')
            require(digest(original) == original_hash, 'Finding leaves original PPTX unchanged')
            report['checks'].append({'name': f'Slides Find {mode}', 'status': 'passed',
                                     'changedHighlightPixels': changed, 'comparison': 'same-dialog-before-and-after-find',
                                     'comparisonCropPixels': list(crop)})
        saved = out / 'fixtures/find-reopened.pptx'
        execute('slides', 'file.saveAs', {'path': str(saved)})
        call('app.open', {'path': str(saved), 'edit': True})
        matches = execute('slides', 'text.find', {'text': 'Juniper'})
        require(len(matches) == 2, 'PPTX save/reopen retains both matches')

        execute('sheets', 'file.new')
        execute('sheets', 'cell.set', {'cell': 'A1', 'input': 'Polymath page setup'})
        execute('sheets', 'cell.set', {'cell': 'B2', 'input': '42'})
        for orientation, dark in (('landscape', False), ('portrait', True)):
            call('app.theme', {'dark': dark})
            ui('sheets', 'ui.dialog', {'name': 'pageSetup'})
            state = ui('sheets', 'ui.inspect')
            require(state['dialog']['name'] == 'pageSetup', 'Page Setup opens')
            ui('sheets', 'ui.dialog.set', {'field': 'orientation', 'value': orientation})
            shot(f'page-setup-{orientation}')
            ui('sheets', 'ui.dialog.confirm')
            settings = execute('sheets', 'pageLayout.pageSetup')
            require(settings['orientation'].lower() == orientation, 'Page Setup applies orientation')
            saved = out / 'fixtures' / f'page-{orientation}.xlsx'
            execute('sheets', 'file.saveAs', {'path': str(saved)})
            call('app.open', {'path': str(saved), 'edit': True})
            require(execute('sheets', 'cell.get', {'cell': 'B2'})['value'] == 42, 'XLSX retains cell value')
            require(execute('sheets', 'pageLayout.pageSetup')['orientation'].lower() == orientation,
                    'XLSX retains orientation after reopen')
            report['checks'].append({'name': f'Sheets Page Setup {orientation}', 'status': 'passed', 'savedSha256': digest(saved)})
        report['status'] = 'passed'
    except Exception as error:
        report['status'] = 'failed'
        report['error'] = f'{type(error).__name__}: {error}'
        raise
    finally:
        stop_owned_group(process, 5)
        log.close()
        endpoint.unlink(missing_ok=True)
        # Only disposable candidate state is removed; captures/fixtures remain reviewable.
        for name in ('data', 'tmp'):
            shutil.rmtree(out / name)
        (out / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(out / 'report.json', flush=True)


if __name__ == '__main__':
    main()
