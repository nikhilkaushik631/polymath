#!/usr/bin/env python3
"""Original Writer Styles management, document style assignment and native round trip."""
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
    parser.add_argument('--keyboard-only',action='store_true',help='Only verify style-row keyboard activation and unchanged document state')
    args=parser.parse_args();out=APP/'artifacts'/('writer-styles-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        for attempt in range(5):
            app.raise_window();image,rects=app.shot('locate')
            boxes=[box for box in rects if box['text'].strip().rstrip('.…').casefold()==label.casefold()]
            if not boxes or lowest:boxes=json.loads(app.call('ocr-phrase',str(image),label))
            if boxes:return (min if lowest else max)(boxes,key=lambda box:box['y'])
            if attempt==4:raise AssertionError('Missing visible control '+label)
            if label in ['Native Acceptance','Style Inspector']:
                b=app.window['bounds'];app.event('scroll',b['X']+b['Width']-80,b['Y']+b['Height']*.72,0,-500 if label=='Native Acceptance' else 600);continue
            closes=json.loads(app.call('ocr-phrase',str(image),'Close'));assert closes,'No visible modal edge'
            edge=max(closes,key=lambda box:box['y']);b=app.window['bounds']
            app.event('scroll',b['X']+(edge['x']+edge['width'])*b['Width']+10,b['Y']+b['Height']*.72,0,-340)
    def click(label,lowest=False):
        for attempt in range(2):
            box=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def field(label,value):
        box=locate(label);b=app.window['bounds']
        app.event('click',b['X']+box['x']*b['Width']+190*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height']);app.key(0,'cmd');app.text(value)
    search_text='Search commands and help'
    def search(command):
        nonlocal search_text
        click(search_text);app.key(0,'cmd');app.text(command);search_text=command;click(command,True)
    w='{http://schemas.openxmlformats.org/wordprocessingml/2006/main}'
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        search('Manage Styles');app.expect('manage-original','Sort order','As Recommended','Show in the Styles gallery','Hide from style lists')
        # Anchor focus on the sort control, close its menu, then traverse the
        # actual style rows. Space selects the character style; retained focus
        # lets Tab/Enter select the following paragraph style without a mouse.
        click('As Recommended');click('As Recommended')
        app.key(48);app.key(48);app.key(49)
        app.expect('style-row-space-selection','Character style')
        app.key(48);app.key(36)
        app.expect('style-row-enter-retains-focus','Paragraph style','Space after:','Based on: Normal')
        app.expect('keyboard-style-selection-keeps-document-clean','Saved')
        if args.keyboard_only:
            report['status']='passed';return
        click('New Style');field('Name:','Native Acceptance');click('OK',True)
        app.expect('new-style-retained-selection','Native Acceptance');click('Modify')
        field('Size:','NaN');click('OK',True);app.expect('invalid-size-retains-form','Enter a font size')
        field('Size:','18');field('Color:','#276FAB');click('Bold');click('OK',True)
        app.expect('modified-style-description','18 pt','Bold','276FAB');click('Close',True)
        saved=app.save_as('styles.docx')
        with zipfile.ZipFile(saved)as archive:styles=ET.fromstring(archive.read('word/styles.xml'))
        style=next(item for item in styles.findall(w+'style') if item.find(w+'name') is not None and item.find(w+'name').get(w+'val')=='Native Acceptance')
        style_id=style.get(w+'styleId');assert style.find('.//'+w+'sz').get(w+'val')=='36';assert style.find('.//'+w+'color').get(w+'val').upper()=='276FAB';assert style.find('.//'+w+'b') is not None
        report['checks'].append({'name':'create-modify-validation-and-docx-style-definition','status':'passed','style_id':style_id})
        search('Styles Pane');app.expect('original-styles-pane','Current style','Update to Match','Manage Styles','Style Inspector')
        click('Native Acceptance');app.key(1,'cmd');time.sleep(1)
        with zipfile.ZipFile(saved)as archive:document=ET.fromstring(archive.read('word/document.xml'))
        assert any(item.get(w+'val')==style_id for item in document.iter(w+'pStyle'))
        click('Style Inspector');app.expect('four-level-inspector','Paragraph','Characters','Direct formatting','Clear All')
        report['checks'].append({'name':'native-styles-pane-assignment-and-inspector','status':'passed'})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600');app.expect('styles-dark-narrow','styles')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
