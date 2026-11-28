#!/usr/bin/env python3
"""Copy-only PDF optimization through native controls; inspect saved PDFs and source hashes."""
import argparse, hashlib, json, socket, time
from pathlib import Path
from pypdf import PdfReader, PdfWriter
from parity_native import APP, Native, fixtures

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,required=True)
args=p.parse_args();out=APP/'artifacts'/('pdf-optimize-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
files=fixtures(out/'fixtures');source=files['pdf']
writer=PdfWriter();writer.append(PdfReader(source));writer.add_metadata({'/Title':'Optimizer metadata fixture'});writer.write(source)
digest=hashlib.sha256(source.read_bytes()).hexdigest()
r={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]};app=Native(args.binary.resolve(),args.helper.resolve(),out,r)
def check(name,value):
 assert value,name
 r['checks'].append({'name':name,'status':'passed'})
def box(text,lowest=False):
 app.raise_window();shot,_=app.shot('locate');boxes=json.loads(app.call('ocr-phrase',str(shot),text));assert boxes,text
 b=(min if lowest else max)(boxes,key=lambda b:b['y']);w=app.window['bounds']
 return(w['X']+(b['x']+b['width']/2)*w['Width'],w['Y']+(1-b['y']-b['height']/2)*w['Height'])
def click(text,lowest=False):app.event('click',*box(text,lowest))
def inspect(name):
 endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
 with socket.create_connection(('127.0.0.1',endpoint['port']),timeout=5)as stream:
  stream.sendall((json.dumps({'id':4,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'pdf'}})+'\n').encode())
  response=json.loads(stream.makefile('rb').readline(1024*1024))
 assert response.get('ok'),response.get('error')
 r.setdefault('inspections',[]).append({'name':name,'state':response['result']});return response['result']
def save(name):
 # The worker opens the native Save panel after the copy is ready.
 time.sleep(1);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5)
 app.panel_shots('save-'+name);app.key(0,'cmd');app.text(name);app.key(36)
 target=out/name;deadline=time.monotonic()+30
 while not target.exists() and time.monotonic()<deadline:time.sleep(.2)
 check('Saved '+name,target.exists());time.sleep(.5);inspect('after-'+name);app.expect('page-after-'+name,'Native PDF fixture');return PdfReader(target)
try:
 app.launch(['--light','--workspace','tools',str(source)],'1100x900');app.expect('tools','Tool catalog');inspect('initial');click('Compress a PDF');click('Reduce file size')
 reduced=save('reduced.pdf');check('Reduce keeps both pages',len(reduced.pages)==2);check('Reduce preserves content','Native PDF fixture' in reduced.pages[0].extract_text());check('Reduce preserves metadata',reduced.metadata.title=='Optimizer metadata fixture')
 click('Advanced');app.expect('optimizer-images','PDF Optimizer','Color Images','Grayscale Images');click('Audit space usage');app.expect('space-audit','Space Audit','Total');click('OK',True)
 click('Discard Objects');app.expect('optimizer-objects','Discard bookmarks','Flatten form fields');click('Clean Up');app.expect('optimizer-clean','Remove invalid links','Remove unused objects');click('Discard User Data');app.expect('optimizer-data','Discard hidden text');click('Discard document information')
 click('OK',True);optimized=save('optimized.pdf');check('Advanced copy keeps both pages',len(optimized.pages)==2);check('Advanced copy preserves content','Native PDF fixture' in optimized.pages[0].extract_text());check('Chosen metadata removal is applied',not optimized.metadata or optimized.metadata.title!='Optimizer metadata fixture')
 check('Original PDF remains byte-identical',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark','--workspace','tools',str(source)],'640x700');click('Compress a PDF');click('Advanced');app.expect('optimizer-narrow','PDF Optimizer','Color Images');click('Discard User Data');app.expect('optimizer-narrow-data','Discard hidden text');app.shot('optimizer-narrow-padding');click('Cancel',True)
 r['status']='passed'
except BaseException as error:r.update(status='failed',error=str(error));raise
finally:app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
