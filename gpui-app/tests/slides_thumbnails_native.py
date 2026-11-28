#!/usr/bin/env python3
"""Original normal-view thumbnail selection, section menus, resize and drag reorder."""
import argparse, base64, hashlib, json, socket, time
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
p.add_argument('--helper',type=Path,required=True)
p.add_argument('--show-only',type=Path,help='Recheck final narrow double-click show using a prior synthetic rail artifact')
a=p.parse_args();out=APP/'artifacts'/('slides-thumbnails-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'checks':[],'processes':[],'synthetic_only':True,'binary_sha256':hashlib.sha256(a.binary.read_bytes()).hexdigest()}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)

def check(name,condition):
    assert condition,name
    r['checks'].append({'name':name,'status':'passed'})

def inspect(method,params):
    endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
    with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5)as stream:
        stream.sendall((json.dumps({'id':4,'token':endpoint['token'],'method':method,'params':params})+'\n').encode())
        result=json.loads(stream.makefile('rb').readline(1024*1024))
    assert result.get('ok'),result.get('error')
    return result['result']

def state():
    return inspect('document.inspect',{'workspace':'slides'})['view']['thumbnails']

def point(index=None,edge=False):
    app.raise_window();app.shot('rail-geometry');s=state();w=app.window['bounds']
    offset=w['Height']-s['viewportHeight'];assert 0<=offset<80,(w,s)
    if index is None:
        x,y,width,height=s['bounds'];x+=width-2 if edge else 17.5;y+=50 if edge else 17.5
    else:
        row=next(row for row in s['rows'] if row['index']==index)
        x,y,width,height=row['bounds'];x+=width*.6;y+=height*.5
    return w['X']+x,w['Y']+offset+y

def click(label,right=False):
    app.raise_window();shot,rects=app.shot('menu-locate')
    boxes=[b for b in rects if b['text'].strip().rstrip('…. ') == label]
    boxes=boxes or json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    b=min(boxes,key=lambda b:b['y']);w=app.window['bounds']
    app.event('rightclick'if right else'click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])

try:
    if a.show_only:
        saved=a.show_only.resolve()
        assert saved.is_relative_to(APP/'artifacts') and saved.parent.name.startswith('slides-thumbnails-native-') and saved.name=='original-thumbnail-rail.deckcraft'
        r['show_only']=str(saved)
    else:
        app.launch(['--light','--workspace','slides'],'1500x1000')
        for title in ['Second original slide','Third original slide','Fourth original slide']:
            query(app,'slide.new',{'title':title})
        query(app,'slide.go',{'index':0});time.sleep(.5)
        app.event('click',*point());time.sleep(.3)
        check('Original rail opens at160 units',state()['visible'] and state()['width']==160)
        command_point=point(1);r['command_click_geometry']={'point':command_point,'state':state(),'window':app.window['bounds']}
        app.event('clickmod',*command_point,'cmd')
        selected=query(app,'document.inspect')['selection'];ids=[s['id']for s in query(app,'document.inspect')['slides']]
        r['command_click_selection']=selected;r['slide_ids']=ids;app.shot('after-command-click')
        check('Command click retains selected slides and activates the added slide',selected['slide']==1 and selected['slides']==ids[:2])
        app.event('clickmod',*point(2),'shift')
        selected=query(app,'document.inspect')['selection']
        check('Shift click selects the contiguous range from the active slide',selected['slide']==2 and selected['slides']==ids[1:3])
        app.event('click',*point(1));app.event('rightclick',*point(1))
        app.expect('original-slide-context','Cut','Copy','Paste','New Slide','Duplicate Slide','Delete Slide','Add Section','Layout','Reset Slide','Format Background','Hide Slide')
        click('Hide Slide');check('Native thumbnail menu hides selected slide',query(app,'document.inspect')['slides'][1]['hidden'])
        click('Undo');check('One Undo restores visibility',not query(app,'document.inspect')['slides'][1]['hidden'])
        app.event('rightclick',*point(1));click('Add Section')
        app.expect('original-section-header','Untitled Section');click('Untitled Section',right=True)
        app.expect('original-section-context','Rename Section','Remove Section','Move Section Up','Move Section Down')
        click('Rename Section');app.key(0,'cmd');app.text('Native Section');click('Rename')
        check('Original section rename updates retained document','Native Section'in json.dumps(query(app,'document.inspect')))
        start=point(3);end=point(0);app.event('drag',*start,end[0],end[1]-35)
        reordered=[s['id']for s in query(app,'document.inspect')['slides']]
        check('Native drag reorders actual slides',reordered==[ids[3],*ids[:3]])
        click('Undo');check('Single Undo restores slide order',[s['id']for s in query(app,'document.inspect')['slides']]==ids)
        edge=point(edge=True);app.event('drag',*edge,edge[0]+100,edge[1])
        check('Original rail resize changes width inside150–420 limits',220<state()['width']<260)
        saved=app.save_as('original-thumbnail-rail.deckcraft')
    app.launch(['--dark','--workspace','slides',str(saved)],'640x700')
    app.event('click',*point());app.expect('thumbnail-dark-narrow','Native Section')
    app.event('doubleclick',*point(0));time.sleep(.8)
    show=inspect('presentation.inspect',{});r['double_click_presentation']=show
    check('Thumbnail double-click starts the selected slide in fullscreen show',show and show['slide']==0 and show['hasImage'] and not show['closed'])
    app.shot('thumbnail-double-click-show')
    if show['presenter']:
        app.window_title='Presenter View — Polymath Slides';app.raise_window()
        app.expect('thumbnail-presenter-before-escape','End Show')
    app.key(53);time.sleep(.8);app.window_title=None
    app.expect('thumbnail-show-return','Save As');check('Escape closes thumbnail-launched show',inspect('presentation.inspect',{}) is None)
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json',flush=True)
