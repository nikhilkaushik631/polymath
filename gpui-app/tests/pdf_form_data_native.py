#!/usr/bin/env python3
"""Native advanced field rules and data import/export, checked against PDF/CSV output."""
import argparse,csv,hashlib,json,time
from pathlib import Path
from pypdf import PdfReader,PdfWriter
from pypdf.generic import ArrayObject,BooleanObject,DictionaryObject,NameObject,NumberObject,TextStringObject
from parity_native import APP,Native,fixtures

p=argparse.ArgumentParser(description=__doc__);p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True);args=p.parse_args()
out=APP/'artifacts'/('pdf-form-data-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir();files=fixtures(out/'fixtures');source=files['pdf']
w=PdfWriter();w.append(PdfReader(source));font=w.pages[0]['/Resources']['/Font']['/F1']
f=DictionaryObject({NameObject('/Type'):NameObject('/Annot'),NameObject('/Subtype'):NameObject('/Widget'),NameObject('/FT'):NameObject('/Tx'),NameObject('/T'):TextStringObject('Amount'),NameObject('/V'):TextStringObject('12.5'),NameObject('/DV'):TextStringObject('12.5'),NameObject('/DA'):TextStringObject('/Helv 12 Tf 0 g'),NameObject('/Rect'):ArrayObject([NumberObject(n)for n in[40,500,200,524]]),NameObject('/F'):NumberObject(4),NameObject('/P'):w.pages[0].indirect_reference})
ref=w._add_object(f);w.pages[0][NameObject('/Annots')]=ArrayObject([ref]);w._root_object[NameObject('/AcroForm')]=w._add_object(DictionaryObject({NameObject('/Fields'):ArrayObject([ref]),NameObject('/DA'):TextStringObject('/Helv 12 Tf 0 g'),NameObject('/NeedAppearances'):BooleanObject(True),NameObject('/DR'):DictionaryObject({NameObject('/Font'):DictionaryObject({NameObject('/Helv'):font})})}));w.write(source)
digest=hashlib.sha256(source.read_bytes()).hexdigest();data=out/'fixtures'/'values.xfdf';data.write_text('<?xml version="1.0"?><xfdf xmlns="http://ns.adobe.com/xfdf/"><fields><field name="Amount"><value>42</value></field></fields></xfdf>')
r={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]};app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def check(name,condition):
 assert condition,name
 r['checks'].append({'name':name,'status':'passed'})
def locate(text,lowest=False):
 app.raise_window();path,_=app.shot('locate');items=json.loads(app.call('ocr-phrase',str(path),text));assert items,text;b=(min if lowest else max)(items,key=lambda item:item['y']);bounds=app.window['bounds'];return bounds['X']+(b['x']+b['width']/2)*bounds['Width'],bounds['Y']+(1-b['y']-b['height']/2)*bounds['Height'],b

def click(text,lowest=False):x,y,_=locate(text,lowest);app.event('click',x,y)
def field(label,value):
 app.raise_window();path,_=app.shot('field-locate');items=json.loads(app.call('ocr-rects',str(path)));items=[item for item in items if item['text'].strip().rstrip(':').casefold()==label.casefold()]
 if items:
  b=max(items,key=lambda item:item['y']);bounds=app.window['bounds'];x=bounds['X']+(b['x']+b['width']/2)*bounds['Width'];y=bounds['Y']+(1-b['y']-b['height']/2)*bounds['Height']
 else:x,y,b=locate(label)
 app.event('click',x,y+b['height']*app.window['bounds']['Height']/2+24);app.key(0,'cmd');app.text(value)
def tool(label):
 click('Find tools and commands');x,y,b=locate('Find tools and commands',True)
 app.event('click',x,y+b['height']*app.window['bounds']['Height']/2+24);app.key(0,'cmd');app.text(label);click(label,True)
def save_dialog(name):
 time.sleep(.5);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5);app.panel_shots('save-'+name);app.key(0,'cmd');app.text(name);app.key(36)
 path=out/name;deadline=time.monotonic()+30
 while not path.exists()and time.monotonic()<deadline:time.sleep(.2)
 check('Saved '+name,path.exists());time.sleep(.5);return path
try:
 app.launch(['--light','--workspace','tools',str(source)],'1100x900');app.expect('initial','Native PDF fixture');tool('Field list');click('Amount');click('Properties');click('Format');click('Number');field('Decimal places','2');click('CHF')
 click('Validate');click('Field value is in range');field('Minimum','0');field('Maximum','100')
 click('Actions');click('On Focus');field('Script',"// Native multiline action\nvar amount = this.getField('Amount');\namount.value;")
 for attempt in range(5):
  app.raise_window();path,_=app.shot('action-add-locate');items=json.loads(app.call('ocr-rects',str(path)));items=[item for item in items if item['text'].strip()=='Add']
  if items:
   item=min(items,key=lambda item:item['y']);b=app.window['bounds'];app.event('click',b['X']+(item['x']+item['width']/2)*b['Width'],b['Y']+(1-item['y']-item['height']/2)*b['Height']);break
  assert attempt<4,'Add action button is not reachable'
  b=app.window['bounds'];app.event('scroll',b['X']+b['Width']*.65,b['Y']+b['Height']*.45,0,-300)
 app.shot('action-added')
 click('OK',True);time.sleep(.6)
 app.key(1,'cmd+shift');rules=save_dialog('rules.pdf');doc=PdfReader(rules);field_obj=doc.get_fields()['Amount'].indirect_reference.get_object();actions=field_obj['/AA'].get_object()
 def script(key):
  value=actions[key].get_object()['/JS'];value=value.get_object();return value.get_data().decode()if hasattr(value,'get_data')else str(value)
 check('Number format action is saved','AFNumber_Format'in script('/F'));check('Selected CHF currency is saved','CHF'in script('/F'));check('Range validation action is saved','AFRange_Validate'in script('/V'));check('Multiline authored action is preserved','\nvar amount'in script('/Fo'))
 tool('Import data');time.sleep(.4);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(data));app.key(36);time.sleep(.4);app.key(36);time.sleep(.8)
 app.key(1,'cmd+shift');imported=save_dialog('imported.pdf');check('Native XFDF import updates retained field',str(PdfReader(imported).get_fields()['Amount']['/V'])=='42')
 tool('Export data');app.expect('export-form-dialog','Export form data','XFDF','CSV');click('CSV')
 app.raise_window();path,_=app.shot('export-action');items=json.loads(app.call('ocr-phrase',str(path),'Export'));items=[item for item in items if item['x']>.5];assert items,'Export dialog action';item=min(items,key=lambda item:item['y']);b=app.window['bounds'];app.event('click',b['X']+(item['x']+item['width']/2)*b['Width'],b['Y']+(1-item['y']-item['height']/2)*b['Height']);csv_file=save_dialog('values.csv')
 with csv_file.open(newline='')as f:rows=list(csv.reader(f))
 check('CSV export contains field name and current value',any('Amount'in row for row in rows)and any('42'in row for row in rows))
 check('Original PDF is unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.expect('page-after-data-export','Native PDF fixture');r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
