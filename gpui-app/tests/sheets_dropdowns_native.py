#!/usr/bin/env python3
"""Original table filter and validation dropdowns; synthetic XLSX/output checks.
Requires the dropdown checkpoint binary and an explicit exclusive GUI handoff.
"""
import argparse
import hashlib
import json
from pathlib import Path
import socket
import time
from openpyxl import Workbook,load_workbook
from openpyxl.worksheet.table import Table
from openpyxl.worksheet.datavalidation import DataValidation
from parity_native import APP,Native
from sheets_native import query

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,required=True);parser.add_argument('--helper',type=Path,required=True)
args=parser.parse_args();out=APP/'artifacts'/('sheets-dropdowns-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
source=out/'dropdown-fixture.xlsx';book=Workbook();sheet=book.active
for row in [['Anchor','Kind','Choice'],['First item','Keep','Red'],['Hidden item','Hide','Red'],['Last item','Keep','Red']]:sheet.append(row)
sheet.add_table(Table(displayName='Inventory',ref='A1:C4'))
validation=DataValidation(type='list',formula1='"Red,Blue"',allow_blank=True);sheet.add_data_validation(validation);validation.add('C2:C4');book.save(source)
digest=hashlib.sha256(source.read_bytes()).hexdigest();report={'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
calibrations={}
def check(name,condition):
 assert condition,name
 report['checks'].append({'name':name,'status':'passed'})
def state():
 endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
 with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5)as stream:
  stream.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'sheets'}})+'\n').encode())
  response=json.loads(stream.makefile('rb').readline(1024*1024))
 assert response.get('ok'),response
 grid=response['result']['grid'];grid['documentDirty']=response['result']['dirty'];return grid
def geometry():
 app.raise_window();s=state();path,_=app.shot('grid-calibration');window=app.window['bounds']
 matches=json.loads(app.call('ocr-phrase',str(path),'Anchor'));left=s['bounds'][0]+s['header'][0];right=left+s['defaultColWidth']*s['scale']
 matches=[box for box in matches if left-3<=(box['x']+box['width']/2)*window['Width']<=right+3]
 key=(app.process.pid,tuple(sorted(window.items())),tuple(s['bounds']),tuple(s['header']),s['scale'])
 if matches:
  box=min(matches,key=lambda b:b['y']);offset=(1-box['y']-box['height']/2)*window['Height']-s['bounds'][1]-s['header'][1]-s['defaultRowHeight']*s['scale']/2
  calibrations[key]=offset
 else:
  # Selecting another cell can make Vision omit the blue table header. Reuse
  # only a measured offset from this same process, window and grid geometry.
  assert key in calibrations,'Synthetic A1 must be visible for initial calibration'
  offset=calibrations[key]
 return s,window,offset

def cell_point(row,col,kind='cell'):
 s,w,offset=geometry();cw=s['defaultColWidth']*s['scale'];rh=s['defaultRowHeight']*s['scale'];x=s['bounds'][0]+s['header'][0]+col*cw;y=s['bounds'][1]+s['header'][1]+row*rh
 if kind=='filter':edge=min(18,max(10,rh-4));x+=cw-edge/2-2;y+=rh-edge/2-2
 elif kind=='validation':edge=min(22,max(14,rh));x+=cw+1+edge/2;y+=rh-edge/2
 else:x+=cw/2;y+=rh/2
 return w['X']+x,w['Y']+offset+y

def choose_filter_value(value,index):
 image,_=app.shot('value-locate');all_boxes=json.loads(app.call('ocr-phrase',str(image),'Select All'));assert all_boxes
 top=min(all_boxes,key=lambda b:b['y']);matches=json.loads(app.call('ocr-phrase',str(image),value));matches=[b for b in matches if b['y']+b['height']<top['y'] and abs(b['x']-top['x'])<.2]
 w=app.window['bounds']
 if matches:
  box=max(matches,key=lambda b:b['y']);x=(box['x']+box['width']/2)*w['Width'];y=(1-box['y']-box['height']/2)*w['Height']
 else:
  # Vision fast can omit checkbox-prefixed labels. The observed Select All
  # center anchors the original 125%-scale list: first row +40pt, pitch 33.75pt.
  # The synthetic fixture has sorted values [Hide, Keep]; saved rows below
  # independently verify the actual native click, not a control-plane edit.
  x=(top['x']+top['width']/2)*w['Width'];y=(1-top['y']-top['height']/2)*w['Height']+40+index*33.75
  report.setdefault('checkbox_geometry',[]).append({'value':value,'index':index,'anchor':top,'point':[x,y]})
 app.event('click',w['X']+x,w['Y']+y)
try:
 app.launch(['--light','--workspace','sheets',str(source)],'1100x850');app.expect('open','Anchor')
 # Small cell text is not a stable OCR target ("Hidden" can become "Hidd8n").
 # Assert exact imported content through the retained engine instead.
 check('Imported fixture retains the row to filter',query(app,'cell.get',{'cell':'A3'})['text']=='Hidden item')
 initial=hashlib.sha256(source.read_bytes()).hexdigest()
 app.event('click',*cell_point(0,1,'filter'));app.expect('filter-popup','Sort Ascending','Sort Descending','Select All','Clear Filter','Apply')
 app.key(53);check('Opening and cancelling a table filter leaves document clean',not state()['documentDirty'] and hashlib.sha256(source.read_bytes()).hexdigest()==initial)
 app.event('click',*cell_point(0,1,'filter'));app.expect('filter-ready','Select All')
 app.click_text('Select All');choose_filter_value('Keep',1);app.click_text('Apply',exact=True);time.sleep(.5)
 filtered=app.save_as('filtered.xlsx',None);saved=load_workbook(filtered)
 check('Native table criterion hides only the rejected worksheet row',saved.active.row_dimensions[3].hidden and not saved.active.row_dimensions[2].hidden and not saved.active.row_dimensions[4].hidden)
 check('Filter button remains enabled on the existing table',saved.active.tables['Inventory'].autoFilter is not None)
 app.key(6,'cmd');time.sleep(.3);undone=app.save_as('filter-undone.xlsx',None)
 check('One Undo restores the unfiltered table rows',not load_workbook(undone).active.row_dimensions[3].hidden)
 app.event('click',*cell_point(1,2));app.event('click',*cell_point(1,2,'validation'));app.expect('validation-list','Red','Blue')
 app.click_text('Blue',exact=True);time.sleep(.3);check('Validation picker commits Blue to the real cell',query(app,'cell.get',{'cell':'C2'})['text']=='Blue')
 selected=app.save_as('validation-selected.xlsx',None);saved=load_workbook(selected)
 check('Saved XLSX retains picked value and original rule',saved.active['C2'].value=='Blue' and any(rule.formula1=='"Red,Blue"' for rule in saved.active.data_validations.dataValidation))
 app.key(6,'cmd');check('Picking a validation value is one Undo',query(app,'cell.get',{'cell':'C2'})['text']=='Red')
 check('Synthetic original source is unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark','--workspace','sheets',str(selected)],'640x700');app.expect('dark-reopen','Anchor','Blue');app.event('click',*cell_point(1,2));app.event('click',*cell_point(1,2,'validation'));app.expect('narrow-list','Red','Blue');app.shot('dark-narrow-validation');report['status']='passed'
except BaseException as error:report.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)
