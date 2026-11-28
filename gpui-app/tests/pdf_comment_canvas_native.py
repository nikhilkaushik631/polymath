#!/usr/bin/env python3
"""Native annotation gestures on a cropped, rotated synthetic PDF.

Requires the canvas-selection slice; never run before the coordinator's GUI handoff.
Uses measured page bounds and actual red annotation pixels to locate the page.
"""
import argparse
import hashlib
import json
import socket
import time
from pathlib import Path
from PIL import Image, ImageCms
from io import BytesIO
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject, NumberObject, TextStringObject
from parity_native import APP, Native, fixtures

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--binary',type=Path,required=True)
parser.add_argument('--helper',type=Path,required=True)
args=parser.parse_args()
out=APP/'artifacts'/('pdf-comment-canvas-native-'+time.strftime('%Y%m%d-%H%M%S'));out.mkdir()
source=fixtures(out/'fixtures')['pdf'];writer=PdfWriter();writer.append(PdfReader(source))
writer.pages[0].cropbox.lower_left=(30,40);writer.pages[0].cropbox.upper_right=(580,760);writer.pages[0].rotate(90)
original=[100.,300.,180.,380.]
writer.add_annotation(0,DictionaryObject({
 NameObject('/Type'):NameObject('/Annot'),NameObject('/Subtype'):NameObject('/Square'),
 NameObject('/Rect'):ArrayObject([FloatObject(v)for v in original]),
 NameObject('/Contents'):TextStringObject('Native movable rectangle'),
 NameObject('/T'):TextStringObject('Canvas reviewer'),NameObject('/NM'):TextStringObject('canvas-square'),
 NameObject('/C'):ArrayObject([FloatObject(1),FloatObject(0),FloatObject(0)]),
 NameObject('/IC'):ArrayObject([FloatObject(1),FloatObject(0),FloatObject(0)]),NameObject('/F'):NumberObject(4),
}))
writer.write(source);digest=hashlib.sha256(source.read_bytes()).hexdigest()
report={'binary':str(args.binary),'synthetic_only':True,'checks':[],'processes':[]}
app=Native(args.binary.resolve(),args.helper.resolve(),out,report)
def check(name,value):
 assert value,name
 report['checks'].append({'name':name,'status':'passed'})
def inspect():
 endpoint=json.loads(app.endpoint.read_text());assert endpoint['host']=='127.0.0.1'
 with socket.create_connection((endpoint['host'],endpoint['port']),timeout=5)as stream:
  stream.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'document.inspect','params':{'workspace':'pdf'}})+'\n').encode())
  result=json.loads(stream.makefile('rb').readline(1024*1024))
 assert result.get('ok'),result.get('error')
 return result['result']
def annotation(path):
 reader=PdfReader(path)
 check('Saved page rotation preserved for '+path.name,reader.pages[0].rotation==90)
 check('Saved crop preserved for '+path.name,list(reader.pages[0].cropbox)==[30,40,580,760])
 return next(ref.get_object()for ref in reader.pages[0]['/Annots']if ref.get_object().get('/NM')=='canvas-square')
def rectangle(path,expected):
 actual=[float(v)for v in annotation(path)['/Rect']]
 check('Saved annotation rectangle matches '+path.name,all(abs(a-b)<1.5 for a,b in zip(actual,expected)))
 report.setdefault('rectangles',[]).append({'file':str(path),'actual':actual,'expected':expected})
def red_center(name):
 app.raise_window();state=inspect();shot,_=app.shot(name);im=Image.open(shot);window=app.window['bounds'];bounds=state['canvas_bounds']
 im=ImageCms.profileToProfile(im,ImageCms.ImageCmsProfile(BytesIO(im.info['icc_profile'])),ImageCms.createProfile('sRGB'),outputMode='RGB') if im.info.get('icc_profile') else im.convert('RGB')
 scale=im.width/window['Width'];left=max(0,int((bounds[0]+5)*scale));right=min(im.width,int((bounds[0]+bounds[2]-5)*scale))
 # Restrict to the actual page's horizontal extent and below the app chrome.
 pixels=im.load();points=[(x,y)for y in range(int((bounds[1]+5)*scale),min(im.height,int((bounds[1]+bounds[3]+60)*scale)))for x in range(left,right)if pixels[x,y][0]>240 and pixels[x,y][1]<20 and pixels[x,y][2]<20]
 assert len(points)>100,'No red rectangle rendered inside page bounds'
 center=[(min(p[i]for p in points)+max(p[i]for p in points))/2/scale for i in range(2)]
 user_scale=bounds[2]/720
 report.setdefault('coordinates',[]).append({'image':str(shot),'center':center,'user_scale':user_scale,'geometry':state})
 return [window['X']+center[0],window['Y']+center[1]],user_scale

def save(name):
 app.key(1,'cmd+shift');time.sleep(.5);app.key(5,'cmd+shift');time.sleep(.3);app.text(str(out));app.key(36);time.sleep(.5)
 app.panel_shots('save-'+name);app.key(0,'cmd');app.text(name);app.key(36)
 target=out/name;deadline=time.monotonic()+30
 while not target.exists()and time.monotonic()<deadline:time.sleep(.2)
 check('Native Save Copy writes '+name,target.exists());time.sleep(.5)
 check('Page remains rendered after '+name,inspect()['canvas_bounds'][3]>100)
 return target
try:
 app.launch(['--light',str(source)],'1100x900');app.expect('fixture','native.pdf')
 center,scale=red_center('before-move');delta=[40.,30.]
 app.event('drag',*center,center[0]+delta[0],center[1]+delta[1]);time.sleep(.8)
 moved=[original[0]+30/scale,original[1]+40/scale,original[2]+30/scale,original[3]+40/scale]
 moved_path=save('moved.pdf');rectangle(moved_path,moved)
 app.key(6,'cmd');time.sleep(.6);rectangle(save('move-undone.pdf'),original)
 app.key(6,'cmd+shift');time.sleep(.6);rectangle(save('move-redone.pdf'),moved)
 center,scale=red_center('before-resize')
 # With /Rotate=90, the bottom-right screen handle is the user-space upper-right.
 handle=[center[0]+(moved[3]-moved[1])*scale/2,center[1]+(moved[2]-moved[0])*scale/2]
 app.event('drag',*handle,handle[0]+20,handle[1]+25);time.sleep(.8)
 resized=[moved[0],moved[1],moved[2]+25/scale,moved[3]+20/scale]
 resized_path=save('resized.pdf');rectangle(resized_path,resized)
 app.key(6,'cmd');time.sleep(.6);rectangle(save('resize-undone.pdf'),moved)
 check('Original source bytes unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
 app.launch(['--dark',str(resized_path)],'640x700');app.expect('narrow-reopen','resized.pdf');red_center('narrow-red-annotation')
 report['status']='passed'
except BaseException as error:
 report.update(status='failed',error=str(error));raise
finally:
 app.stop();(out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(out/'report.json',flush=True)
