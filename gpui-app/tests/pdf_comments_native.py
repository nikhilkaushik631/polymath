#!/usr/bin/env python3
"""Original Comments acceptance: native drafts/replies/properties and saved PDF relationships.

Run only on a coordinated native GUI slot after the Comments modules are mounted.
All input is test-owned; no user documents or printer jobs are involved.
"""
import argparse, hashlib, json, re, socket, time
from collections import deque
from PIL import Image, ImageCms
from io import BytesIO
from pathlib import Path
from pypdf import PdfReader, PdfWriter
from pypdf.generic import ArrayObject, DictionaryObject, FloatObject, NameObject, NumberObject, TextStringObject
from parity_native import APP, Native, fixtures

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--binary', type=Path, required=True)
p.add_argument('--helper', type=Path, required=True)
p.add_argument('--generated-focus-workaround',action='store_true',help='Click generated page before Save on pre-focus-fix binaries only')
p.add_argument('--require-full-default-label',action='store_true',help='Require the complete default-action label inside padded sidebar bounds')
p.add_argument('--legacy-cards',action='store_true',help='Use the pre-canvas card grouping on acd4/9cade binaries')
p.add_argument('--section', choices=['threads','visibility-summary','defaults'], default='threads')
p.add_argument('--resume', type=Path, help='Resume remaining UI/property checks from this suite’s saved synthetic review-edit-undone.pdf')
a = p.parse_args()
assert not (a.resume and a.section != 'threads'), 'Resume belongs to the thread workflow'
out = APP / 'artifacts' / ('pdf-comments-native-' + time.strftime('%Y%m%d-%H%M%S'))
out.mkdir()
files = fixtures(out / 'fixtures')
source = files['pdf']
writer = PdfWriter()
writer.append(PdfReader(source))
writer.add_annotation(0, DictionaryObject({
 NameObject('/Type'): NameObject('/Annot'), NameObject('/Subtype'): NameObject('/Text'),
 NameObject('/Rect'): ArrayObject([FloatObject(v) for v in (70, 660, 92, 682)]),
 NameObject('/Contents'): TextStringObject('Review fixture paragraph'),
 NameObject('/T'): TextStringObject('Fixture reviewer'), NameObject('/NM'): TextStringObject('fixture-root'),
 NameObject('/Name'): NameObject('/Comment'), NameObject('/F'): NumberObject(4),
 NameObject('/C'): ArrayObject([FloatObject(1), FloatObject(.82), FloatObject(0)]),
}))
if a.section == 'visibility-summary':
 writer.add_annotation(0, DictionaryObject({
  NameObject('/Type'): NameObject('/Annot'), NameObject('/Subtype'): NameObject('/Square'),
  NameObject('/Rect'): ArrayObject([FloatObject(v) for v in (430, 640, 480, 690)]),
  NameObject('/Contents'): TextStringObject('Native visible rectangle'),
  NameObject('/T'): TextStringObject('Second reviewer'), NameObject('/NM'): TextStringObject('fixture-square'),
  NameObject('/F'): NumberObject(4), NameObject('/C'): ArrayObject([FloatObject(1), FloatObject(0), FloatObject(0)]),
  NameObject('/IC'): ArrayObject([FloatObject(1), FloatObject(0), FloatObject(0)]),
 }))
writer.write(source)
if a.resume:
 assert a.resume.resolve().is_relative_to((APP/'artifacts').resolve()),'Resume must use a retained synthetic test artifact'
 source.write_bytes(a.resume.read_bytes())
digest = hashlib.sha256(source.read_bytes()).hexdigest()
r = {'binary': str(a.binary), 'synthetic_only': True, 'generated_focus_workaround':a.generated_focus_workaround, 'require_full_default_label':a.require_full_default_label, 'checks': [], 'processes': []}
app = Native(a.binary.resolve(), a.helper.resolve(), out, r)
def check(name, condition):
 assert condition, name
 r['checks'].append({'name': name, 'status': 'passed'})
