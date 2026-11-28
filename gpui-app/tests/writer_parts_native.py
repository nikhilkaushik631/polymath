#!/usr/bin/env python3
"""Synthetic Writer equation/header typing through native ribbon and keyboard."""
import argparse
import hashlib
import json
from pathlib import Path
import time
import zipfile
import xml.etree.ElementTree as ET
from parity_native import APP, WORKSPACE, Native
from writer_pages_native import query


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path, required=True)
    args = parser.parse_args()
    out = APP/'artifacts'/('writer-parts-native-'+time.strftime('%Y%m%d-%H%M%S'))
    out.mkdir()
    report = {'checks': [], 'processes': [], 'synthetic_only': True,
              'binary_sha256': hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app = Native(args.binary.resolve(), args.helper.resolve(), out, report)

    def click(phrase):
        for attempt in range(2):
            app.raise_window()
            image, _ = app.shot('locate-'+phrase.lower().replace(' ', '-'))
            boxes = json.loads(app.call('ocr-phrase', str(image), phrase))
            if not boxes and attempt == 0 and phrase in ('Equation', 'Header'):
                bounds = app.window['bounds']
                app.event('scroll', bounds['X']+bounds['Width']-180, bounds['Y']+300,
                          -900 if phrase == 'Equation' else 900, 0)
                continue
            assert boxes, 'Missing visible control: '+phrase
            exact = [box for box in boxes if box['text'] == phrase]
            box = max(exact or boxes, key=lambda box: box['y'])
            bounds = app.window['bounds']
            try:
                app.event('click', bounds['X']+(box['x']+box['width']/2)*bounds['Width'],
                          bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
                return
            except RuntimeError as error:
                if not app._refused_main_window_input(error, attempt): raise

    try:
        app.launch(['--light', '--workspace', 'writer'], '1500x900')
        click('Insert'); click('Equation')
        app.text('x+7')
        equation = query(app, 'equation.get')
        assert 'x' in equation['latex'] and '7' in equation['latex'], equation
        assert equation['editing'], equation
        report['checks'].append({'name': 'native-structured-equation-input', 'value': equation, 'status': 'passed'})
        app.shot('equation-typed')
        app.key(51)
        equation = query(app, 'equation.get')
        assert '7' not in equation['latex'], equation
        app.key(6, 'cmd')
        equation = query(app, 'equation.get')
        assert '7' in equation['latex'], equation
        app.key(53)
        click('Insert'); click('Header'); click('Blank')
        app.text('Native header proof ')
        app.shot('header-typed')
        saved = app.save_as('equation-header.docx')
        with zipfile.ZipFile(saved) as archive:
            body = archive.read('word/document.xml').decode()
            headers = '\n'.join(archive.read(name).decode() for name in archive.namelist()
                                if name.startswith('word/header') and name.endswith('.xml'))
        equations = ET.fromstring(body).findall('.//{http://schemas.openxmlformats.org/officeDocument/2006/math}oMath')
        assert any('x+7' in ''.join(e.itertext()) for e in equations), 'Saved DOCX lost structured equation'
        assert 'Native header proof' in headers, 'Native typing did not remain in the header story'
        assert 'Native header proof' not in body, 'Header typing leaked into the body story'
        report['checks'].append({'name': 'native-header-and-equation-docx-save', 'path': str(saved), 'status': 'passed'})
        report['status'] = 'passed'
    except BaseException as error:
        report.update(status='failed', error=str(error)); raise
    finally:
        app.stop()
        (out/'report.json').write_text(json.dumps(report, indent=2)+'\n')
        print(out/'report.json', flush=True)

if __name__ == '__main__': main()
