#!/usr/bin/env python3
"""Formula point mode/completion/F4 and real range gestures on synthetic Sheets.

Requires the formula checkpoint build and explicit exclusive GUI ownership.
Assertions read retained engine state and the actual saved XLSX; no control command
performs the edits under test.
"""
import argparse
import hashlib
import json
from pathlib import Path
import socket
import time
import zipfile
from xml.etree import ElementTree as ET
from parity_native import APP, Native
from sheets_native import query

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,required=True)
parser.add_argument('--helper',type=Path,required=True)
args=parser.parse_args()
out=APP/'artifacts'/('sheets-formula-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
source=out/'formula-fixture.csv';source.write_text('Anchor,10,20\n2,4,8\n3,6,12\n')
digest=hashlib.sha256(source.read_bytes()).hexdigest()
report={'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
def check(name,condition):
 assert condition,name
 report['checks'].append({'name':name,'status':'passed'})
def state():
 endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
 with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5)as stream:
  stream.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'sheets'}})+'\n').encode())
  result=json.loads(stream.makefile('rb').readline(1024*1024))
 assert result.get('ok'),result
 return result['result']['grid']
def geometry():
 app.raise_window();s=state();image,_=app.shot('grid-calibration');bounds=app.window['bounds']
 # A known synthetic cell provides an observed content/titlebar offset;
 # small single-letter column headings are often omitted by Vision.
 matches=json.loads(app.call('ocr-phrase',str(image),'Anchor'))
 left=s['bounds'][0]+s['header'][0];right=left+s['defaultColWidth']*s['scale']
 matches=[b for b in matches if left-3 <= (b['x']+b['width']/2)*bounds['Width'] <= right+3]
 assert matches,'Visible synthetic A1 Anchor cell is required for grid calibration'
 heading=min(matches,key=lambda b:b['y'])
 offset=(1-heading['y']-heading['height']/2)*bounds['Height']-s['bounds'][1]-s['header'][1]-s['defaultRowHeight']*s['scale']/2
 report.setdefault('calibrations',[]).append({'offset':offset,'state':s})
 return s,bounds,offset
def point(row,col,edge=False):
 s,w,offset=geometry();fraction=1 if edge else .5
 return (w['X']+s['bounds'][0]+s['header'][0]+(col+fraction)*s['defaultColWidth']*s['scale'],w['Y']+offset+s['bounds'][1]+s['header'][1]+(row+fraction)*s['defaultRowHeight']*s['scale'])
def value(cell,text):
 result=query(app,'cell.get',{'cell':cell});check(cell+' evaluates to '+text,result['text']==text);return result
try:
 app.launch(['--light','--workspace','sheets',str(source)],'1100x850')
 app.expect('open','Anchor')
 app.event('click',*point(1,3));app.text('=su');time.sleep(.3)
 check('Function completion offers SUM', 'SUM' in state()['formula']['suggestions'])
 app.click_text('SUM',exact=True);time.sleep(.2)
 check('Native completion inserts function and opening parenthesis',state()['formula']['text']=='=SUM(')
 start=point(1,1);end=point(2,2);app.event('drag',*start,*end);time.sleep(.3)
 check('Point drag inserts a range without committing the edited cell',state()['formula']['text']=='=SUM(B2:C3')
 app.text(')');app.key(36);value('D2','30')
 app.event('click',*point(2,3));app.text('=');app.event('click',*point(1,1));app.key(118);time.sleep(.3)
 after_f4=state();report['f4_global_state']=after_f4;app.shot('after-f4')
 if after_f4['formula']['text']=='=B2':
  app.event('keymod',118,'','direct');time.sleep(.3);report['f4_direct_state']=state()
 check('F4 cycles the pointed reference to absolute',state()['formula']['text']=='=$B$2')
 app.key(6,'cmd');time.sleep(.2)
 check('Formula F4 remains one native input undo step',state()['formula']['text']=='=B2')
 app.key(6,'cmd+shift');app.key(36);value('D3','4')
 start=point(1,0);end=point(2,0);app.event('drag',*start,*end);time.sleep(.2)
 check('Range selection is retained',state()['selection']=='A2:A3')
 start=point(2,0,True);end=point(5,0);app.event('drag',*start,*end);time.sleep(.4)
 value('A4','4');value('A5','5');value('A6','6')
 app.key(6,'cmd');value('A6','');app.key(6,'cmd+shift');value('A6','6')
 saved=app.save_as('formula-and-fill.xlsx',None)
 with zipfile.ZipFile(saved)as archive:
  sheet=ET.fromstring(archive.read('xl/worksheets/sheet1.xml'));ns={'s':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'}
  formulas={c.attrib['r']:c.find('s:f',ns).text for c in sheet.findall('.//s:c',ns)if c.find('s:f',ns)is not None}
 check('Saved XLSX retains both real formulas',formulas.get('D2')=='SUM(B2:C3)' and formulas.get('D3')=='$B$2')
 check('Original CSV is unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark','--workspace','sheets',str(saved)],'640x700');value('D2','30');value('A6','6');app.shot('dark-narrow-formulas')
 report['status']='passed'
except BaseException as error:
 report.update(status='failed',error=str(error));raise
finally:
 app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)
