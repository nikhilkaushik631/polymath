#!/usr/bin/env python3
"""Original Slides table grid/dialog with undo/redo and saved table dimensions."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from xml.etree import ElementTree as ET
from parity_native import APP, WORKSPACE, Native
from slides_native import query
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
parser.add_argument('--helper',type=Path,required=True)
args=parser.parse_args();out=APP/'artifacts'/('slides-table-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def phrase(label,lowest=False):
    app.raise_window();shot,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    box=(min if lowest else max)(boxes,key=lambda box:box['y']);w=app.window['bounds']
    app.event('click',w['X']+(box['x']+box['width']/2)*w['Width'],w['Y']+(1-box['y']-box['height']/2)*w['Height'])
def tables():return [shape['table'] for shape in query(app,'slide.inspect')['shapes'] if 'table' in shape]
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Insert',exact=True);app.click_text('Table',exact=True)
    app.expect('table-grid','Insert Table');phrase('Insert Table',True)
    app.expect('table-dialog','Number of columns:','Number of rows:')
    app.key(0,'cmd');app.text('4');app.key(48);app.key(0,'cmd');app.text('3');app.key(36)
    table=tables();assert len(table)==1 and (table[0]['rows'],table[0]['cols'])==(3,4),table
    app.key(6,'cmd');assert not tables()
    app.key(6,'cmd+shift');assert len(tables())==1
    r['checks'].append({'name':'native table dimensions undo redo','status':'passed'})
    saved=app.save_as('native-table.pptx')
    with zipfile.ZipFile(saved) as archive:slide=ET.fromstring(archive.read('ppt/slides/slide1.xml'))
    ns={'a':'http://schemas.openxmlformats.org/drawingml/2006/main'}
    table=slide.find('.//a:tbl',ns);assert table is not None
    assert len(table.findall('a:tr',ns))==3 and len(table.findall('a:tblGrid/a:gridCol',ns))==4
    r['checks'].append({'name':'PPTX table retains requested rows and columns','status':'passed'})
    app.launch(['--dark','--workspace','slides',str(saved)],'640x650')
    table=tables();assert len(table)==1 and (table[0]['rows'],table[0]['cols'])==(3,4)
    app.shot('table-narrow-dark');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
