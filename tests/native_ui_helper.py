"""Native egui acceptance helpers, independent of the GPUI checkout.

Extracted from Polymath's native parity helpers. Uses existing screen/input
permissions and targets only the supplied test-owned process. Importing this
module does not compile, launch, capture, or create files.
"""
from __future__ import annotations

import json
from pathlib import Path
import re
import socket
import struct
import subprocess
import time


SWIFT = r'''
import AppKit
import CoreGraphics
import Foundation
import Vision
import ImageIO

if CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "ocr" {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .fast
    request.recognitionLanguages = ["en-US"]
    request.usesCPUOnly = true
    request.usesLanguageCorrection = false
    try VNImageRequestHandler(url: URL(fileURLWithPath: CommandLine.arguments[2])).perform([request])
    let lines = (request.results ?? []).compactMap { $0.topCandidates(1).first?.string }
    print(String(decoding: try JSONSerialization.data(withJSONObject: lines), as: UTF8.self))
    exit(0)
}

guard CommandLine.arguments.count >= 2,
      let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
    as? [[String: Any]] ?? []
let own = windows.filter {
    ($0[kCGWindowOwnerPID as String] as? Int) == Int(pid)
        && ($0[kCGWindowLayer as String] as? Int) == 0
}
for window in own {
    guard let number = window[kCGWindowNumber as String],
          let bounds = window[kCGWindowBounds as String] else { continue }
    let record: [String: Any] = ["id": number, "bounds": bounds]
    let bytes = try JSONSerialization.data(withJSONObject: record)
    print(String(decoding: bytes, as: UTF8.self))
}
'''


ACTIVATE = r'''
if NSWorkspace.shared.frontmostApplication?.processIdentifier != pid {
if AXIsProcessTrusted() {
    let owned = AXUIElementCreateApplication(pid)
    var value: CFTypeRef?
    if AXUIElementCopyAttributeValue(owned, kAXWindowsAttribute as CFString, &value) == .success,
       let windows = value as? [AXUIElement] {
        for window in windows {
            AXUIElementSetAttributeValue(window, kAXMinimizedAttribute as CFString, kCFBooleanFalse)
            AXUIElementPerformAction(window, kAXRaiseAction as CFString)
        }
    }
}
NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows, .activateIgnoringOtherApps])
}
RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.3))
'''


CAPTURE = r'''
if (CommandLine.arguments.count == 4 || CommandLine.arguments.count == 5) && CommandLine.arguments[2] == "capture-window" {
    // ScreenCaptureKit requires an initialized AppKit WindowServer connection.
    // This helper has no windows or Dock presence and must never take focus.
    let application = NSApplication.shared
    application.setActivationPolicy(.prohibited)
    application.finishLaunching()
    guard CGPreflightScreenCaptureAccess() else { print("Existing screen capture permission is unavailable"); exit(4) }
    var finished = false
    var failure: String?
    var metadata: [String:Any]?
    let destination = URL(fileURLWithPath:CommandLine.arguments[3])
    SCShareableContent.getExcludingDesktopWindows(true, onScreenWindowsOnly:false) { content, error in
        guard let window = content?.windows.filter({ $0.owningApplication?.processID == pid && $0.frame.width >= 600 && $0.frame.height >= 500 && (CommandLine.arguments.count == 4 || $0.title == CommandLine.arguments[4]) })
            .max(by: { $0.frame.width*$0.frame.height < $1.frame.width*$1.frame.height }) else {
            failure = error?.localizedDescription ?? "No full-size test-owned capture window"; finished = true; return
        }
        let configuration = SCStreamConfiguration()
        configuration.width = Int(window.frame.width * 2)
        configuration.height = Int(window.frame.height * 2)
        configuration.showsCursor = false
        configuration.ignoreShadowsSingleWindow = true
        let filter = SCContentFilter(desktopIndependentWindow:window)
        SCScreenshotManager.captureImage(contentFilter:filter, configuration:configuration) { image, error in
            guard let image = image,
                  let output = CGImageDestinationCreateWithURL(destination as CFURL, "public.png" as CFString, 1, nil) else {
                failure = error?.localizedDescription ?? "Could not capture test window"; finished = true; return
            }
            CGImageDestinationAddImage(output,image,nil)
            if !CGImageDestinationFinalize(output) { failure = "Could not write native capture" }
            metadata = ["id":Int(window.windowID),"onScreen":window.isOnScreen,"title":window.title ?? "","bounds":["X":window.frame.minX,"Y":window.frame.minY,"Width":window.frame.width,"Height":window.frame.height],"width":image.width,"height":image.height]
            finished = true
        }
    }
    let deadline = Date(timeIntervalSinceNow:15)
    while !finished && Date()<deadline { RunLoop.current.run(until:Date(timeIntervalSinceNow:0.05)) }
    guard finished, failure == nil, let metadata = metadata else {
        print(failure ?? "Native capture timed out"); exit(4)
    }
    print(String(decoding:try JSONSerialization.data(withJSONObject:metadata),as:UTF8.self))
    exit(0)
}
'''


