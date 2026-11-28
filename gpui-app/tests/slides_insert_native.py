#!/usr/bin/env python3
"""Original Slides insertion dialogs: native text entry, engine state and saved PPTX."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-insert-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,ribbon=False):
    for attempt in range(5 if ribbon else 1):
        app.raise_window();image,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(image),label))
        if boxes:
            exact=[b for b in boxes if b['text']==label];b=(max if ribbon else min)(exact or boxes,key=lambda b:b['y']);w=app.window['bounds']
            app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height']);return
        if not ribbon:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']-180,w['Y']+300,-420,0)
    raise AssertionError('Missing visible control: '+label)
def home_scroll():
    w=app.window['bounds'];app.event('scroll',w['X']+w['Width']-180,w['Y']+300,2000,0)
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Insert',exact=True);click('SmartArt',True)
    app.expect('smartart-dialog','Choose a SmartArt Graphic','Basic Process')
    app.key(0,'cmd');app.text('Native Plan\nNative Build\nNative Launch');click('Insert')
    state=json.dumps(query(app,'slide.inspect'));assert all(text in state for text in ['Native Plan','Native Build','Native Launch']),state
    r['checks'].append({'name':'native SmartArt items reach retained group','status':'passed'})
    click('Equation',True);app.text('x^2<=pi');click('Insert')
    state=json.dumps(query(app,'slide.inspect'),ensure_ascii=False);assert 'x²≤π' in state,state
    r['checks'].append({'name':'original equation conversion and insertion','status':'passed'})
    home_scroll();click('Link',True);app.expect('hyperlink-dialog','Insert Hyperlink','ScreenTip:')
    app.key(0,'cmd');app.text('https://example.invalid/native');app.key(48);app.text('Native tooltip');click('OK')
    shape=json.dumps(query(app,'shape.inspect'));assert 'https://example.invalid/native' in shape and 'Native tooltip' in shape,shape
    r['checks'].append({'name':'hyperlink address and tooltip retained without opening URL','status':'passed'})
    saved=app.save_as('native-insert.pptx')
    with zipfile.ZipFile(saved) as archive:
        xml='\n'.join(archive.read(name).decode() for name in archive.namelist() if name.endswith(('.xml','.rels')))
    assert all(text in xml for text in ['Native Plan','Native Build','Native Launch','x²≤π','https://example.invalid/native','Native tooltip'])
    app.launch(['--dark','--workspace','slides',str(saved)],'640x650')
    assert 'x²≤π' in json.dumps(query(app,'slide.inspect'),ensure_ascii=False)
    app.shot('insert-narrow-dark');r['checks'].append({'name':'saved insertion content survives dark reopen','status':'passed'});r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
