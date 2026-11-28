#!/usr/bin/env python3
"""Original Slides Review: comment/reply/resolve, checkers and PPTX persistence."""
import argparse, hashlib, json, time, zipfile
from pathlib import Path
from parity_native import APP, WORKSPACE, Native
from slides_native import query
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
parser.add_argument('--helper',type=Path,required=True)
args=parser.parse_args();out=APP/'artifacts'/('slides-review-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def phrase(label):
    app.raise_window();shot,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),label));assert boxes,label
    exact=[box for box in boxes if box['text']==label];box=max(exact or boxes,key=lambda box:box['y']);w=app.window['bounds']
    app.event('click',w['X']+(box['x']+box['width']/2)*w['Width'],w['Y']+(1-box['y']-box['height']/2)*w['Height'])
try:
    app.launch(['--light','--workspace','slides'],'1280x850')
    app.click_text('Review',exact=True);phrase('New')
    app.text('Native review thread');app.key(36);app.text('Second comment line');phrase('Post')
    comments=query(app,'comment.list');assert comments[0]['text']=='Native review thread\nSecond comment line',comments
    app.expect('comments-pane','Comments','Native review thread','Reply')
    app.click_text('Reply');app.text('Native reply');app.key(36)
    comments=query(app,'comment.list');assert comments[0]['replies'][0]['text']=='Native reply',comments
    phrase('Resolve');assert query(app,'comment.list')[0]['resolved']
    phrase('Reopen');assert not query(app,'comment.list')[0]['resolved']
    r['checks'].append({'name':'native comment reply resolve reopen','status':'passed'})
    phrase('Spelling');app.expect('spelling-dialog','The spelling check is complete');phrase('Close')
    phrase('Check');app.expect('accessibility-dialog','Accessibility Checker','Go to');phrase('Close')
    native=app.save_as('native-review.deckcraft')
    saved=app.save_as('native-review.pptx')
    with zipfile.ZipFile(saved) as archive:
        comment_xml=b'\n'.join(archive.read(name) for name in archive.namelist() if 'comment' in name.lower() and name.endswith('.xml'))
    assert b'Native review thread' in comment_xml and b'Native reply' in comment_xml
    app.launch(['--dark','--workspace','slides',str(saved)],'640x650')
    # Exercise the original horizontal tab strip at narrow width.
    app.raise_window();_,boxes=app.shot('narrow-tabs')
    if not any(b['text']=='Review' for b in boxes):
        target=next(b for b in boxes if b['text'] in ('Slide Show','Transitions','Animations'))
        w=app.window['bounds'];app.event('scroll',w['X']+(target['x']+target['width']/2)*w['Width'],w['Y']+(1-target['y']-target['height']/2)*w['Height'],-700,0)
    app.click_text('Review',exact=True)
    # Reopened data is checked independently of narrow ribbon overflow.
    comments=query(app,'comment.list')
    # Original pptx::write::comments_xml deliberately emits replies as classic
    # separate comments. Verify all text survives that existing format behavior.
    assert [c['text'] for c in comments]==['Native review thread\nSecond comment line','Native reply'],comments
    app.shot('review-dark-narrow')
    r['checks'].append({'name':'PPTX preserves parent and reply text as original classic comments','status':'passed'})
    app.launch(['--dark','--workspace','slides',str(native)],'1100x850')
    comments=query(app,'comment.list');assert comments[0]['replies'][0]['text']=='Native reply',comments
    r['checks'].append({'name':'native presentation preserves reply thread','status':'passed'})
    r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
