#!/usr/bin/env python3
"""Original Slides export dialog: handout PDF and all-slide PNG via native save panels."""
import argparse, hashlib, json, time
from pathlib import Path
from PIL import Image
from pypdf import PdfReader
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-export-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),
   'fixture_setup':'Second slide created through opt-in engine bridge; export settings and save panels use native events.'}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,lowest=False):
    app.raise_window();shot,rects=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    exact=[b for b in rects if b['text'].strip().rstrip('….')==label]
    b=(min if lowest else max)(exact or boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def dialog():click('File');click('Export');app.expect('export-dialog','Export the presentation as:','PDF document')
def save(name,expected):
    click('Export',True)
    deadline=time.monotonic()+15
    while time.monotonic()<deadline:
        panels=json.loads(app.call(str(app.process.pid),'panel-windows'))
        if any(200 < panel['bounds']['Width'] < 900 and panel['bounds']['Height'] < 500 for panel in panels):break
        time.sleep(.2)
    else:raise AssertionError('Native Save panel did not become ready')
    time.sleep(.25)
    app.key(5,'cmd+shift');time.sleep(.4);app.text(str(out));app.key(36);time.sleep(.6)
    app.panel_shots('export-panel');app.key(123,'cmd');app.key(124,'cmd+shift');app.text(name);app.key(36)
    deadline=time.monotonic()+45
    while time.monotonic()<deadline:
        if all((out/file).exists() for file in expected):return
        time.sleep(.2)
    raise AssertionError('Expected export files were not published: '+str(expected))
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Click to add title');app.text('First native export')
    query(app,'slide.new',{'title':'Second native export'})
    before=query(app,'document.inspect')
    dialog();click('Full Page Slides')
    shot,_=app.shot('layout-options');choices=json.loads(app.call('ocr-phrase',str(shot),'Notes Pages'));assert choices
    b=max(choices,key=lambda b:b['y']);w=app.window['bounds']
    app.event('scroll',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'],0,-100)
    click('Handouts (2 slides per page)')
    save('native-handouts.pdf',['native-handouts.pdf'])
    pdf=PdfReader(out/'native-handouts.pdf');assert len(pdf.pages)==1
    text='\n'.join(page.extract_text() for page in pdf.pages);assert 'First native export' in text and 'Second native export' in text,text
    r['checks'].append({'name':'native two-up PDF contains both slide texts on one page','status':'passed'})
    dialog();click('PNG images (all slides)');save('native-slides.png',['native-slides1.png','native-slides2.png'])
    dimensions=[]
    for name in ['native-slides1.png','native-slides2.png']:
        with Image.open(out/name) as image:dimensions.append(image.size)
    assert dimensions==[(1920,1080),(1920,1080)],dimensions
    after=query(app,'document.inspect');assert after['slides']==before['slides'] and after['undo']==before['undo']
    r['checks'].append({'name':'native all-slide PNG numbering dimensions and retained document state','status':'passed','dimensions':dimensions})
    app.shot('export-complete');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
