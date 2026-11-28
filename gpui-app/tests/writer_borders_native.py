#!/usr/bin/env python3
"""Native original Borders and Shading window, multi-tab save and grouped undo."""
import argparse
import hashlib
import json
import time
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, fixtures


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    args=parser.parse_args();out=APP/'artifacts'/('writer-borders-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def click(label,lowest=False):
        for attempt in range(2):
            app.raise_window();image,_=app.shot('locate')
            boxes=json.loads(app.call('ocr-phrase',str(image),label))
            if not boxes and label.endswith(' pt'):boxes=[value for value in json.loads(app.call('ocr-rects',str(image))) if value['text'].replace(' ','').startswith(label.replace(' ',''))]
            if not boxes and label=='Page Borders':boxes=json.loads(app.call('ocr-phrase',str(image),'Borders'))
            assert boxes,'Missing visible border control '+label
            box=(min if lowest else max)(boxes,key=lambda b:b['y']);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def document(path):
        with zipfile.ZipFile(path)as archive:return ET.fromstring(archive.read('word/document.xml'))
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        click('Design');click('Page Borders')
        app.expect('original-border-window','Borders and Shading','Setting','Preview','Whole document')
        click('Box');click('Single');click('Double');click('0.5 pt');click('1.5 pt')
        click('Borders',lowest=True);click('Shadow');click('Single');click('Double');click('0.5 pt');click('1.5 pt')
        click('Shading',lowest=True);click('No Color')
        click('Type here');app.text('276FAB')
        app.shot('paragraph-page-fill-preview');click('OK',lowest=True)
        saved=app.save_as('borders-edited.docx')
        tree=document(saved);ns={'w':'http://schemas.openxmlformats.org/wordprocessingml/2006/main'};w='{'+ns['w']+'}'
        para=tree.find('.//w:pPr',ns);border=para.find('w:pBdr',ns)
        assert border is not None,ET.tostring(tree)
        assert border.find('w:top',ns).get(w+'val')=='double',ET.tostring(border)
        assert border.find('w:top',ns).get(w+'sz')=='12',ET.tostring(border)
        assert border.find('w:bottom',ns).get(w+'sz')=='24',ET.tostring(border)
        assert para.find('w:shd',ns).get(w+'fill').upper()=='276FAB',ET.tostring(para)
        page=tree.find('.//w:sectPr/w:pgBorders',ns)
        assert page is not None and page.find('w:top',ns).get(w+'val')=='double',ET.tostring(tree)
        report['checks'].append({'name':'native-border-page-fill-save','status':'passed','path':str(saved)})
        before_undo=hashlib.sha256(saved.read_bytes()).hexdigest()
        app.key(6,'cmd');app.key(1,'cmd')
        deadline=time.monotonic()+12
        while time.monotonic()<deadline and hashlib.sha256(saved.read_bytes()).hexdigest()==before_undo:time.sleep(.1)
        assert hashlib.sha256(saved.read_bytes()).hexdigest()!=before_undo,'Current-path Save did not publish the undo'
        tree=document(saved)
        assert tree.find('.//w:pPr/w:pBdr',ns)is None and tree.find('.//w:pPr/w:shd',ns)is None and tree.find('.//w:sectPr/w:pgBorders',ns)is None,ET.tostring(tree)
        report['checks'].append({'name':'native-border-tabs-one-undo','status':'passed'})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600');app.expect('border-reopen-dark-narrow','Native office fixture')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
