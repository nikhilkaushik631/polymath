#!/usr/bin/env python3
"""Native reading/fullscreen playback, keyboard navigation and return to editor."""
import argparse,hashlib,json,time
from pathlib import Path
from parity_native import Native,APP,WORKSPACE
from slides_native import query
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--helper',type=Path,required=True)
parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
args=parser.parse_args()
out=APP/'artifacts'/('slides-show-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
r={'binary':str(args.binary),'binary_sha256':hashlib.sha256(args.binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary,args.helper.resolve(),out,r)
try:
    app.launch(['--light','--workspace','slides'])
    app.expect('editor','Click to add title')
    _,boxes=app.shot('title-locate');title=max((b for b in boxes if 'Click to add title' in b['text']),key=lambda b:b['height']);bounds=app.window['bounds']
    app.event('click',bounds['X']+(title['x']+title['width']/2)*bounds['Width'],bounds['Y']+(1-title['y']-title['height']/2)*bounds['Height'])
    app.text('Slide show fixture')
    before=query(app,'document.inspect')
    app.click_text('View',exact=True);app.click_text('Reading View',exact=True)
    app.expect('reading','Slide show fixture','Close')
    app.expect_absent('reading-no-editor-prompts','Click to add subtitle')
    app.click_text('Next',exact=True);app.expect('reading-end','End of slide show')
    app.click_text('Previous',exact=True);app.expect('reading-back','Slide show fixture')
    app.click_text('Close',exact=True);app.expect('back-to-editor','Save As')
    app.click_text('Slide Show',exact=True);app.click_text('Play from Start',exact=True)
    time.sleep(1)
    app.expect('full-screen','Slide show fixture')
    app.expect_absent('full-screen-no-shell','Save As')
    app.key(11);app.expect_absent('black-screen','Slide show fixture')
    app.key(11);app.expect('black-cleared','Slide show fixture')
    app.key(124);app.expect('full-screen-end','End of slide show')
    app.key(123);app.expect('full-screen-back','Slide show fixture')
    app.key(53);time.sleep(.8);app.expect('returned-editor','Save As')
    assert query(app,'document.inspect')==before,'Playback modified the authored document'
    r['checks'].append({'name':'playback preserves authored document','status':'passed'})
    r['status']='passed'
except BaseException as e:r.update(status='failed',error=str(e));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2));print(out/'report.json')
