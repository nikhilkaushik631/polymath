#!/usr/bin/env python3
"""Synthetic native Whiteboard drawing, undo/redo and export acceptance."""
import argparse
import hashlib
import json
import socket
import re
from pathlib import Path
import time
import xml.etree.ElementTree as ET
from parity_native import APP, WORKSPACE, Native


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    args=parser.parse_args()
    out=APP/'artifacts'/('whiteboard-native-'+time.strftime('%Y%m%d-%H%M%S'))
    out.mkdir(parents=True,exist_ok=False)
    report={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[],'scope':'Native shape, undo/redo, resize/rotation handles and SVG export; image import and notes separate.'}
    app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
    def inspect(name):
        endpoint=json.loads(app.endpoint.read_text())
        assert endpoint['host']=='127.0.0.1'
        with socket.create_connection(('127.0.0.1',endpoint['port']),timeout=5) as connection:
            connection.sendall((json.dumps({'id':4,'token':endpoint['token'],
                'method':'document.inspect','params':{'workspace':'whiteboard'}})+'\n').encode())
            response=json.loads(connection.makefile('rb').readline(1024*1024))
        assert response.get('ok'), response.get('error')
        state=response['result']
        report.setdefault('inspections',[]).append({'name':name,'state':state})
        return state
    def anchored_click(label, edge='center', dx=0, dy=0):
        for attempt in range(2):
            app.raise_window()
            image, _ = app.shot('locate-'+label.lower().replace(' ','-'))
            boxes=json.loads(app.call('ocr-phrase',str(image),label))
            assert boxes, 'Visible anchor not found: '+label
            box=max(boxes,key=lambda b:b['y']);b=app.window['bounds']
            x=box['x']+(0 if edge=='left' else box['width'] if edge=='right' else box['width']/2)
            y=1-box['y']-box['height']/2
            try:
                app.event('click',b['X']+x*b['Width']+dx,b['Y']+y*b['Height']+dy)
                return
            except RuntimeError as error:
                if not app._refused_main_window_input(error,attempt): raise
    def export(name):
        before=inspect(name+"-before-picker")
        # Raise only this test-owned GPUI parent before normal controls, never
        # while an AppKit save panel owns focus.
        endpoint=json.loads(app.endpoint.read_text())
        assert endpoint['host']=='127.0.0.1'
        with socket.create_connection(('127.0.0.1',endpoint['port']),timeout=5) as connection:
            connection.sendall((json.dumps({'id':3,'token':endpoint['token'],'method':'app.activate','params':{'raiseWindow':True}})+'\n').encode())
            response=json.loads(connection.makefile('rb').readline(1024*1024))
            assert response.get('ok'), response.get('error')
        time.sleep(.2)
        app.click_text('Export')
        path=app.save_as(name,label='SVG image')
        # File publication can precede the AppKit sheet's closing animation.
        # Keyboard commands belong to the canvas only after the panel is gone.
        deadline=time.monotonic()+5
        polls=0
        while True:
            windows=json.loads(app.call(str(app.process.pid),'panel-windows'))
            panels=[window for window in windows if window['id'] != app.window['id']
                    and window['bounds']['Width']>100 and window['bounds']['Height']>50]
            if not panels: break
            if time.monotonic()>deadline: raise AssertionError('Native export panel did not close')
            polls+=1;time.sleep(.1)
        report.setdefault('panel_close_waits',[]).append({'name':name,'polls':polls})
        groups=ET.parse(path).getroot().findall('{http://www.w3.org/2000/svg}g')
        report['checks'].append({'name':name,'objects':len(groups),'path':str(path)})
        after=inspect(name+'-after-picker')
        assert after['objects']==before['objects'], 'Export menu changed board objects: '+json.dumps({'before':before,'after':after})
        assert after['undoDepth']==before['undoDepth'], 'Export menu changed retained history'
        return len(groups)
    try:
        app.launch(['--light','--workspace','whiteboard'],'1100x800')
        _, initial = app.shot('initial-state')
        if any('all boards' in box['text'].lower() for box in initial):
            report['initial_state'] = 'board; navigated to library through native All boards'
            app.click_text('All boards')
        else:
            report['initial_state'] = 'library'
        app.expect('library','Whiteboards','New board','GET STARTED')
        app.click_text('New board')
        app.expect('empty-board','All boards','Shapes','INSPECTOR','RENAME BOARD')
        app.key(0,'cmd'); app.text('Native board proof')
        app.click_text('Done',exact=True)
        app.expect('renamed-board','Native board proof')
        # Vision merges the compact icon toolbar into one OCR record.
        # Source geometry at the default 1280px window places Shapes here.
        app.click_window(360,177)
        app.shot('shape-palette')
        app.click_window(360,177)
        # The custom-color glyph immediately precedes the visible SIZE label;
        # use its original 125%-scale control spacing, never an unowned click.
        anchored_click('SIZE',edge='left',dx=-38.75)
        app.expect('custom-color','Custom color','RGB hexadecimal')
        app.click_text('#21272F',exact=True);app.key(0,'cmd');app.text('#276FAB')
        app.click_text('Apply',exact=True);app.click_text('Close',exact=True)
        # Halfway across the original 1–20 continuous size track is 10.5px.
        anchored_click('SIZE',edge='right',dx=7.5+95*1.25/2)
        anchored_click('Fill')
        app.shot('custom-color-size-fill')
        b=app.window['bounds']
        app.event('drag',b['X']+430,b['Y']+380,b['X']+710,b['Y']+550)
        app.shot('rectangle')
        inspect('drawn-before-picker')
        assert export('rectangle.svg')==1,'Native drag did not create one rectangle'
        rectangle=ET.parse(out/'rectangle.svg').getroot().find('{http://www.w3.org/2000/svg}g/{http://www.w3.org/2000/svg}rect')
        assert rectangle.attrib['stroke'].lower()=='#276fab',rectangle.attrib
        assert rectangle.attrib['fill'].lower()=='#276fab',rectangle.attrib
        assert abs(float(rectangle.attrib['stroke-width'])-10.5)<1,rectangle.attrib
        report['checks'].append({'name':'original-color-size-fill-controls','status':'passed','svg':rectangle.attrib})
        inspect('after-first-export')
        app.key(6,'cmd')
        app.shot('after-export-undo')
        keyboard_failure = inspect('after-native-command-z')['objectCount'] != 0
        if keyboard_failure:
            report['checks'].append({'name':'keyboard-undo-after-export','status':'failed'})
            # Diagnose the same retained history after the failed keyboard action.
            # Continue independent handle checks, but the overall gate stays failed.
            app.click_window(731,120)
            toolbar_state=inspect('after-native-toolbar-undo')
            assert toolbar_state['objectCount']==0, 'Toolbar Undo after export also failed: '+json.dumps(toolbar_state)
            assert export('toolbar-undo.svg')==0, 'Export did not reflect native toolbar Undo'
            app.click_window(776,120)
            assert export('toolbar-redo.svg')==1,'Toolbar Redo after export failed'
        else:
            assert export('undo.svg')==0, 'Export did not reflect native Undo'
            app.key(6,'cmd+shift')
            inspect('after-native-command-shift-z')
            assert export('redo.svg')==1,'Native redo did not restore rectangle'
        app.click_window(93,177)
        app.click_window(430,380)
        app.expect('rectangle-selected','Rectangle','POSITION','ROTATION')
        b=app.window['bounds']
        app.event('drag',b['X']+710,b['Y']+550,b['X']+760,b['Y']+600)
        assert export('resized.svg')==1
        group=ET.parse(out/'resized.svg').getroot().find('{http://www.w3.org/2000/svg}g')
        rectangle=group.find('{http://www.w3.org/2000/svg}rect')
        assert abs(float(rectangle.attrib['width'])-330)<2, 'Corner drag did not resize width'
        assert abs(float(rectangle.attrib['height'])-220)<2, 'Corner drag did not resize height'
        report['checks'].append({'name':'native-corner-resize','status':'passed'})
        b=app.window['bounds']
        app.event('drag',b['X']+595,b['Y']+356,b['X']+729,b['Y']+490)
        assert export('rotated.svg')==1
        group=ET.parse(out/'rotated.svg').getroot().find('{http://www.w3.org/2000/svg}g')
        angle=float(re.search(r'rotate\(([-+0-9.eE]+)\)',group.attrib['transform']).group(1))
        assert abs(angle-90)<2, f'Rotation handle produced {angle}, expected 90 degrees'
        report['checks'].append({'name':'native-rotation-handle','status':'passed'})
        # The retained rotation slider starts at the same left edge as its label.
        anchored_click('ROTATION',edge='left',dx=122*1.25/2,dy=35)
        assert export('rotation-slider.svg')==1
        group=ET.parse(out/'rotation-slider.svg').getroot().find('{http://www.w3.org/2000/svg}g')
        angle=float(re.search(r'rotate\(([-+0-9.eE]+)\)',group.attrib['transform']).group(1))
        assert abs(angle)<6, f'Rotation slider midpoint produced {angle}'
        report['checks'].append({'name':'native-rotation-slider','status':'passed','angle':angle})
        app.click_text('All boards')
        app.expect('returned-library','Whiteboards','1 item','Native board proof','Rename','Open')
        app.launch(['--dark','--workspace','whiteboard'],'640x600')
        app.expect('library-dark-narrow','Whiteboards','New board')
        app.click_text('New board')
        app.shot('board-dark-narrow')
        if keyboard_failure: raise AssertionError('Native keyboard undo after export remains unresolved; toolbar and later canvas checks are recorded separately')
        report['status']='passed'
    except BaseException as e:
        report.update(status='failed',error=str(e));raise
    finally:
        app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)

if __name__=='__main__':main()
