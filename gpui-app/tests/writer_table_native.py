#!/usr/bin/env python3
"""Original Insert Table and Table Properties controls through native input."""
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
    args=parser.parse_args();out=APP/'artifacts'/('writer-table-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
    doc=fixtures(out/'fixtures')['office'];original=hashlib.sha256(doc.read_bytes()).hexdigest()
    report={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest()}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def locate(label,lowest=False):
        app.raise_window();image,_=app.shot('locate')
        boxes=json.loads(app.call('ocr-phrase',str(image),label))
        if not boxes and label=='OK':
            b=app.window['bounds'];app.event('scroll',b['X']+b['Width']*.62,b['Y']+b['Height']*.72,0,-420)
            image,_=app.shot('table-dialog-scrolled');boxes=json.loads(app.call('ocr-phrase',str(image),label))
        assert boxes,label
        return (min if lowest else max)(boxes,key=lambda box:box['y'])
    def click(label,lowest=False):
        for attempt in range(2):
            box=locate(label,lowest);b=app.window['bounds']
            try:
                app.event('click',b['X']+(box['x']+box['width']/2)*b['Width'],b['Y']+(1-box['y']-box['height']/2)*b['Height']);return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt):raise
    def field(label,text):
        box=locate(label);b=app.window['bounds'];app.event('click',b['X']+box['x']*b['Width']+220*1.25,b['Y']+(1-box['y']-box['height']/2)*b['Height']);app.key(0,'cmd');app.text(text)
    ns='http://schemas.openxmlformats.org/wordprocessingml/2006/main';w='{'+ns+'}'
    def table(path):
        with zipfile.ZipFile(path)as archive:return ET.fromstring(archive.read('word/document.xml')).find('.//'+w+'tbl')
    def wait_changed(path,previous):
        deadline=time.monotonic()+12
        while time.monotonic()<deadline and hashlib.sha256(path.read_bytes()).hexdigest()==previous:time.sleep(.1)
        assert hashlib.sha256(path.read_bytes()).hexdigest()!=previous,'Current-path Save did not publish changes'
    try:
        app.launch(['--light','--workspace','writer',str(doc)],'1500x1000')
        click('Insert');click('Table')
        app.expect('original-insert-table','Number of columns','Number of rows','OK','Cancel');click('OK',lowest=True)
        saved=app.save_as('table-edited.docx');before=table(saved)
        assert len(before.findall(w+'tr'))==2 and len(before.find(w+'tr').findall(w+'tc'))==5
        baseline=ET.tostring(before);report['checks'].append({'name':'original-five-column-two-row-insert','status':'passed'})
        for attempt in range(5):
            app.raise_window();image,_=app.shot('table-tab-locate');boxes=json.loads(app.call('ocr-phrase',str(image),'Table Layout'))
            if boxes:click('Table Layout');break
            tabs=json.loads(app.call('ocr-phrase',str(image),'Insert')) or json.loads(app.call('ocr-phrase',str(image),'Help'))
            assert tabs,'Cannot locate ribbon tab strip for guarded horizontal scroll'
            box=max(tabs,key=lambda value:value['y']);b=app.window['bounds'];app.event('scroll',b['X']+b['Width']-140,b['Y']+(1-box['y']-box['height']/2)*b['Height'],-900,0)
        else:raise AssertionError('Table Layout tab did not become visible')
        click('Properties');app.expect('original-table-properties','Indent from left','Specify height','Allow row','Vertical alignment')
        click('Preferred width');field('Preferred width','5');click('Center')
        click('Specify height');field('Specify height','0.4');click('At least');click('Exactly')
        click('Allow row');click('Repeat as header');click('Bottom',lowest=True)
        app.shot('table-row-cell-properties');click('OK',lowest=True)
        digest=hashlib.sha256(saved.read_bytes()).hexdigest();app.key(1,'cmd');wait_changed(saved,digest)
        result=table(saved);props=result.find(w+'tblPr');row=result.find(w+'tr');rp=row.find(w+'trPr')
        assert props.find(w+'tblW').get(w+'w')=='7200',ET.tostring(props)
        assert props.find(w+'jc').get(w+'val')=='center',ET.tostring(props)
        assert rp.find(w+'trHeight').get(w+'val')=='576' and rp.find(w+'trHeight').get(w+'hRule')=='exact',ET.tostring(rp)
        assert rp.find(w+'cantSplit')is not None and rp.find(w+'tblHeader')is not None,ET.tostring(rp)
        assert row.find('.//'+w+'vAlign').get(w+'val')=='bottom',ET.tostring(row)
        report['checks'].append({'name':'native-table-properties-docx','status':'passed'})
        digest=hashlib.sha256(saved.read_bytes()).hexdigest();app.key(6,'cmd');app.key(1,'cmd');wait_changed(saved,digest)
        assert ET.tostring(table(saved))==baseline,'One Undo did not restore table properties'
        report['checks'].append({'name':'table-properties-one-undo-current-save','status':'passed'})
        assert hashlib.sha256(doc.read_bytes()).hexdigest()==original
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
