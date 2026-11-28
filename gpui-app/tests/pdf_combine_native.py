#!/usr/bin/env python3
"""Native Combine Files: mixed input, page selection, ordering, undo and PDF output."""
import argparse,hashlib,json,time
from pathlib import Path
from pypdf import PdfReader
from parity_native import APP,Native,fixtures

p=argparse.ArgumentParser(description=__doc__);p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True);args=p.parse_args()
out=APP/'artifacts'/('pdf-combine-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
files=fixtures(out/'fixtures');text_file=out/'fixtures'/'second-source.txt';text_file.write_text('Native combined text source\n')
hashes={str(path):hashlib.sha256(path.read_bytes()).hexdigest() for path in [files['pdf'],text_file]}
r={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]};app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def check(name,value):
 assert value,name
 r['checks'].append({'name':name,'status':'passed'})
def box(text):
 app.raise_window();shot,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),text));assert boxes,text
 b=max(boxes,key=lambda b:b['y']);w=app.window['bounds'];return(w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def click(text):app.event('click',*box(text))
def choose(path):
 app.key(5,'cmd+shift');time.sleep(.3);app.text(str(path));app.key(36);time.sleep(.5);app.key(36);time.sleep(.8)
try:
 app.launch(['--light','--workspace','tools'],'1100x900');app.expect('tools-landing','Work with PDFs');click('Open combine');app.expect('combine-empty','Combine Files','Add files')
 for path in [files['pdf'],text_file]:click('Add files');time.sleep(.3);choose(path);app.expect('added-'+path.stem,path.name)
 x,_=box('Pages to take');_,y=box('native.pdf');app.event('click',x,y);app.text('2')
 click('native.pdf');click('Move down');check('Move down changes source order',box('second-source.txt')[1]<box('native.pdf')[1])
 click('Undo');check('Native list undo restores order',box('native.pdf')[1]<box('second-source.txt')[1])
 click('Redo');check('Native list redo restores move',box('second-source.txt')[1]<box('native.pdf')[1])
 app.shot('combine-configured')
 # The footer Combine button is below the matching view title.
 shot,_=app.shot('combine-create-locate');boxes=json.loads(app.call('ocr-phrase',str(shot),'Combine'));b=min(boxes,key=lambda b:b['y']);w=app.window['bounds'];app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
 app.expect('combined-document','Native combined text source');click('Native combined text source');app.key(1,'cmd+shift');time.sleep(.5)
 app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5);app.panel_shots('combine-save-folder')
 app.key(0,'cmd');app.text('combined-output.pdf');app.key(36)
 saved=out/'combined-output.pdf';deadline=time.monotonic()+30
 while not saved.exists() and time.monotonic()<deadline:time.sleep(.2)
 check('Native Save Copy writes combined PDF',saved.exists());reader=PdfReader(saved)
 check('Per-file range produces two output pages',len(reader.pages)==2)
 check('Text source appears first','Native combined text source' in reader.pages[0].extract_text())
 check('Selected PDF page appears second','Second page searchable' in reader.pages[1].extract_text())
 check('Input files remain unchanged',all(hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest for path,digest in hashes.items()))
 app.launch(['--dark',str(saved)],'640x600');app.expect('combined-narrow-reopen','Native combined text source');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
