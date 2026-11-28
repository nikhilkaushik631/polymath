#!/usr/bin/env python3
"""Original Draw/Pin/style workflow; run only after its build and explicit GUI handoff.

Uses synthetic pages, guarded native events, measured canvas coordinates and actual
saved PDF annotations. This suite is deliberately separate from the earlier canvas
move/resize acceptance so old-binary results cannot imply Draw support.
"""
import argparse
from collections import deque
import hashlib
import json
from pathlib import Path
import socket
import time
from PIL import Image
from pypdf import PdfReader, PdfWriter
from parity_native import APP, Native

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,required=True)
parser.add_argument('--helper',type=Path,required=True)
parser.add_argument('--narrow-only',type=Path,help='Recheck only the flyout using a prior synthetic polygon.pdf artifact')
args=parser.parse_args()
out=APP/'artifacts'/('pdf-comment-drawing-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
source=out/'draw-fixture.pdf';writer=PdfWriter();writer.add_blank_page(612,792);writer.write(source)
digest=hashlib.sha256(source.read_bytes()).hexdigest()
report={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
def check(name,condition):
 assert condition,name
 report['checks'].append({'name':name,'status':'passed'})
def inspect():
 endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
 with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5)as stream:
  stream.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'pdf'}})+'\n').encode())
  value=json.loads(stream.makefile('rb').readline(1024*1024))
 assert value.get('ok'),value.get('error')
 return value['result']