def locate(text, lowest=False):
 app.raise_window()
 shot, _ = app.shot('locate')
 boxes = json.loads(app.call('ocr-phrase', str(shot), text))
 assert boxes, 'Missing visible control: ' + text
 item = (min if lowest else max)(boxes, key=lambda b: b['y'])
 bounds = app.window['bounds']
 return bounds['X'] + item['x'] * bounds['Width'], bounds['Y'] + (1-item['y']-item['height']) * bounds['Height'], item['width']*bounds['Width'], item['height']*bounds['Height']
def click(text, lowest=False):
 x,y,w,h = locate(text, lowest)
 app.event('click', x+w/2, y+h/2)
def field(label, text):
 x,y,w,h = locate(label)
 app.event('click', x+w/2, y+h+24)
 app.key(0,'cmd'); app.text(text)
def inspect():
 endpoint = json.loads(app.endpoint.read_text())
 assert endpoint['host'] == '127.0.0.1'
 with socket.create_connection(('127.0.0.1',endpoint['port']),timeout=5) as stream:
  stream.sendall((json.dumps({'id': 4, 'token': endpoint['token'], 'method': 'document.inspect', 'params': {'workspace':'pdf'}})+'\n').encode())
  result = json.loads(stream.makefile('rb').readline(1024*1024))
 assert result.get('ok'), result.get('error')
 return result['result']
