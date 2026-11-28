#!/usr/bin/env python3
"""Native original Writer Font dialog, selected text formatting and saved DOCX."""
import argparse
import hashlib
import json
import os
import time
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, fixtures
from writer_pages_native import query


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    parser.add_argument('--continue-after-escape-defect',action='store_true')
    parser.add_argument('--key-diagnostics',action='store_true',help='Enable the app’s opt-in key routing diagnostics for this test process only')
    args=parser.parse_args()
    if args.key_diagnostics: os.environ['POLYMATH_GPUI_KEY_DIAGNOSTICS']='1'
    out=APP/'artifacts'/('writer-font-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        app.raise_window();image,_=app.shot('locate')
        boxes=json.loads(app.call('ocr-phrase',str(image),label))
        if not boxes and label=='OK':
            b=app.window['bounds'];app.event('scroll',b['X']+b['Width']*.62,b['Y']+b['Height']*.7,0,-520)
            image,_=app.shot('dialog-scrolled');boxes=json.loads(app.call('ocr-phrase',str(image),label))
        assert boxes,'Missing visible Font dialog control '+label
        return (min if lowest else max)(boxes,key=lambda box:box['y'])
    def click(label,offset=0,lowest=False):
        for attempt in range(2):
            box=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width']+offset,b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def field(label,text):
        box=locate(label);b=app.window['bounds']
        app.event('click',b['X']+box['x']*b['Width']+150*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height'])
        app.key(0,'cmd');app.text(text)
    def props(path):
        with zipfile.ZipFile(path) as archive:tree=ET.fromstring(archive.read('word/document.xml'))
        ns={'w':'http://schemas.openxmlformats.org/wordprocessingml/2006/main'}
        return tree.find('.//w:rPr',ns),ns
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        app.click_text('Native office fixture');app.key(0,'cmd')
        original_format=query(app,'format.state')
        # The preceding Font group ends where Paragraph's208px group begins;
        # its original launcher center is11px before that shared edge.
        click('Paragraph',-(208/2+11)*1.25,lowest=True)
        app.expect('original-font-dialog','Font color','Spacing (pt)','Effects','Preview')
        field('Size:','32');app.key(53)
        assert query(app,'format.state')==original_format,'Escape changed selected document formatting'
        image,_=app.shot('font-cancelled')
        if json.loads(app.call('ocr-phrase',str(image),'Font color:')):
            report['checks'].append({'name':'native-font-escape-cancel','status':'failed','error':'Escape left the focused native Font field open'})
            assert args.continue_after_escape_defect,'Escape did not close Font window'
            click('Close');assert query(app,'format.state')==original_format
        else:
            report['checks'].append({'name':'native-font-escape-cancel','status':'passed'})
        click('Paragraph',-(208/2+11)*1.25,lowest=True)
        field('Font:','Aptos');field('Size:','24');field('Font color:','#276FAB');field('Spacing (pt):','NaN')
        click('OK',lowest=True);app.expect('invalid-spacing-keeps-font-dialog','character spacing')
        field('Spacing (pt):','1.5');click('Bold');click('Italic');click('Underline')
        app.shot('live-font-preview')
        field('Spacing (pt):','1.5');app.key(36)
        app.text('!');app.key(6,'cmd')
        saved=app.save_as('font-edited.docx');p,ns=props(saved);w='{'+ns['w']+'}'
        assert p is not None
        with zipfile.ZipFile(saved) as archive:
            tree=ET.fromstring(archive.read('word/document.xml'))
        assert 'Native office fixture' in ''.join(tree.itertext()),'Modal submission did not restore canvas typing/undo'
        report['checks'].append({'name':'native-font-enter-canvas-type-undo','status':'passed'})
        assert p.find('w:sz',ns).get(w+'val')=='48',ET.tostring(p)
        assert p.find('w:color',ns).get(w+'val').upper()=='276FAB',ET.tostring(p)
        assert p.find('w:spacing',ns).get(w+'val')=='30',ET.tostring(p)
        assert all(p.find('w:'+name,ns) is not None for name in ('b','i','u')),ET.tostring(p)
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        report['checks'].append({'name':'native-font-selected-text-save','status':'passed','path':str(saved),'properties':ET.tostring(p).decode()})
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600')
        app.expect('font-reopen-dark-narrow','Native office fixture')
        report['status']='failed' if any(check.get('status')=='failed' for check in report['checks']) else 'passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop()
        if args.key_diagnostics:
            report['key_diagnostics']=[line for log in sorted(out.glob('process-*.log')) for line in log.read_text(errors='replace').splitlines() if 'close-shortcut' in line]
        (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