OCR_RECTS = r'''
if (CommandLine.arguments.count == 3 && CommandLine.arguments[1] == "ocr-rects") || (CommandLine.arguments.count == 4 && CommandLine.arguments[1] == "ocr-phrase") {
    let request = VNRecognizeTextRequest()
    request.recognitionLevel = .fast
    request.recognitionLanguages = ["en-US"]
    request.usesCPUOnly = true
    request.usesLanguageCorrection = false
    try VNImageRequestHandler(url: URL(fileURLWithPath: CommandLine.arguments[2])).perform([request])
    let records: [[String: Any]] = (request.results ?? []).compactMap { item in
        guard let recognized = item.topCandidates(1).first else { return nil }
        let text = recognized.string
        if CommandLine.arguments[1] == "ocr-phrase" {
            guard let range = text.range(of: CommandLine.arguments[3], options: .caseInsensitive),
                  let observation = try? recognized.boundingBox(for: range) else { return nil }
            let box = observation.boundingBox
            return ["text": String(text[range]), "x": box.minX, "y": box.minY,
                    "width": box.width, "height": box.height]
        }
        return ["text": text, "x": item.boundingBox.minX, "y": item.boundingBox.minY,
                "width": item.boundingBox.width, "height": item.boundingBox.height]
    }
    print(String(decoding: try JSONSerialization.data(withJSONObject: records), as: UTF8.self))
    exit(0)
}
'''


