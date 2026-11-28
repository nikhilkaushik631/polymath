#!/usr/bin/env python3
"""Native original Find/Replace dialog, reading highlight and saved replacements."""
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
    args=parser.parse_args()
    out=APP/'artifacts'/('writer-find-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def box(label,lowest=False):
        app.raise_window();image,_=app.shot('locate')
        boxes=json.loads(app.call('ocr-phrase',str(image),label));assert boxes,label
        return (min if lowest else max)(boxes,key=lambda value:value['y'])
    def click(label,lowest=False):
        for attempt in range(2):
            value=box(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(value['x']+value['width']/2)*b['Width'],b['Y']+(1-value['y']-value['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def field(label,text):
        value=box(label);b=app.window['bounds']
        app.event('click',b['X']+value['x']*b['Width']+140*1.25,b['Y']+(1-value['y']-value['height']/2)*b['Height'])
        app.key(0,'cmd');app.text(text)
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        app.click_text('Native office fixture');app.key(0,'cmd');app.text('Cat cat catalog cat')
        app.key(3,'cmd');app.expect('find-dialog','Find what','Whole words','Wildcards','Reading Highlight')
        field('Find what:','cat');click('Whole words');click('Match case');click('Reading Highlight')
        app.expect('reading-highlight','2 items highlighted')
        click('Find Next');app.expect('first-match','Match','of 2')
        field('Find what:','(');click('Wildcards');click('Find Next')
        app.expect('invalid-regex-retains-dialog','bad pattern','Find Next')
        field('Find what:','cat');click('Wildcards');click('Replace',lowest=True)
        field('Replace with:','dog');click('Replace All')
        app.expect('replacement-count','2 replacements')
        app.key(53)
        saved=app.save_as('find-replaced.docx')
        with zipfile.ZipFile(saved)as archive: tree=ET.fromstring(archive.read('word/document.xml'))
        assert 'Cat dog catalog dog' in ''.join(tree.itertext()),ET.tostring(tree)
        report['checks'].append({'name':'native-find-options-highlight-replace-save','status':'passed','path':str(saved)})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600')
        app.click_text('Cat dog catalog dog');app.key(3,'cmd');app.expect('find-dark-narrow','Find what','Reading Highlight')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
