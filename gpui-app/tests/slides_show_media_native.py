#!/usr/bin/env python3
"""Silent slideshow autoplay and immediate audio teardown when the original show closes."""
import argparse, base64, hashlib, io, json, time, wave
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-show-media-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'silent_pcm':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label):
    for _ in range(6):
        app.raise_window();shot,rects=app.shot('locate')
        boxes=[b for b in rects if b['text'].strip()==label]
        boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label))
        if not boxes and label=='Reading View':boxes=[b for b in rects if b['text'].strip()=='Reading']
        if boxes:break
        w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.6,w['Y']+min(310,w['Height']*.4),-450,0)
    assert boxes,label
    b=max(boxes,key=lambda b:b['y']);w=app.window['bounds'];app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
try:
    raw=io.BytesIO()
    with wave.open(raw,'wb')as wav:
        wav.setnchannels(1);wav.setsampwidth(2);wav.setframerate(8000);wav.writeframes(bytes(30*8000*2))
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'insert.audio',{'name':'silent-show.wav','data':base64.b64encode(raw.getvalue()).decode(),'rect':[100,120,100,100]})
    query(app,'media.options',{'autoplay':True,'loop':True,'volume':0})
    before=query(app,'document.inspect')['undo']
    click('View');click('Reading View')
    deadline=time.monotonic()+8
    while time.monotonic()<deadline:
        status=query(app,'media.info').get('status')
        if status and status['state']=='playing' and status['positionMs']>250:break
        time.sleep(.15)
    assert status and status['state']=='playing' and status['positionMs']>250,status
    app.shot('silent-autoplay-reading-view')
    app.key(53);app.expect('original-show-closed','Save As','View')
    assert query(app,'media.info').get('status') is None,query(app,'media.info')
    assert query(app,'document.inspect')['undo']==before
    r['checks'].append({'name':'original Reading View autoplays silent media; Escape immediately clears shared playback and preserves Undo','status':'passed'})
    # Re-enter and leave immediately: a late initializer must not restart playback.
    click('Reading View');app.key(53);time.sleep(.6)
    assert query(app,'media.info').get('status') is None
    r['checks'].append({'name':'closing a newly started show leaves no delayed media owner','status':'passed'})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
