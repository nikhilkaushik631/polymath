#!/usr/bin/env python3
"""Native slide transition compositing, bounded playback and authored-state preservation."""
import argparse, hashlib, json, socket, time
from pathlib import Path
from PIL import Image, ImageCms
from io import BytesIO
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__);p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-transition-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest(),'fixture_setup':'Two solid-color slides with a six-second Fade set through the opt-in engine bridge; slide advance and return use native controls.'}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def show_state():
    endpoint=json.loads(app.endpoint.read_text())
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps({'id':2,'token':endpoint['token'],'method':'presentation.inspect','params':{}})+'\n').encode())
        response=json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok'),response.get('error');return response['result']
def pixels(name,condition):
    path,_=app.shot(name)
    with Image.open(path) as im:
        profile=im.info.get('icc_profile')
        im=ImageCms.profileToProfile(im,ImageCms.ImageCmsProfile(BytesIO(profile)),ImageCms.createProfile('sRGB'),outputMode='RGB') if profile else im.convert('RGB')
        im.thumbnail((640,480));values=list(im.getdata())
    fraction=sum(condition(*pixel) for pixel in values)/len(values)
    return fraction
try:
    app.launch(['--light','--workspace','slides'],'1100x850')
    query(app,'design.background',{'color':'#ff0000'})
    query(app,'slide.new',{'title':'Blue transition target'})
    query(app,'design.background',{'color':'#0000ff'})
    query(app,'transition.set',{'kind':'fade','duration':6000})
    query(app,'slide.go',{'index':0});before=query(app,'document.inspect')
    app.click_text('View',exact=True);app.click_text('Reading View')
    assert pixels('first-red',lambda red,green,blue:red>220 and green<25 and blue<25)>.35
    app.click_text('Next',exact=True)
    deadline=time.monotonic()+8
    while time.monotonic()<deadline:
        state=show_state();transition=state.get('transition') or {}
        if transition.get('progress',0)>.15:break
        time.sleep(.08)
    else:raise AssertionError('Fade never began')
    fraction=pixels('fade-middle',lambda red,green,blue:red>25 and blue>25 and green<25)
    assert fraction>.3,(fraction,state)
    r['checks'].append({'name':'native intermediate Fade contains blended old and new slide pixels','status':'passed','fraction':fraction,'state':state})
    deadline=time.monotonic()+12
    while time.monotonic()<deadline:
        state=show_state()
        if state.get('transition') is None and not state['busy']:break
        time.sleep(.1)
    else:raise AssertionError('Fade did not finish with an idle renderer')
    assert pixels('final-blue',lambda red,green,blue:blue>220 and green<25 and red<25)>.35
    app.click_text('Close',exact=True);app.expect('returned-editor','Save As')
    after=query(app,'document.inspect');assert after['slides']==before['slides'] and after['undo']==before['undo']
    r['checks'].append({'name':'transition completes and preserves authored slides and history','status':'passed'});r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
