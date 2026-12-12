#!/usr/bin/env python3
"""Prepared guarded native Mac icon checks; importing/--help performs no GUI IO.

Requires a separately scheduled idle Mac and an existing signed candidate. Only
one initial empty route selection and bounded inspection use the documented API.
Native Open/Update/Copy/Save/Reset/navigation perform the actual work. Independent
package/ICO/PNG checks reuse frozen synthetic fixture expectations, not app output
as an oracle. No build, network request, user document or privacy-setting change.
"""
from __future__ import annotations
import argparse
import copy
import hashlib
import json
from pathlib import Path
import signal
import sys
import time

from PIL import Image
from generated_assets_native import AssetRun
from developer_ids_time_native import Run as GuardedRun
from icon_output_checks import check_icon_output, read_zip, Links, HTML_LINKS
from utilities_native import ROOT, HELPERS, digest

SCOPES = ('favicon', 'ico', 'text', 'app')
TOOLS = {
    'favicon-generator': 'Favicon Generator',
    'image-to-ico': 'Image to ICO',
    'text-favicon': 'Letter or Emoji Favicon',
    'app-icon-generator': 'App Icon Generator',
}
FIXTURES = ROOT / 'tests/fixtures/icon-tools/package-fixtures.json'
API_FIXTURES = ROOT / 'tests/fixtures/icon-tools/host-api.json'


def fixture(name):
    document = json.loads(FIXTURES.read_text())
    cases = [case for case in document['cases'] if case['name'] == name]
    if len(cases) != 1:
        raise AssertionError('Frozen icon fixture is not unique: ' + name)
    return copy.deepcopy(cases[0])


def emoji_fixture():
    document = json.loads(API_FIXTURES.read_text())
    cases = [case for case in document['cases'] if case['name'] == 'text-emoji-cluster']
    if len(cases) != 1:
        raise AssertionError('Frozen emoji fixture missing')
    source = json.loads(cases[0]['input'])['source']
    if source.get('kind') != 'text' or source.get('text') != '🚀':
        raise AssertionError('Native emoji edit contract changed; review the harness')
    # This independently authored package contract explicitly uses native default
    # weight 800; the API input uses 400 to exercise a separate shaping path.
    # The native smoke checks container/alpha/nonblank semantics, not a glyph golden.
    package = copy.deepcopy(cases[0]['expected']['package'])
    if package['options']['weight'] != 800:
        raise AssertionError('Native default text weight no longer matches the package fixture')
    return package