def open_comments(author='Fixture reviewer'):
 # Calibrate GPUI content coordinates against the real white page in the
 # screenshot; native titlebar/backing scale is not assumed to be 32 pixels.
 state = inspect(); app.raise_window(); path,_ = app.shot('rail-calibration')
 image=Image.open(path).convert('RGB'); step=4
 small=image.resize((image.width//step,image.height//step));w,h=small.size;pixels=small.load()
 white={(x,y)for y in range(10,h-10)for x in range(30,w-10)if min(pixels[x,y])>=254};largest=[]
 while white:
  first=white.pop();queue=deque([first]);component=[first]
  while queue:
   x,y=queue.popleft()
   for at in [(x-1,y),(x+1,y),(x,y-1),(x,y+1)]:
    if at in white:white.remove(at);queue.append(at);component.append(at)
  if len(component)>len(largest):largest=component
 assert largest,'No page available for coordinate calibration'
 left=min(x for x,y in largest)*step;right=(max(x for x,y in largest)+1)*step
 top=min(y for x,y in largest)*step;bottom=(max(y for x,y in largest)+1)*step
 assert right-left>180 and bottom-top>200,'Calibration component is not a PDF page'
 b=app.window['bounds'];offset=top/image.height*b['Height']-state['canvas_bounds'][1]
 r.setdefault('coordinate_calibrations',[]).append({'content_offset_y':offset,'page_bounds':state['canvas_bounds']})
 # Rail: 7.5pt top inset, 42.5pt chevron, 5pt gap, 21.25pt comment center.
 # Single-page canvas begins 35pt below the same body top.
 app.event('click',b['X']+b['Width']-22.5,b['Y']+offset+state['raw_canvas_bounds'][1]+41.25)
 app.expect('comments-open','Comments',author,'Review fixture paragraph')

def card_action(which):
 if a.legacy_cards:
  x,y,w,h=locate('Post reply');app.event('click',x+w+(31 if which=='more' else 68.5),y+h/2)
 else:
  # Original card header: right-aligned 22pt More and checkmark actions.
  # Locate the selected root's visible author prefix, which may truncate.
  app.raise_window();_,boxes=app.shot('card-header');b=app.window['bounds']
  authors=[box for box in boxes if re.search(r'\bfixture\s+revie',box['text'],re.I)]
  assert authors,'No visible fixture author header'
  author=min(authors,key=lambda box:box['y'])
  y=b['Y']+(1-author['y']-author['height'])*b['Height'];h=author['height']*b['Height']
  right=b['X']+b['Width']-36*1.25-12*1.25-8*1.25
  app.event('click',right-11*1.25-(27*1.25 if which=='mark' else 0),y+h/2)
def menu():
 card_action('more');app.expect('comment-menu','Set status','Properties')
def header_button(which, count=2):
 x,y,w,h=locate(f'{count} comments')
 # Original header: count plus More/Filter/Search, each 26pt at 125%.
 # Right panel is 208pt with 12pt side padding and a one-pixel border.
 inner=208*1.25-2*12*1.25-1;edge=26*1.25;gap=max(0,(inner-w-3*edge)/3)
 index={'more':0,'filter':1,'search':2}[which]
 app.event('click',x+w+gap+edge/2+index*(edge+gap),y+h/2)

def save(name, visible='Native PDF fixture'):
 app.key(1,'cmd+shift'); time.sleep(.5)
 app.key(5,'cmd+shift'); time.sleep(.3); app.text(str(out)); app.key(36); time.sleep(.5)
 app.panel_shots('save-'+name); app.key(0,'cmd'); app.text(name); app.key(36)
 target=out/name; deadline=time.monotonic()+30
 while not target.exists() and time.monotonic()<deadline: time.sleep(.2)
 check('Saved '+name,target.exists()); time.sleep(.6)
 app.expect('visible-after-'+name,visible)
 return target,PdfReader(target)
def annotations(reader):
 return [ref.get_object() for page in reader.pages for ref in page.get('/Annots',[])]
def root(reader):
 return next(v for v in annotations(reader) if v.get('/NM')=='fixture-root')
def replies(reader):
 result=[]
 for item in annotations(reader):
  parent=item.get('/IRT')
  if parent and parent.get_object().get('/NM')=='fixture-root':result.append(item)
 return result
try:
 app.launch(['--light',str(source)],'1100x900')
 app.expect('fixture','Native PDF fixture'); open_comments(); click('Fixture reviewer')
 if a.section == 'visibility-summary':
  def rendered_color(name):
   state=inspect();path,_=app.shot(name);im=Image.open(path);b=app.window['bounds']
   # ScreenCaptureKit embeds the display profile; test PDF RGB colors in sRGB.
   im=ImageCms.profileToProfile(im,ImageCms.ImageCmsProfile(BytesIO(im.info['icc_profile'])),ImageCms.createProfile('sRGB'),outputMode='RGB') if im.info.get('icc_profile') else im.convert('RGB')
   x,y,w,h=state['canvas_bounds'];offset=r['coordinate_calibrations'][-1]['content_offset_y']
   # Rectangle center on the synthetic 612x792-point page, mapped through
   # measured page bounds and the observed native content offset.
   sx=round((x+w*455/612)*im.width/b['Width']);sy=round((y+offset+h*127/792)*im.height/b['Height'])
   assert 2<=sx<im.width-2 and 2<=sy<im.height-2,'Fixture center must be visible'
   pixels=[im.getpixel((sx+dx,sy+dy))for dx in range(-2,3)for dy in range(-2,3)]
   color=tuple(sum(p[i]for p in pixels)//len(pixels)for i in range(3))
   r.setdefault('render_samples',[]).append({'name':name,'point':[sx,sy],'color':color,'geometry':state})
   return color
  shown=rendered_color('comments-visible')
  check('Original rectangle paints red',shown[0]>220 and shown[1]<50 and shown[2]<50)
  header_button('more');click('Hide all comments');time.sleep(.8)
  hidden=rendered_color('comments-hidden')
  # Fixture chart beneath the annotation is the original RGB(142,104,49) rectangle.
  check('Hide All reveals original chart pixels',all(abs(actual-expected)<=2 for actual,expected in zip(hidden,(142,104,49))) and inspect()['comments_hidden'])
  app.expect('hidden-sidebar-retained','2 comments','Review fixture paragraph')
  header_button('more');click('Show all comments');time.sleep(.8)
  shown=rendered_color('comments-shown-again')
  check('Show All restores actual raster',shown[0]>220 and shown[1]<50 and shown[2]<50 and not inspect()['comments_hidden'])
  header_button('more')
  # The original menu is bounded; scroll its own surface to the summary item.
  x,y,w,h=locate('Sort by');app.event('scroll',x+80,y+140,0,-350)
  click('Create PDF comment');app.expect('summary-options','Summarize Options','Comments only','Sort comments by')
  check('Retained summary modal is active',inspect()['comment_summary'])
  click('Page',lowest=True);click('Author');click('Create PDF Comment Summary');time.sleep(.8)
  app.expect('generated-summary','Summary of Comments','Review fixture paragraph','Native visible rectangle')
  check('Generated summary has a rendered page',inspect()['canvas_bounds'][3]>100)
  if a.generated_focus_workaround:
   click('Review fixture paragraph',lowest=True)
  saved,reader=save('native-comment-summary.pdf','Summary of Comments')
  content='\n'.join(page.extract_text()or''for page in reader.pages)
  check('Summary PDF contains actual annotation contents',all(v in content for v in ['Review fixture paragraph','Native visible rectangle','Fixture reviewer','Second reviewer']))
  check('Summary preserves selected author ordering',content.index('Fixture reviewer')<content.index('Second reviewer'))
  check('Summary source bytes unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
  app.launch(['--dark',str(saved)],'640x700');app.expect('summary-dark-narrow','Summary of Comments')
  _,boxes=app.shot('summary-dark-narrow')
  # Vision sometimes reads the small fi glyph pair as ii. Exact saved PDF text
  # was checked above; require the complete visible phrase with only this known glyph variation.
  ocr=' '.join(box['text']for box in boxes)
  check('Reopened summary comment text visible (fi/ii OCR variation)',bool(re.search(r'\breview [fi]ixture paragraph\b',ocr,re.I)))
 elif a.section == 'defaults':
  menu();click('Properties');app.expect('default-appearance','Appearance','Colour','Opacity')
  x,y,w,h=locate('Colour')
  # Original swatches: 24pt square, 6pt gap; Blue is sixth in the row.
  app.event('click',x+(5*30+12)*1.25,y+h+30)
  field('Opacity','45');click('OK',lowest=True);time.sleep(.6)
  menu()
  x,y,w,h=locate('Properties');app.event('scroll',x+w/2,y+h/2,0,-300)
  # Existing native capture records the overflowing full label; its visible prefix
  # targets the same real action while keeping saved-output acceptance independent.
  if a.require_full_default_label:
   # Vision emits each wrapped line separately. Require both complete lines,
   # then validate their union rather than falling back to a clipped prefix.
   first=locate('Make Current');second=locate('Properties Default')
   x=min(first[0],second[0]);y=min(first[1],second[1]);w=max(first[0]+first[2],second[0]+second[2])-x;h=max(first[1]+first[3],second[1]+second[3])-y
   bounds=app.window['bounds']
   check('Full default label stays inside padded sidebar',x+w<=bounds['X']+bounds['Width']-60+1 and y+h<=bounds['Y']+bounds['Height']-15+1)
   app.shot('full-default-label');app.event('click',x+w/2,y+h/2)
  else:
   click('Make Current')
  time.sleep(.6)
  # Return to the original Add field after scrolling the retained narrow panel.
  b=app.window['bounds'];app.event('scroll',b['X']+b['Width']-160,b['Y']+b['Height']/2,0,800)
  click('Add a comment');app.text('Native default styled note');click('Post');time.sleep(.6)
  saved,reader=save('default-styled-note.pdf')
  note=next(v for v in annotations(reader)if v.get('/Contents')=='Native default styled note')
  check('Current properties become actual next-note color',all(abs(float(v)-expected)<.001 for v,expected in zip(note['/C'],[0,.47,.84])))
  check('Current properties become actual next-note opacity',abs(float(note.get('/CA',1))-.45)<.001)
  check('Default style action preserves original source',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
  app.key(6,'cmd');time.sleep(.6);_,reader=save('default-note-undone.pdf')
  check('Default preference adds no extra document undo step',not any(v.get('/Contents')=='Native default styled note'for v in annotations(reader)))
  check('Undo retains earlier original-note style edit',all(abs(float(v)-expected)<.001 for v,expected in zip(root(reader)['/C'],[0,.47,.84])))
 else:
  if not a.resume:
   click('Add a reply'); app.text('Native review reply'); click('Post reply' if a.legacy_cards else 'Post'); time.sleep(.7)
   app.expect('reply-posted','Native review reply')
   menu(); click('Set status'); click('Accepted'); time.sleep(.6)
   card_action('mark'); time.sleep(.5)
   _,reader=save('review-thread.pdf')
   check('Reply links to original root',any(v.get('/Contents')=='Native review reply' for v in replies(reader)))
   check('Review Accepted state persists',any(v.get('/State')=='Accepted' for v in replies(reader)))
   check('Checkmark persists',any(v.get('/State')=='Marked' for v in replies(reader)))
   menu();click('Edit');app.expect('edit-focused','Save','Cancel');app.key(0,'cmd');app.text('Edited native review\nSecond line retained');click('Save');time.sleep(.6)
   _,reader=save('review-edited.pdf');check('Multiline comment edit persists',root(reader).get('/Contents')=='Edited native review\nSecond line retained')
   app.key(6,'cmd');time.sleep(.6);_,reader=save('review-edit-undone.pdf');check('Undo restores original comment text',root(reader).get('/Contents')=='Review fixture paragraph')
   check('Edit undo retains existing thread',any(v.get('/Contents')=='Native review reply'for v in replies(reader)))
  header_button('search');app.text('Native review reply')
  app.expect('reply-search','Fixture reviewer','Native review reply');app.key(0,'cmd');app.key(51);header_button('search')
  header_button('more');app.expect('sort-menu','Sort by','Author','Date');click('Author');app.expect('author-sort','Fixture reviewer','Native review reply')
  header_button('filter');app.expect('filter-menu','Type','Author','Status');click('Accepted');app.expect('accepted-hidden','No comments match')
  x,y,w,h=locate('Status');app.event('scroll',x+70,y+100,0,-500);click('Show all');header_button('filter')
  app.expect('filters-reset','Fixture reviewer','Native review reply')
  menu(); click('Properties'); app.expect('properties','Appearance','General','Review History')
  click('General'); field('Author','Native reviewer'); field('Subject','Final proof')
  click('Locked'); click('OK',True); time.sleep(.6)
  saved,reader=save('review-properties.pdf')
  check('Author and subject persisted',root(reader).get('/T')=='Native reviewer' and root(reader).get('/Subj')=='Final proof')
  check('Locked flag persisted',bool(int(root(reader).get('/F',0))&128))
  app.key(6,'cmd'); time.sleep(.6); _,reader=save('review-properties-undone.pdf')
  check('One undo restores author and lock',root(reader).get('/T')=='Fixture reviewer' and not(int(root(reader).get('/F',0))&128))
  check('Undo retains earlier reply and status',len(replies(reader))>=3)
  click('Add a comment');app.text('New native note');click('Post');time.sleep(.6)
  _,reader=save('review-added.pdf');check('Current-page Post creates a real new note',any(v.get('/Contents')=='New native note'and v.get('/Subtype')=='/Text'for v in annotations(reader)))
  check('Source bytes unchanged',hashlib.sha256(source.read_bytes()).hexdigest()==digest)
  app.launch(['--dark',str(saved)],'640x700'); app.expect('narrow-page','Native PDF fixture')
  open_comments('Native reviewer')
  app.expect('narrow-threads','Native reviewer','Native review reply');app.shot('comments-dark-narrow')
 r['status']='passed'
except BaseException as error:
 r.update(status='failed',error=str(error));raise
finally:
 app.stop();(out/'report.json').write_text(json.dumps(r,indent=2)+'\n');print(out/'report.json',flush=True)
