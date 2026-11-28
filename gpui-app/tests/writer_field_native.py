#!/usr/bin/env python3
"""Original Quick Parts Field window: options, field codes and native DOCX round trip."""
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
    args=parser.parse_args();out=APP/'artifacts'/('writer-field-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        for attempt in range(5):
            app.raise_window();image,rects=app.shot('locate')
            boxes=[box for box in rects if box['text'].strip().rstrip('.…').casefold()==label.casefold()]
            if not boxes and label not in ['Symbol','Field']:boxes=json.loads(app.call('ocr-phrase',str(image),label))
            if boxes:return (min if lowest else max)(boxes,key=lambda box:box['y'])
            if label=='i, ii, iii':
                upper=[box for box in rects if box['text'].replace(' ','').startswith('A,B,C')]
                arabic=[box for box in rects if box['text'].replace(' ','').startswith('1,2,3')]
                if upper and arabic:
                    row=max(upper,key=lambda box:box['y']).copy();above=max(arabic,key=lambda box:box['y'])
                    step=(above['y']-row['y'])/2;assert .02<step<.09
                    row['y']-=step;report.setdefault('locator_notes',[]).append('Vision omitted lowercase Roman sample; selected next visible row below A,B,C using measured menu row spacing.')
                    return row
            if attempt==4:raise AssertionError('Missing visible control '+label)
            b=app.window['bounds']
            if label=='Numbering':
                anchors=json.loads(app.call('ocr-phrase',str(image),'Categories:'));assert anchors,'Category menu anchor missing'
                anchor=max(anchors,key=lambda box:box['y'])
                app.event('scroll',b['X']+(anchor['x']+.06)*b['Width'],b['Y']+(1-anchor['y'])*b['Height']+110,0,-220);continue
            if label in ['OK','Field Codes','Field codes:']:
                closes=json.loads(app.call('ocr-phrase',str(image),'Close'));assert closes,'Cannot locate Field window edge'
                edge=max(closes,key=lambda box:box['y'])
                app.event('scroll',b['X']+(edge['x']+edge['width'])*b['Width']+10,b['Y']+b['Height']*.72,0,-350);continue
            if label!='Quick Parts':raise AssertionError('Missing visible control '+label)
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
    ns='http://schemas.openxmlformats.org/wordprocessingml/2006/main';w='{'+ns+'}'
    def instructions(path):
        with zipfile.ZipFile(path)as archive:tree=ET.fromstring(archive.read('word/document.xml'))
        return [item.get(w+'instr','') for item in tree.iter(w+'fldSimple')]+[item.text or '' for item in tree.iter(w+'instrText')]
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        click('Insert');click('Quick Parts');click('Field')
        app.expect('original-field-window','Pick a field','Categories','Field names','Field properties','Date formats')
        click('(All)');click('Numbering')
        click('PAGE');click('(none)');click('i, ii, iii')
        app.expect('page-field-preview','PAGE','roman','MERGEFORMAT');click('OK',lowest=True)
        saved=app.save_as('fields.docx');assert any('PAGE' in code and 'roman' in code for code in instructions(saved)),instructions(saved)
        report['checks'].append({'name':'native-page-field-roman-docx','status':'passed','path':str(saved)})
        click('Insert');click('Quick Parts');click('Field');click('Field Codes')
        label=locate('Field codes:');b=app.window['bounds']
        app.event('click',b['X']+(label['x']+label['width']/2)*b['Width']+70,b['Y']+(1-label['y'])*b['Height']+40)
        app.key(0,'cmd');app.text('NUMWORDS \\* Arabic');click('OK',lowest=True)
        previous=hashlib.sha256(saved.read_bytes()).hexdigest();app.key(1,'cmd')
        deadline=time.monotonic()+12
        while time.monotonic()<deadline and hashlib.sha256(saved.read_bytes()).hexdigest()==previous:time.sleep(.1)
        assert any('NUMWORDS' in code and 'Arabic' in code for code in instructions(saved)),instructions(saved)
        report['checks'].append({'name':'native-raw-field-code-current-save','status':'passed'})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600')
        click('Insert');click('Quick Parts');click('Field');app.expect('field-dark-narrow','Field names','Field properties')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
