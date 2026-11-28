#!/usr/bin/env python3
"""Original native Animation Pane, preview, timing and undo/export persistence."""
import argparse, hashlib, json, subprocess, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, native_helper_source
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
a=p.parse_args();out=APP/'artifacts'/('slides-animation-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
helper=out/'helper';(out/'helper.swift').write_text(native_helper_source())
subprocess.run(['/usr/bin/swiftc','-O',str(out/'helper.swift'),'-o',str(helper)],check=True,capture_output=True)
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),helper,out,r)
def locate(label):
    app.raise_window();shot,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),label));return boxes
def click(label,kind='click',lowest=False):
    for attempt in range(5):
        boxes=locate(label)
        if not boxes and label=='Animation Pane':boxes=locate('Pane')
        if boxes:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.55,w['Y']+w['Height']*.32,-350,0)
    assert boxes,label
    b=(min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event(kind,w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Click to add title');app.text('Native animation fixture');app.key(53)
    click('Animations');click('Fade')
    animations=query(app,'animation.get');assert len(animations)==1 and animations[0]['effect']=='fade',animations
    click('Animation Pane');app.expect('animation-pane','Animation Pane','Play All')
    before=query(app,'document.inspect');slide_before=query(app,'slide.inspect');click('Play All');time.sleep(2)
    app.expect('preview-return','Animation Pane','Play All','Native animation fixture')
    after=query(app,'document.inspect');assert after['slides']==before['slides'] and after['undo']==before['undo'] and query(app,'slide.inspect')==slide_before
    r['checks'].append({'name':'native animation preview returns without changing authored slides/history','status':'passed'})
    # The row name is the original engine shape name, distinct from canvas text.
    shapes=query(app,'slide.inspect')['shapes'];shape=next(s for s in shapes if s['id']==animations[0]['shape'])
    click(shape['name'],'rightclick',True);click('Start With Previous')
    assert query(app,'animation.get')[0]['start']=='withPrevious'
    click(shape['name'],'rightclick',True);click('Remove')
    assert query(app,'animation.get')==[]
    app.click_text('Undo',exact=True);assert len(query(app,'animation.get'))==1
    path=app.save_as('native-animation.pptx')
    with zipfile.ZipFile(path) as archive:
        slide=archive.read('ppt/slides/slide1.xml').decode();assert '<p:timing' in slide
    r['checks'].append({'name':'native pane timing removal undo and saved PPTX animation','status':'passed'})
    app.shot('animation-saved');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
