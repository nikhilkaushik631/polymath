#!/usr/bin/env python3
"""Original Selection pane: visibility, rename, ordering, undo and PPTX output."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-selection-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)

def click(label,kind='click',lowest=False):
    for attempt in range(6):
        app.raise_window();shot,rects=app.shot('locate')
        exact=[box for box in rects if box['text'].strip().rstrip('….▾ ')==label]
        boxes=exact or json.loads(app.call('ocr-phrase',str(shot),label))
        if boxes:break
        w=app.window['bounds']
        if label == 'Selection Pane':
            anchor=next((box for box in rects if box['text'].startswith('Rotate')),None)
            assert anchor,'Arrange menu missing its visible scroll anchor'
            app.event('scroll',w['X']+(anchor['x']+anchor['width']/2)*w['Width'],w['Y']+(1-anchor['y']-anchor['height']/2)*w['Height'],0,-160)
        elif label == 'Arrange':
            app.event('scroll',w['X']+w['Width']*.6,w['Y']+w['Height']*.32,-350,0)
        else:raise AssertionError('Missing control: '+label)
    assert boxes,label
    b=(min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event(kind,w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])

def shapes():return query(app,'slide.inspect')['shapes']

try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    query(app,'shape.insert',{'preset':'rect','rect':[100,100,180,90]})
    query(app,'shape.rename',{'name':'Native rectangle'})
    target=next(shape['id'] for shape in shapes() if shape['name']=='Native rectangle')
    click('Arrange');click('Selection Pane')
    app.expect('selection-pane','Selection','Show All','Hide All','Native rectangle')
    before=shapes();click('Hide All');assert all(shape.get('hidden') for shape in shapes())
    app.click_text('Undo',exact=True);assert shapes()==before
    click('Show All');assert not any(shape.get('hidden') for shape in shapes())
    click('Native rectangle','doubleclick',True)
    app.expect('rename-dialog','Rename','Name');app.key(0,'cmd');app.text('Renamed native object');click('Rename',lowest=True)
    assert next(shape for shape in shapes() if shape['id']==target)['name']=='Renamed native object'
    order=[shape['id'] for shape in shapes()]
    click('Renamed native','rightclick',True);click('Send Backward')
    reordered=[shape['id'] for shape in shapes()];assert reordered!=order
    app.click_text('Undo',exact=True);assert [shape['id'] for shape in shapes()]==order
    path=app.save_as('native-selection.pptx')
    with zipfile.ZipFile(path) as archive:assert b'Renamed native object' in archive.read('ppt/slides/slide1.xml')
    r['checks'].append({'name':'native visibility undo rename order undo and PPTX name persist','status':'passed'})
    app.shot('selection-saved');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
