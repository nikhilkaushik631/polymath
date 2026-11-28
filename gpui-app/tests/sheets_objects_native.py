#!/usr/bin/env python3
"""Native chart insertion, ink gestures, retained undo and XLSX persistence."""
from __future__ import annotations
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time
from parity_native import APP, WORKSPACE, Native, fixtures, native_helper_source
from sheets_native import query


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path)
    parser.add_argument('--output', type=Path)
    args = parser.parse_args()
    output = (args.output or APP/'artifacts'/('sheets-objects-native-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    output.mkdir(parents=True, exist_ok=False)
    helper = args.helper
    if helper is None:
        source = output/'native-helper.swift'; source.write_text(native_helper_source())
        helper = output/'native-helper'
        subprocess.run(['/usr/bin/swiftc', '-O', str(source), '-o', str(helper)], check=True, capture_output=True, timeout=90)
    report = {'binary':str(args.binary), 'synthetic_only':True, 'checks':[], 'processes':[], 'setup_commands':[]}
    app = Native(args.binary.resolve(), helper.resolve(), output, report)
    files = fixtures(output/'fixtures')
    def check(name, condition):
        assert condition, name
        report['checks'].append({'name':name, 'status':'passed'})
    def model():
        return query(app, 'document.inspect', {})['sheets'][0]
    def phrase(text, name='locate', top=True):
        app.raise_window()
        path, _ = app.shot(name)
        boxes = json.loads(app.call('ocr-phrase', str(path), text))
        assert boxes, f'Visible control missing: {text}'
        box = (max if top else min)(boxes,key=lambda box:box['y'])
        bounds = app.window['bounds']
        return (bounds['X']+(box['x']+box['width']/2)*bounds['Width'],
                bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
    def click(text): app.event('click',*phrase(text))
    try:
        app.launch(['--light','--workspace','sheets',str(files['csv'])], '1100x800')
        app.expect('objects-start','Product','Apples')
        # Seed the data selection through the documented test bridge; insertion,
        # ink, undo, save and reopen below are actual native input.
        query(app,'selection.set',{'range':'A1:B3'})
        report['setup_commands'].append({'command':'selection.set','range':'A1:B3'})
        click('Insert'); click('Column Chart')
        check('Native Column Chart creates one retained chart', len(model()['charts']) == 1)
        time.sleep(1)
        app.shot('chart-rendered-light')
        app.key(6,'cmd'); check('Native undo removes chart',len(model()['charts']) == 0)
        app.key(6,'cmd+shift'); check('Native redo restores chart',len(model()['charts']) == 1)
        click('Draw'); click('Pen Blue')
        x,y = phrase('Product', 'ink-origin', top=False)
        app.event('drag',x+20,y+180,x+130,y+240)
        check('Native pen drag creates retained ink',model()['shapes'] == 1)
        app.shot('ink-rendered-light')
        app.key(6,'cmd'); check('Native undo removes ink',model()['shapes'] == 0)
        app.key(6,'cmd+shift'); check('Native redo restores ink',model()['shapes'] == 1)
        click('Select Objects'); click('Save As')
        time.sleep(.5); app.key(5,'cmd+shift'); time.sleep(.4)
        app.text(str(output)); app.key(36); time.sleep(.5)
        app.panel_shots('objects-save-folder-selected')
        app.key(0,'cmd'); app.text('native-objects.xlsx'); app.key(36)
        saved = output/'native-objects.xlsx'
        deadline = time.monotonic()+30
        while not saved.exists() and time.monotonic()<deadline: time.sleep(.2)
        check('Native Save As writes chart and ink workbook',saved.exists() and saved.stat().st_size>0)
        report['saved_output']={'path':str(saved),'sha256':hashlib.sha256(saved.read_bytes()).hexdigest()}
        app.launch(['--dark','--workspace','sheets',str(saved)],'1100x800')
        check('XLSX reopen retains chart',len(model()['charts']) == 1)
        check('XLSX reopen retains ink',model()['shapes'] == 1)
        app.expect('objects-reopened-dark','Product','Apples')
        app.launch(['--light','--workspace','sheets',str(saved)],'640x600')
        check('Narrow reopen retains both objects',len(model()['charts']) == 1 and model()['shapes'] == 1)
        app.expect('objects-reopened-narrow','Product','Ready')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error)); raise
    finally:
        app.stop()
        (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
        print(output/'report.json',flush=True)

if __name__=='__main__': main()
