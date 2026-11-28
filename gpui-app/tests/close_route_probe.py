#!/usr/bin/env python3
"""Native retained-editor switching, dirty-close cancellation and saved close."""
import argparse, hashlib, json, socket, subprocess, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
a=p.parse_args();out=APP/'artifacts'/('close-route-probe-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def shell_state():
    endpoint=json.loads(app.endpoint.read_text())
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps({'id':2,'token':endpoint['token'],'method':'app.inspect','params':{}})+'\n').encode())
        response=json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok'),response.get('error');return response['result']
def prompt_button(label):
    deadline=time.monotonic()+12
    while time.monotonic()<deadline:
        panels=json.loads(app.call(str(app.process.pid),'panel-windows'))
        for panel in panels:
            if panel['owner_pid'] != app.process.pid:continue
            path=out/('prompt-'+str(panel['id'])+'.png')
            subprocess.run(['/usr/sbin/screencapture','-x','-o','-l',str(panel['id']),str(path)],check=True,capture_output=True)
            boxes=json.loads(app.call('ocr-phrase',str(path),label))
            if not boxes:continue
            b=max(boxes,key=lambda b:b['y']);w=panel['bounds']
            app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height']);return
        time.sleep(.2)
    raise AssertionError('Missing native prompt choice: '+label)
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Click to add title');app.text('Close route diagnostic')
    r['before']=shell_state()
    app.key(13,'cmd');time.sleep(.6)
    r['after_key']=shell_state()
    try:r['document_after_key']=query(app,'document.inspect')
    except BaseException as error:r['document_after_key_error']=str(error)
    r['panels_after_key']=json.loads(app.call(str(app.process.pid),'panel-windows'))
    app.panel_shots('after-key')
    app.key(53)
    app.key(13,'cmd');time.sleep(.6)
    r['after_escape_key']=shell_state()
    r['panels_after_escape_key']=json.loads(app.call(str(app.process.pid),'panel-windows'))
    app.panel_shots('after-escape-key')
    app.key(53)
    app.click_window(80,440)
    app.key(13,'cmd');time.sleep(.6)
    r['after_canvas_key']=shell_state()
    r['panels_after_canvas_key']=json.loads(app.call(str(app.process.pid),'panel-windows'))
    app.panel_shots('after-canvas-key')
    app.key(53)
    app.click_text('File',exact=True);app.click_text('Close',exact=True)
    time.sleep(.6)
    r['after_menu']=shell_state()
    r['panels_after_menu']=json.loads(app.call(str(app.process.pid),'panel-windows'))
    app.panel_shots('after-menu')
    r['status']='diagnostic'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