EVENTS = r'''
if CommandLine.arguments.count >= 4 && ["keymod", "text", "click", "clickmod", "rightclick", "doubleclick", "drag", "scroll"].contains(CommandLine.arguments[2]) {
    guard CGPreflightPostEventAccess() else {
        print("{\"status\":\"skipped\",\"reason\":\"Existing macOS event permission unavailable\"}")
        exit(0)
    }
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.35))
    let source = CGEventSource(stateID: .hidSystemState)
    let command = CommandLine.arguments[2]
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        print("{\"status\":\"skipped\",\"reason\":\"The test-owned app is not foreground for native input\"}")
        exit(0)
    }
    if command == "keymod" {
        guard let code = UInt16(CommandLine.arguments[3]) else { exit(3) }
        let modifiers = CommandLine.arguments.count > 4 ? CommandLine.arguments[4] : ""
        var flags: CGEventFlags = []
        if modifiers.contains("cmd") { flags.insert(.maskCommand) }
        if modifiers.contains("shift") { flags.insert(.maskShift) }
        if modifiers.contains("alt") { flags.insert(.maskAlternate) }
        if modifiers.contains("fn") { flags.insert(.maskSecondaryFn) }
        guard let down = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: true),
              let up = CGEvent(keyboardEventSource: source, virtualKey: code, keyDown: false) else { exit(3) }
        let chars: [UInt16: UniChar] = [0:97, 1:115, 2:100, 3:102, 5:103, 6:122, 7:120, 8:99, 9:118, 13:119, 18:49, 31:111, 43:44]
        if var character = chars[code] {
            down.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
            up.keyboardSetUnicodeString(stringLength: 1, unicodeString: &character)
        }
        down.flags = flags; up.flags = flags
        let route = CommandLine.arguments.count > 5 ? CommandLine.arguments[5] : ""
        guard route.isEmpty || route == "direct" else { exit(3) }
        if route == "direct" {
            // The same foreground PID guard applies; bypass an unrelated process's global hotkey.
            down.postToPid(pid); Thread.sleep(forTimeInterval: 0.06); up.postToPid(pid)
        } else {
            down.post(tap:.cghidEventTap); Thread.sleep(forTimeInterval: 0.06); up.post(tap:.cghidEventTap)
        }
    } else if command == "text" {
        let text = Array(CommandLine.arguments[3].utf16)
        guard let down = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: true),
              let up = CGEvent(keyboardEventSource: source, virtualKey: 0, keyDown: false) else { exit(3) }
        text.withUnsafeBufferPointer { pointer in
            down.keyboardSetUnicodeString(stringLength: text.count, unicodeString: pointer.baseAddress)
            up.keyboardSetUnicodeString(stringLength: text.count, unicodeString: pointer.baseAddress)
        }
        down.flags = []; up.flags = []; down.post(tap:.cghidEventTap)
        Thread.sleep(forTimeInterval: 0.06); up.post(tap:.cghidEventTap)
    } else {
        guard CommandLine.arguments.count >= 5,
              let x = Double(CommandLine.arguments[3]), let y = Double(CommandLine.arguments[4]),
              let down = CGEvent(mouseEventSource: source, mouseType: command == "rightclick" ? .rightMouseDown : .leftMouseDown, mouseCursorPosition: CGPoint(x:x,y:y), mouseButton:command == "rightclick" ? .right : .left) else { exit(3) }
        var clickFlags: CGEventFlags = []
        if command == "clickmod" {
            guard CommandLine.arguments.count == 6 else { exit(3) }
            let modifier = CommandLine.arguments[5]
            guard ["cmd", "shift", "cmd+shift", "alt"].contains(modifier) else { exit(3) }
            if modifier.contains("cmd") { clickFlags.insert(.maskCommand) }
            if modifier.contains("shift") { clickFlags.insert(.maskShift) }
            if modifier.contains("alt") { clickFlags.insert(.maskAlternate) }
        }
        down.flags = clickFlags
        down.setIntegerValueField(.mouseEventClickState, value:1)
        // WindowServer performs the global-to-window conversion for mouse events.
        // postToPid bypasses that conversion and can activate the wrong local control.
        // Refuse global delivery unless the point is on a foreground test-owned window.
        let records = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
            as? [[String: Any]] ?? []
        let hit = records.first { record in
            guard (record[kCGWindowLayer as String] as? Int) == 0,
                  let bounds = record[kCGWindowBounds as String] as? [String: CGFloat],
                  let bx = bounds["X"], let by = bounds["Y"],
                  let bw = bounds["Width"], let bh = bounds["Height"] else { return false }
            return CGRect(x:bx,y:by,width:bw,height:bh).contains(CGPoint(x:x,y:y))
        }
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
              (hit?[kCGWindowOwnerPID as String] as? Int) == Int(pid) else {
            let result: [String:Any] = ["status":"skipped", "reason":"Pointer target is not the test-owned foreground window",
                "expected_pid":Int(pid), "frontmost_pid":Int(NSWorkspace.shared.frontmostApplication?.processIdentifier ?? -1),
                "hit_pid":hit?[kCGWindowOwnerPID as String] as? Int ?? -1, "x":x, "y":y]
            print(String(decoding:try JSONSerialization.data(withJSONObject:result),as:UTF8.self))
            exit(0)
        }
        if command == "scroll" {
            let unitName = CommandLine.arguments.count > 8 ? CommandLine.arguments[8] : "pixel"
            guard ["pixel", "line"].contains(unitName) else { exit(3) }
            guard CommandLine.arguments.count >= 7,
                  let dx = Int32(CommandLine.arguments[5]), let dy = Int32(CommandLine.arguments[6]),
                  abs(Int64(dx)) <= 2000, abs(Int64(dy)) <= 2000,
                  let wheel = CGEvent(scrollWheelEvent2Source:source, units:unitName == "line" ? .line : .pixel, wheelCount:2,
                      wheel1:dy, wheel2:dx, wheel3:0) else { exit(3) }
            wheel.location = CGPoint(x:x,y:y)
            let modifier = CommandLine.arguments.count > 7 ? CommandLine.arguments[7] : ""
            guard ["", "cmd", "ctrl", "control"].contains(modifier) else { exit(3) }
            wheel.flags = modifier == "cmd" ? .maskCommand : (modifier.isEmpty ? [] : .maskControl)
            // Establish pointer hover before wheel delivery instead of relying
            // solely on the wheel's synthetic location. Move inside the
            // already-guarded owned window as a real trackpad user would.
            guard let moved = CGEvent(mouseEventSource:source, mouseType:.mouseMoved,
                mouseCursorPosition:CGPoint(x:x,y:y), mouseButton:.left) else { exit(3) }
            moved.flags = []
            moved.post(tap:.cghidEventTap)
            RunLoop.current.run(until:Date(timeIntervalSinceNow:0.08))
            // Hover delivery can change the frontmost window. Check again
            // before posting the wheel; never send it to another application.
            let afterMove = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID)
                as? [[String: Any]] ?? []
            let scrollHit = afterMove.first { record in
                guard (record[kCGWindowLayer as String] as? Int) == 0,
                      let bounds = record[kCGWindowBounds as String] as? [String: CGFloat],
                      let bx = bounds["X"], let by = bounds["Y"],
                      let bw = bounds["Width"], let bh = bounds["Height"] else { return false }
                return CGRect(x:bx,y:by,width:bw,height:bh).contains(CGPoint(x:x,y:y))
            }
            guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
                  (scrollHit?[kCGWindowOwnerPID as String] as? Int) == Int(pid) else {
                print("{\"status\":\"skipped\",\"reason\":\"Pointer target changed before scroll delivery\"}")
                exit(0)
            }
            wheel.post(tap:.cghidEventTap)
            RunLoop.current.run(until:Date(timeIntervalSinceNow:0.1))
            print("{\"status\":\"posted\"}")
            exit(0)
        }
        if command == "doubleclick" {
            down.post(tap:.cghidEventTap); Thread.sleep(forTimeInterval:0.04)
            guard let firstUp = CGEvent(mouseEventSource:source,mouseType:.leftMouseUp,
                mouseCursorPosition:CGPoint(x:x,y:y),mouseButton:.left) else { exit(3) }
            firstUp.flags = []; firstUp.setIntegerValueField(.mouseEventClickState,value:1)
            firstUp.post(tap:.cghidEventTap); Thread.sleep(forTimeInterval:0.08)
            down.setIntegerValueField(.mouseEventClickState,value:2)
        }
        down.post(tap:.cghidEventTap); Thread.sleep(forTimeInterval: 0.06)
        var end = CGPoint(x:x,y:y)
        if command == "drag", CommandLine.arguments.count >= 7,
           let x2 = Double(CommandLine.arguments[5]), let y2 = Double(CommandLine.arguments[6]) {
            end = CGPoint(x:x2,y:y2)
            for step in 1...12 {
                let t = Double(step)/12
                CGEvent(mouseEventSource:source,mouseType:.leftMouseDragged,mouseCursorPosition:CGPoint(x:x+(x2-x)*t,y:y+(y2-y)*t),mouseButton:.left)?.post(tap:.cghidEventTap)
                Thread.sleep(forTimeInterval:0.02)
            }
        }
        if let up = CGEvent(mouseEventSource:source,mouseType:command == "rightclick" ? .rightMouseUp : .leftMouseUp,mouseCursorPosition:end,mouseButton:command == "rightclick" ? .right : .left) {
            up.flags = clickFlags; up.setIntegerValueField(.mouseEventClickState,value:command == "doubleclick" ? 2 : 1)
            up.post(tap:.cghidEventTap)
        }
    }
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.1))
    print("{\"status\":\"posted\"}")
    exit(0)
}
'''


