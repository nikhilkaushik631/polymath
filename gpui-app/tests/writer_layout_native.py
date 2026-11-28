#!/usr/bin/env python3
"""Native original Custom Margins and More Columns dialogs with DOCX checks."""
import argparse
import hashlib
import json
import re
import time
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, fixtures


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    args=parser.parse_args();out=APP/'artifacts'/('writer-layout-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        app.raise_window();image,_=app.shot('locate')
        values=json.loads(app.call('ocr-phrase',str(image),label));assert values,'Missing visible layout control '+label
        return (min if lowest else max)(values,key=lambda value:value['y'])
    def click(label,lowest=False):
        for attempt in range(2):
            value=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(value['x']+value['width']/2)*b['Width'],b['Y']+(1-value['y']-value['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def margin(label,value):
        box=locate(label);b=app.window['bounds'];app.event('click',b['X']+box['x']*b['Width']+90*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height']);app.key(0,'cmd');app.text(value)
    def col_value(label,value):
        header=locate(label);image,rects=app.shot('column-field-locate')
        center=header['x']+header['width']/2
        rows=[box for box in rects if re.fullmatch(r'\d+(?:[.,]\d+)?',box['text'].strip()) and abs(box['x']+box['width']/2-center)<.035 and box['y']+box['height']<header['y']]
        assert rows,'Missing visible numeric column field below '+label
        row=max(rows,key=lambda box:box['y']);b=app.window['bounds'];app.event('click',b['X']+(row['x']+row['width']/2)*b['Width'],b['Y']+(1-row['y']-row['height']/2)*b['Height']);app.key(0,'cmd');app.text(value)
    def section(path):
        with zipfile.ZipFile(path)as archive:tree=ET.fromstring(archive.read('word/document.xml'))
        return tree.find('.//w:sectPr',{'w':ns})
    ns='http://schemas.openxmlformats.org/wordprocessingml/2006/main';w='{'+ns+'}'
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        click('Layout');click('Margins');click('Custom Margins')
        app.expect('original-page-setup','Top:','Bottom:','Left:','Right:','Orientation')
        margin('Top:','NaN');click('OK',lowest=True);app.expect('invalid-margin-retained','nonnegative margins')
        for label,value in [('Top:','0.5'),('Bottom:','0.75'),('Left:','1.25'),('Right:','1')]:margin(label,value)
        click('Landscape');click('OK',lowest=True)
        saved=app.save_as('layout-edited.docx');sect=section(saved);margins=sect.find(w+'pgMar');paper=sect.find(w+'pgSz')
        assert [margins.get(w+key)for key in ['top','bottom','left','right']]==['720','1080','1800','1440'],ET.tostring(sect)
        assert paper.get(w+'orient')=='landscape' and int(paper.get(w+'w'))>int(paper.get(w+'h')),ET.tostring(sect)
        report['checks'].append({'name':'custom-margin-orientation-docx','status':'passed'})
        click('Layout');click('Columns');click('More Columns')
        app.expect('original-more-columns','Presets','Number of columns','Equal column width','Apply to')
        click('Left',lowest=False);click('Line between');col_value('Width:','1.75');col_value('Spacing:','0.4')
        app.shot('unequal-column-preview');click('OK',lowest=True);app.key(1,'cmd')
        deadline=time.monotonic()+12
        while time.monotonic()<deadline:
            cols=section(saved).find(w+'cols')
            if cols is not None and cols.get(w+'sep')in('1','true'):break
            time.sleep(.1)
        assert cols is not None and cols.get(w+'sep')in('1','true'),ET.tostring(section(saved))
        first=cols.find(w+'col');assert first is not None and first.get(w+'w')=='2520' and first.get(w+'space')=='576',ET.tostring(cols)
        report['checks'].append({'name':'unequal-columns-line-native-save','status':'passed'})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        app.launch(['--dark','--workspace','writer',str(saved)],'640x600');app.expect('layout-dark-narrow','Native office fixture')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
