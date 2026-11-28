#!/usr/bin/env python3
"""Native original Slides view modes, outline/notes editing and saved PPTX."""
import argparse
import hashlib
import json
import socket
import time
from pathlib import Path
from parity_native import APP, WORKSPACE, Native, inspect_office
from slides_native import query


def inspect(app):
    endpoint=json.loads(app.endpoint.read_text())
    assert endpoint['host']=='127.0.0.1'
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5) as stream:
        stream.sendall((json.dumps({'id':4,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'slides'}})+'\n').encode())
        response=json.loads(stream.makefile('rb').readline(1024*1024))
    assert response.get('ok'),response.get('error')
    return response['result']


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--helper',type=Path,required=True)
    parser.add_argument('--gestures',action='store_true',help='Validate original Sorter wheel/reorder, Outline resize and Notes Page navigation')
    args=parser.parse_args()
    output=APP/'artifacts'/('slides-views-native-'+time.strftime('%Y%m%d-%H%M%S'));output.mkdir()
    report={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
    app=Native(args.binary.resolve(),args.helper.resolve(),output,report)
    def mode(expected):
        state=inspect(app);assert state['view']['mode']==expected,state
        report['checks'].append({'name':'view-'+expected,'state':state,'status':'passed'})
    def control(label, direction=-1):
        for attempt in range(5):
            app.raise_window();image,_=app.shot('locate-'+label.replace(' ','-'))
            boxes=json.loads(app.call('ocr-phrase',str(image),label))
            if not boxes and label=='Close Master View':
                boxes=json.loads(app.call('ocr-phrase',str(image),'Close Master'))
            if boxes:
                box=max(boxes,key=lambda b:b['y']);w=app.window['bounds']
                app.event('click',w['X']+(box['x']+box['width']/2)*w['Width'],w['Y']+(1-box['y']-box['height']/2)*w['Height'])
                return
            if attempt<4:
                w=app.window['bounds'];app.event('scroll',w['X']+w['Width']-180,w['Y']+300,direction*420,0)
        raise AssertionError('Missing visible ribbon control '+label)
    def reset_scroll():
        app.raise_window();w=app.window['bounds'];app.event('scroll',w['X']+w['Width']-180,w['Y']+300,2000,0)
    try:
        app.launch(['--light','--workspace','slides'],'1500x900')
        app.click_text('Click to add title');app.text('First view slide')
        app.click_text('Home',exact=True);control('New Slide')
        app.click_text('Click to add title');app.text('Second view slide')
        app.click_text('View',exact=True);control('Slide Sorter');mode('sorter')
        app.expect('sorter-two-slides','First view slide')
        snapshot=json.dumps(query(app,'document.inspect'))
        assert 'First view slide' in snapshot and 'Second view slide' in snapshot, snapshot
        report['checks'].append({'name':'sorter-two-title-model-values','status':'passed'})
        if args.gestures:
            app.raise_window();image,_=app.shot('sorter-gesture-locate')
            first=max(json.loads(app.call('ocr-phrase',str(image),'First view slide')),key=lambda b:b['y']);w=app.window['bounds']
            x=w['X']+(first['x']+first['width']/2)*w['Width'];y=w['Y']+(1-first['y']-first['height']/2)*w['Height']
            before=inspect(app)['view']['sorterZoom'];app.event('scroll',x,y,0,90,'cmd')
            assert inspect(app)['view']['sorterZoom']>before
            app.event('scroll',x,y,0,-90,'cmd')
            app.raise_window();image,_=app.shot('sorter-drag-locate')
            first=max(json.loads(app.call('ocr-phrase',str(image),'First view slide')),key=lambda b:b['y'])
            second=max(json.loads(app.call('ocr-phrase',str(image),'Second view slide')),key=lambda b:b['y']);w=app.window['bounds']
            app.event('drag',w['X']+(first['x']+first['width']/2)*w['Width'],w['Y']+(1-first['y']-first['height']/2)*w['Height'],w['X']+(second['x']+second['width']/2)*w['Width']+70,w['Y']+(1-second['y']-second['height']/2)*w['Height'])
            assert inspect(app)['slide']==1,inspect(app)
            assert [slide['title'] for slide in query(app,'document.inspect')['slides']]==['Second view slide','First view slide']
            app.key(6,'cmd')
            assert [slide['title'] for slide in query(app,'document.inspect')['slides']]==['First view slide','Second view slide']
            report['checks'].append({'name':'sorter-modifier-wheel-edge-reorder-undo','status':'passed'})
        app.click_text('First view slide',exact=True);app.key(124)
        assert inspect(app)['slide']==1
        app.click_text('View',exact=True);control('Outline View');mode('outline')
        if args.gestures:
            width=inspect(app)['view']['outlineWidth'];app.raise_window();image,_=app.shot('outline-resize-locate')
            first=max(json.loads(app.call('ocr-phrase',str(image),'First view slide')),key=lambda b:b['y']);w=app.window['bounds']
            x=w['X']+width*1.25-2;y=w['Y']+(1-first['y']-first['height']/2)*w['Height']
            app.event('drag',x,y,x+80,y)
            assert inspect(app)['view']['outlineWidth']>width+20,inspect(app)
            report['checks'].append({'name':'outline-original-divider-resize','status':'passed'})
        app.click_text('First view slide',exact=True);app.key(0,'cmd');app.text('Outline revised')
        app.click_text('View',exact=True)
        assert 'Outline revised' in json.dumps(query(app,'document.inspect'))
        control('Notes Page');mode('notesPage')
        app.click_text('Click to add notes');app.text('View notes first');app.key(36);app.text('View notes second')
        if args.gestures:
            before=inspect(app)['slide'];app.key(121);assert inspect(app)['slide']==before+1
            assert 'View notes first' in json.dumps(query(app,'document.inspect'))
            app.click_text('Click to add notes');app.key(116);assert inspect(app)['slide']==before
            report['checks'].append({'name':'notes-page-pageup-pagedown-flush','status':'passed'})
        app.click_text('View',exact=True)
        saved=app.save_as('view-modes.pptx')
        inspect_office(saved,'Outline revised');inspect_office(saved,'View notes first');inspect_office(saved,'View notes second')
        report['checks'].append({'name':'outline-notes-native-save','status':'passed','path':str(saved)})
        control('Normal',direction=1);mode('normal')
        control('Slide Master')
        assert inspect(app)['target']['kind'] in ('master','layout')
        app.shot('master-canvas')
        control('Close Master View',direction=1)
        assert inspect(app)['target']['kind']=='slides'
        for label,key in [('Ruler','ruler'),('Gridlines','gridlines'),('Guides','guides')]:
            control(label);assert inspect(app)['view'][key]
        control('Grayscale');assert inspect(app)['view']['grayscale']
        app.shot('rulers-grid-guides-grayscale')
        app.launch(['--dark','--workspace','slides',str(saved)],'640x600')
        app.expect('reopen-dark-narrow','Outline revised')
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error));raise
    finally:
        app.stop();(output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(output/'report.json',flush=True)

if __name__=='__main__':main()
