#!/usr/bin/env python3
"""Original selected-object/empty-slide context menus, nested arrange, Undo and output."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-context-menu-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)

def click(label,rightmost=False,lowest=False):
    app.raise_window();shot,rects=app.shot('locate')
    boxes=[b for b in rects if b['text'].strip().rstrip('….▸ ')==label]
    boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    b=max(boxes,key=lambda b:b['x']) if rightmost else (min if lowest else max)(boxes,key=lambda b:b['y'])
    w=app.window['bounds'];app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])

def menu(edge=False):
    app.raise_window();app.shot('before-context')
    w=app.window['bounds'];app.event('rightclick',w['X']+w['Width']*(.96 if edge else .52),w['Y']+w['Height']*(.91 if edge else .6))

try:
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'shape.insert',{'preset':'rect','rect':[80,80,150,90]})
    target=query(app,'shape.inspect')['shape']['id']
    query(app,'shape.insert',{'preset':'ellipse','rect':[240,100,150,90]})
    query(app,'edit.select',{'ids':[target]})
    before=query(app,'slide.inspect')['shapes']
    menu();app.expect('selected-original-context','Cut','Copy','Paste','Edit Text','Bring to Front','Send to Back','Group','Link','Edit Alt Text','Set as Default Shape','Format Shape')
    click('Bring to Front');click('Bring to Front',rightmost=True)
    assert query(app,'slide.inspect')['shapes'][-1]['id']==target
    click('Undo');assert query(app,'slide.inspect')['shapes']==before
    r['checks'].append({'name':'original nested Bring to Front changes actual order and one Undo restores it','status':'passed'})
    menu();click('Edit Alt Text');app.text('Original context description');click('OK',lowest=True)
    assert query(app,'shape.inspect')['shape']['descr']=='Original context description'
    menu();app.key(53)
    query(app,'edit.deselect');menu()
    app.expect('empty-original-context','Layout','Reset Slide','Format Background','New Comment')
    click('Format Background');app.expect('context-background-pane','Solid fill','Gradient fill')
    saved=app.save_as('original-context-menu.pptx')
    with zipfile.ZipFile(saved)as archive:assert b'Original context description'in archive.read('ppt/slides/slide1.xml')
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700')
    menu(True);app.expect('context-dark-narrow-edge','Layout','Reset Slide','Format Background','New Comment')
    r['checks'].append({'name':'original context dialog persists description; empty-slide menu remains reachable near narrow-window edge','status':'passed'})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
