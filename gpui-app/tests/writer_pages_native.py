#!/usr/bin/env python3
"""Native Writer page navigation and original View-ribbon acceptance."""
import argparse
import hashlib
import json
from pathlib import Path
import socket
import time
import zipfile

from parity_native import APP, WORKSPACE, Native, fixtures


def query(app, command):
    endpoint = json.loads(app.endpoint.read_text())
    assert endpoint['host'] == '127.0.0.1'
    with socket.create_connection(('127.0.0.1', endpoint['port']), timeout=5) as connection:
        connection.sendall((json.dumps({'id': 1, 'token': endpoint['token'],
            'method': 'engine.execute', 'params': {'workspace': 'writer',
            'command': command, 'params': {}}})+'\n').encode())
        response = json.loads(connection.makefile('rb').readline(1024*1024))
    assert response.get('ok'), response.get('error')
    return response['result']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path, required=True)
    args = parser.parse_args()
    out = APP/'artifacts'/('writer-pages-native-'+time.strftime('%Y%m%d-%H%M%S'))
    out.mkdir()
    files = fixtures(out/'fixtures')
    document = files['office']
    with zipfile.ZipFile(document) as source:
        entries = {name: source.read(name) for name in source.namelist()}
    paragraphs = []
    for index, marker in enumerate(['First page marker', 'Second page marker', 'Third page marker']):
        page_break = '<w:pPr><w:pageBreakBefore/></w:pPr>' if index else ''
        paragraphs.append(f'<w:p>{page_break}<w:r><w:rPr><w:rFonts w:ascii="Inter" w:hAnsi="Inter"/><w:sz w:val="32"/></w:rPr><w:t>{marker}</w:t></w:r></w:p>')
    entries['word/document.xml'] = ('<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>'+''.join(paragraphs)+'<w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720"/></w:sectPr></w:body></w:document>').encode()
    with zipfile.ZipFile(document, 'w') as target:
        for name, content in entries.items(): target.writestr(name, content)
    source_hash = hashlib.sha256(document.read_bytes()).hexdigest()
    report = {'checks': [], 'processes': [], 'synthetic_only': True,
              'binary_sha256': hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app = Native(args.binary.resolve(), args.helper.resolve(), out, report)

    def click_phrase(phrase):
        for attempt in range(2):
            app.raise_window()
            screenshot, _ = app.shot('locate-'+phrase.lower().replace(' ', '-'))
            boxes = json.loads(app.call('ocr-phrase', str(screenshot), phrase))
            assert boxes, f'Visible native control missing: {phrase}'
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
        app.launch(['--light', '--workspace', 'writer', str(document)], '1500x900')
        app.expect('three-page-open', 'First', 'marker', 'Page 1 of 3')
        app.click_text('First')
        app.key(121)
        app.expect('native-page-down', 'Second', 'marker', 'Page 2 of 3')
        app.key(121)
        app.expect('native-third-page', 'Third', 'marker', 'Page 3 of 3')
        app.key(116); app.key(116)
        app.expect('native-page-up', 'First', 'marker', 'Page 1 of 3')
        click_phrase('View')
        click_phrase('One Page')
        assert query(app, 'view.state')['fit'] == 'onePage'
        app.shot('one-page-fit')
        click_phrase('Multiple Pages')
        assert query(app, 'view.state')['fit'] == 'multiplePages'
        app.expect('multiple-pages-fit', 'Second', 'Third', 'marker')
        click_phrase('Page Width')
        assert query(app, 'view.state')['fit'] == 'pageWidth'
        app.shot('page-width-fit')
        before = query(app, 'view.state')['ruler']
        click_phrase('Ruler')
        assert query(app, 'view.state')['ruler'] != before
        click_phrase('Ruler')
        assert query(app, 'view.state')['ruler'] == before
        click_phrase('Gridlines')
        assert query(app, 'view.state')['gridlines'] is True
        app.shot('rulers-and-gridlines')
        assert hashlib.sha256(document.read_bytes()).hexdigest() == source_hash
        report['checks'].append({'name': 'native-fit-ruler-grid-controls', 'status': 'passed'})
        app.launch(['--dark', '--workspace', 'writer', str(document)], '640x600')
        app.expect('dark-narrow-pages', 'Writer', 'Page 1 of 3')
        report['status'] = 'passed'
    except BaseException as error:
        report.update(status='failed', error=str(error))
        raise
    finally:
        app.stop()
        (out/'report.json').write_text(json.dumps(report, indent=2)+'\n')
        print(out/'report.json', flush=True)


if __name__ == '__main__':
    main()
