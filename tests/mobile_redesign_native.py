#!/usr/bin/env python3
"""Native phone redesign acceptance, using an explicit freshly built desktop binary.

No helper compilation, model downloads or Android installation occurs here.
The preview covers real egui rendering and pointer/keyboard input, not Android
SAF providers, hardware Back, IME, TalkBack or the Android touch adapter.
"""
from pathlib import Path
import argparse
import hashlib
import importlib.util
import json
import os
import re
import stat
import subprocess
import time
import wave
import zipfile

from native_ui_helper import Native
from mobile_shell_native import fixture_pdf, fixture_png

ROOT = Path(__file__).resolve().parents[1]


def compact(text):
    return re.sub(r'\s+', '', text).lower().replace('×', 'x')




def label_pattern(label):
    normalized = label.casefold().replace('×', 'x')
    characters = [char for char in normalized if not char.isspace()]
    if not characters:
        raise ValueError('Control labels cannot be empty')
    # Allow OCR-inserted spaces within ligatures, but never match a suffix
    # inside another word (View in preview, Files in profiles, etc.).
    start = r'(?<!\w)' if re.match(r'\w', characters[0]) else ''
    end = r'(?!\w)' if re.match(r'\w', characters[-1]) else ''
    return re.compile(start + r'\s*'.join(re.escape(char) for char in characters) + end)


def filter_phrase_boxes(rows, precise, label):
    pattern = label_pattern(label)
    literal = label.casefold().replace('×', 'x')
    allowed = []
    for row in rows:
        text = row['text'].casefold().replace('×', 'x')
        if not pattern.search(text):
            continue
        first = text.find(literal)
        if first >= 0 and not pattern.match(text, first):
            # The helper returns the first literal substring in an observation.
            # A merged observation containing both "preview" and "View" cannot
            # supply the latter's box safely. Refuse it instead of guessing.
            continue
        allowed.append(row)

    def contains(row, box):
        epsilon = .001
        return (row['x'] - epsilon <= box['x']
                and row['y'] - epsilon <= box['y']
                and box['x'] + box['width'] <= row['x'] + row['width'] + epsilon
                and box['y'] + box['height'] <= row['y'] + row['height'] + epsilon)

    filtered = [box for box in precise if any(contains(row, box) for row in allowed)]
    # Only allowed observations may provide the ligature/spacing fallback.
    return filtered or allowed


def parse_sizes(value):
    sizes = []
    for item in value.split(','):
        match = re.fullmatch(r'(\d+)x(\d+)', item.strip())
        if not match:
            raise argparse.ArgumentTypeError('Use comma-separated WIDTHxHEIGHT sizes, e.g. 360x520,700x360')
        width, height = map(int, match.groups())
        if not (320 <= width <= 4096 and 280 <= height <= 4096):
            raise argparse.ArgumentTypeError('Phone preview sizes must be 320–4096 wide and 280–4096 high')
        if (width, height) in sizes:
            raise argparse.ArgumentTypeError('Duplicate sizes would overwrite screenshot evidence')
        sizes.append((width, height))
    return sizes



def parse_preview_sections(value):
    sections = [section.strip() for section in value.split(',')]
    allowed = {'epub', 'image', 'text', 'archive', 'media'}
    invalid = [section for section in sections if section not in allowed]
    if invalid:
        raise argparse.ArgumentTypeError('Preview sections must be epub,image,text,archive,media')
    if len(sections) != len(set(sections)):
        raise argparse.ArgumentTypeError('Duplicate preview sections are not allowed')
    return sections


