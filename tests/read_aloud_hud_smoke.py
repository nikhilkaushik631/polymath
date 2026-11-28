#!/usr/bin/env python3
"""Native speech panel rendering and Stop interaction with a generated audio fixture."""
from pathlib import Path
import json,os,subprocess,tempfile,time,threading
root=Path(__file__).resolve().parent.parent;out=root/'target/readaloud-hud-qa';out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix='polymath-hud-qa-') as temporary:
 env=os.environ.copy();env['POLYMATH_CLIPBOARD_DIR']=temporary;env['POLYMATH_DATA_DIR']=str(Path(temporary)/'app-data')
 helper=os.environ.get('POLYMATH_CLIPBOARD_HELPER',str(root/'dist/Polymath.app/Contents/MacOS/PolymathGlobalDictation'))
 p=subprocess.Popen([helper,'--clipboard',str(os.getpid()),'disabled','paused','disabled','disabled'],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=(out/'helper.log').open('w'),text=True)
 events=[]
 def read():
  for line in p.stdout:
   try:events.append(json.loads(line))
   except ValueError:pass
 threading.Thread(target=read,daemon=True).start()
 def send(v):p.stdin.write(json.dumps(v)+'\n');p.stdin.flush()
 def window():
  script='import CoreGraphics;let w=CGWindowListCopyWindowInfo([.optionOnScreenOnly],kCGNullWindowID)! as! [[String:Any]];for x in w where (x[kCGWindowOwnerPID as String] as? Int)=='+str(p.pid)+' && (x[kCGWindowName as String] as? String)=="Polymath Read Aloud" {print(String(data:try! JSONSerialization.data(withJSONObject:["id":x[kCGWindowNumber as String]!,"bounds":x[kCGWindowBounds as String]!]),encoding:.utf8)!)}'
  result=subprocess.check_output(['/usr/bin/swift','-e','import Foundation;'+script],text=True).strip()
  return json.loads(result) if result else None
 def capture(name):
  time.sleep(.8);w=window();assert w,'Reading panel is not visible';subprocess.run(['/usr/sbin/screencapture','-x','-l',str(w['id']),str(out/name)],check=True);return w
 try:
  time.sleep(.5)
  front_before=subprocess.check_output(['/usr/bin/osascript','-e','tell application "System Events" to get unix id of first application process whose frontmost is true'],text=True).strip()
  send({'reading':{'phase':'preparing','voice':'Samantha (Trained)','message':'Preparing your voice','reduceMotion':False}})
  capture('preparing.png')
  import wave,math,struct
  path=str(Path(temporary)/'test-speech-envelope.wav')
  with wave.open(path,'wb') as fixture:
   fixture.setparams((1,2,24000,0,'NONE','not compressed'))
   fixture.writeframes(b''.join(struct.pack('<h',int(12000*(.5+.5*math.sin(i/24000*7))*math.sin(i/24000*2*math.pi*220))) for i in range(96000)))
  send({'reading':{'phase':'speaking','voice':'Samantha (Trained)','audioPath':path,'reduceMotion':False}})
  w=capture('speaking.png')
  send({'reading':{'phase':'speaking','voice':'Samantha (Trained)','audioPath':path,'reduceMotion':True}})
  capture('reduced-motion.png')
  # Press only the Stop accessibility element descended from our helper PID.
  # No global pointer event can land on a user's window that moves over the HUD.
  stop_script = r'''import AppKit
import ApplicationServices
let pid = Int32(CommandLine.arguments[1])!
guard AXIsProcessTrusted() else { fputs("Existing accessibility permission unavailable\n", stderr); exit(2) }
let app = AXUIElementCreateApplication(pid)
var queue = [app]
var visited = 0
while !queue.isEmpty && visited < 2000 {
    let element = queue.removeFirst(); visited += 1
    var owner: pid_t = 0
    guard AXUIElementGetPid(element, &owner) == .success, owner == pid else { continue }
    var role: CFTypeRef?
    AXUIElementCopyAttributeValue(element, kAXRoleAttribute as CFString, &role)
    var labels = [String]()
    for name in [kAXTitleAttribute, kAXDescriptionAttribute] {
        var value: CFTypeRef?
        if AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success,
           let label = value as? String { labels.append(label) }
    }
    if role as? String == kAXButtonRole && labels.contains(where: { $0 == "Stop reading aloud" || $0 == "Stop" }) {
        guard AXUIElementPerformAction(element, kAXPressAction as CFString) == .success else { exit(3) }
        print("Pressed owned Stop button"); exit(0)
    }
    var children: CFTypeRef?
    if AXUIElementCopyAttributeValue(element, kAXChildrenAttribute as CFString, &children) == .success,
       let list = children as? [AXUIElement] { queue.append(contentsOf: list) }
}
fputs("Owned Stop accessibility button not found\n", stderr); exit(4)
'''
  stop_source=Path(temporary)/'stop-owned-hud.swift';stop_source.write_text(stop_script)
  subprocess.run(['/usr/bin/swift',str(stop_source),str(p.pid)],check=True,timeout=30);time.sleep(.5)
  assert any(e.get('kind')=='stopReading' for e in events),events
  assert window() is None,'Stop left the panel visible'
  front_after=subprocess.check_output(['/usr/bin/osascript','-e','tell application "System Events" to get unix id of first application process whose frontmost is true'],text=True).strip()
  assert front_before==front_after,'The read-aloud panel took focus from another app'
  send({'reading':{'phase':'error','voice':'Selected voice','message':'Could not generate speech. Try a shorter passage, or choose another saved voice.','reduceMotion':True}})
  capture('error.png')
  send({'reading':{'phase':'idle'}})
  time.sleep(.2)
  assert window() is None,'The error panel did not close'
  (out/'receipt.json').write_text(json.dumps({'stop_event':True,'panel_hidden_after_stop':True,'screenshots':['preparing.png','speaking.png','reduced-motion.png','error.png'],'focus_preserved':True,'stop_route':'owned-PID AXPress','global_shortcuts_registered':False},indent=2)+'\n')
  print('PASS: preparing / measured waveform / reduced motion render, and Stop sends cancellation and closes the panel.',flush=True)
 finally:
  if p.poll() is None:
   try:
    send({'quit':True});p.wait(timeout=10)
   except (BrokenPipeError,subprocess.TimeoutExpired):
    p.terminate()
    try:p.wait(timeout=5)
    except subprocess.TimeoutExpired:p.kill();p.wait(timeout=5)
