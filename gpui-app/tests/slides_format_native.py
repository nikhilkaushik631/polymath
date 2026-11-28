#!/usr/bin/env python3
"""Original Background/Shape and Slide Master controls with actual saved output."""
import argparse,hashlib,json,time,zipfile
from pathlib import Path
from parity_native import APP,WORKSPACE,Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-format-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,lowest=False,scroll=False):
    for attempt in range(5 if scroll else 1):
        app.raise_window();shot,rects=app.shot('locate')
        boxes=[b for b in rects if b['text'].strip().rstrip('….▾ ')==label]
        boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label))
        if not boxes and label in {'Format Background','Slide Master','Insert Layout','Insert Placeholder','Close Master View'}:
            alias={'Format Background':'Format','Slide Master':'Master','Insert Layout':'Layout','Insert Placeholder':'Placeholder','Close Master View':'Close Master'}[label]
            boxes=[b for b in rects if b['text'].strip()==alias]
        if boxes:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.6,w['Y']+min(310,w['Height']*.4),-400,0)
    assert boxes,'Missing original control: '+label
    b=max(boxes,key=lambda b:b['x']) if label=='Color' else (min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def custom_color(text):
    click('Color',lowest=True)
    app.expect('original-color-grid','Theme Colors','Standard Colors','More Colors')
    click('RRGGBB');app.text(text);app.key(36)
def background():return query(app,'slide.inspect')['background']
try:
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'slide.new',{'title':'Second original slide'})
    click('Design');click('Format Background',scroll=True)
    app.expect('background-original','Solid fill','Gradient fill','Picture or texture fill','Pattern fill','Follow the layout')
    click('Solid fill');custom_color('276FAB');assert background()=='#276FAB',background()
    click('Apply to All');assert query(app,'slide.inspect',{'index':0})['background']=='#276FAB'
    click('Gradient fill');app.expect('original-gradient-top','Preset gradients','Gradient stops')
    click('Linear');click('Radial');assert background()=='gradient',background()
    app.shot('gradient-controls')
    w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.94,w['Y']+w['Height']*.7,0,-420)
    app.expect('original-gradient-lower','Position','Transparency')
    # Undo is deliberately native: restore the linear gradient, then the shared solid fill.
    click('Undo');click('Undo');assert background()=='#276FAB'
    click('View');click('Slide Master',scroll=True)
    app.expect('master-contextual','Insert Layout','Insert Placeholder','Close Master View')
    click('Insert Layout');click('Rename',scroll=True)
    app.text('Native Master Layout');click('Rename',lowest=True)
    click('Insert Placeholder');click('Picture')
    click('Close Master View',scroll=True)
    assert background()=='#276FAB'
    saved=app.save_as('native-formatting.pptx')
    with zipfile.ZipFile(saved)as archive:
        assert b'276FAB' in archive.read('ppt/slides/slide1.xml')
        assert b'276FAB' in archive.read('ppt/slides/slide2.xml')
        layouts=[archive.read(name)for name in archive.namelist()if name.startswith('ppt/slideLayouts/slideLayout')and name.endswith('.xml')]
        assert any(b'Native Master Layout' in data and b'type="pic"' in data for data in layouts)
    r['checks'].append({'name':'native backgrounds apply-all undo and Master layout placeholder persist to PPTX','status':'passed','path':str(saved)})
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700')
    click('Design');click('Format Background',scroll=True)
    app.expect('formatting-dark-narrow','Format Background','Solid fill')
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
