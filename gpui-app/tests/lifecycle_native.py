#!/usr/bin/env python3
"""Native retained-editor switching, dirty-close cancellation and saved close."""
import argparse, hashlib, json, socket, subprocess, time, zipfile, os
from pathlib import Path
from PIL import Image
from parity_native import APP, WORKSPACE, Native
from slides_native import query
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
p.add_argument('--key-diagnostics',action='store_true')
p.add_argument('--direct-close-key',action='store_true',help='Target the owned native QA process when another running app captures global Cmd-W')
a=p.parse_args()
if a.key_diagnostics:os.environ['POLYMATH_GPUI_KEY_DIAGNOSTICS']='1'
out=APP/'artifacts'/('lifecycle-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
r['close_key_route']='targeted native CGEvent to owned PID' if a.direct_close_key else 'global HID'
def close_key():
    if a.direct_close_key:app.event('keymod',13,'cmd','direct')
    else:app.key(13,'cmd')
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
            b=max(boxes,key=lambda b:b['y'])
            # AppKit sheet captures may include the complete parent window.
            # Map OCR against the owned bounds whose scale matches this image.
            with Image.open(path) as image: width,height=image.size
            candidates=[panel['bounds'],app.window['bounds']]
            w=next((bounds for bounds in candidates
                if min(abs(width/bounds['Width']-scale)+abs(height/bounds['Height']-scale)
                    for scale in (1,2)) < .03),None)
            assert w is not None, 'Prompt screenshot does not match owned window bounds'
            app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height']);return
        time.sleep(.2)
    raise AssertionError('Missing native prompt choice: '+label)
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Click to add title');app.text('Keep this first document')
    first=query(app,'document.inspect')
    app.click_text('File',exact=True);app.click_text('New Presentation')
    app.expect('second-document','Click to add title')
    app.click_text('Click to add title');app.text('Second unsaved document')
    second=query(app,'document.inspect')
    close_key();prompt_button('Keep editing')
    assert query(app,'document.inspect')['slides']==second['slides']
    assert shell_state()['editorTabs']==2
    r['checks'].append({'name':'Keep editing preserves dirty current document','status':'passed'})
    close_key();prompt_button('Discard changes')
    app.expect('first-document-retained','Keep this first document')
    restored=query(app,'document.inspect');assert restored['slides']==first['slides'] and restored['undo']==first['undo']
    assert shell_state()['editorTabs']==1
    r['checks'].append({'name':'discarding second tab preserves first document and undo history','status':'passed'})
    path=app.save_as('retained-document.pptx')
    with zipfile.ZipFile(path) as archive:assert b'Keep this first document' in archive.read('ppt/slides/slide1.xml')
    close_key();time.sleep(.4)
    app.expect('saved-document-closed','Reader','Open a file')
    assert shell_state()['editorTabs']==0
    r['checks'].append({'name':'saved document closes after output verification','status':'passed'})
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Click to add title');app.text('Retain through native window close')
    before_quit=query(app,'document.inspect')
    app.click_window(16,16);prompt_button('Keep editing')
    assert shell_state()['editorTabs']==1 and shell_state()['dirty']
    assert query(app,'document.inspect')['slides']==before_quit['slides']
    app.key(12,'cmd');prompt_button('Discard and quit')
    app.process.wait(timeout=15)
    r['checks'].append({'name':'native window close keeps dirty document and explicit discard quits','status':'passed'})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
