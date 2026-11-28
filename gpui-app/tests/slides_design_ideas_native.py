#!/usr/bin/env python3
"""Original local Design Ideas previews, actual theme application and Undo."""
import argparse, hashlib, json, time
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-design-ideas-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,scroll=False):
    for _ in range(8 if scroll else 1):
        app.raise_window();shot,rects=app.shot('locate')
        boxes=[b for b in rects if b['text'].strip().rstrip('….▾ ')==label]
        boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label))
        if not boxes and label=='Design Ideas':boxes=[b for b in rects if b['text'].strip()=='Ideas']
        if boxes:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.6,w['Y']+min(310,w['Height']*.4),-450,0)
    assert boxes,label
    b=max(boxes,key=lambda b:b['y']);w=app.window['bounds'];app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
try:
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'shape.insert',{'preset':'rect','rect':[150,140,400,180]})
    query(app,'text.set',{'text':'Original theme preview'})
    query(app,'design.theme',{'name':'Harbor'})
    click('Design');click('Design Ideas',True)
    app.expect('original-design-ideas','Design Ideas')
    app.expect_absent('local-previews-ready','Rendering previews')
    _,rects=app.shot('preview-card-locate')
    caption=next((b for b in rects if 'device' in b['text'].lower()),None)
    header=min((b for b in rects if b['text'].strip()=='Design Ideas'),key=lambda b:b['y'])
    w=app.window['bounds']
    y=(1-caption['y'])*w['Height']+80 if caption else (1-header['y'])*w['Height']+140
    app.event('click',w['X']+w['Width']-137.5,w['Y']+y)
    assert query(app,'document.inspect')['theme']=='Polymath'
    click('Undo');assert query(app,'document.inspect')['theme']=='Harbor'
    r['checks'].append({'name':'first local preview applies original Polymath theme and one Undo restores Harbor','status':'passed'})
    saved=app.save_as('original-design-ideas.deckcraft')
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700')
    click('Design');click('Design Ideas',True)
    app.expect('ideas-dark-narrow','Design Ideas')
    app.expect_absent('ideas-dark-previews','Rendering previews')
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
