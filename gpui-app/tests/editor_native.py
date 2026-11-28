#!/usr/bin/env python3
"""Exercise retained GPUI editor sessions with synthetic content and native input."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import socket
import time

from parity_native import APP, WORKSPACE, Native, inspect_office, native_helper_source


def writer_text(app):
    endpoint = json.loads(app.endpoint.read_text())
    if endpoint.get('host') != '127.0.0.1':
        raise AssertionError('Test control is not loopback-only')
    with socket.create_connection(('127.0.0.1', int(endpoint['port'])), timeout=5) as connection:
        connection.settimeout(5)
        connection.sendall((json.dumps({'id': 2, 'token': endpoint['token'], 'method': 'engine.execute',
            'params': {'workspace': 'writer', 'command': 'document.text', 'params': {}}})+'\n').encode())
        response = json.loads(connection.makefile('rb').readline(1024*1024))
    if not response.get('ok'):
        raise AssertionError(response.get('error'))
    return response['result']['text']


def expect_writer_text(app, name, marker, present=True):
    deadline = time.monotonic() + 15
    while True:
        text = writer_text(app)
        if (marker in text) == present:
            screenshot, _ = app.shot(name)
            app.report['checks'].append({'name': name, 'status': 'passed',
                'verification': 'read-only document.text after native input',
                'expected_present': present, 'expected': marker, 'screenshot': str(screenshot)})
            return
        if time.monotonic() >= deadline:
            raise AssertionError(f'{name}: native document text mismatch: {text!r}')
        time.sleep(.1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path)
    parser.add_argument('--output', type=Path)
    parser.add_argument('--case', choices=['writer', 'sheets', 'slides'], default='writer')
    args = parser.parse_args()
    output = (args.output or APP/'artifacts'/('editor-native-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    output.mkdir(parents=True, exist_ok=False)
    helper = args.helper
    if helper is None:
        source = output/'native-helper.swift'
        source.write_text(native_helper_source())
        helper = output/'native-helper'
        subprocess.run(['/usr/bin/swiftc', '-O', str(source), '-o', str(helper)], check=True, capture_output=True, timeout=90)
    binary = args.binary.resolve()
    report = {'binary': str(binary), 'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest(),
              'synthetic_only': True, 'checks': [], 'processes': [], 'saved_outputs': [],
              'scope': 'Direct input, undo/redo, Save As, current-path Save and reopen; full feature parity is separate.'}
    app = Native(binary, helper.resolve(), output, report)
    kind = args.case
    marker = {'writer': 'Native writer edit', 'sheets': '42', 'slides': 'Native slide edit'}[kind]
    try:
        app.launch(['--light', '--workspace', kind])
        app.expect(kind+'-open', kind.title(), 'Save As')
        if kind == 'writer':
            # Click within the paper, below the ribbon. The engine resolves the
            # closest paragraph position even when the document is empty.
            app.click_window(400, 470)
        else:
            app.click_input_after('A1' if kind == 'sheets' else 'Edit text')
        app.text(marker)
        if kind != 'writer':
            app.key(36)
        if kind == 'writer': expect_writer_text(app, kind+'-edited', marker)
        else: app.expect(kind+'-edited', marker)
        app.key(6, 'cmd')
        if kind == 'writer': expect_writer_text(app, kind+'-undo', marker, False)
        else: app.expect_absent(kind+'-undo', marker)
        app.key(6, 'cmd+shift')
        if kind == 'writer': expect_writer_text(app, kind+'-redo', marker)
        else: app.expect(kind+'-redo', marker)
        extension = {'writer': 'docx', 'sheets': 'xlsx', 'slides': 'pptx'}[kind]
        saved = app.save_as(kind+'-saved.'+extension)
        inspect_office(saved, marker)
        report['saved_outputs'].append({'path': str(saved), 'initial_sha256': hashlib.sha256(saved.read_bytes()).hexdigest(), 'contains': marker})
        if kind == 'writer':
            before = hashlib.sha256(saved.read_bytes()).hexdigest()
            app.click_window(400, 470)
            app.key(124, 'cmd')
            app.text(' AutoSave proof')
            deadline = time.monotonic() + 12
            while hashlib.sha256(saved.read_bytes()).hexdigest() == before:
                if time.monotonic() >= deadline:
                    raise AssertionError('AutoSave did not update the explicitly saved synthetic copy')
                time.sleep(.1)
            inspect_office(saved, 'AutoSave proof')
            report['checks'].append({'name': 'writer-autosave-after-explicit-save', 'status': 'passed'})
        app.launch(['--dark', '--workspace', kind, str(saved)])
        if kind == 'writer': expect_writer_text(app, kind+'-reopened-dark', marker)
        else: app.expect(kind+'-reopened-dark', marker)
        if kind == 'writer':
            # Replace only this run's synthetic copy; no repository fixture or
            # user original is used to exercise the current-path Save action.
            before = hashlib.sha256(saved.read_bytes()).hexdigest()
            app.click_window(400, 470)
            app.key(124, 'cmd')
            app.text(' Current path save')
            time.sleep(4)
            assert hashlib.sha256(saved.read_bytes()).hexdigest() == before, 'AutoSave modified a newly opened document before explicit Save'
            report['checks'].append({'name': 'writer-open-does-not-enable-autosave', 'status': 'passed'})
            app.key(1, 'cmd')
            deadline = time.monotonic() + 15
            while hashlib.sha256(saved.read_bytes()).hexdigest() == before:
                if time.monotonic() >= deadline:
                    raise AssertionError('Cmd-S did not update the synthetic current document')
                time.sleep(.1)
            inspect_office(saved, 'Current path save')
            expect_writer_text(app, kind+'-current-path-saved', 'Current path save')
            report['checks'].append({'name': 'writer-current-path-save', 'passed': True})
        app.launch(['--light', '--workspace', kind, str(saved)], '640x600')
        app.expect(kind+'-reopened-narrow', kind.title(), 'Save As')
        report['saved_outputs'][-1]['sha256'] = hashlib.sha256(saved.read_bytes()).hexdigest()
        report['status'] = 'passed'
    except BaseException as error:
        report.update(status='failed', error=str(error))
        raise
    finally:
        app.stop()
        (output/'report.json').write_text(json.dumps(report, indent=2)+'\n')
        print(output/'report.json', flush=True)


if __name__ == '__main__':
    main()