class IconRun(AssetRun):
    def __init__(self, args):
        super().__init__(args)
        self.sources = self.output / 'synthetic-sources'
        self.sources.mkdir(mode=0o700)
        self.source = self.sources / 'red-blue.png'
        with Image.new('RGBA', (8, 4)) as image:
            image.putdata([(255, 0, 0, 255) if x < 4 else (0, 0, 255, 255)
                           for _ in range(4) for x in range(8)])
            image.save(self.source, format='PNG')
        self.source_sha = digest(self.source)
        self.ico_source = self.sources / 'solid-red.png'
        definitions = json.loads(FIXTURES.read_text())['sourceDefinitions']
        red = definitions['solid-red-4x4']
        with Image.new('RGBA', (red['width'], red['height']), tuple(red['uniformRgba'])) as image:
            image.save(self.ico_source, format='PNG')
        self.ico_source_sha = digest(self.ico_source)
        if (fixture('website-package')['source'] != 'red-blue-8x4'
                or fixture('app-package')['source'] != 'red-blue-8x4'
                or fixture('ico-default')['source'] != 'solid-red-4x4'):
            raise AssertionError('Frozen source correspondence changed; review native setup')
        self.report.update(harness='icon-tools-native', harnessSha256=digest(Path(__file__)),
                           status='prepared', idleAcknowledged=args.ack_idle,
                           nativeActionsExecuted=False, requestedScopes=args.only,
                           fixtureSha256=digest(FIXTURES), apiFixtureSha256=digest(API_FIXTURES),
                           checkerSha256=digest(ROOT / 'tests/icon_output_checks.py'),
                           inheritedGuardSha256=digest(ROOT / 'tests/generated_assets_native.py'),
                           syntheticSources=[
                               {'fixture': 'red-blue-8x4', 'bytes': self.source.stat().st_size, 'sha256': self.source_sha},
                               {'fixture': 'solid-red-4x4', 'bytes': self.ico_source.stat().st_size, 'sha256': self.ico_source_sha}])
        self.report['limitations'] = [
            'Prepared driver only until executed. One initial app.utilities.open with ID only; inspect never executes, decodes, edits, copies or exports.',
            'Existing owned PID/frontmost/pointer-hit/window-geometry, English native panel and one-time viewport guards remain required. Focus changes abort without reactivation.',
            'All source paths are private synthetic files; clipboard previous item/type data remains in RAM under the existing bounded guard.',
            'Copy HTML is exact compared to the complete independently checked saved HTML member, excluding its documented one final LF. This proves Copy/export agreement as well as semantic link validation.',
            'Saved packages are reopened by the independent decoder. Favicon scope also natively reopens an owned extracted PNG and updates its preview; reopening ICO/ZIP as source is intentionally not claimed.',
            'Text scope uses actual native edits for the frozen Latin A and rocket emoji, then real local helper output. Package/nonblank verification does not independently prove glyph identity or arbitrary cluster/font coverage.',
            'Save-panel and Open-panel cancellation are covered. Active child cancellation, source replacement confirmation, file drop/paste, collision, every color/shape/size, Android and Windows are outside this focused driver.',
            'Four routes can be run separately. No timing/availability assumption authorizes OS input; --ack-idle is required after separate user coordination.',
        ]

    def state(self, allow_error=False):
        outer = self.call('app.utilities.inspect')
        if outer.get('selected') != self.tool:
            raise AssertionError('Selected icon tool changed')
        state = outer.get('icons')
        if not isinstance(state, dict) or state.get('route') != self.tool:
            raise AssertionError('Candidate lacks the documented icon inspection metadata')
        for name in ('hasDraft', 'busy', 'cancelling', 'pendingReplacement',
                     'hasImage', 'resultCurrent', 'error'):
            if not isinstance(state.get(name), bool):
                raise AssertionError('Missing bounded icon state: ' + name)
        if not allow_error and (outer.get('error') or state['error']):
            self.native.shot('icon-operation-error')
            raise AssertionError('Native icon operation failed; see owned screenshot')
        return state

    def ready(self, output=False):
        state = self.state()
        return state if not state['busy'] and (not output or state['resultCurrent']) else None

    def select(self, tool):
        if self.tool == tool:
            return
        if not self.initial_selection:
            self.tool = tool
            self.call('app.utilities.open', {'id': tool})
            self.initial_selection = True
            self.wait(lambda: self.state(True), 'initial icon workspace')
            self.setup_initial_window()
        else:
            self.click('All utilities', exact=True)
            self.wait(lambda: self.call('app.utilities.inspect').get('selected') is None,
                      'native tool catalogue')
            self.edit_labelled('Search tools', TOOLS[tool])
            self.click(TOOLS[tool], exact=True)
            self.tool = tool
            self.wait(lambda: self.state(True), 'native icon navigation')
        self.report['attemptedTools'].append(tool)
        self.report['nativeActionsExecuted'] = True
        self.wait(self.ready, 'idle icon workspace')

    def reset_native(self):
        before = self.wait(self.ready, 'idle state before native reset')
        if not before['hasDraft'] and not before['hasImage'] and not before['resultCurrent']:
            if before['pendingReplacement']:
                raise AssertionError('Unexpected pending replacement in a clean icon family')
            self.mark('fresh-icon-family-needs-no-reset-' + self.tool)
            return
        self.click('Reset', exact=True)
        self.click('Clear icon workspace', exact=True)
        state = self.wait(self.ready, 'explicit shared icon reset')
        if state['hasImage'] or state['hasDraft'] or state['resultCurrent'] or state['pendingReplacement']:
            raise AssertionError('Native reset did not clear the shared family')

    def update(self, expected_entries):
        self.click('Update preview', exact=True)
        state = self.wait(lambda: self.ready(True), 'actual native icon preparation', 40)
        if state.get('entries') != expected_entries or not isinstance(state.get('preview'), list):
            raise AssertionError('Actual current icon result has unexpected package/preview metadata')
        self.native.shot('icon-result-' + self.tool)
        self.mark('native-update-' + self.tool)
        return state

    def edit_native(self, label, value):
        self.edit_labelled(label, value)
        self.wait(lambda: self.ax.focused_value_equals(value), 'exact synthetic native field')
        self.wait(self.ready, 'edited icon draft')

    @staticmethod
    def stable_state(state):
        return {key: state.get(key) for key in
                ('route', 'hasDraft', 'pendingReplacement', 'sourceMode', 'hasImage',
                 'textBytes', 'resultCurrent', 'entries', 'preview', 'memberPreview', 'error')}

    def open_panel(self, label, action):
        # Exact label excludes descriptive prose such as 'Open or drop an image'.
        self.click(label, exact=True)
        self.wait(lambda: self.ax.panel(action), 'recognized owned ' + action + ' panel')
        self.panel = action
        time.sleep(.5)

    def open_source(self, source, cancel_first=False):
        if source.is_symlink() or not source.is_file() or not source.resolve().is_relative_to(self.sources.resolve()):
            raise AssertionError('Open requires an owned synthetic regular image')
        before = self.wait(self.ready, 'state before Open')
        if before['hasImage'] or before['hasDraft']:
            raise AssertionError('This focused import path requires explicit native reset first')
        self.open_panel('Open', 'Open')
        if cancel_first:
            self.panel_event('keymod', 53, '')
            after = self.close_panel()
            if self.stable_state(after) != self.stable_state(before):
                raise AssertionError('Open cancellation changed the native draft')
            self.mark('native-open-cancel-keeps-draft')
            self.open_panel('Open', 'Open')
        self.choose_path(source)
        state = self.wait(self.ready, 'source normalization', 40)
        if not state['hasImage'] or state['pendingReplacement'] or state['sourceMode'] != 'image':
            raise AssertionError('Native Open did not accept the owned image')
        self.mark('native-open-synthetic-image-' + self.tool)

    def save_icon(self, label, filename, folder, cancel_first=False):
        if folder.exists():
            raise AssertionError('Export folder already exists; no overwrites')
        folder.mkdir(mode=0o700)
        destination = folder / filename
        before = self.wait(lambda: self.ready(True), 'current icon output before Save')
        if cancel_first:
            self.open_save(label)
            self.panel_event('keymod', 53, '')
            after = self.close_panel()
            if self.stable_state(after) != self.stable_state(before) or any(folder.iterdir()):
                raise AssertionError('Cancelled Save changed the retained result or created output')
            self.mark('native-save-cancel-retains-icon-result-' + self.tool)
        self.open_save(label)
        self.choose_path(folder, filename)
        self.wait(destination.is_file, 'new owned icon output', 40)
        state = self.wait(lambda: self.ready(True), 'native export terminal', 40)
        if destination.is_symlink() or not 0 < destination.stat().st_size <= 8 * 1024**2:
            raise AssertionError('Invalid or excessive synthetic icon export')
        if self.stable_state(state) != self.stable_state(before):
            raise AssertionError('Export unexpectedly changed source/options/current preview')
        self.report.setdefault('exports', []).append({
            'tool': self.tool, 'path': str(destination.relative_to(self.output)),
            'bytes': destination.stat().st_size, 'sha256': digest(destination)})
        return destination

    def verify_output(self, path, case):
        result = check_icon_output(path.read_bytes(), case)
        if not result['checksPassed']:
            raise AssertionError('Independent package checker did not pass')
        self.report.setdefault('independentChecks', []).append(result)
        self.mark('native-save-independent-reopen-' + case['name'],
                  'Exact container members/frames, full PNG decoding and frozen semantics; pending glyph identity remains explicit')
        if case['id'] == 'image-to-ico':
            return None
        members = read_zip(path.read_bytes(), case['expected'].get('archiveMembers') or
                           fixture('website-package')['expected']['archiveMembers'])
        return members

    def copy_html(self, members):
        raw = members['favicon-snippet.html']
        if not raw.endswith(b'\n') or raw.endswith(b'\n\n'):
            raise AssertionError('Packaged installation HTML must have exactly one trailing LF')
        source = raw[:-1].decode('utf-8')
        parser = Links()
        parser.feed(source)
        parser.close()
        if parser.links != HTML_LINKS:
            raise AssertionError('Installation HTML differs from independent link contract')
        self.copy('Copy installation HTML', source, 'native-copy-exact-installation-html')

    def favicon(self):
        self.select('favicon-generator')
        self.reset_native()
        self.open_source(self.source, cancel_first=True)
        self.click('Square', exact=True)
        self.edit_native('Site name', 'Synthetic')
        before = self.update(10)
        package = self.save_icon('Save favicon ZIP', 'favicons.zip', self.exports / 'favicon', True)
        members = self.verify_output(package, fixture('website-package'))
        self.copy_html(members)
        manifest = self.save_icon('Save manifest', 'site.webmanifest', self.exports / 'manifest')
        if manifest.read_bytes() != members['site.webmanifest']:
            raise AssertionError('Separate manifest is not byte-identical to accepted packaged manifest')
        self.mark('native-save-manifest-exact-package-bytes')
        self.select('image-to-ico')
        if not self.state()['hasImage']:
            raise AssertionError('Source image was lost on native route navigation')
        self.select('favicon-generator')
        retained = self.wait(lambda: self.ready(True), 'retained favicon result')
        if self.stable_state(retained) != self.stable_state(before):
            raise AssertionError('Route navigation changed the native accepted result')
        self.mark('native-navigation-retains-shared-image-and-favicon-result')
        # Reopen a checked, saved image member without asking the icon importer to
        # treat a ZIP archive or ICO as a source format it does not advertise.
        source = self.sources / 'reopened-favicon.png'
        source.write_bytes(members['favicon-32x32.png'])
        self.reset_native()
        self.open_source(source)
        self.update(10)
        if digest(self.source) != self.source_sha:
            raise AssertionError('Original synthetic source was modified')
        self.mark('native-open-saved-png-member-and-update', 'Actual Open and Update; full second-package equivalence is not claimed')

    def ico(self):
        self.select('image-to-ico')
        self.reset_native()
        self.open_source(self.ico_source)
        self.click('Square', exact=True)
        self.update(1)
        ico = self.save_icon('Save ICO', 'favicon.ico', self.exports / 'ico', True)
        self.verify_output(ico, fixture('ico-default'))
        if digest(self.ico_source) != self.ico_source_sha:
            raise AssertionError('Original synthetic ICO source was modified')

    def text(self):
        self.select('text-favicon')
        self.reset_native()
        self.edit_native('Letter or emoji', fixture('text-package')['source']['text'])
        self.update(10)
        latin = self.save_icon('Save favicon ZIP', 'favicons.zip', self.exports / 'text-latin', True)
        self.verify_output(latin, fixture('text-package'))
        self.edit_native('Letter or emoji', '🚀')
        self.update(10)
        rocket = self.save_icon('Save favicon ZIP', 'favicons.zip', self.exports / 'text-rocket')
        self.verify_output(rocket, emoji_fixture())
        self.mark('native-latin-and-emoji-edit-update-export', 'Actual local helper path; independent shaped-glyph identity remains outside this native smoke')

    def app(self):
        self.select('app-icon-generator')
        self.reset_native()
        self.open_source(self.source)
        self.click('Square', exact=True)
        self.update(19)
        package = self.save_icon('Save app icons ZIP', 'red-blue-app-icons.zip', self.exports / 'app', True)
        self.verify_output(package, fixture('app-package'))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, required=True)
    parser.add_argument('--helper', type=Path, default=HELPERS / 'mobile-native-helper')
    parser.add_argument('--output', type=Path, default=ROOT / 'artifacts/icon-tools-verification/native')
    parser.add_argument('--only', choices=('all',) + SCOPES, default='all')
    parser.add_argument('--timeout', type=int, default=600)
    parser.add_argument('--ack-idle', action='store_true', help='Required after separate Mac availability coordination')
    args = parser.parse_args()
    if sys.platform != 'darwin' or not 120 <= args.timeout <= 600:
        parser.error('Requires macOS and timeout 120–600 seconds')
    if not args.ack_idle:
        parser.error('Coordinate an idle Mac, then explicitly pass --ack-idle')
    run = IconRun(args)
    def expired(*_):
        raise TimeoutError('Native icon deadline exceeded')
    signal.signal(signal.SIGALRM, expired)
    signal.alarm(args.timeout - 60)
    try:
        run.start()
        for scope in SCOPES:
            if args.only in ('all', scope):
                run.report.setdefault('attemptedScopes', []).append(scope)
                getattr(run, scope)()
        run.report['status'] = 'passed'
    except Exception as error:
        run.report.update(status='failed', error=str(error), nativePanel=run.panel)
        if run.ax is not None and run.panel:
            run.report['panelStructure'] = run.ax.structure_diagnostic()
    finally:
        GuardedRun.finish(run)
    return 0 if run.report['status'] == 'passed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
