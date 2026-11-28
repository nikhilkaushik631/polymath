#!/usr/bin/env python3
"""Native ruler double-click and original Tabs dialog preserve inherited stop edits."""
import argparse
import hashlib
import json
from pathlib import Path
import time
import socket
import zipfile
import xml.etree.ElementTree as ET
from PIL import Image
from parity_native import APP, WORKSPACE, Native, fixtures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary', type=Path, default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper', type=Path, required=True)
    args = parser.parse_args()
    out = APP/'artifacts'/('writer-tabs-native-'+time.strftime('%Y%m%d-%H%M%S'))
    out.mkdir()
    document = fixtures(out/'fixtures')['office']
    with zipfile.ZipFile(document) as source:
        entries = {name: source.read(name) for name in source.namelist()}
    entries['word/document.xml'] = b'''<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:tabs><w:tab w:val="left" w:pos="720"/><w:tab w:val="left" w:pos="1440"/></w:tabs></w:pPr><w:r><w:t>Native ruler tabs</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr></w:body></w:document>'''
    with zipfile.ZipFile(document, 'w') as target:
        for name, content in entries.items(): target.writestr(name, content)
    original = hashlib.sha256(document.read_bytes()).hexdigest()
    report = {'checks': [], 'processes': [], 'synthetic_only': True,
              'binary_sha256': hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app = Native(args.binary.resolve(), args.helper.resolve(), out, report)
    def inspect():
        endpoint=json.loads(app.endpoint.read_text())
        assert endpoint['host']=='127.0.0.1'
        with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as connection:
            connection.sendall((json.dumps({'id':5,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'writer'}})+'\n').encode())
            response=json.loads(connection.makefile('rb').readline(1024*1024))
        assert response.get('ok'),response.get('error')
        return response['result']
    def click_label(label):
        for attempt in range(2):
            app.raise_window();image,_=app.shot('locate-'+label.lower())
            boxes=json.loads(app.call('ocr-phrase',str(image),label))
            assert boxes,'Missing visible dialog control '+label
            box=max(boxes,key=lambda b:b['y']);bounds=app.window['bounds']
            try:
                app.event('click',bounds['X']+(box['x']+box['width']/2)*bounds['Width'],bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
                return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    try:
        app.launch(['--light', '--workspace', 'writer', str(document)], '1500x900')
        app.expect('open', 'ruler tabs')
        app.raise_window()
        screenshot, _ = app.shot('locate-paper-and-ruler')
        image = Image.open(screenshot).convert('RGB')
        row = int(image.height*.68)
        white = lambda x,y: min(image.getpixel((x,y))) >= 252
        center = image.width//2
        assert white(center,row), 'Native paper not found at expected viewport center'
        left=right=center
        while left>0 and white(left-1,row): left-=1
        while right+1<image.width and white(right+1,row): right+=1
        top=row
        while top>0 and white(center,top-1): top-=1
        bounds=app.window['bounds']
        # Letter page, 72pt left margin and the first existing stop at36pt.
        # The marker sits5px above the ruler bottom; the paper gap is25px.
        x=bounds['X']+(left+(72+36)/612*(right-left))*bounds['Width']/image.width
        y=bounds['Y']+top*bounds['Height']/image.height-30.0
        assert right-left>image.width*.4 and top>image.height*.25
        report['ruler_target']={'x':x,'y':y,'paper_pixels':[left,top,right]}
        state=inspect();report['before_click']=state
        markers=state.get('rulerTabs',{}).get('bounds',[])
        if markers:
            marker=min(markers,key=lambda b:b['index']);paper=state['pageBounds']
            # Read-only layout resolves the exact interactive rectangle. The
            # actual screenshot determines the native titlebar/content offset.
            dx=left*bounds['Width']/image.width-paper['x']
            dy=top*bounds['Height']/image.height-paper['y']
            x=bounds['X']+dx+marker['x']+marker['width']/2
            y=bounds['Y']+dy+marker['y']+marker['height']/2
            report['ruler_target']['measured_hit_center']={'x':x,'y':y}
        app.event('doubleclick',x,y)
        report['after_click']=inspect()
        click=report['after_click'].get('rulerTabs',{}).get('lastClick')
        assert click and click[1]>=2, 'Ruler marker did not receive the second click: '+json.dumps({'target':report['ruler_target'],'before':report['before_click']['rulerTabs'],'after':report['after_click']['rulerTabs']})
        app.expect('tabs-dialog','Tab stop position','Default tab stops','Alignment','Leader','Clear All')
        click_label('Right')
        click_label('Set')
        click_label('OK')
        saved=app.save_as('tabs-edited.docx')
        with zipfile.ZipFile(saved) as archive:
            tree=ET.fromstring(archive.read('word/document.xml'))
        ns={'w':'http://schemas.openxmlformats.org/wordprocessingml/2006/main'}
        stops=[(int(e.attrib['{'+ns['w']+'}pos']),e.attrib['{'+ns['w']+'}val']) for e in tree.findall('.//w:tabs/w:tab',ns)]
        assert (720,'right') in stops and (1440,'left') in stops, stops
        assert hashlib.sha256(document.read_bytes()).hexdigest()==original
        report['checks'].append({'name':'native-ruler-tabs-save','status':'passed','stops':stops,'path':str(saved)})
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
