#!/usr/bin/env python3
"""Exercise Settings with app input, native pointer/scroll and isolated preferences."""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
binary = Path(os.environ.get("POLYMATH_QA_BINARY", ROOT / "dist/Polymath-verify.app/Contents/MacOS/Polymath"))
if not binary.is_file():
    raise SystemExit(f"Missing native test candidate: {binary}. Build dist/Polymath-verify.app or set POLYMATH_QA_BINARY to the verified new binary; no older build will be used.")
OUT = ROOT / 'artifacts/settings-native'
OUT.mkdir(parents=True, exist_ok=True)
from native_ui_helper import Native, native_helper_source
spec = importlib.util.spec_from_file_location('bridge', ROOT / 'packaging/agent_bridge.py')
bridge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bridge)
helper = OUT / 'native-helper'
source = OUT / 'native-helper.swift'
source.write_text(native_helper_source())
subprocess.run(['swiftc', str(source), '-o', str(helper)], check=True, capture_output=True, timeout=60)
report = {'checks': []}
from reportlab.pdfgen import canvas
fixture = OUT / 'settings-fixture.pdf'
pdf = canvas.Canvas(str(fixture))
pdf.drawString(72, 720, 'Settings interaction fixture')
pdf.save()

for narrow in (False, True):
    endpoint = OUT / f'control-{os.getpid()}.json'
    with (OUT / ('narrow.log' if narrow else 'desktop.log')).open('w') as log:
        process = subprocess.Popen([str(binary), '--control', str(endpoint)],
            env={**os.environ, 'POLYMATH_NO_PREFS':'1', 'PDFCRAFT_SYSTEM_FONTS':'0', 'POLYMATH_DATA_DIR':str((OUT / f'app-data-{time.time_ns()}').resolve())}, stdout=log, stderr=log)
        app = Native(binary, helper, OUT, report)
        app.process = process
        def activate(*args):
            subprocess.run(['osascript', '-e', f'tell application "System Events" to set frontmost of first application process whose unix id is {process.pid} to true'],
                check=True, capture_output=True, timeout=20)
            time.sleep(.2)
        app.activate = activate
        app.raise_window = activate
        native_event = app.event
        def owned_event(kind, *args):
            for attempt in range(3):
                activate()
                try:
                    return native_event(kind, *args)
                except RuntimeError as error:
                    if 'not foreground' not in str(error) or attempt == 2:
                        raise
        app.event = owned_event
        def call(method, params=None):
            return bridge.request(endpoint, method, params)
        def key(code, mods=''):
            call('ui.key', {'key': {48:'Tab', 53:'Escape'}[code]})
            time.sleep(.25)
        native_click_text = app.click_text
        def click_control(label, **kwargs):
            if label in ('Dark', 'Create a custom voice'):
                call('ui.click', {'label':label})
            else:
                native_click_text(label, **kwargs)
        app.click_text = click_control
        try:
            deadline = time.monotonic() + 60
            while not endpoint.exists():
                if process.poll() is not None or time.monotonic() > deadline:
                    raise RuntimeError('Settings fixture did not start')
                time.sleep(.2)
            call('app.open', {'path':str(fixture)})
            if narrow:
                window_source = OUT / 'minimum-window.swift'
                window_source.write_text((ROOT / 'tests/native_window.swift').read_text().replace('width: 1200, height: 800', 'width: 980, height: 700'))
                window_helper = OUT / 'minimum-window'
                subprocess.run(['swiftc', str(window_source), '-o', str(window_helper)], check=True, capture_output=True, timeout=60)
                subprocess.run([str(window_helper), str(process.pid)], check=True, capture_output=True, timeout=20)
            call('app.settings', {'page':'appearance'})
            app.expect('narrow-appearance' if narrow else 'appearance-light', 'Done', 'Theme', 'Reduce motion')
            if not narrow:
                app.click_text('Dark', exact=True)
                assert call('app.inspect')['dark'] is True
                app.expect('appearance-dark', 'Done', 'Theme', 'Reduce motion')
                # Injected Tab exposes a visible focus state; Escape closes the modal.
                key(48)
                app.shot('keyboard-focus')
                key(53)
                app.expect_absent('escape-closed', 'Reduce motion')
                call('app.settings', {'page':'shortcuts'})
                app.expect('shortcuts', 'Open Reader', 'Change')
                app.click_text('Change', exact=True)
                app.expect('shortcut-recording', 'Press shortcut')
                key(53)
                app.expect_absent('shortcut-recording-ended', 'Press shortcut')
                app.expect('shortcut-cancelled', 'Done', 'Open Reader', 'Change')
                app.event('keymod', 53, '')
                app.expect_absent('shortcut-settings-closed', 'Open Reader')
                call('app.theme', {'dark':False})
            call('app.settings', {'page':'voice'})
            app.expect('narrow-voice' if narrow else 'voice-reading', 'Reading voice', 'Text to speech')
            # Scroll within the content to reach the secondary voice form.
            _, rects = app.shot('voice-before-scroll')
            b = app.window['bounds']
            app.event('scroll', b['X'] + b['Width']*.68, b['Y'] + b['Height']*.60, 0, -650, '', 'pixel')
            app.expect('narrow-voice-scrolled' if narrow else 'voice-scrolled', 'Create a custom voice')
            if not narrow:
                app.click_text('Create a custom voice')
                app.event('scroll', b['X'] + b['Width']*.68, b['Y'] + b['Height']*.60, 0, -350, '', 'pixel')
                app.expect('voice-form', 'Voice name', 'Language')
            key(53)
            app.expect_absent('narrow-closed' if narrow else 'voice-closed', 'Reading voice')
            assert call('app.inspect')['dirtyWorkspaces'] == []
        finally:
            if process.poll() is None:
                try:
                    call('app.quit')
                    process.wait(timeout=15)
                finally:
                    if process.poll() is None:
                        process.terminate()
                        process.wait(timeout=10)
            endpoint.unlink(missing_ok=True)
(OUT / 'report.json').write_text(json.dumps(report, indent=2))
print('PASS: theme selection, keyboard dismissal, shortcut capture, scrolling, custom voice disclosure and narrow Settings.')
