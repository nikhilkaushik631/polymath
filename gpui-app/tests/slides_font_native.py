#!/usr/bin/env python3
"""Original Home Font toggles, character spacing, split palettes and saved text properties."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from xml.etree import ElementTree as ET
from parity_native import APP, WORKSPACE, Native
from slides_native import query

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-font-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)

def click(label):
    app.raise_window();shot,rects=app.shot('locate')
    boxes=[b for b in rects if b['text'].strip().rstrip('….▾ ')==label]
    boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    b=max(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])

def font_icon(offset):
    app.raise_window();_,rects=app.shot('font-controls-locate')
    b=next(b for b in rects if b['text'].strip()=='Arial')
    w=app.window['bounds']
    # Use the visible Font selector as origin; original rows use25pt controls,1pt gaps.
    x=w['X']+b['x']*w['Width']-5*1.25+offset*1.25
    y=w['Y']+(1-b['y']-b['height']/2)*w['Height']+30*1.25
    app.event('click',x,y)

try:
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'shape.insert',{'preset':'rect','rect':[150,140,400,180]})
    query(app,'text.set',{'text':'Original font controls'})
    query(app,'format.font',{'family':'Arial'})
    font_icon(12.5);assert query(app,'format.state')['bold']
    font_icon(26+12.5);assert query(app,'format.state')['italic']
    font_icon(6*26+12.5);app.expect('original-character-spacing','Very Tight','Tight','Normal','Loose','Very Loose');click('Loose')
    font_icon(8*26+12.5)
    font_icon(8*26+25+8);app.expect('original-highlight-palette','Theme Colors','Standard Colors','No Color');click('No Color')
    font_icon(8*26+42+25+8);app.expect('original-font-palette','Theme Colors','Standard Colors','More Colors')
    click('RRGGBB');app.text('276FAB');app.key(36)
    saved=app.save_as('original-font-controls.pptx')
    with zipfile.ZipFile(saved)as archive:
        xml=ET.fromstring(archive.read('ppt/slides/slide1.xml'))
    ns={'a':'http://schemas.openxmlformats.org/drawingml/2006/main'}
    run=next(run for run in xml.findall('.//a:r',ns)if run.findtext('a:t',namespaces=ns)=='Original font controls')
    props=run.find('a:rPr',ns);assert props is not None
    assert props.get('b')=='1'and props.get('i')=='1'and props.get('spc')=='300',ET.tostring(props)
    assert props.find('a:solidFill/a:srgbClr',ns).get('val')=='276FAB'
    assert props.find('a:highlight',ns)is None
    r['checks'].append({'name':'original Font controls serialize bold italic3ptspacing customcolor and clearedhighlight to actual PPTX','status':'passed'})
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700');app.shot('font-dark-narrow')
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
