#!/usr/bin/env python3
"""Native regression: Escape leaves an actual Slides show, not just macOS fullscreen."""
from pathlib import Path
import sys,os,json,subprocess,time
from pptx import Presentation
root=Path(__file__).resolve().parent.parent;out=Path(os.environ.get('POLYMATH_QA_OUTPUT',root/'artifacts/slideshow-escape'));out.mkdir(parents=True,exist_ok=True);sys.path.insert(0,str(root/'packaging'));import agent_bridge
sys.path.insert(0,str(root/'gpui-app/tests'))
from parity_native import native_helper_source
helper=out/'native-helper'; source=out/'native-helper.swift';source.write_text(native_helper_source())
subprocess.run(['swiftc',str(source),'-o',str(helper)],check=True,capture_output=True,timeout=60)
p=Presentation()
for text in ['Escape exit check','Second slide']:
 s=p.slides.add_slide(p.slide_layouts[0]);s.shapes.title.text=text
path=out/'escape.pptx';p.save(path)
endpoint=out/f'control-{os.getpid()}.json'
binary=os.environ.get('POLYMATH_QA_BINARY',str(root.parent/'reader/target/release/polymath'))
proc=subprocess.Popen([binary,'--control',str(endpoint)],env={**os.environ,'POLYMATH_NO_PREFS':'1','PDFCRAFT_SYSTEM_FONTS':'0'},stdout=(out/'app.log').open('w'),stderr=subprocess.STDOUT)
def call(m,p=None):return agent_bridge.request(endpoint,m,p)
def activate():
 subprocess.run(['osascript','-e',f'tell application "System Events" to set frontmost of first application process whose unix id is {proc.pid} to true'],check=True,capture_output=True)
def key(code):
 activate();time.sleep(.2)
 result=json.loads(subprocess.check_output([str(helper),str(proc.pid),'keymod',str(code),''],text=True))
 assert result.get('status')=='posted',result
 time.sleep(.5)
def state():return call('ui.inspect',{'workspace':'slides'})
try:
 limit=time.monotonic()+45
 while not endpoint.exists():
  assert time.monotonic()<limit and proc.poll() is None
  time.sleep(.2)
 activate()
 call('app.presentation.start',{'path':str(path)})
 time.sleep(3)
 before=state();print('Before',json.dumps(before),flush=True)
 key(53);time.sleep(3)
 after=state();print('After',json.dumps(after),flush=True)
 assert before['showing'] is not None, before
 assert after['showing'] is None, 'Escape left the slideshow active'
 assert after['documents']==before['documents'], 'Escape changed or closed the document'
 print('PASS: native Escape ends the show and preserves the open deck.',flush=True)
 activate();call('ui.screenshot',{'path':str(out/'after-escape.png')})
 (out/'result.json').write_text(json.dumps({'before':before,'after':after},indent=2))
finally:
 call('app.presentation.end');call('app.quit');proc.wait(timeout=15);endpoint.unlink(missing_ok=True)
