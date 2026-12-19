import AppKit
import Carbon
import ApplicationServices

if CommandLine.arguments.count == 3, CommandLine.arguments[1] == "--dock-open" {
    let target = URL(fileURLWithPath: CommandLine.arguments[2]).standardizedFileURL.resolvingSymlinksInPath()
    guard Bundle(url: target)?.bundleIdentifier?.hasPrefix("qa.pmath.") == true,
          let dock = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.dock").first,
          AXIsProcessTrusted() else {
        fputs("Expected an accessible Dock and a private QA bundle\n", stderr); exit(2)
    }
    func attr(_ node: AXUIElement, _ key: String) -> CFTypeRef? {
        var result: CFTypeRef?
        return AXUIElementCopyAttributeValue(node, key as CFString, &result) == .success ? result : nil
    }
    var nodes = [AXUIElementCreateApplication(dock.processIdentifier)]
    var matches = [AXUIElement]()
    for _ in 0..<4 {
        for node in nodes where attr(node, kAXSubroleAttribute) as? String == "AXApplicationDockItem" {
            if let url = attr(node, kAXURLAttribute) as? URL,
               url.standardizedFileURL.resolvingSymlinksInPath().path == target.path {
                matches.append(node)
            }
        }
        nodes = nodes.flatMap { attr($0, kAXChildrenAttribute) as? [AXUIElement] ?? [] }
    }
    guard matches.count == 1 else {
        fputs("Expected one Dock application tile for the exact fixture URL; found \(matches.count)\n", stderr); exit(3)
    }
    let result = AXUIElementPerformAction(matches[0], kAXPressAction as CFString)
    guard result == .success || result == .cannotComplete else {
        fputs("Dock tile press failed (\(result.rawValue))\n", stderr); exit(5)
    }
    exit(0)
}

