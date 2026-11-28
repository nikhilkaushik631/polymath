#!/usr/bin/env python3
"""Native GPUI reader/editor acceptance checks using generated fixtures only.

Uses existing screen/event permissions without requesting or changing them.
Only test-owned PIDs are controlled. Reports retain screenshots and exact output
checks; a skipped interaction is never counted as passed.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import struct
import subprocess
import sys
import time
import zipfile
from xml.etree import ElementTree as ET

from native_smoke import APP, WORKSPACE, SWIFT, write_fixture_png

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

PANELS = r'''
if CommandLine.arguments.count == 3 && CommandLine.arguments[2] == "panel-windows" {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
        print("[]"); exit(0)
    }
    let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
    var found: [[String:Any]] = []
    for window in windows {
        guard (window[kCGWindowLayer as String] as? Int) == 0 else { continue }
        let owner = window[kCGWindowOwnerPID as String] as? Int ?? -1
        let name = window[kCGWindowOwnerName as String] as? String ?? ""
        guard owner == Int(pid) || name.localizedCaseInsensitiveContains("Open and Save Panel") else { continue }
        if let id = window[kCGWindowNumber as String], let bounds = window[kCGWindowBounds as String] {
            found.append(["id":id,"bounds":bounds,"owner_pid":owner])
        }
    }
    print(String(decoding: try JSONSerialization.data(withJSONObject:found),as:UTF8.self))
    exit(0)
}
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


def pdf_fixture(path: Path) -> None:
    """Two pages with standard PDF text and a bounded vector color chart."""
    stream1 = b'BT /F1 24 Tf 36 740 Td (Native PDF fixture) Tj ET\n'
    colors = [(42,95,126), (44,105,113), (161,85,64), (142,104,49)]
    for index, color in enumerate(colors):
        x, y = 36 + (index % 2) * 270, 80 + (index // 2) * 300
        stream1 += ('%.5f %.5f %.5f rg %d %d 270 300 re f\n' % (*[v/255 for v in color],x,y)).encode()
    stream2 = b'BT /F1 24 Tf 36 740 Td (Second page searchable) Tj 0 -45 Td (Native keyword confirms navigation) Tj ET\n'
    objects = [b'<< /Type /Catalog /Pages 2 0 R /Outlines 8 0 R >>',
        b'<< /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >>',
        b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 7 0 R >> >> /Contents 4 0 R >>',
        b'<< /Length '+str(len(stream1)).encode()+b' >>\nstream\n'+stream1+b'endstream',
        b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 7 0 R >> >> /Contents 6 0 R >>',
        b'<< /Length '+str(len(stream2)).encode()+b' >>\nstream\n'+stream2+b'endstream',
        b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
        b'<< /Type /Outlines /First 9 0 R /Last 10 0 R /Count 2 >>',
        b'<< /Title (First page) /Parent 8 0 R /Dest [3 0 R /Fit] /Next 10 0 R >>',
        b'<< /Title (Second page) /Parent 8 0 R /Dest [5 0 R /Fit] /Prev 9 0 R >>']
    data = bytearray(b'%PDF-1.7\n'); offsets = [0]
    for i, obj in enumerate(objects, 1):
        offsets.append(len(data)); data.extend(f'{i} 0 obj\n'.encode()+obj+b'\nendobj\n')
    start = len(data); data.extend(f'xref\n0 {len(offsets)}\n0000000000 65535 f \n'.encode())
    for offset in offsets[1:]: data.extend(f'{offset:010d} 00000 n \n'.encode())
    data.extend(f'trailer\n<< /Size {len(offsets)} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n'.encode())
    path.write_bytes(data)


def fixtures(folder: Path) -> dict[str, Path]:
    folder.mkdir()
    files = {kind: folder / name for kind,name in [('pdf','native.pdf'),('office','native.docx'),('csv','native.csv'),('markdown','native.md'),('archive','native.zip'),('image','native.png')]}
    pdf_fixture(files['pdf']); write_fixture_png(files['image'])
    files['csv'].write_text('Product,Count,Note\nApples,12,"Fresh, local"\nPears,7,Green\n')
    files['markdown'].write_text('# Native Markdown fixture\n\nFormatted **bold** text and a local list.\n\n- Alpha item\n- Beta item\n\n## Details\n\nA second section for outline navigation.\n')
    with zipfile.ZipFile(files['office'], 'w') as archive:
        archive.writestr('[Content_Types].xml', '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
        archive.writestr('_rels/.rels', '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
        archive.writestr('word/document.xml', '<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="Inter" w:hAnsi="Inter"/><w:sz w:val="36"/></w:rPr><w:t>Native office fixture</w:t></w:r></w:p><w:p><w:r><w:t>Office preview preserves the original.</w:t></w:r></w:p><w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="720" w:right="720" w:bottom="720" w:left="720"/></w:sectPr></w:body></w:document>')
    with zipfile.ZipFile(files['archive'], 'w') as archive:
        archive.writestr('notes.txt', 'Synthetic archive member.\n')
        archive.writestr('folder/data.csv', 'a,b\n1,2\n')
    try:
        from pypdf import PdfReader, PdfWriter
        reader = PdfReader(files['pdf']); writer = PdfWriter()
        for page in reader.pages: writer.add_page(page)
        writer.encrypt('native-secret', 'native-owner', algorithm='AES-128')
        files['password'] = folder / 'protected.pdf'
        with files['password'].open('wb') as handle: writer.write(handle)
    except ImportError:
        pass
    return files


class Native:
    def __init__(self, binary: Path, helper: Path, output: Path, report: dict):
        self.binary, self.helper, self.output, self.report = binary, helper, output, report
        self.process = None; self.window = None; self.counter = 0
        self.endpoint = None
        self.window_title = None

    def launch(self, args: list[str], size: str | None = None):
        self.stop()
        env = os.environ.copy(); env['POLYMATH_GPUI_NO_PREFS'] = '1'
        if size: env['POLYMATH_GPUI_WINDOW_SIZE'] = size
        else: env.pop('POLYMATH_GPUI_WINDOW_SIZE', None)
        self.counter += 1
        self.endpoint = self.output/f'control-{self.counter}.json'
        log = (self.output / f'process-{self.counter}.log').open('w')
        self.process = subprocess.Popen([str(self.binary), *args, '--control', str(self.endpoint)], stdout=log, stderr=log, env=env)
        log.close()
        with self.binary.open('rb') as executable:
            launched_hash=hashlib.file_digest(executable,'sha256').hexdigest()
        self.report['processes'].append({'pid':self.process.pid, 'args':args, 'size':size, 'binary_sha256':launched_hash})
        deadline = time.monotonic()+35
        while time.monotonic() < deadline:
            if self.process.poll() is not None: raise RuntimeError(f'App exited: {args}')
            if self.endpoint.exists(): self.activate()
            result = self.call(str(self.process.pid))
            windows = [json.loads(line) for line in result.splitlines() if line.startswith('{')]
            if windows:
                self.window = max(windows,key=lambda w:w['bounds']['Width']*w['bounds']['Height'])
                if size: assert self.window['bounds']['Width'] <= float(size.lower().split('x')[0]) + 20
                time.sleep(.7); return
            time.sleep(.3)
        raise RuntimeError('Test-owned process did not open a window')

    def stop(self):
        if self.process is not None:
            self.report['processes'][-1]['exit_before_cleanup'] = self.process.poll()
            if self.process.poll() is None:
                self.process.terminate()
                try: self.process.wait(timeout=5)
                except subprocess.TimeoutExpired: self.process.kill(); self.process.wait(timeout=5)
            self.report['processes'][-1]['stopped'] = self.process.poll() is not None
            self.process = None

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
        # Do not make the GPUI parent key here: an active AppKit Save/Open
        # panel must retain focus. The helper verifies foreground ownership.
        result = json.loads(self.call(str(self.process.pid),kind,*map(str,args)))
        if result.get('status') != 'posted': raise RuntimeError(f'Native input unavailable: {result}')
        # Never record typed contents (passwords use the same event path).
        self.report.setdefault('events',[]).append({'kind':kind,'coordinates':args if kind in ['click','clickmod','rightclick','doubleclick','drag','scroll'] else None,'window':self.window,'key_route':('direct' if kind=='keymod' and len(args)>2 and args[2]=='direct' else None)})
        time.sleep(.12)

    def key(self, code:int, modifiers=''): self.event('keymod',code,modifiers)
    def text(self, text:str): self.event('text',text)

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

    def click_input_after(self, label:str):
        self.click_text(label,exact=True,dx=180)

    def click_window(self, x:float, y:float):
        """Window-relative point; negative offsets measure from trailing edges."""
        for attempt in range(2):
            self.raise_window()
            self.shot('point-locate')
            b=self.window['bounds']
            local_x=x+b['Width'] if x<0 else x
            local_y=y+b['Height'] if y<0 else y
            assert 0<=local_x<b['Width'] and 0<=local_y<b['Height'], 'Control falls outside the window'
            try:
                self.event('click',b['X']+local_x,b['Y']+local_y)
                return
            except RuntimeError as error:
                if not self._refused_main_window_input(error,attempt): raise

    def save_as(self, name:str, label='Save As') -> Path:
        target=self.output/name
        if label is None:
            self.key(1,'cmd+shift')
        else:
            self.click_text(label)
        time.sleep(.6)
        self.key(5,'cmd+shift'); time.sleep(.4)
        self.text(str(self.output)); self.key(36); time.sleep(.5)
        self.panel_shots(name+'-folder-selected')
        # The Save As name is selected when the Go To Folder sheet closes.
        self.key(123,'cmd'); self.key(124,'cmd+shift'); self.text(name)
        self.panel_shots(name+'-name-entered')
        self.key(36)
        deadline=time.monotonic()+30
        while time.monotonic()<deadline:
            if target.exists() and target.stat().st_size>0: return target
            time.sleep(.4)
        raise AssertionError(f'Native Save As did not publish {target}')

    def panel_shots(self, name:str):
        """Capture app-owned windows and its foreground Open/Save service for diagnosis."""
        windows=json.loads(self.call(str(self.process.pid),'panel-windows'))
        for index,window in enumerate(windows):
            path=self.output/f'{name}-{index}.png'
            subprocess.run(['/usr/sbin/screencapture','-x','-o','-l',str(window['id']),str(path)],check=True,capture_output=True,timeout=15)
            self.report.setdefault('native_panels',[]).append({'path':str(path),'window':window})


def inspect_office(path:Path, needle:str):
    with zipfile.ZipFile(path) as archive:
        xmls=[archive.read(name) for name in archive.namelist() if name.endswith('.xml')]
    texts=[]
    for xml in xmls:
        try: texts.extend(ET.fromstring(xml).itertext())
        except ET.ParseError: pass
    text=' '.join(texts)
    assert needle in text, f'{path.name}: saved content missing {needle!r}'


def native_helper_source() -> str:
    source=SWIFT.replace('import AppKit','import AppKit\nimport ApplicationServices\nimport ScreenCaptureKit',1)
    source=source.replace('guard CommandLine.arguments.count >= 2,',OCR_RECTS+'\nguard CommandLine.arguments.count >= 2,',1)
    # Opt in when small checkbox labels are missed by fast Vision recognition.
    # Keep the established default and apply the same mode to text and rectangles.
    source=source.replace('request.recognitionLevel = .fast',
        'request.recognitionLevel = ProcessInfo.processInfo.environment["POLYMATH_NATIVE_OCR_ACCURATE"] == "1" ? .accurate : .fast')
    return source.replace('NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateAllWindows])',ACTIVATE+'\n'+PANELS+'\n'+CAPTURE+'\n'+EVENTS,1)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--binary',type=Path,default=WORKSPACE/'reader/target/debug/polymath-gpui')
    parser.add_argument('--output',type=Path)
    parser.add_argument('--case',action='append',choices=['pdf','pdf-tools','office','csv','markdown','archive','password','writer','sheets','slides','utilities'])
    parser.add_argument('--screenshots-only',action='store_true')
    args=parser.parse_args()
    if sys.platform!='darwin': raise SystemExit('Requires macOS')
    output=(args.output or APP/'artifacts'/('parity-native-'+time.strftime('%Y%m%d-%H%M%S'))).resolve()
    output.mkdir(parents=True,exist_ok=False)
    binary=args.binary.resolve(); files=fixtures(output/'fixtures')
    hashes={str(path):hashlib.sha256(path.read_bytes()).hexdigest() for path in files.values()}
    helper_source=output/'native-helper.swift'
    helper_source.write_text(native_helper_source()); helper=output/'native-helper'
    subprocess.run(['/usr/bin/swiftc','-O',str(helper_source),'-o',str(helper)],check=True,capture_output=True,timeout=90)
    report={'binary':str(binary),'binary_sha256':hashlib.sha256(binary.read_bytes()).hexdigest(),'synthetic_only':True,'checks':[],'processes':[],'saved_outputs':[],'scope':'Native interactions plus output structure and source preservation; remaining features not implied.'}
    app=Native(binary,helper,output,report)
    cases=set(args.case or ['pdf','pdf-tools','office','csv','markdown','archive','password','writer','sheets','slides','utilities'])
    try:
        for kind in ['pdf','office','csv','markdown','archive']:
            if kind not in cases: continue
            expected={'pdf':'Native PDF fixture','office':'Native office fixture','csv':'Apples','markdown':'Native Markdown fixture','archive':'notes.txt'}[kind]
            for theme,size in [('light',None),('dark','640x600')]:
                app.launch(['--'+theme,str(files[kind])],size)
                app.expect(f'{kind}-{theme}',expected)
                if kind=='pdf' and not size and not args.screenshots_only:
                    # PDF navigation now uses icon actions. Focus the page and use
                    # the equivalent keyboard action instead of guessing glyph OCR.
                    app.click_window(400,350); app.key(121)
                    app.expect('pdf-next','Second page searchable')
                    app.key(116)
                    app.expect('pdf-previous','Native PDF fixture')
                    # The 36-point rail's first action exposes the bookmarks panel.
                    # Its fixed bounds are defined by PdfView::right_rail at 125%.
                    _,rects=app.shot('pdf-panel-locate')
                    filename=[r for r in rects if files['pdf'].name.lower() in r['text'].lower()]
                    if not filename: raise AssertionError('PDF tab title was not located')
                    tab=sorted(filename,key=lambda r:-r['y'])[0]
                    tab_bottom=(1-tab['y'])*app.window['bounds']['Height']
                    app.click_window(-22.5,tab_bottom+35)
                    app.expect('pdf-outline','First page','Second page')
                    app.click_text('Second page',exact=True)
                    app.expect('pdf-outline-second','Second page searchable')
                    app.click_text('First page',exact=True)
                    app.expect('pdf-outline-navigation','Native PDF fixture')
                    app.key(3,'cmd'); app.text('Second page'); app.key(36)
                    app.expect('pdf-find-navigation','Second page searchable','Next match')
        if 'pdf-tools' in cases:
            for theme,size in [('light',None),('dark','640x600')]:
                app.launch(['--'+theme,'--workspace','pdf-tools',str(files['pdf'])],size)
                app.expect(f'pdf-tools-{theme}','Tool catalog','Organize pages')
                if not size and not args.screenshots_only:
                    from pypdf import PdfReader
                    app.click_text('Organize pages',exact=True)
                    app.expect('pdf-tools-organize','Rotate','Insert','Page options')
                    app.click_text('Insert',exact=True); time.sleep(1)
                    app.click_window(450,380)
                    saved=app.save_as('pdf-inserted.pdf',None)
                    assert len(PdfReader(saved).pages)==3,'Insert did not add a page to the saved PDF'
                    app.click_window(450,380); app.key(6,'cmd'); time.sleep(.6)
                    saved=app.save_as('pdf-undone.pdf',None)
                    assert len(PdfReader(saved).pages)==2,'Undo did not restore the two-page PDF'
                    app.click_window(450,380); app.key(6,'cmd+shift'); time.sleep(.6)
                    saved=app.save_as('pdf-redone.pdf',None)
                    assert len(PdfReader(saved).pages)==3,'Redo did not restore the inserted page'
                    app.report['checks'].append({'name':'pdf-edit-undo-redo-save','status':'passed','output':str(saved),'page_counts':[3,2,3]})
                    app.click_text('Page grid',exact=True)
                    app.expect('pdf-thumbnails','Page thumbnails','Page 1','Page 2')
        if 'password' in cases:
            if 'password' not in files: report['checks'].append({'name':'password','status':'skipped','reason':'pypdf encryption fixture generator unavailable'})
            else:
                app.launch(['--light',str(files['password'])])
                app.expect('password-prompt','Unlock PDF')
                if not args.screenshots_only:
                    app.click_text('Type here'); app.text('incorrect-password'); app.click_text('Unlock',exact=True)
                    app.expect('password-wrong','incorrect')
                    app.click_text('Type here'); app.text('native-secret')
                    _,rects=app.shot('password-masked')
                    assert 'native-secret' not in ' '.join(r['text'] for r in rects)
                    app.click_text('Unlock',exact=True)
                    app.expect('password-unlocked','Native PDF fixture')
        for workspace in ['writer','sheets','slides']:
            if workspace not in cases: continue
            app.launch(['--light','--workspace',workspace])
            app.expect(f'{workspace}-open',workspace.title(),'Save As')
            if not args.screenshots_only:
                marker={'writer':'Native writer edit','sheets':'42','slides':'Native slide edit'}[workspace]
                app.click_input_after('A1' if workspace=='sheets' else 'Edit text')
                app.text(marker)
                if workspace!='writer': app.key(36)
                app.expect(f'{workspace}-edited',marker)
                app.click_text('Undo',exact=True); time.sleep(.4)
                app.expect_absent(f'{workspace}-undo',marker)
                app.click_text('Redo',exact=True)
                app.expect(f'{workspace}-redo',marker)
                extension={'writer':'docx','sheets':'xlsx','slides':'pptx'}[workspace]
                saved=app.save_as(f'{workspace}-saved.{extension}')
                inspect_office(saved,marker)
                report['saved_outputs'].append({'path':str(saved),'sha256':hashlib.sha256(saved.read_bytes()).hexdigest(),'contains':marker})
                app.launch(['--dark','--workspace',workspace,str(saved)],'640x600')
                app.expect(f'{workspace}-reopened-narrow',marker,workspace.title())
        if 'utilities' in cases:
            for workspace in ['video','compress','whiteboard']:
                app.launch(['--light','--workspace',workspace],'640x600')
                app.expect(f'{workspace}-narrow',{'video':'Video','compress':'Compress','whiteboard':'Whiteboard'}[workspace])
        report['fixtures_unchanged']=all(hashlib.sha256(Path(path).read_bytes()).hexdigest()==value for path,value in hashes.items())
        assert report['fixtures_unchanged'],'A source fixture was modified'
        report['status']='passed'
    except BaseException as error:
        report.update(status='failed',error=str(error)); raise
    finally:
        app.stop(); (output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
        print(output/'report.json',flush=True)

if __name__=='__main__': main()
