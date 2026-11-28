#!/usr/bin/env python3
"""Original PDF Print dialog acceptance using Save as PDF only; never submits a printer job."""
import argparse, hashlib, json, time
from pathlib import Path
from pypdf import PdfReader
from parity_native import APP, Native, fixtures

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True)
p.add_argument('--section',choices=['all','poster-narrow'],default='all')
a=p.parse_args();out=APP/'artifacts'/('pdf-print-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
source=fixtures(out/'fixtures')['pdf'];digest=hashlib.sha256(source.read_bytes()).hexdigest()
r={'binary':str(a.binary),'synthetic_only':True,'physical_printing':False,'section':a.section,'checks':[],'processes':[]}
app=Native(a.binary.resolve(),a.helper.resolve(),out,r)
def check(name,value):
 assert value,name
 r['checks'].append({'name':name,'status':'passed'})
def boxes(text,exact=False):
 app.raise_window();path,_=app.shot('locate')
 items=json.loads(app.call('ocr-rects' if exact else 'ocr-phrase',str(path),*(()if exact else(text,))))
 return [b for b in items if not exact or b['text'].strip().rstrip(':').casefold()==text.casefold()]
def click_box(b):
 w=app.window['bounds'];app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def scroll(dy):
 w=app.window['bounds'];app.event('scroll',w['X']+w['Width']*.35,w['Y']+w['Height']*.6,0,dy)
def click(text,scrolling=True):
 for attempt in range(6 if scrolling else 1):
  items=boxes(text,True) or boxes(text)
  if items:click_box(max(items,key=lambda b:b['y']));return
  if scrolling:scroll(-300)
 raise AssertionError('Missing visible print control: '+text)
def combo(label,value):
 for attempt in range(6):
  items=boxes(label,True) or boxes(label)
  if items:break
  scroll(-300)
 assert items,label
 b=max(items,key=lambda b:b['y']);w=app.window['bounds']
 app.event('click',w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y'])*w['Height']+24)
 items=[b for b in (boxes(value,True) or boxes(value))if b['x']<.62]
 if not items and label=='Pages per sheet' and value=='2':
  # Vision fast OCR omits isolated one-digit labels. The visible final '16'
  # anchors the original five-row menu: 2,4,6,9,16, each 34pt at 125% scale.
  anchors=[b for b in boxes('16',True)if b['x']<.62];assert anchors,'No verified pages-per-sheet menu'
  anchor=min(anchors,key=lambda b:b['y']);w=app.window['bounds']
  x=w['X']+(anchor['x']+anchor['width']/2)*w['Width'];y=w['Y']+(1-anchor['y']-anchor['height']/2)*w['Height']-4*42.5
  r.setdefault('locator_fallbacks',[]).append({'control':label,'value':value,'anchor':'16','row_height':42.5})
  app.event('click',x,y);return
 assert items,value
 click_box(min(items,key=lambda b:b['y']))
def open_print():
 app.key(35,'cmd');app.expect('print-open','Print','Printer','Copies')
 # Always select Save as PDF explicitly; the test never clicks a Print action.
 combo('Printer','Save as PDF')
def save(name):
 items=[b for b in boxes('Save as PDF')if b['x']>.6 and b['y']<.3]
 assert items,'Save as PDF footer must be selected before submitting'
 click_box(min(items,key=lambda b:b['y']));time.sleep(.6)
 app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5)
 app.panel_shots('save-'+name);app.key(0,'cmd');app.text(name);app.key(36)
 path=out/name;deadline=time.monotonic()+40
 while not path.exists()and time.monotonic()<deadline:time.sleep(.2)
 check('Saved '+name,path.exists());time.sleep(.6);return PdfReader(path)
try:
 app.launch(['--light','--workspace','tools',str(source)],'1100x900');app.expect('reader','Native PDF fixture');click('Native PDF fixture',False)
 if a.section=='all':
  open_print();combo('Paper','A4');click('Landscape');doc=save('a4-landscape.pdf')
  check('All pages print',len(doc.pages)==2)
  check('A4 output preserves source text','Native PDF fixture' in doc.pages[0].extract_text())
  check('A4 landscape geometry',abs(float(doc.pages[0].mediabox.width)-841.89)<.1 and abs(float(doc.pages[0].mediabox.height)-595.28)<.1)
  open_print();click('Multiple');combo('Pages per sheet','2');click('Print page border');doc=save('two-up.pdf')
  check('Two source pages become one imposed sheet',len(doc.pages)==1)
  check('Imposition preserves source content','Native PDF fixture'in doc.pages[0].extract_text())
  open_print();click('Booklet');doc=save('booklet.pdf');check('Booklet creates two sides',len(doc.pages)==2)
 open_print();click('Poster');scroll(-300);app.expect('poster-controls','Tile scale','Overlap','Cut marks');click('Cancel',False)
 check('Original source byte-identical',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark','--workspace','tools',str(source)],'640x700');w=app.window['bounds'];app.event('click',w['X']+w['Width']*.7,w['Y']+w['Height']*.52);app.key(35,'cmd');app.expect('print-narrow','Print','Printer','Cancel');app.shot('print-narrow-padding');click('Cancel',False)
 r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
