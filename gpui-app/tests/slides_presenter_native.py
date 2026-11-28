#!/usr/bin/env python3
"""Native two-window presenter navigation, notes and owned-window cleanup."""
import argparse, hashlib, json, socket, subprocess, time
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, native_helper_source
from slides_native import query

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
args=parser.parse_args()
out=APP/'artifacts'/('slides-presenter-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
helper=out/'helper';(out/'helper.swift').write_text(native_helper_source())
subprocess.run(['/usr/bin/swiftc','-O',str(out/'helper.swift'),'-o',str(helper)],check=True,capture_output=True)
r={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'checks':[],'processes':[],
   'synthetic_only':True,'fixture_setup':'Second slide and notes created through the opt-in local engine bridge; presentation navigation uses native controls.'}
app=Native(args.binary.resolve(),helper,out,r)
def inspect_show():
    endpoint=json.loads(app.endpoint.read_text())
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps({'id':7,'token':endpoint['token'],'method':'presentation.inspect','params':{}})+'\n').encode())
        result=json.loads(stream.makefile('rb').readline(1024*1024))
    r.setdefault('presentation_inspections',[]).append(result.get('result',{'error':result.get('error')}))
def phrase(label):
    app.raise_window();shot,_=app.shot('locate')
    boxes=json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    box=max(boxes,key=lambda box:box['y']);bounds=app.window['bounds']
    app.event('click',bounds['X']+(box['x']+box['width']/2)*bounds['Width'],bounds['Y']+(1-box['y']-box['height']/2)*bounds['Height'])
try:
    app.launch(['--light','--workspace','slides'])
    app.click_text('Click to add title');app.text('First presenter slide')
    query(app,'slide.notes',{'index':0,'text':'First presenter note'})
    query(app,'slide.new',{'title':'Second presenter slide'})
    query(app,'slide.notes',{'index':1,'text':'Second presenter note'})
    before=query(app,'document.inspect')
    app.click_text('Slide Show',exact=True);phrase('Play from')
    app.window_title='Presenter View — Polymath Slides';app.raise_window();inspect_show()
    app.expect('presenter-first','First presenter slide','Second presenter slide','First presenter note','Slide 1 of 2','End Show')
    phrase('Next')
    app.expect('presenter-second','Second presenter slide','Second presenter note','Slide 2 of 2','End of slide show')
    phrase('Previous')
    app.expect('presenter-previous','First presenter note','Slide 1 of 2')
    app.click_text('End Show',exact=True)
    app.window_title='Polymath — GPUI';app.raise_window();app.expect('presenter-closed-editor','Save As')
    after=query(app,'document.inspect')
    assert after['slides']==before['slides'],'Presenter changed authored slides or notes'
    assert after['undo']==before['undo'],'Presenter created an edit-history entry'
    r['checks'].append({'name':'presenter navigation preserves authored slides and history','status':'passed'})
    # Targeted capture must fail once the presenter was closed, without touching other apps.
    result=subprocess.run([str(helper),str(app.process.pid),'capture-window',str(out/'closed.png'),'Presenter View — Polymath Slides'],capture_output=True,text=True,timeout=30)
    assert result.returncode!=0,'Presenter window remained open'
    r['checks'].append({'name':'End Show closes presenter window','status':'passed'})
    r['status']='passed'
except BaseException as error:
    r.update(status='failed',error=str(error))
    try:inspect_show()
    except Exception as diagnostic:r['inspection_error']=str(diagnostic)
    raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
