#!/usr/bin/env python3
"""Native Sheets grid editing, model selection, undo, formulas, save and reopen."""
from __future__ import annotations
import argparse
import hashlib
import json
from pathlib import Path
import socket
import subprocess
import time
from parity_native import APP, WORKSPACE, Native, fixtures, native_helper_source


def query(app: Native, command: str, params: dict):
    endpoint = json.loads(app.endpoint.read_text())
    assert endpoint['host'] == '127.0.0.1'
    request = {'id': 1, 'token': endpoint['token'], 'method': 'engine.execute',
               'params': {'workspace': 'sheets', 'command': command, 'params': params}}
    with socket.create_connection((endpoint['host'], endpoint['port']), timeout=5) as stream:
        stream.sendall((json.dumps(request)+'\n').encode())
        response = json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok'), response.get('error')
    return response.get('result')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    output = (args.output or APP/'artifacts'/('sheets-native-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    output.mkdir(parents=True, exist_ok=False)
    helper = args.helper
    if helper is None:
        source = output/'native-helper.swift'; source.write_text(native_helper_source())
        helper = output/'native-helper'
        subprocess.run(['/usr/bin/swiftc', '-O', str(source), '-o', str(helper)], check=True, capture_output=True, timeout=90)
    binary = args.binary.resolve()
    files = fixtures(output/'fixtures')
    report = {'binary':str(binary), 'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
              'synthetic_only':True, 'checks':[], 'processes':[], 'saved_outputs':[]}
    app = Native(binary, helper.resolve(), output, report)
    def cell(address, expected):
        result = query(app, 'cell.get', {'cell':address})
        assert result['text'] == expected, (address, result, expected)
        report['checks'].append({'name':address+' model value', 'expected':expected, 'status':'passed'})
    def click_cell(row: int, col: int):
        # Locate the visible A1 content; the fixture uses the engine's standard
        # 64-point columns and 20-point rows at 100% zoom (125% chrome × 0.8 grid).
        path, _ = app.shot('grid-cell-locate')
        anchors = json.loads(app.call('ocr-phrase',str(path),'Product'))
        assert anchors, 'A1 must be visible before grid input'
        anchor = min(anchors, key=lambda box: box['y'])
        bounds = app.window['bounds']
        x = bounds['X']+(anchor['x']+anchor['width']/2)*bounds['Width']+col*64
        y = bounds['Y']+(1-anchor['y']-anchor['height']/2)*bounds['Height']+row*20
        app.event('click', x, y)
    def click_phrase(phrase):
        path, _ = app.shot('ribbon-phrase-locate')
        boxes = json.loads(app.call('ocr-phrase',str(path),phrase))
        assert boxes, f'Visible ribbon command not found: {phrase}'
        box=max(boxes,key=lambda box:box['y']); bounds=app.window['bounds']
        app.event('click',bounds['X']+(box['x']+box['width']/2)*bounds['Width'],
                  bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
    try:
        app.launch(['--light', '--workspace', 'sheets', str(files['csv'])])
        app.expect('sheets-open', 'Product', 'Apples', 'Sheet', 'Ready')
        click_cell(1, 0)
        app.text('42'); app.key(36)
        cell('A2', '42')
        app.key(6, 'cmd'); cell('A2', 'Apples')
        app.key(6, 'cmd+shift'); cell('A2', '42')
        click_cell(1, 1)
        app.text('=A2*2'); app.key(36)
        cell('B2', '84')
        app.expect('sheets-formula', '42', '84')
        click_cell(1, 1); app.key(11, 'cmd')
        assert query(app, 'cell.get', {'cell':'B2'})['style']['font']['bold'] is True
        report['checks'].append({'name':'Native bold applies to selected B2', 'status':'passed'})
        app.click_text('View', exact=True)
        click_phrase('Freeze Top Row')
        app.expect('sheets-frozen', 'Product', '84')
        assert query(app, 'document.inspect', {})['sheets'][0]['freeze'] == [1,0]
        report['checks'].append({'name':'Native Freeze Top Row updates retained sheet', 'status':'passed'})
        # Save through the native editor shortcut: OCR may combine the compact
        # quick-access label and neighboring document title into one text box.
        click_phrase('Save As'); time.sleep(.6)
        app.key(5, 'cmd+shift'); time.sleep(.4)
        app.text(str(output)); app.key(36); time.sleep(.5)
        app.panel_shots('sheets-save-folder-selected')
        app.key(0, 'cmd'); app.text('native-sheet.xlsx'); app.key(36)
        saved = output/'native-sheet.xlsx'
        deadline = time.monotonic()+30
        while not saved.exists() and time.monotonic()<deadline: time.sleep(.3)
        assert saved.exists() and saved.stat().st_size > 0, 'Native Save As did not publish workbook'
        report['saved_outputs'].append({'path':str(saved), 'sha256':hashlib.sha256(saved.read_bytes()).hexdigest()})
        app.launch(['--dark', '--workspace', 'sheets', str(saved)])
        cell('A2','42'); cell('B2','84')
        app.expect('sheets-reopened-dark','Product','42','84')
        before_save = hashlib.sha256(saved.read_bytes()).hexdigest()
        click_cell(1, 0); app.text('50'); app.key(36)
        cell('A2','50'); cell('B2','100')
        app.key(1, 'cmd')
        deadline=time.monotonic()+30
        while hashlib.sha256(saved.read_bytes()).hexdigest()==before_save and time.monotonic()<deadline: time.sleep(.3)
        assert hashlib.sha256(saved.read_bytes()).hexdigest()!=before_save, 'Cmd-S did not update synthetic workbook'
        report['checks'].append({'name':'Cmd-S saves current synthetic workbook', 'status':'passed'})
        app.launch(['--light', '--workspace', 'sheets', str(saved)], '640x600')
        cell('A2','50'); cell('B2','100')
        assert query(app, 'document.inspect', {})['sheets'][0]['zoom'] == 100
        app.expect('sheets-reopened-narrow','Product','50','100','Ready')
        report['checks'].append({'name':'Narrow view retains 100 percent zoom', 'status':'passed'})
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error)); raise
    finally:
        app.stop(); (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
        print(output/'report.json',flush=True)

if __name__ == '__main__': main()
