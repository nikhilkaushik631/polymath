// Harness-only activation of one explicitly supplied candidate window.
// Uses existing Accessibility permission. Resizing requires explicit --size; never changes fullscreen.
import AppKit
import ApplicationServices
import CoreGraphics
import Foundation

func finish(_ status: String, _ reason: String, _ front: pid_t?, _ hit: Int?,
            _ details: [String: Any] = [:]) -> Never {
    var value: [String: Any] = ["status": status, "reason": reason,
        "frontmostPid": front.map { Int($0) } ?? -1, "hitPid": hit ?? -1]
    value.merge(details) { existing, _ in existing }
    if let data = try? JSONSerialization.data(withJSONObject: value) {
        print(String(decoding: data, as: UTF8.self))
    }
    exit(status == "ready" ? 0 : 4)
}
guard [3, 6].contains(CommandLine.arguments.count),
      let pid = Int32(CommandLine.arguments[1]), pid > 0,
      CommandLine.arguments[2].hasPrefix("Polymath"),
      CommandLine.arguments[2].utf8.count <= 200,
      let target = NSRunningApplication(processIdentifier: pid), !target.isTerminated
else { finish("refused", "Invalid owned candidate", nil, nil) }
var requestedSize: CGSize?
if CommandLine.arguments.count == 6 {
    guard CommandLine.arguments[3] == "--size",
          let width = Double(CommandLine.arguments[4]), let height = Double(CommandLine.arguments[5]),
          width.isFinite, height.isFinite, (240...4096).contains(width), (240...4096).contains(height)
    else { finish("refused", "Invalid explicit size; use240–4096points", nil, nil) }
    requestedSize = CGSize(width: width, height: height)
}
guard AXIsProcessTrusted() else {
    finish("refused", "Existing accessibility permission unavailable", nil, nil)
}
let title = CommandLine.arguments[2]
let app = AXUIElementCreateApplication(pid)
func value(_ element: AXUIElement, _ attribute: CFString) -> CFTypeRef? {
    var result: CFTypeRef?
    return AXUIElementCopyAttributeValue(element, attribute, &result) == .success ? result : nil
}
var lastHit: Int?
var reason = "Owned window did not become foreground and unobscured"
var details: [String: Any] = [:]
var sized = requestedSize == nil
if let size = requestedSize {
    details["requestedSize"] = ["width": size.width, "height": size.height]
}
for _ in 0..<4 {
    guard let windows = value(app, kAXWindowsAttribute as CFString) as? [AXUIElement] else {
        reason = "Owned windows unavailable"
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.3))
        continue
    }
    let matches = windows.filter { (value($0, kAXTitleAttribute as CFString) as? String) == title }
    guard matches.count == 1, let window = matches.first else {
        details["ownedWindowTitles"] = windows.prefix(8).compactMap {
            value($0, kAXTitleAttribute as CFString) as? String
        }
        reason = "Expected one exact owned window title"
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.3))
        continue
    }
    // A process may already be frontmost while a different app's window covers
    // this window. Raise it unconditionally, without touching any other process.
    _ = target.activate(options: [.activateAllWindows, .activateIgnoringOtherApps])
    _ = AXUIElementSetAttributeValue(window, kAXMainAttribute as CFString, kCFBooleanTrue)
    _ = AXUIElementSetAttributeValue(window, kAXFocusedAttribute as CFString, kCFBooleanTrue)
    _ = AXUIElementPerformAction(window, kAXRaiseAction as CFString)
    if var size = requestedSize, !sized {
        // Never resize a fullscreen window or assume a missing AX flag means false.
        let fullscreen = value(window, "AXFullScreen" as CFString) as? Bool
        details["fullscreenState"] = fullscreen.map { $0 ? "true" : "false" } ?? "unknown"
        guard fullscreen == false else {
            finish("refused", "Explicit resize requires a confirmed non-fullscreen window", pid, lastHit, details)
        }
        var point = CGPoint(x: 80, y: 80)
        guard let positionValue = AXValueCreate(.cgPoint, &point), let sizeValue = AXValueCreate(.cgSize, &size) else {
            finish("refused", "Cannot encode requested geometry", pid, lastHit, details)
        }
        let positionResult = AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, positionValue)
        let sizeResult = AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, sizeValue)
        details["positionResult"] = positionResult.rawValue
        details["sizeResult"] = sizeResult.rawValue
        sized = positionResult == .success && sizeResult == .success
        if !sized { reason = "Owned window rejected requested geometry" }
    }
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.2))
    if let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]],
       let own = all.first(where: { ($0[kCGWindowOwnerPID as String] as? Int) == Int(pid)
            && ($0[kCGWindowLayer as String] as? Int) == 0
            && ($0[kCGWindowName as String] as? String) == title }),
       let bounds = own[kCGWindowBounds as String] as? NSDictionary,
       let rect = CGRect(dictionaryRepresentation: bounds) {
        details["bounds"] = ["X": rect.minX, "Y": rect.minY, "Width": rect.width, "Height": rect.height]
        let center = CGPoint(x: rect.midX, y: rect.midY)
        lastHit = all.first(where: {
            guard ($0[kCGWindowLayer as String] as? Int) == 0,
                  ($0[kCGWindowAlpha as String] as? Double ?? 1) > 0,
                  let raw = $0[kCGWindowBounds as String] as? NSDictionary,
                  let frame = CGRect(dictionaryRepresentation: raw) else { return false }
            return frame.contains(center)
        })?[kCGWindowOwnerPID as String] as? Int
        if sized && NSWorkspace.shared.frontmostApplication?.processIdentifier == pid && lastHit == Int(pid) {
            finish("ready", requestedSize == nil ? "Owned window raised" : "Owned window sized and raised", pid, lastHit, details)
        }
    }
}
finish("refused", reason,
       NSWorkspace.shared.frontmostApplication?.processIdentifier, lastHit, details)