def parse_dialog_editors(value):
    editors = [editor.strip() for editor in value.split(',')]
    if any(editor not in {'writer', 'sheets', 'slides', 'images'} for editor in editors):
        raise argparse.ArgumentTypeError('Dialog editors must be writer,sheets,slides,images')
    if len(editors) != len(set(editors)):
        raise argparse.ArgumentTypeError('Duplicate dialog editors are not allowed')
    return editors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', required=True, type=Path)
    parser.add_argument('--scope', choices=('shell', 'files', 'previews', 'dialogs', 'all'), default='all')
    parser.add_argument('--preview-sections', type=parse_preview_sections,
                        default='epub,image,text,archive,media',
                        help='Preview sections only; all checks run within each selected section')
    parser.add_argument('--dialog-editors', type=parse_dialog_editors, default='writer,sheets,slides,images',
                        help='Dialog scope only; all forms and both themes run for each selected editor')
    parser.add_argument('--sizes', type=parse_sizes, default='320x640,360x520,412x850,700x360',
                        help='Shell sizes only; every surface runs in both themes for each selected size')
    parser.add_argument('--output', type=Path, default=ROOT / 'artifacts/android-design/redesign-native')
    parser.add_argument('--helper', type=Path, default=ROOT / 'artifacts/mobile-shell-native-verified/mobile-native-helper')
    parser.add_argument('--window-helper', type=Path, default=ROOT / 'artifacts/mobile-shell-native-verified/mobile-window')
    args = parser.parse_args()
    binary, helper, window_helper = (p.resolve(strict=True) for p in (args.binary, args.helper, args.window_helper))
    for path in (binary, helper, window_helper):
        if not os.access(path, os.X_OK):
            parser.error(f'Not executable: {path}')
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    if (output / 'report.json').exists():
        parser.error('Use a new output directory; previous evidence must be preserved')
    spec = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    endpoint = output / f'control-{os.getpid()}.json'
    assert not endpoint.exists()
    report = {
        'status': 'running', 'checks': [], 'phases': [], 'binary': str(binary),
        'binarySha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
        'mode': 'desktop --mobile-preview', 'deviceTested': False, 'scope': args.scope,
        'shellSizes': args.sizes, 'previewSections': args.preview_sections, 'dialogEditors': args.dialog_editors,
        'limitations': [
            'Files preview lists recents; Android private folders/export providers require an Android test.',
            'Pointer drags do not establish Android Touch/IME/Back/TalkBack behavior.',
            'No file import/export system picker, extraction, compression or synthesis is started by this run.',
            'Synthetic silent WAV exercises audio speed; video fit requires a separate video fixture/device check.',
        ],
    }
    fixtures = output / 'fixtures'
    fixtures.mkdir(exist_ok=True)
    long_pdf = fixtures / 'Long reading document with a detailed descriptive filename for phone layout.pdf'
    second_pdf = fixtures / 'Second reading sample.pdf'
    fixture_pdf(long_pdf)
    fixture_pdf(second_pdf)
    picture = fixtures / 'Phone sample image.png'
    fixture_png(picture)
    note = fixtures / 'Phone editing document.txt'
    note.write_text('Preserve this synthetic phone editing document.\n')
    recents = []
    for index in range(8):
        path = fixtures / f'Recent document {index:02d} with a descriptive name.txt'
        path.write_text(f'Synthetic recent document {index}.\n')
        recents.append(path)
    preview_fixtures = {}
    if args.scope in ('previews', 'all'):
        for theme in ('light', 'dark'):
            for width, height in ((412, 850), (700, 360)):
                case = f'preview-{theme}-{width}x{height}'
                folder = fixtures / case
                folder.mkdir()
                book = folder / 'Phone preview book.epub'
                paragraphs = ''.join(f'<p>Reading paragraph {n}: Local text scrolls inside this book. '
                                     + 'A readable page preserves its contents. ' * 10 + '</p>' for n in range(40))
                entries = {
                    'mimetype': 'application/epub+zip',
                    'META-INF/container.xml': '<container><rootfiles><rootfile full-path="OPS/book.opf"/></rootfiles></container>',
                    'OPS/book.opf': '<package><metadata><title>Phone reading preview</title><creator>Polymath QA</creator></metadata><manifest><item id="one" href="one.xhtml" media-type="application/xhtml+xml"/><item id="two" href="two.xhtml" media-type="application/xhtml+xml"/><item id="nav" href="nav.xhtml" properties="nav" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="one"/><itemref idref="two"/></spine></package>',
                    'OPS/nav.xhtml': '<html xmlns:epub="http://www.idpf.org/2007/ops"><body><nav epub:type="toc"><ol><li><a href="one.xhtml">Opening chapter</a></li><li><a href="two.xhtml">Another chapter</a></li></ol></nav></body></html>',
                    'OPS/one.xhtml': '<html><body><h1>Opening chapter</h1>' + paragraphs + '</body></html>',
                    'OPS/two.xhtml': '<html><body><h1>Another chapter</h1><p>The chosen chapter remains open when its controls close.</p>' + paragraphs + '</body></html>',
                }
                with zipfile.ZipFile(book, 'w', zipfile.ZIP_DEFLATED) as archive:
                    for name, content in entries.items():
                        archive.writestr(name, content, compress_type=zipfile.ZIP_STORED if name == 'mimetype' else zipfile.ZIP_DEFLATED)
                image_path = folder / 'Phone preview image.png'
                fixture_png(image_path)
                markdown = folder / 'Phone article.md'
                markdown.write_text('# Markdown opening\n\n' + '\n\n'.join(
                    ('## Reading target marker' if n == 79 else f'## Reading section {n}')
                    + f'\n\nParagraph {n} keeps the document local and readable. '
                    + 'Scroll to continue reading. ' * 8
                    for n in range(80)))
                source_file = folder / 'Phone source.txt'
                source_file.write_text('\n'.join('Reading target marker' if n == 79 else 'Source opening line' if n == 0
                                                else f'Source line {n} local text' for n in range(100)))
                zip_path = folder / 'Phone sample archive.zip'
                with zipfile.ZipFile(zip_path, 'w', zipfile.ZIP_DEFLATED) as archive:
                    for n in range(24):
                        archive.writestr(f'entry-{n:02}.txt', f'Synthetic archive entry {n}.\n')
                sound = folder / 'Phone silent audio.wav'
                with wave.open(str(sound), 'wb') as wav:
                    wav.setparams((1, 2, 16000, 0, 'NONE', 'not compressed'))
                    wav.writeframes(b'\0\0' * 16000 * 5)
                preview_fixtures[case] = (book, image_path, markdown, source_file, zip_path, sound)
    hashes = {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in fixtures.rglob('*') if p.is_file()}
    report['fixtureSha256Before'] = hashes
    os.environ['POLYMATH_NATIVE_OCR_ACCURATE'] = '0'

    def call(method, params=None):
        return bridge.request(endpoint, method, params)

    def state():
        return call('app.inspect')

    def active_path():
        tabs = state()['readerTabs']
        return next((tab.get('path') for tab in tabs['tabs'] if tab['id'] == tabs['active']), None)

    def checkpoint(name):
        report['phases'].append(name)
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
        print(json.dumps({'phase': name, 'checks': len(report['checks'])}), flush=True)

    class Phone(Native):
        def _activate(self, raise_window):
            if endpoint.exists():
                call('app.window.show')
                time.sleep(.15)

        def shot(self, name):
            current = state()['workspace']
            label = {'tools': 'PDF Tools', 'android': 'Android files'}.get(current, current.title())
            self.window_title = 'Polymath — ' + label
            return super().shot(name)

        def phrase(self, path, label, bottom=False):
            rows = json.loads(self.call('ocr-rects', str(path)))
            precise = json.loads(self.call('ocr-phrase', str(path), label))
            boxes = filter_phrase_boxes(rows, precise, label)
            if not boxes:
                raise AssertionError(f'Cannot locate whole-label control: {label}')
            return (min if bottom else max)(boxes, key=lambda box: box['y'])

        def point(self, box):
            bounds = self.window['bounds']
            return (bounds['X'] + (box['x'] + box['width'] / 2) * bounds['Width'],
                    bounds['Y'] + (1 - box['y'] - box['height'] / 2) * bounds['Height'])

        def click_text(self, label, *, bottom=False):
            for attempt in range(2):
                self.raise_window()
                path, _ = self.shot('control-locate')
                point = self.point(self.phrase(path, label, bottom))
                try:
                    self.event('click', *point)
                    return
                except RuntimeError as error:
                    # One fresh-geometry retry only when the helper refused to
                    # post anything. Never retry an event which was delivered.
                    if not self._refused_main_window_input(error, attempt):
                        raise

        def icon_at_reader_row(self, filename_prefix):
            for attempt in range(2):
                self.raise_window()
                path, _ = self.shot('control-locate')
                box = self.phrase(path, filename_prefix)
                _, y = self.point(box)
                bounds = self.window['bounds']
                # Reader's named File actions icon occupies the trailing 48pt
                # button in this measured filename row. The helper still verifies PID.
                try:
                    self.event('click', bounds['X'] + bounds['Width'] - 32, y)
                    return
                except RuntimeError as error:
                    if not self._refused_main_window_input(error, attempt):
                        raise

        def scroll(self, amount, y=.68, point=None):
            bounds = self.window['bounds']
            x, target_y = point if point is not None else (
                bounds['X'] + bounds['Width'] * .65, bounds['Y'] + bounds['Height'] * y)
            assert bounds['X'] < x < bounds['X'] + bounds['Width']
            assert bounds['Y'] < target_y < bounds['Y'] + bounds['Height']
            self.event('scroll', x, target_y, 0, amount, '', 'pixel')

        def reveal(self, name, label, *, up=False, attempts=5, scroll_point=None, before_scroll=None, step=None):
            for index in range(attempts + 1):
                path, rows = self.shot(f'{name}-{index}')
                if compact(label) in compact(' '.join(row['text'] for row in rows)):
                    return path, rows
                if index == attempts:
                    raise AssertionError(f'Cannot scroll to {label}')
                point = scroll_point(path) if callable(scroll_point) else scroll_point
                if before_scroll is not None:
                    before_scroll(path)
                amount = step if step is not None else (240 if up else 200)
                assert 0 < amount <= 2000, 'Reveal steps must fit the native helper scroll bounds'
                self.scroll(amount if up else -amount, point=point)

        def click_slider_below(self, label, name):
            # Locate the real label and the 48pt control directly below it.
            # Its state change is checked independently through app.inspect.
            for attempt in range(8):
                path, rows = self.shot(name + '-locate')
                if compact(label) in compact(' '.join(row['text'] for row in rows)):
                    box = self.phrase(path, label)
                    bounds = self.window['bounds']
                    left = bounds['X'] + box['x'] * bounds['Width']
                    bottom = bounds['Y'] + (1 - box['y']) * bounds['Height']
                    target_y = bottom + 32
                    if target_y < bounds['Y'] + bounds['Height'] - 32:
                        slider_width = min(bounds['Width'] - 48, 440) - 100
                        self.event('click', left + slider_width * .72, target_y)
                        return
                self.scroll(-55, y=.75)
            raise AssertionError('Slider is not reachable: ' + label)

        def nav(self, label):
            self.click_text(label, bottom=True)

        def escape(self):
            self.event('keymod', 53, '', 'direct')

        def dismiss(self, name, marker, *, done=False):
            if done:
                self.click_text('Done')
            else:
                self.escape()
            self.expect_absent(name, marker, timeout=3)

        def replace_text(self, text):
            self.event('keymod', 0, 'cmd', 'direct')
            self.event('keymod', 51, '', 'direct')
            if text:
                self.event('text', text)

        def check_page_header(self, name, title):
            path, _ = self.shot(name)
            heading = self.phrase(path, title)
            done = self.phrase(path, 'Done')
            hx, hy = self.point(heading)
            dx, dy = self.point(done)
            bounds = self.window['bounds']
            assert 0 < hy - bounds['Y'] < 110, (title, bounds, heading)
            assert abs(hy - dy) < 14 and hx < dx, (heading, done)
            # Settings is also a bottom destination. Count its title only in
            # the measured top header band, without conflating navigation.
            title_boxes = json.loads(self.call('ocr-phrase', str(path), title))
            if not title_boxes:
                rows = json.loads(self.call('ocr-rects', str(path)))
                title_boxes = [row for row in rows if compact(title) in compact(row['text'])]
            headings = [row for row in title_boxes
                        if self.point(row)[1] - bounds['Y'] < bounds['Height'] - 80]
            assert len(headings) == 1, (title, headings)
            self.check_navigation(name + '-navigation')
            report['checks'].append({'name': name + '-single-top-header', 'status': 'passed',
                                     'title': title, 'heading': heading, 'done': done})

        def check_navigation(self, name):
            path, _ = self.shot(name)
            boxes = [self.phrase(path, label, True) for label in ('Home', 'Files', 'Workspaces', 'Settings')]
            centers = [box['x'] + box['width'] / 2 for box in boxes]
            ys = [box['y'] + box['height'] / 2 for box in boxes]
            assert centers == sorted(centers) and all(0 < x < 1 for x in centers), centers
            assert (max(ys) - min(ys)) * self.window['bounds']['Height'] < 12, ys
            report['checks'].append({'name': name + '-navigation-bounds', 'status': 'passed', 'centers': centers})

    native = Phone(binary, helper, output, report)
    env = {**os.environ, 'POLYMATH_NO_PREFS': '1', 'PDFCRAFT_SYSTEM_FONTS': '0',
           'POLYMATH_DATA_DIR': str(output / 'app-data')}
    with (output / 'app.log').open('w') as log:
        process = subprocess.Popen([str(binary), '--mobile-preview', '--control', str(endpoint)],
                                   env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report['pid'] = process.pid

        def wait(predicate, timeout=40):
            deadline = time.monotonic() + timeout
            while not predicate():
                assert process.poll() is None, 'Candidate exited unexpectedly'
                assert time.monotonic() < deadline, 'Timed out waiting for application state'
                time.sleep(.15)

        def workspace(name):
            call('app.workspace', {'workspace': name})
            wait(lambda: state()['workspace'] == name)

        def execute(editor, command, params=None):
            return call('engine.execute', {'workspace': editor, 'command': command, 'params': params or {}})

        def resize(width, height, name):
            subprocess.run([str(window_helper), str(process.pid), str(width), str(height)],
                           check=True, capture_output=True, timeout=20)
            time.sleep(.5)
            native.shot(name)
            bounds = native.window['bounds']
            assert abs(bounds['Width'] - width) <= 8, bounds
            assert abs(bounds['Height'] - height) <= 35, bounds
            report['checks'].append({'name': name + '-geometry', 'status': 'passed', 'requested': [width, height], 'actual': bounds})

        def home():
            native.nav('Home')
            wait(lambda: state()['workspace'] == 'home')

        def more(name):
            before = state()['workspace']
            native.click_text('More')
            native.expect(name + '-open', 'More actions', 'Open a file', 'Done')
            native.dismiss(name + '-done', 'More actions', done=True)
            native.click_text('More')
            native.expect(name + '-reopened', 'More actions', 'Done')
            native.dismiss(name + '-escape', 'More actions')
            assert state()['workspace'] == before, 'Dismissing More navigated away'

        def files(name):
            native.nav('Files')
            native.expect(name, 'Your files', 'Search by name', 'Open a file', 'Done')
            # The shell has no ui.accessTree route; Search files accessibility
            # is covered by the host geometry regression, not claimed here.
            native.check_page_header(name + '-header', 'Your files')
            before = active_path()
            # Drag across a real row; it must scroll rather than activate that file.
            path, before_rows = native.shot(name + '-before-drag')
            boxes = json.loads(native.call('ocr-phrase', str(path), 'Recent document'))
            for attempt in range(8):
                if boxes:
                    break
                native.scroll(-80)
                path, before_rows = native.shot(f'{name}-before-drag-scrolled-{attempt}')
                boxes = json.loads(native.call('ocr-phrase', str(path), 'Recent document'))
            assert boxes, 'A real recent row must be visible for the drag check'
            # Derive the list body from actual controls so short/landscape
            # windows still exercise a real row, without guessed screen ratios.
            _, search_y = native.point(native.phrase(path, 'Search by name'))
            _, footer_y = native.point(native.phrase(path, 'Home', True))
            body_boxes = [row for row in boxes
                          if search_y + 28 < native.point(row)[1] < footer_y - 24]
            assert body_boxes, 'No recent row is fully within the scrollable body'
            box = max(body_boxes, key=lambda row: row['y'])
            x, y = native.point(box)
            native.event('drag', x, y, x, y - 65)
            after_rows = native.expect(name + '-after-drag', 'Your files', 'Search by name', 'Done')
            before_positions = {compact(row['text']): row['y'] for row in before_rows if 'recentdocument' in compact(row['text'])}
            after_positions = {compact(row['text']): row['y'] for row in after_rows if 'recentdocument' in compact(row['text'])}
            moved = any(abs(after_positions[label] - y) * native.window['bounds']['Height'] > 8
                        for label, y in before_positions.items() if label in after_positions)
            assert moved or set(before_positions) != set(after_positions), 'File-row drag did not scroll the list'
            report['checks'].append({'name': name + '-drag-scrolls-without-opening', 'status': 'passed'})
            assert active_path() == before, 'Swiping the file list opened a document'
            native.check_page_header(name + '-header-after-drag', 'Your files')
            native.click_text('Search by name')
            native.replace_text('no-matching-file-qa')
            native.expect(name + '-empty-search', 'No matching files', 'Clear', 'Done')
            native.click_text('Clear')
            native.expect(name + '-cleared', 'Search by name', 'Your files')
            native.dismiss(name + '-escape', 'Your files')

        def settings(name, dark):
            native.nav('Settings')
            native.check_page_header(name + '-header', 'Settings')
            native.reveal(name + '-appearance', 'Appearance', up=True)
            native.expect(name + '-themes', 'Light', 'Dark', 'Done')
            native.click_text('Light' if dark else 'Dark')
            wait(lambda: state()['dark'] is not dark)
            native.shot(name + '-theme-changed')
            native.click_text('Dark' if dark else 'Light')
            wait(lambda: state()['dark'] is dark)
            native.reveal(name + '-comfort', 'Reduce motion')
            native.click_text('Reduce motion')
            native.expect(name + '-motion-on', 'Reduce motion', 'Done')
            native.click_text('Reduce motion')
            native.expect(name + '-motion-restored', 'Reduce motion', 'Done')
            native.reveal(name + '-manage', 'Manage files')
            native.check_page_header(name + '-header-after-scroll', 'Settings')
            native.click_text('Manage files')
            native.expect(name + '-manage-opened', 'Your files', 'Done')
            native.dismiss(name + '-manage-back', 'Your files')
            native.nav('Settings')
            native.expect(name + '-reopened', 'Settings', 'Done')
            native.dismiss(name + '-escape', 'Files and privacy')
            # The whole sheet must close; its heading can share a navigation label.
            native.expect(name + '-home-return', 'Your documents')

        def reader(name):
            call('app.open', {'path': str(long_pdf)})
            wait(lambda: active_path() == str(long_pdf))
            native.expect(name, 'Reader', 'Long reading', 'Phone reading sample')
            more(name + '-more')
            native.icon_at_reader_row('Long reading')
            native.expect(name + '-actions', 'File actions', 'Done')
            native.reveal(name + '-favorite', 'Add to Favorites')
            native.click_text('Add to Favorites')
            native.expect_absent(name + '-favorite-dismissed', 'File actions', timeout=3)
            assert active_path() == str(long_pdf), 'Favorite switched document'
            native.icon_at_reader_row('Long reading')
            native.expect(name + '-favorite-set', 'Remove from Favorites')
            native.click_text('Remove from Favorites')
            native.icon_at_reader_row('Long reading')
            native.reveal(name + '-split', 'Show side by side')
            native.click_text('Show side by side')
            wait(lambda: state()['readerTabs']['secondary'] is not None)
            native.shot(name + '-split-open')
            native.icon_at_reader_row('Long reading')
            native.reveal(name + '-split-close', 'Close side-by-side view')
            native.click_text('Close side-by-side view')
            wait(lambda: state()['readerTabs']['secondary'] is None)
            native.icon_at_reader_row('Long reading')
            native.reveal(name + '-close-label', 'Close current file')
            native.dismiss(name + '-actions-escape', 'File actions')
            native.click_text('Long reading')
            native.expect(name + '-picker', 'Open files', 'Done')
            native.reveal(name + '-picker-second', second_pdf.name)
            native.click_text('Second reading sample')
            wait(lambda: active_path() == str(second_pdf))
            native.expect(name + '-switched', 'Second reading')
            native.click_text('Second reading')
            native.reveal(name + '-picker-long', long_pdf.name)
            native.click_text('Long reading document', bottom=True)
            wait(lambda: active_path() == str(long_pdf))
            native.click_text('Long reading')
            native.expect(name + '-picker-again', 'Open files', 'Done')
            native.dismiss(name + '-picker-escape', 'Open files')
            assert active_path() == str(long_pdf)
            home()

        def editor_tools(editor, name):
            native.nav('Workspaces')
            native.expect(name + '-choose', 'Your workspaces', 'Done')
            native.scroll(2000)
            native.reveal(name + '-choose-tool', editor.title())
            native.click_text(editor.title())
            wait(lambda: state()['workspace'] == editor)
            native.expect(name, editor.title(), 'Tools', 'Home')
            native.click_text('Tools')
            native.expect(name + '-tools', 'Find a tool', 'Done')
            native.click_text('Find a tool')
            native.replace_text('Undo')
            native.expect(name + '-search', 'Undo', 'Done')
            native.replace_text('')
            native.expect(name + '-search-cleared', 'Find a tool')
            native.dismiss(name + '-done', 'Find a tool', done=True)
            native.click_text('Tools')
            native.expect(name + '-tools-again', 'Find a tool', 'Done')
            native.dismiss(name + '-escape', 'Find a tool')
            assert state()['workspace'] == editor
            home()

        def utilities(name):
            workspace('tools')
            native.expect(name + '-pdf-tools', 'PDF tools', 'Export a PDF')
            native.scroll(-300)
            native.shot(name + '-pdf-tools-scroll')
            native.scroll(1800)
            native.expect(name + '-pdf-tools-return', 'Export a PDF')
            home()
            workspace('whiteboard')
            native.expect(name + '-board', 'All boards', 'Tools')
            native.click_text('Tools')
            native.expect(name + '-board-tools', 'Drawing tools', 'Done')
            native.reveal(name + '-board-ink', 'Pencil')
            native.dismiss(name + '-board-tools-escape', 'Drawing tools')
            native.click_text('More', bottom=True)
            native.expect(name + '-board-actions', 'Board actions', 'Done')
            native.reveal(name + '-board-save-option', 'Save board')
            native.expect(name + '-board-save-visible', 'Save board', 'Done')
            native.dismiss(name + '-board-actions-done', 'Board actions', done=True)
            home()
            workspace('compress')
            native.expect(name + '-compress', 'Compress files', 'Add files')
            native.reveal(name + '-compress-quality', 'Quality')
            native.click_text('Quality')
            native.expect(name + '-compress-quality-open', 'Compression quality', 'Done')
            native.reveal(name + '-compress-small-choice', 'Small file')
            native.click_text('Small file')
            native.expect_absent(name + '-compress-small-dismissed', 'Compression quality', timeout=3)
            native.expect(name + '-compress-small', 'Small file')
            native.click_text('Quality')
            native.reveal(name + '-compress-balanced-choice', 'Balanced')
            native.click_text('Balanced')
            native.expect_absent(name + '-compress-balanced-dismissed', 'Compression quality', timeout=3)
            native.click_text('Quality')
            native.expect(name + '-compress-quality-reopened', 'Compression quality', 'Done')
            native.dismiss(name + '-compress-quality-escape', 'Compression quality')
            native.reveal(name + '-compress-list', 'Your files')
            native.shot(name + '-compress-bottom')
            home()

        def preview_cases(name, width, height):
            book, picture, markdown, source_file, zip_path, sound = preview_fixtures[name]
            def open_preview(path, key):
                call('app.open', {'path': str(path)})
                wait(lambda: state().get(key) is not None and state()[key]['path'] == str(path))
                wait(lambda: not state()[key].get('loading', False)
                     and state()[key].get('state') != 'loading')
                current = state()[key]
                assert current.get('state') != 'error' and not current.get('error'), current
                assert state()['workspace'] == 'reader'

            def change_epub_slider(label, field):
                before = state()['epubPreview'][field]
                native.click_slider_below(label, name + '-epub-' + field)
                wait(lambda: state()['epubPreview'][field] != before, 4)
                native.shot(name + '-epub-' + field + '-changed')
                report['checks'].append({'name': name + '-epub-' + field + '-changes',
                                         'status': 'passed', 'before': before,
                                         'after': state()['epubPreview'][field]})

            if 'epub' in args.preview_sections:
                open_preview(book, 'epubPreview')
                native.expect(name + '-epub', 'View', 'Chapter', 'Opening chapter')
                before = state()['epubPreview']['scrollY']
                native.scroll(-220)
                wait(lambda: state()['epubPreview']['scrollY'] > before, 4)
                native.shot(name + '-epub-scrolled')
                native.click_text('Chapter')
                native.expect(name + '-epub-chapters', 'Chapters', 'Opening chapter', 'Another chapter', 'Done')
                native.click_text('Another chapter')
                wait(lambda: state()['epubPreview']['chapter'] == 2 and not state()['epubPreview']['loading'])
                native.expect(name + '-epub-changed', 'Another chapter', 'View')
                native.click_text('Chapter')
                native.expect(name + '-epub-chapters-reopened', 'Chapters', 'Done')
                native.dismiss(name + '-epub-chapters-escape', 'Chapters')
                assert state()['epubPreview']['chapter'] == 2
                native.click_text('View')
                native.expect(name + '-epub-view', 'Reading view', 'Done')
                native.scroll(2000, y=.75)
                native.expect(name + '-epub-view-top', 'Text size', 'Done')
                change_epub_slider('Text size', 'textSize')
                change_epub_slider('Zoom', 'zoom')
                native.reveal(name + '-epub-fit', 'Fit to page')
                native.click_text('Fit to page')
                wait(lambda: abs(state()['epubPreview']['zoom'] - 1) < .001)
                native.dismiss(name + '-epub-view-done', 'Reading view', done=True)
                native.click_text('View')
                native.expect(name + '-epub-view-reopened', 'Reading view', 'Done')
                native.dismiss(name + '-epub-view-escape', 'Reading view')
                chapter_before_fullscreen = state()['epubPreview']['chapter']
                native.click_text('View')
                native.expect(name + '-epub-fullscreen-menu', 'Reading view', 'Done')
                native.reveal(name + '-epub-fullscreen-option', 'Fullscreen')
                native.click_text('Fullscreen')
                wait(lambda: state()['epubPreview']['fullscreen'])
                time.sleep(1)
                native.shot(name + '-epub-fullscreen')
                native.escape()
                wait(lambda: not state()['epubPreview']['fullscreen'], 5)
                assert active_path() == str(book), 'EPUB fullscreen exit switched books'
                assert state()['epubPreview']['chapter'] == chapter_before_fullscreen, 'EPUB fullscreen exit changed chapter'
                resize(width, height, name + '-epub-return-geometry')
                native.expect(name + '-epub-fullscreen-return', 'Chapter', 'View', 'Home')
                report['checks'].append({'name': name + '-epub-single-escape-preserves-book-and-chapter',
                                         'status': 'passed', 'path': str(book), 'chapter': chapter_before_fullscreen})
                home()

            if 'image' in args.preview_sections:
                open_preview(picture, 'imagePreview')
                native.expect(name + '-image', 'Fit', 'View')
                native.click_text('View')
                native.expect(name + '-image-view', 'Image view', 'Done')
                native.scroll(2000, y=.75)
                native.expect(name + '-image-view-top', 'Zoom', 'Fit image', 'Done')
                native.click_slider_below('Zoom', name + '-image-zoom')
                native.expect_absent(name + '-image-zoom-changed', '100%', timeout=3)
                native.reveal(name + '-image-fit-option', 'Fit image')
                native.click_text('Fit image')
                native.expect(name + '-image-fit', 'Zoom', '100%')
                native.dismiss(name + '-image-view-escape', 'Image view')
                native.click_text('View')
                native.reveal(name + '-image-fullscreen-option', 'Fullscreen')
                native.click_text('Fullscreen')
                wait(lambda: state()['imagePreview']['fullscreen'])
                time.sleep(1)
                native.shot(name + '-image-fullscreen')
                native.escape()
                wait(lambda: not state()['imagePreview']['fullscreen'], 5)
                # Wait for macOS Space animation, then restore the requested test
                # size through the owned window helper, never by changing app state.
                resize(width, height, name + '-image-return-geometry')
                native.expect(name + '-image-return', 'Fit', 'View', 'Home')
                assert active_path() == str(picture)
                home()

            if 'text' in args.preview_sections:
                for path, key, marker in ((markdown, 'source', 'Markdown opening'),
                                          (source_file, 'source', 'Source opening line')):
                    open_preview(path, key)
                    native.expect(name + '-' + path.suffix[1:] + '-open', marker, 'Find in file')
                    native.scroll(-520)
                    native.expect_absent(name + '-' + path.suffix[1:] + '-scroll', marker, timeout=4)
                    assert state()['source']['path'] == str(path)
                    native.reveal(name + '-' + path.suffix[1:] + '-return', marker,
                                  up=True, attempts=8)
                    search_path, _ = native.shot(name + '-' + path.suffix[1:] + '-search-position')
                    _, search_y = native.point(native.phrase(search_path, 'Find in file'))
                    native.click_text('Find in file')
                    native.replace_text('Reading target marker')
                    native.expect(name + '-' + path.suffix[1:] + '-find', 'Reading target marker')
                    shot, _ = native.shot(name + '-' + path.suffix[1:] + '-find-content')
                    matches = json.loads(native.call('ocr-phrase', str(shot), 'Reading target marker'))
                    assert any(native.point(row)[1] > search_y + 30 for row in matches), 'Search text appeared only in the input; target line was not visible'
                    home()

            if 'archive' in args.preview_sections:
                open_preview(zip_path, 'archivePreview')
                native.expect(name + '-zip', 'Archive', 'Find in archive', 'Extract all')
                before = state()['archivePreview']
                assert before['entries'] == 24 and not before['extracting'], before
                native.scroll(-150)
                native.shot(name + '-zip-scroll')
                assert state()['archivePreview']['selected'] == 0
                native.click_text('Find in archive')
                native.replace_text('no-matching-archive-entry')
                native.expect(name + '-zip-empty-search', 'No matching files')
                native.replace_text('entry-17.txt')
                native.expect(name + '-zip-filtered', 'entry-17.txt')
                native.click_text('entry-17.txt', bottom=True)
                wait(lambda: state()['archivePreview']['selected'] == 1)
                native.shot(name + '-zip-selected')
                assert not state()['archivePreview']['extracting']
                native.click_text('entry-17.txt', bottom=True)
                wait(lambda: state()['archivePreview']['selected'] == 0)
                # Navigation itself must never extract anything.
                assert not state()['archivePreview']['extracting']
                home()

            if 'media' in args.preview_sections:
                open_preview(sound, 'media')
                call('app.media.pause')
                native.shot(name + '-audio')
                native.reveal(name + '-audio-speed-control', 'Speed', attempts=8)
                native.click_text('Speed')
                native.expect(name + '-audio-speed', 'Playback speed', 'Done')
                native.reveal(name + '-audio-speed-choice', '1.5×')
                native.click_text('1.5×')
                wait(lambda: abs(state()['media']['queue']['speed'] - 1.5) < .001)
                native.expect_absent(name + '-audio-speed-chosen', 'Playback speed', timeout=3)
                native.click_text('Speed')
                native.expect(name + '-audio-speed-reopened', 'Playback speed', 'Done')
                native.dismiss(name + '-audio-speed-escape', 'Playback speed')
                native.click_text('Speed')
                native.reveal(name + '-audio-normal-choice', '1×')
                native.click_text('1×', bottom=True)
                wait(lambda: abs(state()['media']['queue']['speed'] - 1) < .001)
                native.shot(name + '-audio-normal')
                home()
            report['checks'].append({'name': name + '-preview-actions-preserve-paths', 'status': 'passed', 'sections': args.preview_sections})

        def dialog_cases(name):
            def ui_state(editor):
                return call('ui.inspect', {'workspace': editor})

            def open_ids(editor):
                current = ui_state(editor)
                if editor == 'writer':
                    return [dialog['key'] for dialog in current['dialogs']]
                if editor == 'sheets':
                    return [current['dialog']['name']] if current['dialog'] else []
                if editor == 'slides':
                    return [current['dialog']] if current['dialog'] else []
                # Images deliberately omits transient dialogs from serialized
                # ui.inspect. Its registered Settings filter exists only while
                # that form is actually laid out. Do not infer it from a title
                # also present in the host's persistent navigation.
                controls = call('ui.widgets', {'workspace': editor, 'filter': 'settingsFilter'})
                return ['settings'] if controls else []

            def snapshot(editor):
                document = call('document.inspect', {'workspace': editor})
                if editor == 'images':
                    # Renderer timings and widget focus are not document state.
                    assert document['photo'] is not None, 'Synthetic image was not loaded'
                    return {'photo': document['photo'], 'settings': document['ui']['ui']['settings']}
                extra = (execute('writer', 'format.state') if editor == 'writer'
                         else execute('sheets', 'cell.get', {'cell': 'A1'}) if editor == 'sheets'
                         else execute('slides', 'design.variants'))
                return {'document': document, 'format': extra}

            cases = [
                ('writer', 'format.fontDialog', {}, 'font', 'Font', 'Preview'),
                ('writer', 'para.dialog', {}, 'paragraph', 'Paragraph', 'Preview'),
                ('sheets', 'home.formatCells', {}, 'formatCells', 'Format Cells', None),
                ('slides', 'design.colors', {}, 'themeColors', 'Create New Theme', 'Name:'),
                ('images', 'app.settings', {'tab': 'interface'}, 'settings', 'Settings', 'Reduce motion'),
            ]
            for editor, command, params, dialog_id, title, body_marker in cases:
                if editor not in args.dialog_editors:
                    continue
                close_label = 'Close' if editor == 'images' else 'Cancel'
                close_slug = close_label.lower()
                case_name = f'{name}-{editor}-{dialog_id}'
                workspace(editor)
                assert not open_ids(editor), 'An unrelated dialog is already open'
                before = snapshot(editor)
                execute(editor, command, params)
                wait(lambda: dialog_id in open_ids(editor))
                native.expect(case_name + '-open', title)

                def dialog_gutter(path):
                    # The title's observed left edge aligns with the dialog's
                    # body clip. Wheel over its 2pt inner gutter, before editable
                    # fields, rather than a numeric control in the body centre.
                    # Recalculate after each capture in case the window moves.
                    box = native.phrase(path, title)
                    bounds = native.window['bounds']
                    x = bounds['X'] + box['x'] * bounds['Width'] + 2
                    title_bottom = bounds['Y'] + (1 - box['y']) * bounds['Height']
                    y = min(bounds['Y'] + bounds['Height'] - 80,
                            max(title_bottom + 48, bounds['Y'] + bounds['Height'] * .55))
                    report.setdefault('dialogScrollTargets', []).append({
                        'case': case_name, 'point': [x, y], 'titleBox': box, 'window': bounds,
                    })
                    return x, y

                def focus_cancel_before_scroll(path):
                    # Craft numeric fields take every wheel while focused, even
                    # over empty padding. Empty clicks do not surrender focus,
                    # and macOS Tab policy can skip buttons. Use the existing
                    # access action to focus (never activate) the visible Cancel
                    # button, then verify the reported focus before native scroll.
                    assert state()['workspace'] == 'writer'
                    cancel_box = native.phrase(path, 'Cancel')
                    tree = call('ui.accessTree')
                    buttons = [node for node in tree['nodes']
                               if node.get('role') == 'Button'
                               and node.get('name', '').casefold() == 'cancel']
                    assert len(buttons) == 1, 'Expected one accessible Cancel button'
                    target = buttons[0]['id']
                    if str(tree['focus']) != str(target):
                        # No workspace argument: the input protocol accepts only
                        # id/label, and the already-active Writer owns this form.
                        call('ui.focus', {'id': str(target)})
                    wait(lambda: str(call('ui.accessTree')['focus']) == str(target), 5)
                    assert dialog_id in open_ids(editor), 'Focusing Cancel closed the dialog'
                    report.setdefault('dialogScrollFocus', []).append({
                        'case': case_name, 'node': str(target), 'label': 'Cancel',
                        'method': 'ui.focus', 'verified': True,
                        'visibleBox': cancel_box, 'capture': str(path),
                        'nativeInput': False,
                    })

                before_scroll = focus_cancel_before_scroll if editor == 'writer' else None
                if editor == 'sheets':
                    for tab in ('Alignment', 'Font'):
                        native.reveal(case_name + '-' + tab.lower(), tab, up=True, attempts=8, scroll_point=dialog_gutter, before_scroll=before_scroll)
                        native.click_text(tab)
                        wait(lambda: ui_state(editor)['dialog']['tab'] == tab)
                        native.shot(case_name + '-' + tab.lower() + '-selected')
                elif body_marker:
                    if editor == 'images':
                        # Settings restores its Interface-page scroll position.
                        # Reveal the upper preference through real, small scroll
                        # steps; never reset the application's internal state.
                        native.reveal(case_name + '-body', body_marker, up=True, attempts=24,
                                      step=80, scroll_point=dialog_gutter)
                    else:
                        native.reveal(case_name + '-body', body_marker, attempts=18,
                                      scroll_point=dialog_gutter, before_scroll=before_scroll)
                    native.shot(case_name + '-body-visible')
                # Only inspect/scroll the forms: Images settings apply instantly,
                # so neither fields nor preferences are changed in this suite.
                native.reveal(case_name + '-' + close_slug, close_label, attempts=18, scroll_point=dialog_gutter, before_scroll=before_scroll)
                path, _ = native.shot(case_name + '-' + close_slug + '-visible')
                box = native.phrase(path, close_label)
                bounds = native.window['bounds']
                assert 0 <= box['x'] < box['x'] + box['width'] <= 1
                assert 0 <= box['y'] < box['y'] + box['height'] <= 1
                if editor == 'images':
                    controls = call('ui.widgets', {'workspace': editor, 'filter': 'dialogOk'})
                    buttons = [control for control in controls if control['id'] == 'button:dialogOk']
                    assert len(buttons) == 1, 'Images Close must have one registered control'
                    rect = buttons[0]['rect']
                    assert len(rect) == 4 and rect[2] >= 48 and rect[3] >= 48, f'Images Close touch target is too small: {rect}'
                    report.setdefault('dialogActionBounds', []).append({
                        'case': case_name, 'label': 'Close', 'id': 'button:dialogOk', 'rect': rect,
                    })
                native.click_text(close_label)
                wait(lambda: not open_ids(editor), 5)
                assert state()['workspace'] == editor, f'{close_label} navigated away from the document'
                native.expect(case_name + '-' + close_slug + '-return', 'Tools', 'Home')
                # Images preferences apply immediately. This suite only inspects
                # them; unchanged state establishes no edits, not rollback.
                assert snapshot(editor) == before, f'{editor} document or formatting changed after {close_label}'
                execute(editor, command, params)
                wait(lambda: dialog_id in open_ids(editor))
                native.expect(case_name + '-reopened', title)
                native.escape()
                wait(lambda: not open_ids(editor), 5)
                assert state()['workspace'] == editor, 'Escape navigated away from the document'
                native.expect(case_name + '-escape-return', 'Tools', 'Home')
                after = snapshot(editor)
                assert after == before, f'{editor} document or formatting changed after Escape'
                report['checks'].append({
                    'name': case_name + '-' + close_slug + '-escape-preserve-document', 'status': 'passed',
                    'dialog': dialog_id, 'window': bounds,
                    'stateSha256': hashlib.sha256(json.dumps(before, sort_keys=True).encode()).hexdigest(),
                })
                home()

        try:
            wait(endpoint.is_file, 60)
            assert stat.S_IMODE(endpoint.stat().st_mode) == 0o600
            resize(412, 850, 'setup-window')
            assert call('app.workspace', {'workspace': 'android'})['workspace'] == 'home'
            if args.scope in ('shell', 'files', 'all'):
                for path in recents + [second_pdf, long_pdf]:
                    call('app.open', {'path': str(path)})
                wait(lambda: active_path() == str(long_pdf))
                call('app.open', {'path': str(note), 'edit': True})
                wait(lambda: state()['workspace'] == 'writer')
                execute('sheets', 'file.new')
                execute('sheets', 'cell.set', {'cell': 'A1', 'input': 'Keep phone matrix cell'})
                execute('slides', 'file.new')
                original_slides = call('document.inspect', {'workspace': 'slides'})['slides']
                call('app.open', {'path': str(picture), 'edit': True})
                wait(lambda: state()['workspace'] == 'images')
                _, rows = native.shot('images-initial')
                if 'welcome' in ' '.join(row['text'] for row in rows).lower():
                    native.click_text('Skip')
                    native.expect_absent('images-welcome-dismissed', 'Welcome to LightCraft')
                workspace('whiteboard')
                native.expect('whiteboard-library-initial', 'New board')
                native.click_text('New board')
                native.expect('whiteboard-created', 'All boards', 'Tools')
                home()
                checkpoint('synthetic-fixtures-ready')
                for dark in (False, True):
                    call('app.theme', {'dark': dark})
                    theme = 'dark' if dark else 'light'
                    for width, height in args.sizes:
                        name = f'{theme}-{width}x{height}'
                        resize(width, height, name + '-window')
                        if args.scope == 'files':
                            files(name + '-files')
                            checkpoint(name)
                            continue
                        native.expect(name + '-home', 'Your documents', 'Open a file')
                        native.check_navigation(name + '-home-nav')
                        more(name + '-more')
                        native.nav('Workspaces')
                        native.expect(name + '-workspaces', 'Your workspaces', 'Done')
                        native.check_page_header(name + '-workspaces-header', 'Your workspaces')
                        native.expect_absent(name + '-workspaces-no-usb-top', 'Android files')
                        native.expect_absent(name + '-workspaces-no-voice', 'Dictation')
                        native.scroll(-500)
                        native.expect_absent(name + '-workspaces-no-usb', 'Android files')
                        native.dismiss(name + '-workspaces-escape', 'Your workspaces')
                        files(name + '-files')
                        settings(name + '-settings', dark)
                        reader(name + '-reader')
                        for editor in ('writer', 'sheets', 'slides', 'images'):
                            editor_tools(editor, f'{name}-{editor}')
                        utilities(name)
                        checkpoint(name)
                workspace('writer')
                assert 'Preserve this synthetic phone editing document' in json.dumps(call('document.inspect', {'workspace': 'writer'}))
                assert 'Keep phone matrix cell' in json.dumps(execute('sheets', 'cell.get', {'cell': 'A1'}))
                assert call('document.inspect', {'workspace': 'slides'})['slides'] == original_slides
            if args.scope in ('dialogs', 'all'):
                if args.scope == 'dialogs':
                    call('app.open', {'path': str(note), 'edit': True})
                    wait(lambda: state()['workspace'] == 'writer')
                    execute('sheets', 'file.new')
                    execute('sheets', 'cell.set', {'cell': 'A1', 'input': 'Preserve dialog sample'})
                    execute('slides', 'file.new')
                    call('app.open', {'path': str(picture), 'edit': True})
                    wait(lambda: state()['workspace'] == 'images')
                    _, rows = native.shot('dialogs-images-initial')
                    if 'welcome' in ' '.join(row['text'] for row in rows).lower():
                        native.click_text('Skip')
                        native.expect_absent('dialogs-images-welcome-dismissed', 'Welcome to LightCraft')
                    home()
                for dark in (False, True):
                    call('app.theme', {'dark': dark})
                    name = f"dialogs-{'dark' if dark else 'light'}-360x520"
                    resize(360, 520, name + '-geometry')
                    dialog_cases(name)
                    checkpoint(name)
            if args.scope in ('previews', 'all'):
                for dark in (False, True):
                    call('app.theme', {'dark': dark})
                    for width, height in ((412, 850), (700, 360)):
                        name = f"preview-{'dark' if dark else 'light'}-{width}x{height}"
                        resize(width, height, name + '-geometry')
                        preview_cases(name, width, height)
                        checkpoint(name)
            after_hashes = {path: hashlib.sha256(Path(path).read_bytes()).hexdigest() for path in hashes}
            report['fixtureSha256After'] = after_hashes
            assert after_hashes == hashes, 'A source fixture changed during navigation'
            report['checks'].append({'name': 'documents-and-source-files-preserved', 'status': 'passed'})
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
            (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')
            print(json.dumps({'status': report['status'], 'report': str(output / 'report.json')}), flush=True)


if __name__ == '__main__':
    main()
