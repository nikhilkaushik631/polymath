#!/usr/bin/env python3
"""Prepare Form native acceptance: create, edit properties, undo/redo, save, and reopen."""
import argparse, hashlib, json, time
from collections import deque
from pathlib import Path
from PIL import Image
from pypdf import PdfReader
from parity_native import APP, Native, fixtures

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True)
args=p.parse_args();out=APP/'artifacts'/('pdf-forms-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
files=fixtures(out/'fixtures');source=files['pdf'];digest=hashlib.sha256(source.read_bytes()).hexdigest()
r={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]};app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def check(name,value):
 assert value,name
 r['checks'].append({'name':name,'status':'passed'})
def locate(text,lowest=False):
 app.raise_window();shot,_=app.shot('locate');items=json.loads(app.call('ocr-phrase',str(shot),text));assert items,'Missing visible control: '+text
 item=(min if lowest else max)(items,key=lambda b:b['y']);b=app.window['bounds']
 return b['X']+(item['x']+item['width']/2)*b['Width'],b['Y']+(1-item['y']-item['height']/2)*b['Height'],item

def click(text,lowest=False):
 x,y,_=locate(text,lowest);app.event('click',x,y)
def field(label,value):
 x,y,item=locate(label);app.event('click',x,y+item['height']*app.window['bounds']['Height']/2+24);app.key(0,'cmd');app.text(value)
def tool(label):
 click('Find tools and commands');x,y,b=locate('Find tools and commands',True)
 app.event('click',x,y+b['height']*app.window['bounds']['Height']/2+24);app.key(0,'cmd');app.text(label);click(label,True)
def page_rect():
 # Locate the large connected white page, excluding small inputs and chrome.
 app.raise_window();path,_=app.shot('page-placement');image=Image.open(path).convert('RGB');step=4
 small=image.resize((image.width//step,image.height//step));w,h=small.size;px=small.load()
 white={(x,y)for y in range(10,h-10)for x in range(60,w-10)if min(px[x,y])>=254};largest=[]
 while white:
  start=white.pop();q=deque([start]);component=[start]
  while q:
   x,y=q.popleft()
   for next_point in[(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
    if next_point in white:white.remove(next_point);q.append(next_point);component.append(next_point)
  if len(component)>len(largest):largest=component
 assert largest,'No rendered white page'
 left=min(x for x,y in largest)*step;right=(max(x for x,y in largest)+1)*step;top=min(y for x,y in largest)*step;bottom=(max(y for x,y in largest)+1)*step
 assert right-left>180 and bottom-top>250,'Detected component is not a PDF page'
 b=app.window['bounds'];result=(b['X']+left/image.width*b['Width'],b['Y']+top/image.height*b['Height'],(right-left)/image.width*b['Width'],(bottom-top)/image.height*b['Height'])
 r.setdefault('page_bounds',[]).append(result);return result

def save(name):
 # Avoid clicking the page: the retained field-creation tool may still be active.
 app.key(1,'cmd+shift');time.sleep(.5);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5)
 app.panel_shots('save-'+name);app.key(0,'cmd');app.text(name);app.key(36)
 target=out/name;deadline=time.monotonic()+30
 while not target.exists() and time.monotonic()<deadline:time.sleep(.2)
 check('Saved '+name,target.exists());time.sleep(.5);return target,PdfReader(target)

def rect_for(reader,name):
 for page in reader.pages:
  for ref in page.get('/Annots',[]):
   widget=ref.get_object();parent=widget.get('/Parent');owner=parent.get_object()if parent else widget
   if owner.get('/T')==name:return [float(v)for v in widget['/Rect']]
 raise AssertionError('No widget for '+name)
try:
 app.launch(['--light','--workspace','tools',str(source)],'1100x900');app.expect('tools','Tool catalog','Native PDF fixture');tool('Text field')
 x,y,w,h=page_rect();app.event('drag',x+w*.15,y+h*.22,x+w*.6,y+h*.27);time.sleep(.8)
 app.expect('field-created','Text1','Properties');click('Properties');app.expect('properties-general','Text Field Properties','Name','Tooltip')
 field('Name','Customer');field('Tooltip','Customer full name');click('Required');click('Appearance');field('Font Size','14')
 click('Position');field('Left','48');field('Bottom','500');field('Width','180');field('Height','26')
 click('Options');field('Default Value','Example customer');click('OK',True);time.sleep(.8)
 saved,reader=save('prepared-form.pdf');fields=reader.get_fields()or{};check('Native creation and rename persist',set(fields)=={'Customer'})
 check('Required property persists',int(fields['Customer'].get('/Ff',0))&2!=0);check('Tooltip persists',fields['Customer'].get('/TU')=='Customer full name');check('Default value persists',fields['Customer'].get('/DV')=='Example customer')
 check('Position properties persist',all(abs(a-b)<.01 for a,b in zip(rect_for(reader,'Customer'),[48,500,228,526])))
 app.key(6,'cmd');time.sleep(.6);_,undone=save('properties-undone.pdf');check('Undo restores original field identity','Text1'in(undone.get_fields()or{})and'Customer'not in(undone.get_fields()or{}))
 app.key(6,'cmd+shift');time.sleep(.6);_,redone=save('properties-redone.pdf');check('Redo restores edited field','Customer'in(redone.get_fields()or{}))
 click('Customer',True);click('Delete field');time.sleep(.5);_,deleted=save('field-deleted.pdf');check('Native delete removes form field',not deleted.get_fields())
 check('Original source remains unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark','--workspace','tools',str(saved)],'640x700')
 for attempt in range(5):
  try:click('Prepare a form');break
  except AssertionError:
   assert attempt<4,'Prepare a form is not reachable in the narrow catalog'
   b=app.window['bounds'];app.event('scroll',b['X']+100,b['Y']+b['Height']*.65,0,-300)
 b=app.window['bounds'];app.event('scroll',b['X']+100,b['Y']+b['Height']*.65,0,1800);click('Field list')
 app.expect('form-narrow-reopen','Customer');click('Customer',True);click('Properties');app.expect('properties-narrow','Text Field Properties','Tooltip');app.shot('properties-narrow-padding');click('Cancel',True)
 r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