// Target only the explicitly owned test process, never Launch Services' choice
// of another running application with the same bundle identifier.
guard CommandLine.arguments.count == 3,
      let pid = Int32(CommandLine.arguments[1]), pid > 1,
      NSRunningApplication(processIdentifier: pid) != nil else {
    fputs("Usage: send_open_event PID FILE|--reopen|--quit|--hide|--state|--close-window|--menu-open|--menu-quit|--cmd-q\n", stderr)
    exit(2)
}
let operation = CommandLine.arguments[2]
if operation == "--state" {
    let app = NSRunningApplication(processIdentifier: pid)
    let windows = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as? [[String:Any]] ?? []
    let primary = windows.filter { ($0[kCGWindowOwnerPID as String] as? Int32) == pid
        && ($0[kCGWindowName as String] as? String ?? "").hasPrefix("Polymath")
        && ($0[kCGWindowLayer as String] as? Int ?? -1) == 0 }
    let result: [String:Any] = ["bundleID": app?.bundleIdentifier ?? "",
                                "bundlePath": app?.bundleURL?.resolvingSymlinksInPath().path ?? "",
                                "visible": primary.filter { $0[kCGWindowIsOnscreen as String] as? Bool == true }.count,
                                "policy": app?.activationPolicy.rawValue ?? -1,
                                "front": NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
                                "hidden": app?.isHidden ?? false]
    print(String(decoding: try JSONSerialization.data(withJSONObject:result), as:UTF8.self))
    exit(0)
}
if operation == "--hide" {
    guard AXIsProcessTrusted() else { fputs("Accessibility permission unavailable\n", stderr); exit(2) }
    let app = AXUIElementCreateApplication(pid)
    let status = AXUIElementSetAttributeValue(app, kAXHiddenAttribute as CFString, kCFBooleanTrue)
    guard status == .success else { fputs("Could not hide test process (AX error \(status.rawValue))\n", stderr); exit(6) }
    exit(0)
}
if operation == "--close-window" {
    guard AXIsProcessTrusted() else { fputs("Accessibility permission unavailable\n", stderr); exit(2) }
    let app = AXUIElementCreateApplication(pid)
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &value) == .success,
          let windows = value as? [AXUIElement] else { exit(3) }
    let primary = windows.filter { window in
        var title: CFTypeRef?
        return AXUIElementCopyAttributeValue(window, kAXTitleAttribute as CFString, &title) == .success
            && (title as? String ?? "").hasPrefix("Polymath")
    }
    guard primary.count == 1 else { fputs("Expected one primary test window\n", stderr); exit(3) }
    var button: CFTypeRef?
    guard AXUIElementCopyAttributeValue(primary[0], kAXCloseButtonAttribute as CFString, &button) == .success,
          let button else { exit(4) }
    let pressed = AXUIElementPerformAction(button as! AXUIElement, kAXPressAction as CFString)
    // The clean target can terminate before its AX acknowledgement is returned.
    // Callers always verify the observed quit or unsaved dialog after this event.
    guard pressed == .success || pressed == .cannotComplete || pressed == .invalidUIElement else {
        fputs("Cannot press test window close (\(pressed.rawValue))\n", stderr); exit(5)
    }
    exit(0)
}
if ["--menu-open", "--standby-open", "--menu-quit"].contains(operation) {
    // The clipboard helper owns its NSStatusItem. Scope the entire AX traversal
    // to the helper PID supplied by the fixture: no global coordinates or keys.
    guard AXIsProcessTrusted() else { exit(2) }
    func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
        var value: CFTypeRef?
        guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
        return value
    }
    func children(_ element: AXUIElement) -> [AXUIElement] {
        attribute(element, kAXChildrenAttribute) as? [AXUIElement] ?? []
    }
    let app = AXUIElementCreateApplication(pid)
    guard let bar = attribute(app, "AXExtrasMenuBar") else { fputs("Helper has no accessible status menu bar\n", stderr); exit(7) }
    let items = children(bar as! AXUIElement).filter { (attribute($0, kAXRoleAttribute) as? String) == kAXMenuBarItemRole }
    guard items.count == 1, let item = items.first else { fputs("Expected one status item in fixture helper\n", stderr); exit(8) }
    AXUIElementSetMessagingTimeout(item, 0.4)
    let opened = AXUIElementPerformAction(item, kAXPressAction as CFString)
    guard opened == .success || opened == .cannotComplete else { fputs("Cannot open status menu (\(opened.rawValue))\n", stderr); exit(9) }
    let title = operation == "--menu-quit" ? "Quit Polymath" : "Open Polymath"
    for _ in 0..<30 {
        let entries = children(item).flatMap { children($0) }
        if let action = entries.first(where: { (attribute($0, kAXTitleAttribute) as? String) == title }) {
            if operation == "--standby-open" {
                for name in ["Clipboard History", "Read Selection Aloud", "Stop Reading"] {
                    guard let entry = entries.first(where: { (attribute($0, kAXTitleAttribute) as? String ?? "").hasPrefix(name) }),
                          let enabled = attribute(entry, kAXEnabledAttribute) as? Bool, enabled == (name == "Clipboard History") else {
                        fputs("Incorrect standby availability for \(name)\n", stderr); exit(14)
                    }
                }
            }
            let pressed = AXUIElementPerformAction(action, kAXPressAction as CFString)
            guard pressed == .success || pressed == .cannotComplete || pressed == .invalidUIElement else { exit(10) }
            exit(0)
        }
        Thread.sleep(forTimeInterval: 0.1)
    }
    fputs("Missing status menu action: \(title)\n", stderr)
    exit(11)
}
if operation == "--cmd-q" {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { fputs("Refusing Cmd+Q: fixture is not frontmost\n", stderr); exit(12) }
    let source = CGEventSource(stateID: .hidSystemState)
    for down in [true, false] {
        guard let key = CGEvent(keyboardEventSource:source, virtualKey:12, keyDown:down) else { exit(13) }
        var q: UniChar = 113
        key.keyboardSetUnicodeString(stringLength: 1, unicodeString: &q)
        key.flags = .maskCommand
        key.postToPid(pid)
        if down { Thread.sleep(forTimeInterval: 0.06) }
    }
    exit(0)
}
let eventID: AEEventID = operation == "--reopen" ? AEEventID(kAEReopenApplication)
    : operation == "--quit" ? AEEventID(kAEQuitApplication) : AEEventID(kAEOpenDocuments)
let target = NSAppleEventDescriptor(processIdentifier: pid)
let event = NSAppleEventDescriptor(eventClass: AEEventClass(kCoreEventClass),
                                   eventID: eventID,
                                   targetDescriptor: target,
                                   returnID: AEReturnID(kAutoGenerateReturnID),
                                   transactionID: AETransactionID(kAnyTransactionID))
if eventID == AEEventID(kAEOpenDocuments) {
    let files = NSAppleEventDescriptor.list()
    files.insert(NSAppleEventDescriptor(fileURL: URL(fileURLWithPath: operation)), at: 1)
    event.setParam(files, forKeyword: AEKeyword(keyDirectObject))
}
do {
    _ = try event.sendEvent(options: .noReply, timeout: 5)
} catch {
    fputs("Owned-process Apple event failed: \(error)\n", stderr)
    exit(1)
}