def coordinates():
 app.raise_window();state=inspect();path,_=app.shot('coordinate-calibration');im=Image.open(path).convert('RGB')
 step=4;small=im.resize((im.width//step,im.height//step));width,height=small.size;pixels=small.load()
 remaining={(x,y)for x in range(30,width-10)for y in range(10,height-10)if min(pixels[x,y])>=254};largest=[]
 while remaining:
  first=remaining.pop();queue=deque([first]);component=[first]
  while queue:
   x,y=queue.popleft()
   for adjacent in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
    if adjacent in remaining:remaining.remove(adjacent);queue.append(adjacent);component.append(adjacent)
  if len(component)>len(largest):largest=component
 assert largest,'No real white page available for calibration'
 left=min(p[0]for p in largest)*step;right=(max(p[0]for p in largest)+1)*step
 top=min(p[1]for p in largest)*step;bottom=(max(p[1]for p in largest)+1)*step
 assert right-left>180 and bottom-top>200,'Calibration component is not a document page'
 window=app.window['bounds'];offset=top/im.height*window['Height']-state['canvas_bounds'][1]
 report.setdefault('calibrations',[]).append({'offset':offset,'geometry':state})
 return state,window,offset

def point(user):
 state,window,offset=coordinates();x,y,width,height=state['canvas_bounds']
 return window['X']+x+width*user[0]/612,window['Y']+offset+y+height*(1-user[1]/792)

def quick(row):
 state,window,offset=coordinates();stage=state['comment_selection']['drawing']['stage']
 # Original 14pt inset + 4pt pill padding, 32pt button + 2pt gap, at 125%.
 app.event('click',window['X']+stage[0]+(14+4+16)*1.25,
           window['Y']+offset+stage[1]+(14+4+16+row*34)*1.25)
 time.sleep(.2)

def choose(label,command):
 if inspect()['comment_selection']['draw_tool'] is None:quick(4)
 quick(4);app.expect('draw-tools-'+label,'Rectangle','Arrow','Eraser')
 app.click_text(label);time.sleep(.25)
 check('Original flyout selects '+command,inspect()['comment_selection']['draw_tool']==command)

def annotations(path):
 return [ref.get_object()for page in PdfReader(path).pages for ref in page.get('/Annots',[])]

def save(name):
 target=app.save_as(name,None);time.sleep(.6)
 check('Canvas remains visible after '+name,inspect()['canvas_bounds'][3]>100)
 return annotations(target)
try:
 if args.narrow_only:
  saved=args.narrow_only.resolve();assert saved.is_relative_to(APP/'artifacts') and saved.parent.name.startswith('pdf-comment-drawing-native-') and saved.name=='polygon.pdf'
  page=PdfReader(saved).pages[0];assert list(page.mediabox)==[0,0,612,792]
  report['narrow_only']=str(saved)
  app.launch(['--dark',str(saved)],'640x700');app.expect('narrow-reopen','polygon.pdf');choose('Rectangle','comment.square')
  app.shot('draw-tools-dark-narrow');report['status']='passed'
 else:
  app.launch(['--light',str(source)],'1100x900');app.expect('fixture','draw-fixture.pdf')
  check('Draw source is mounted', 'drawing' in inspect()['comment_selection'])
  choose('Rectangle','comment.square')
  quick(6) # Original pin button follows the six primary tools.
  quick(8);app.expect('opacity-popup','Opacity');app.key(48) # Native Tab from popup into numeric field
  app.key(0,'cmd');app.text('45');app.key(36);app.key(53);time.sleep(.2)
  check('Escape dismisses the style popup before drawing',inspect()['comment_selection']['drawing']['popup'] is None)
  start=point((110,700));end=point((210,620));app.event('drag',*start,*end);time.sleep(.7)
  check('Pinned Rectangle remains selected',inspect()['comment_selection']['draw_tool']=='comment.square')
  first=save('rectangle.pdf');squares=[a for a in first if a.get('/Subtype')=='/Square']
  check('First rectangle gesture creates an actual saved Square',len(squares)==1);rect=squares[0]
  check('Rectangle gesture saves actual coordinates',all(abs(float(a)-b)<1.5 for a,b in zip(rect['/Rect'],[110,620,210,700])))
  check('Native opacity input affects saved annotation',abs(float(rect.get('/CA',1))-.45)<.001)
  quick(6) # Turn off pin, then finish one more rectangle.
  start=point((270,700));end=point((350,640));app.event('drag',*start,*end);time.sleep(.7)
  check('Unpinned drawing returns to Select',inspect()['comment_selection']['draw_tool']is None)
  app.key(6,'cmd');time.sleep(.6);undone=save('second-rectangle-undone.pdf')
  check('Drawing is one document undo step',len([a for a in undone if a.get('/Subtype')=='/Square'])==1)
  choose('Polygon','comment.polygon')
  vertices=[(260,590),(350,590),(300,510)]
  for vertex in vertices:app.event('click',*point(vertex));time.sleep(.1)
  app.event('click',*point(vertices[0]));time.sleep(.7)
  polygon=next(a for a in save('polygon.pdf')if a.get('/Subtype')=='/Polygon')
  expected=[coordinate for vertex in vertices for coordinate in vertex]
  check('Closing on first vertex saves the original polygon vertices',len(polygon['/Vertices'])==6 and all(abs(float(a)-b)<1.5 for a,b in zip(polygon['/Vertices'],expected)))
  choose('Connected lines','comment.polyline');app.event('click',*point((100,550)));app.event('click',*point((200,520)))
  check('Connected lines retain an unfinished gesture',inspect()['comment_selection']['drawing_pending'])
  app.key(53);time.sleep(.2)
  check('Escape cancels unfinished drawing',not inspect()['comment_selection']['drawing_pending'])
  cancelled=save('cancelled-polyline.pdf');check('Cancelled drawing creates no annotation',not any(a.get('/Subtype')=='/PolyLine'for a in cancelled))
  check('Source bytes unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
  app.launch(['--dark',str(out/'polygon.pdf')],'640x700');app.expect('narrow-reopen','polygon.pdf');choose('Rectangle','comment.square')
  app.shot('draw-tools-dark-narrow');report['status']='passed'
except BaseException as error:
 report.update(status='failed',error=str(error));raise
finally:
 app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)