class Native:
    def __init__(self, binary: Path, helper: Path, output: Path, report: dict):
        self.binary, self.helper, self.output, self.report = binary, helper, output, report
        self.process = None; self.window = None; self.counter = 0
        self.endpoint = None
        self.window_title = None

    def call(self, *args: str) -> str:
        result=subprocess.run([str(self.helper),*args],capture_output=True,text=True,timeout=30)
        if result.returncode:
            raise RuntimeError(f'Native helper exit {result.returncode}: {result.stdout[-2000:]} {result.stderr[-4000:]}')
        return result.stdout

    def activate(self):
        self._activate(False)

    def raise_window(self):
        """Raise only before main-window controls; never before native-panel input."""
        self._activate(True)

    def _activate(self, raise_window):
        """Ask only this explicitly-enabled test app to activate itself."""
        if self.endpoint is None or not self.endpoint.exists(): return
        endpoint=json.loads(self.endpoint.read_text())
        if endpoint.get('host')!='127.0.0.1': raise AssertionError('Test control is not loopback-only')
        with socket.create_connection(('127.0.0.1',int(endpoint['port'])),timeout=5) as connection:
            connection.settimeout(5)
            connection.sendall((json.dumps({'id':1,'token':endpoint['token'],'method':'app.activate','params':{'raiseWindow':raise_window, 'windowTitle':self.window_title}})+'\n').encode())
            response=json.loads(connection.makefile('rb').readline(1024*1024))
        if not response.get('ok'): raise AssertionError(f'Test app activation failed: {response.get("error")}')
        time.sleep(.15)

    def event(self, kind: str, *args):
        # Do not make the main window key here: an active AppKit Save/Open
        # panel must retain focus. The helper verifies foreground ownership.
        result = json.loads(self.call(str(self.process.pid),kind,*map(str,args)))
        if result.get('status') != 'posted': raise RuntimeError(f'Native input unavailable: {result}')
        # Never record typed contents (passwords use the same event path).
        self.report.setdefault('events',[]).append({'kind':kind,'coordinates':args if kind in ['click','clickmod','rightclick','doubleclick','drag','scroll'] else None,'window':self.window,'key_route':('direct' if kind=='keymod' and len(args)>2 and args[2]=='direct' else None)})
        time.sleep(.12)

    def shot(self, name:str) -> tuple[Path,list[dict]]:
        path = self.output / (name+'.png')
        self.activate()
        for attempt in range(3):
            try:
                self.window=json.loads(self.call(str(self.process.pid),'capture-window',str(path),*([self.window_title] if self.window_title else [])))
                break
            except RuntimeError as error:
                if 'Failed to start stream due to audio/video capture failure' not in str(error) or attempt == 2:
                    raise
                self.report.setdefault('capture_retries',[]).append({'name':name,'attempt':attempt+1,'reason':'Transient ScreenCaptureKit stream startup failure'})
                time.sleep(.4)
        with path.open('rb') as captured:
            header=captured.read(24)
        if header[:8]!=b'\x89PNG\r\n\x1a\n': raise AssertionError('Native capture was not a PNG')
        width,height=struct.unpack('!II',header[16:24])
        if width<self.window['bounds']['Width']*.9 or height<self.window['bounds']['Height']*.9:
            raise AssertionError(f'Native capture was a transformed thumbnail ({width}x{height}); full window expected')
        rects = json.loads(self.call('ocr-rects',str(path)))
        return path,rects

    def expect(self, name:str, *texts:str, timeout=35) -> list[dict]:
        deadline=time.monotonic()+timeout
        while True:
            path,rects=self.shot(name)
            text=' '.join(r['text'] for r in rects).lower()
            # Vision fast OCR separates embedded-font ligatures ("off ice", "f ixture").
            # Compare complete expected wording while ignoring OCR-inserted whitespace.
            compact=re.sub(r'\s+','',text)
            if all(re.sub(r'\s+','',needle.lower()) in compact for needle in texts):
                self.report['checks'].append({'name':name,'status':'passed','expected':texts,'screenshot':str(path),'ocr':rects})
                return rects
            if time.monotonic()>=deadline: raise AssertionError(f'{name}: expected {texts}; found {text}')
            time.sleep(.5)

    def expect_absent(self, name:str, text:str, timeout=20):
        deadline=time.monotonic()+timeout
        while True:
            path,rects=self.shot(name)
            content=' '.join(r['text'] for r in rects)
            if text.lower() not in content.lower():
                self.report['checks'].append({'name':name,'status':'passed','absent':text,'screenshot':str(path),'ocr':rects})
                return
            if time.monotonic()>=deadline: raise AssertionError(f'{name}: undo did not remove {text!r}')
            time.sleep(.4)

    def _refused_main_window_input(self, error, attempt):
        message=str(error)
        refused=('Native input unavailable:' in message and "'status': 'skipped'" in message
                 and ('test-owned app is not foreground' in message or 'Pointer target is not the test-owned foreground window' in message))
        if not refused or attempt: return False
        # Nothing was posted. Retry the same main-window control after raising
        # only our process and obtaining fresh geometry. Native-panel input and
        # all other failures keep their original behavior.
        self.report.setdefault('refused_input_retries',[]).append({'reason':message})
        return True

    def click_text(self, label:str, *, exact=False, occurrence=0, dx=0, dy=0):
        for attempt in range(2):
            self.raise_window()
            _, rects=self.shot('control-locate')
            expected=re.sub(r'\s+','',label.lower())
            matches=[r for r in rects if (re.sub(r'\s+','',r['text'].lower())==expected if exact else expected in re.sub(r'\s+','',r['text'].lower()))]
            matches.sort(key=lambda r:-r['y'])
            if len(matches)<=occurrence: raise AssertionError(f'Cannot find control {label}: {[r["text"] for r in rects]}')
            box=matches[occurrence]; b=self.window['bounds']
            x=b['X']+(box['x']+box['width']/2)*b['Width']+dx
            y=b['Y']+(1-box['y']-box['height']/2)*b['Height']+dy
            try:
                self.event('click',x,y)
                return
            except RuntimeError as error:
                if not self._refused_main_window_input(error,attempt): raise


def native_helper_source() -> str:
    source=SWIFT.replace('import AppKit','import AppKit\nimport ApplicationServices\nimport ScreenCaptureKit',1)
    source=source.replace('guard CommandLine.arguments.count >= 2,',OCR_RECTS+'\nguard CommandLine.arguments.count >= 2,',1)
    # Opt in when small checkbox labels are missed by fast Vision recognition.
    # Keep the established default and apply the same mode to text and rectangles.
    source=source.replace('request.recognitionLevel = .fast',
        'request.recognitionLevel = ProcessInfo.processInfo.environment["POLYMATH_NATIVE_OCR_ACCURATE"] == "1" ? .accurate : .fast')
    return source.replace('NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])',ACTIVATE+'\n'+CAPTURE+'\n'+EVENTS,1)
