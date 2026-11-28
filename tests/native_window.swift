import AppKit
import ApplicationServices
if !AXIsProcessTrusted() { print("Existing accessibility permission unavailable"); exit(2) }
guard (CommandLine.arguments.count == 2 || CommandLine.arguments.count == 4),
      let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
let width = CommandLine.arguments.count == 4 ? Double(CommandLine.arguments[2]) : 1200
let height = CommandLine.arguments.count == 4 ? Double(CommandLine.arguments[3]) : 800
guard let width = width, let height = height,
      width.isFinite, height.isFinite, width >= 240, height >= 240,
      width <= 4096, height <= 4096 else { exit(2) }
NSRunningApplication(processIdentifier: pid)?.activate(options: [.activateIgnoringOtherApps])
RunLoop.current.run(until: Date(timeIntervalSinceNow: 1))
let app = AXUIElementCreateApplication(pid)
var value: CFTypeRef?
guard AXUIElementCopyAttributeValue(app, kAXWindowsAttribute as CFString, &value) == .success,
      let windows = value as? [AXUIElement], let window = windows.first else { exit(3) }
AXUIElementSetAttributeValue(window, "AXFullScreen" as CFString, kCFBooleanFalse)
RunLoop.current.run(until: Date(timeIntervalSinceNow: 1))
var point = CGPoint(x: 80, y: 80)
var size = CGSize(width: width, height: height)
guard let p = AXValueCreate(.cgPoint, &point), let s = AXValueCreate(.cgSize, &size) else { exit(3) }
// macOS can reject a position change while the fullscreen animation is ending.
// Retry only this owned test window, with a bounded wait.
for attempt in 0..<5 {
    AXUIElementSetAttributeValue(window, "AXFullScreen" as CFString, kCFBooleanFalse)
    let a = AXUIElementSetAttributeValue(window, kAXPositionAttribute as CFString, p)
    let b = AXUIElementSetAttributeValue(window, kAXSizeAttribute as CFString, s)
    if a == .success && b == .success {
        print("Position: 0, size: 0")
        exit(0)
    }
    if attempt == 4 {
        print("Position: \(a.rawValue), size: \(b.rawValue)")
        exit(4)
    }
    RunLoop.current.run(until: Date(timeIntervalSinceNow: 1))
}
