#!/usr/bin/env python3
"""Native Slides canvas input, original ribbons, undo and PPTX round trip."""
from __future__ import annotations
import argparse, hashlib, json, socket, subprocess, time
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, native_helper_source, inspect_office


def query(app, command, params=None):
    endpoint=json.loads(app.endpoint.read_text())
    assert endpoint['host']=='127.0.0.1'
    request={'id':1,'token':endpoint['token'],'method':'engine.execute',
             'params':{'workspace':'slides','command':command,'params':params or {}}}
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps(request)+'\n').encode())
        response=json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok'),response.get('error')
    return response['result']


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--helper',type=Path)
    args=parser.parse_args()
    output=APP/'artifacts'/('slides-native-'+time.strftime('%Y%m%d-%H%M%S'));output.mkdir()
    helper=args.helper
    if helper is None:
        source=output/'native-helper.swift';source.write_text(native_helper_source());helper=output/'native-helper'
        subprocess.run(['/usr/bin/swiftc','-O',str(source),'-o',str(helper)],check=True,capture_output=True,timeout=90)
    binary=WORKSPACE/'reader/target/debug/polymath-gpui'
    report={'binary':str(binary),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),
            'synthetic_only':True,'checks':[],'processes':[],'saved_outputs':[]}
    app=Native(binary,helper.resolve(),output,report)
    marker='Native slide edit'
    def contains(expected=True):
        text=json.dumps(query(app,'slide.inspect'))
        assert (marker in text)==expected,(expected,text)
        report['checks'].append({'name':'retained slide text','contains':expected,'status':'passed'})
    try:
        app.launch(['--light','--workspace','slides'])
        app.expect('slides-open','Slides','Save As')
        _,boxes=app.shot('slides-canvas-locate')
        title=max((b for b in boxes if 'Click to add title' in b['text']),key=lambda b:b['height'])
        bounds=app.window['bounds']
        app.event('click',bounds['X']+(title['x']+title['width']/2)*bounds['Width'],
                  bounds['Y']+(1-title['y']-title['height']/2)*bounds['Height'])
        app.text(marker);contains();app.shot('slides-canvas-edited')
        app.key(6,'cmd');contains(False)
        app.key(6,'cmd+shift');contains()
        app.click_text('Draw',exact=True);app.expect('slides-draw','Black Pen','Red Pen','Highlighter')
        app.click_text('Design',exact=True);app.expect('slides-design','Colors','Fonts','Slide Size')
        app.click_text('Colors');app.expect('slides-colors','Harbor','Ember','Grayscale')
        app.key(53)
        app.click_text('View',exact=True);app.click_text('Notes',exact=True)
        app.click_text('Click to add notes');app.text('First note line');app.key(36);app.text('Second note line')
        app.click_text('Home',exact=True)
        notes=query(app,'document.inspect')['slides'][0]['notes']
        assert notes=='First note line\nSecond note line',notes
        report['checks'].append({'name':'multiline notes commit on blur','status':'passed'})
        saved=app.save_as('native-slide.pptx');inspect_office(saved,marker)
        inspect_office(saved,'First note line');inspect_office(saved,'Second note line')
        report['saved_outputs'].append({'path':str(saved),'sha256':hashlib.sha256(saved.read_bytes()).hexdigest()})
        app.launch(['--dark','--workspace','slides',str(saved)]);contains();app.shot('slides-reopened-dark')
        app.launch(['--light','--workspace','slides',str(saved)],'640x600');contains();app.shot('slides-reopened-narrow')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(output/'report.json',flush=True)

if __name__=='__main__':main()
