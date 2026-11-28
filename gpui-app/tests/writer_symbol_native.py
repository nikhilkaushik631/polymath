#!/usr/bin/env python3
"""Original Symbol gallery, Unicode code selection and special characters through native input."""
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
    args=parser.parse_args();out=APP/'artifacts'/('writer-symbol-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        for attempt in range(5):
            app.raise_window();image,rects=app.shot('locate')
            boxes=[box for box in rects if box['text'].strip().casefold()==label.casefold()]
            if not boxes and label!='Symbol':boxes=json.loads(app.call('ocr-phrase',str(image),label))
            if label=='Insert' and lowest:boxes=[box for box in boxes if box['x']>.3 and box['y']<.5]
            if boxes:return (min if lowest else max)(boxes,key=lambda box:box['y'])
            if attempt==4:raise AssertionError('Missing visible control '+label)
            if label in ['Character code:','Special Characters','More Symbols'] or (label=='Insert' and lowest):
                closes=json.loads(app.call('ocr-phrase',str(image),'Close'));assert closes,'Cannot locate modal edge for guarded scroll'
                edge=max(closes,key=lambda box:box['y']);b=app.window['bounds']
                app.event('scroll',b['X']+(edge['x']+edge['width'])*b['Width']+10,b['Y']+b['Height']*.72,0,550 if label=='Special Characters' else -420)
                continue
            if label!='Symbol':raise AssertionError('Missing visible control '+label)
            tabs=json.loads(app.call('ocr-phrase',str(image),'Insert'));assert tabs,'Cannot locate ribbon for guarded scroll'
            tab=max(tabs,key=lambda box:box['y']);b=app.window['bounds']
            app.event('scroll',b['X']+b['Width']-130,b['Y']+(1-tab['y']-tab['height']/2)*b['Height']+55*1.25,-550,0)
    def click(label,lowest=False):
        for attempt in range(2):
            box=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def code(value):
        box=locate('Character code:');b=app.window['bounds']
        app.event('click',b['X']+(box['x']+box['width'])*b['Width']+42*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height']);app.key(0,'cmd');app.text(value)
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        app.click_text('Native office fixture');app.key(0,'cmd');app.text('Symbols: ')
        click('Insert');click('Symbol',lowest=True);click('More Symbols')
        app.expect('original-symbol-window','Special Characters','Subset')
        code('03A9');app.expect('unicode-greek-selection','U+03A9')
        code('D800');app.expect('invalid-unicode-retains-selection','U+03A9')
        code('03A9');click('Insert',lowest=True)
        app.expect('insert-keeps-symbol-window','Recently used symbols','Character code')
        click('Special Characters');click('Nonbreaking Space');click('Insert',lowest=True)
        click('Em Dash');click('Insert',lowest=True);click('Close',lowest=True)
        saved=app.save_as('symbols.docx')
        with zipfile.ZipFile(saved) as archive:tree=ET.fromstring(archive.read('word/document.xml'))
        text=''.join(tree.itertext());assert 'Symbols: Ω\u00a0—' in text,repr(text)
        report['checks'].append({'name':'unicode-special-characters-native-docx','status':'passed','path':str(saved)})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        click('Insert');click('Symbol',lowest=True);click('More Symbols')
        app.expect('recent-selection-retained','Recently used symbols')
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600')
        click('Insert');click('Symbol',lowest=True);click('More Symbols')
        app.expect('symbol-dark-narrow','Special Characters','Font','Subset')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
