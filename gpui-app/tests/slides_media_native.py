#!/usr/bin/env python3
"""Original Playback controls with silent synthetic WAV, timing, Trim/Undo and saved media."""
import argparse,base64,hashlib,io,json,time,wave,zipfile
from pathlib import Path
from parity_native import APP,WORKSPACE,Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui');p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('slides-media-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'silent_pcm':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def click(label,lowest=False):
    app.raise_window();shot,rects=app.shot('locate')
    boxes=[b for b in rects if b['text'].strip().rstrip('….▾ ')==label]
    boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,'Missing '+label
    b=(min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def info():return query(app,'media.info')
def state(wanted):
    deadline=time.monotonic()+8
    while time.monotonic()<deadline:
        result=info()
        if (result.get('status')or{}).get('state')==wanted:return result['status']
        time.sleep(.15)
    raise AssertionError((wanted,result))
try:
    raw=io.BytesIO()
    with wave.open(raw,'wb')as wav:wav.setnchannels(1);wav.setsampwidth(2);wav.setframerate(8000);wav.writeframes(bytes(8000*2*30))
    app.launch(['--light','--workspace','slides'],'1500x1000')
    query(app,'insert.audio',{'name':'silent-native.wav','data':base64.b64encode(raw.getvalue()).decode(),'rect':[120,130,100,100]})
    authored=query(app,'document.inspect');initial=info()['options']
    click('Playback');app.expect('original-playback-ribbon','Play','Trim','Start Automatically','Play Across Slides','Loop until Stopped','Hide During Show','Rewind after Playing','Play Full Screen','Volume')
    # Use original Mute explicitly: playback remains clocked and no audible signal is generated.
    click('Volume');click('Mute');before_play=query(app,'document.inspect')
    click('Play');first=state('playing');time.sleep(.7);second=state('playing');assert second['positionMs']>first['positionMs'],(first,second)
    click('Pause');paused=state('paused');time.sleep(.3);assert abs(state('paused')['positionMs']-paused['positionMs'])<80
    assert query(app,'document.inspect')['undo']==before_play['undo']
    app.shot('selected-media-bar-paused')
    r['checks'].append({'name':'native Play advances clock, Pause freezes it, playback preserves Undo','status':'passed'})
    before_trim=info()['options'];click('Trim');app.expect('original-trim-fields','Start time','End trim','Fade in','Fade out')
    for index,value in enumerate(['1','2','0.2','0.3']):
        if index:app.key(48)
        app.key(0,'cmd');app.text(value)
    click('OK',lowest=True);trimmed=info()['options'];assert [trimmed[k]for k in ['trimStart','trimEnd','fadeIn','fadeOut']]==[1000,2000,200,300],trimmed
    click('Undo');assert info()['options']==before_trim
    r['checks'].append({'name':'original four Trim fields write milliseconds and undo together','status':'passed'})
    click('Start Automatically');click('Loop until Stopped');options=info()['options'];assert options['autoplay']and options['loop']
    saved=app.save_as('original-media-controls.pptx')
    with zipfile.ZipFile(saved)as archive:
        media=[archive.read(name)for name in archive.namelist()if name.startswith('ppt/media/')and name.endswith('.wav')]
        assert raw.getvalue()in media
    r['checks'].append({'name':'original WAV bytes persist through saved PPTX','status':'passed','path':str(saved)})
    native=app.save_as('original-media-controls.deckcraft')
    app.launch(['--dark','--workspace','slides',str(native)],'640x700');app.shot('media-dark-reopen')
    reopened=query(app,'document.inspect')
    assert len(reopened['slides'])==len(authored['slides'])
    assert [s['shapes']for s in reopened['slides']]==[s['shapes']for s in authored['slides']]
    media_shape=next(s for s in query(app,'slide.inspect')['shapes']if 'media'in s)
    reopened_options=query(app,'media.info',{'id':media_shape['id']})['options']
    assert reopened_options==options,(reopened_options,options)
    r['checks'].append({'name':'reopened native media retains options and slide shape count','status':'passed','options':reopened_options})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
