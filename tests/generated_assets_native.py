#!/usr/bin/env python3
"""Prepared, guarded native image-generator checks. --help/import performs no GUI IO.
Run only during separately scheduled Mac availability against an existing signed
candidate. API selects one empty route and inspects metadata; all later edits,
preview entry, Copy and Save use native controls. No source/result injection.
"""
from __future__ import annotations
import argparse
import ctypes as ct
import hashlib
import io
import json
from pathlib import Path
import shutil
import signal
import stat
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from PIL import Image
from developer_ids_time_native import Run as GuardedRun
from file_workspaces_native import FileRun
from native_clipboard_guard import ClipboardGuard
from native_owned_viewport import OwnedViewportMixin
from utilities_native import ROOT, HELPERS, digest

SCOPES = ('css', 'background', 'placeholder', 'collision')
TOOLS = {'css-noise-generator':'CSS Noise Generator', 'noise-texture-generator':'Noise Texture Generator',
         'placeholder-image':'Placeholder Image Generator'}

class AssetRun(OwnedViewportMixin, GuardedRun):
    collision_panel = FileRun.collision_panel
    button_rect = FileRun.button_rect
    click_panel_button = FileRun.click_panel_button

    def __init__(self, args):
        self.deadline = time.monotonic() + args.timeout - 60
        self.initial_selection = False
        self.collision_target = None
        super().__init__(args)
        self.initialize_owned_viewport()
        self.exports = self.output / 'exports'
        self.exports.mkdir(mode=0o700)
        self.report.update(harness='generated-assets-native', harnessSha256=digest(Path(__file__)),
            nativeActionsExecuted=False, timeoutSeconds=args.timeout, cleanupReserveSeconds=60,
            artifactBudgetBytes=64*1024**2, status='prepared')
        self.report['limitations'] = [
            'Prepared script; only executed scopes may become native acceptance. No native action occurs during import or --help.',
            'One initial route selection and bounded inspect use API. Actual controls enter native preview and edit settings; no render/result injection.',
            'One initial owned-window activation/resize; later foreground/window/ownership changes abort without reactivation.',
            'Clipboard previous contents remain in RAM; unrelated changes are retained. Identical first writes cannot be attributed.',
            'Owned small synthetic exports only. Reopen means independent filesystem readback/decoder, not opening another app or Reader.',
            'Save-panel cancellation is covered; cancellation of an already-running large codec is not forced by this harness.',
            'CSS Copy is checked against complete current explicit native source, with independent SVG/filter checks; not a complete CSS renderer equivalence test.',
            'PNG exact straight alpha, JPEG black matte with tolerance, WebP alpha/color with lossy tolerance, SVG XML semantics are independently checked.',
            'English AppKit panels and exact role/label recognition required; unfamiliar dialogs abort.',
        ]

    def budget(self):
        if time.monotonic() >= self.deadline:
            raise TimeoutError('Native asset deadline exceeded')
        if shutil.disk_usage(self.output).free < 3*1024**3:
            raise AssertionError('Stopped at3GiB free-space reserve')
        total=0
        for p in self.output.rglob('*'):
            info=p.lstat()
            if stat.S_ISLNK(info.st_mode): raise AssertionError('Symlink in private run')
            if stat.S_ISREG(info.st_mode): total+=info.st_size
        if total>64*1024**2: raise AssertionError('64MiB artifact budget exceeded')

    def start(self):
        subprocess.run(['/usr/bin/codesign','--verify','--strict',str(self.binary)],check=True,capture_output=True,timeout=20)
        self.report['signatureVerified']=True
        GuardedRun.start(self)

    def call(self, method, params=None):
        if method=='app.utilities.open' and (self.initial_selection or params!={'id':self.tool}):
            raise AssertionError('Only initial empty route selection allowed')
        return super().call(method, params)

    def state(self, allow_error=False):
        outer=self.call('app.utilities.inspect')
        if outer.get('selected')!=self.tool: raise AssertionError('Selected tool changed')
        value=outer.get('assets')
        if not isinstance(value,dict) or value.get('route')!=self.tool:
            raise AssertionError('Candidate lacks agreed native asset inspection')
        for name in ('busy','current','automation','cancelling','error','exportError'):
            if not isinstance(value.get(name),bool): raise AssertionError('Incomplete asset inspection: '+name)
        if not allow_error and (value['error'] or value['exportError']): raise AssertionError('Native asset operation failed')
        return value

    def ready(self, output=False):
        v=self.state()
        return v if not v['busy'] and (not output or v['current']) else None

    def select(self, tool):
        if self.tool==tool:return
        if not self.initial_selection:
            self.tool=tool;self.call('app.utilities.open',{'id':tool});self.initial_selection=True
        else:
            self.click('All utilities',exact=True)
            self.wait(lambda:self.call('app.utilities.inspect').get('selected') is None,'native catalogue')
            self.edit_labelled('Search tools',TOOLS[tool]);self.click(TOOLS[tool],exact=True);self.tool=tool
        self.report['attemptedTools'].append(tool)
        self.wait(lambda:self.state(True),'native asset workspace');self.setup_initial_window()
        if self.state(True)['automation']:self.click('Open image preview',exact=True)
        self.report['nativeActionsExecuted']=True
        self.wait(lambda:self.ready(True),'current preview')

    def edit_labelled(self, label, value):
        # Exact heading avoids matching Backgrounds & textures or Text color.
        self.click(label, exact=True)
        first = self.field_frame(label)
        self.native.shot('editor-confirm')
        second = self.field_frame(label)
        if first != second:
            raise AssertionError('Editor geometry changed before native input')
        x,y,width,height = first
        b = self.native.window['bounds']
        if not (width>=12 and height>=12 and b['X']<=x and b['Y']<=y
                and x+width<=b['X']+b['Width'] and y+height<=b['Y']+b['Height']):
            raise AssertionError('Editor frame outside owned visible window')
        self.native.event('click',x+width/2,y+min(height/2,20))
        self.type_text(value)

    def edit_value(self,label,value):
        self.edit_labelled(label,value)
        self.wait(lambda:self.ax.focused_value_equals(value),'exact synthetic editor value')
        self.wait(lambda:self.ready(True),'edited preview')

    def copy(self,label,expected,name):
        self.click(label,exact=True,locate_only=True)
        self.clipboard=ClipboardGuard(expected);self.clipboard.ready()
        self.click(label,exact=True)
        receipt=self.clipboard.finish();self.clipboard=None
        self.wait(lambda:self.ready(True),'Copy completion')
        self.report.setdefault('clipboardChecks',[]).append({'name':name,**receipt});self.mark(name)

    def source_text(self):
        self.click('CSS source',exact=True)
        def read():
            self.owned();self.native.raise_window();self.ax.clear()
            windows=[w for w in self.ax.children(self.ax.app,'AXWindows')[:8] if self.ax.text(w,'AXTitle')==self.native.window_title]
            if len(windows)!=1:raise AssertionError('Owned source window not unique')
            found=[]
            for node in self.ax.nodes(windows[0]):
                if self.ax.text(node,'AXRole') not in ('AXTextArea','AXTextField'):continue
                pid=ct.c_int()
                if self.ax.ax.AXUIElementGetPid(node,ct.byref(pid))!=0 or pid.value!=self.process.pid:
                    raise AssertionError('Source editor ownership changed')
                value=self.ax.text(node,'AXValue')
                if value.startswith('background-color:') and 'data:image/svg+xml' in value:found.append(value)
            if len(found)>1:raise AssertionError('Explicit CSS source ambiguous')
            return found[0] if found else None
        source=self.wait(read,'complete owned CSS source')
        if len(source.encode())!=self.state()['result']['cssBytes'] or len(source.encode())>16*1024:
            raise AssertionError('Source pane is truncated or differs from complete CSS size')
        return source

    def css(self):
        self.select('css-noise-generator');self.edit_value('Base color','#123456')
        source=self.source_text()
        if '#123456' not in source.lower():raise AssertionError('CSS does not reflect explicit color')
        import re, urllib.parse
        match=re.search(r'data:image/svg\+xml[^,]*,([^"\')]+)',source)
        if not match:raise AssertionError('Missing explicit CSS SVG payload')
        svg=urllib.parse.unquote(match.group(1));root=ET.fromstring(svg)
        ns={'s':'http://www.w3.org/2000/svg'};noise=root.find('.//s:feTurbulence',ns)
        if noise is None or noise.get('seed')!='0' or noise.get('stitchTiles')!='stitch':
            raise AssertionError('CSS grain semantic mismatch')
        self.copy('Copy CSS',source,'css-copy-matches-complete-current-source')

    def configure_placeholder(self):
        self.select('placeholder-image')
        self.edit_value('Width (px)','32');self.edit_value('Height (px)','16')
        self.edit_value('Text',' ');self.edit_value('Background','#1234')
        self.click('None',exact=True);self.wait(lambda:self.ready(True),'unpatterned transparent placeholder')
        if self.state()['result']['width']!=32 or self.state()['result']['height']!=16:
            raise AssertionError('Explicit dimensions not reflected')

    def open_save(self,label):
        self.click(label,exact=True)
        self.wait(lambda:self.ax.panel('Save'),'owned Save panel');self.panel='Save'

    def panel_event(self,kind,*args):
        if self.panel=='Replace':
            if kind!='click' or not self.collision_panel():raise AssertionError('Exact owned collision alert required')
            self.native.event(kind,*args);return
        GuardedRun.panel_event(self,kind,*args)

    def save(self,label,filename,folder,cancel_first=False):
        folder.mkdir(mode=0o700)
        dest=folder/filename;before=self.wait(lambda:self.ready(True),'current output before Save')
        if cancel_first:
            self.open_save(label);self.panel_event('keymod',53,'');after=self.close_panel()
            if after['result']!=before['result'] or after['dirty']!=before['dirty'] or any(folder.iterdir()):
                raise AssertionError('Save cancellation changed retained draft/result or created output')
            self.mark('save-cancel-retains-draft-and-result')
        self.open_save(label);self.choose_path(folder,filename)
        self.wait(dest.is_file,'new synthetic export')
        if dest.is_symlink() or dest.stat().st_size>2*1024**2:raise AssertionError('Invalid or excessive synthetic export')
        return dest

    def verify(self,path,fmt,expected):
        raw=path.read_bytes() # Independent reopen/readback of the completed new file.
        if fmt=='SVG':
            if b'<!DOCTYPE' in raw.upper() or b'<!ENTITY' in raw.upper():raise AssertionError('Unexpected SVG declaration')
            root=ET.fromstring(raw)
            if root.tag!='{http://www.w3.org/2000/svg}svg' or root.get('width')!='32' or root.get('height')!='16':
                raise AssertionError('SVG dimensions/namespace mismatch')
            rects=list(root.iter('{http://www.w3.org/2000/svg}rect'))
            if not any(r.get('fill','').lower()=='#112233' and abs(float(r.get('fill-opacity','1'))-68/255)<.001 for r in rects):
                raise AssertionError('SVG straight background color/alpha mismatch')
        else:
            with Image.open(io.BytesIO(raw)) as im:
                if im.format!={'PNG':'PNG','JPG':'JPEG','WebP':'WEBP'}[fmt] or im.size!=(32,16):
                    raise AssertionError('Decoded output format/dimensions mismatch')
                im.load();pixels=list(im.convert('RGBA').getdata())
            tolerance=0 if fmt=='PNG' else 3 if fmt=='JPG' else 5
            if any(any(abs(a-b)>tolerance for a,b in zip(pixel[:3],expected[:3])) or pixel[3]!=expected[3] for pixel in pixels):
                raise AssertionError('Decoded uniform pixel/alpha mismatch')
        self.report.setdefault('exports',[]).append({'path':str(path.relative_to(self.output)),'format':fmt,'bytes':len(raw),'sha256':hashlib.sha256(raw).hexdigest(),'independentReadback':True})
        self.mark('save-'+fmt.lower()+'-independent-readback')

    def background(self):
        self.select('noise-texture-generator');self.click('Noise / grain',exact=True);self.click('Solid',exact=True)
        self.wait(lambda:self.ready(True),'solid background')
        self.edit_value('Width (px)','32');self.edit_value('Height (px)','16');self.edit_value('Background','#123456')
        for fmt,expected in [('PNG',(18,52,86,255)),('JPG',(18,52,86,255))]:
            p=self.save('Save '+fmt,'background-32x16.'+fmt.lower(),self.exports/('background-'+fmt.lower()),fmt=='PNG')
            self.verify(p,fmt,expected)

    def placeholder(self):
        self.configure_placeholder();current='PNG'
        for fmt,extension,expected in [('PNG','png',(17,34,51,68)),('JPG','jpg',(5,9,14,255)),('WebP','webp',(17,34,51,68)),('SVG','svg',None)]:
            if fmt!=current:
                self.click(current,exact=True);self.click(fmt,exact=True);current=fmt
                self.wait(lambda:self.ready(True),'selected format preview')
            p=self.save('Save image','placeholder-32x16.'+extension,self.exports/('placeholder-'+extension),fmt=='PNG')
            self.verify(p,fmt,expected)

    def collision(self):
        self.configure_placeholder()
        # Scope may follow placeholder ending in SVG; select PNG through its actual control.
        self.click('Save format',exact=True,locate_only=True)
        # A fresh collision-only route starts PNG. Following placeholder explicitly selects SVG→PNG.
        if 'placeholder' in self.report.get('attemptedScopes',[]):
            self.click('SVG',exact=True);self.click('PNG',exact=True);self.wait(lambda:self.ready(True),'PNG format')
        folder=self.exports/'collision';folder.mkdir(mode=0o700);target=folder/'placeholder-32x16.png'
        sentinel=b'Owned destination must survive unchanged\n';target.write_bytes(sentinel)
        self.open_save('Save image')
        self.panel_event('keymod',5,'cmd+shift');self.wait(self.ax.go_to_folder,'Go to Folder')
        self.panel_event('keymod',0,'cmd');self.panel_event('text',str(folder));self.wait(lambda:self.ax.focused_value_equals(str(folder)),'exact collision directory')
        self.panel_event('keymod',36,'');self.wait(lambda:self.ax.go_path_field() is None,'collision directory accepted')
        self.wait(lambda:self.ax.panel_contains('Save',folder.name),'owned directory displayed')
        self.wait(lambda:self.ax.panel_contains('Save',target.name),'exact synthetic collision filename')
        self.collision_target=(target,digest(target));self.panel_event('keymod',36,'')
        branch=self.wait(lambda:'replace' if self.collision_panel() else 'closed' if not self.ax.panel('Save') else None,'strict collision alert or backend refusal')
        if branch=='replace':self.panel='Replace';self.click_panel_button('Replace')
        self.wait(lambda:not self.ax.panel(self.panel),'collision modal dismissal');self.panel=None
        terminal=self.wait(lambda:v if not(v:=self.state(True))['busy'] else None,'collision rejection')
        if not terminal['exportError'] or target.is_symlink() or target.read_bytes()!=sentinel:
            raise AssertionError('Existing synthetic destination was not preserved with explicit error')
        self.collision_target=None;self.mark('existing-destination-collision-preserved')


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary',type=Path,required=True);p.add_argument('--helper',type=Path,default=HELPERS/'mobile-native-helper')
    p.add_argument('--output',type=Path,default=ROOT/'artifacts/generated-assets-verification/native')
    p.add_argument('--only',choices=('all',)+SCOPES,default='all');p.add_argument('--timeout',type=int,default=300)
    args=p.parse_args()
    if sys.platform!='darwin' or not 90<=args.timeout<=300:p.error('Requires macOS and timeout90–300seconds')
    run=AssetRun(args)
    def expired(*_):raise TimeoutError('Native asset deadline exceeded')
    signal.signal(signal.SIGALRM,expired);signal.alarm(args.timeout-60)
    try:
        run.start()
        for scope in SCOPES:
            if args.only in ('all',scope):
                run.report.setdefault('attemptedScopes',[]).append(scope);getattr(run,scope)()
        run.report['status']='passed'
    except Exception as error:
        run.report.update(status='failed',error=str(error),nativePanel=run.panel)
        if run.ax is not None and run.panel:run.report['panelStructure']=run.ax.structure_diagnostic()
    finally:GuardedRun.finish(run)
    return 0 if run.report['status']=='passed' else 1
if __name__=='__main__':raise SystemExit(main())
