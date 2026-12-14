// Appended to the production clipboard source by clipboard_interaction.py so
// this exercises the actual private SwiftUI rows with synthetic, named boards.
@main
private struct ClipboardInteractionTest {
    static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        app.finishLaunching()
        if let rawPID = ProcessInfo.processInfo.environment["POLYMATH_PASTE_QA_PID"],
           let pid = pid_t(rawPID),
           let output = ProcessInfo.processInfo.environment["POLYMATH_PASTE_QA_OUTPUT"] {
            ClipboardBridge.exerciseNativePaste(pid: pid, output: URL(fileURLWithPath: output))
            return
        }
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent("polymath-clip-interaction-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: folder) }
        let board = NSPasteboard.withUniqueName()
        let result = NSPasteboard.withUniqueName()
        defer { board.releaseGlobally(); result.releaseGlobally() }
        let library = ClipLibrary(folder: folder, pasteboard: board)
        for text in ["Earlier synthetic clip", "Latest synthetic clip"] {
            board.clearContents()
            board.setString(text, forType: .string)
            library.capture(board)
        }
        var pasted: [String] = []
        let panel = NSPanel(contentRect: NSRect(x: 100, y: 100, width: 850, height: 570),
                            styleMask: [.titled, .fullSizeContentView, .utilityWindow],
                            backing: .buffered, defer: false)
        panel.title = "Polymath synthetic clipboard test"
        panel.titleVisibility = .hidden
        panel.titlebarAppearsTransparent = true
        panel.contentView = ClipboardHostingView(rootView: ClipPanelView(
            library: library, targetName: "Synthetic destination", shortcut: "⌘D",
            paste: { clip in
                pasted.append(clip.id)
                _ = library.restore(clip, on: result)
            }, copy: { _ in }, close: {}, clearRecent: {}))
        panel.makeKeyAndOrderFront(nil)
        defer { panel.orderOut(nil) }
        func settle(_ interval: TimeInterval = 0.15) {
            RunLoop.current.run(until: Date(timeIntervalSinceNow: interval))
        }
        var timestamp = ProcessInfo.processInfo.systemUptime
        func click(_ y: CGFloat, count: Int) {
            for type in [NSEvent.EventType.leftMouseDown, .leftMouseUp] {
                timestamp += 0.02
                guard let event = NSEvent.mouseEvent(with: type,
                    location: NSPoint(x: 145, y: y), modifierFlags: [],
                    timestamp: timestamp, windowNumber: panel.windowNumber,
                    context: nil, eventNumber: count, clickCount: count, pressure: 1)
                else { fatalError("Could not construct owned-window mouse event") }
                app.sendEvent(event)
            }
        }
        settle(0.5)
        // Header + section caption + rows; coordinates are local to this panel.
        click(385, count: 1)
        settle(0.6)
        precondition(library.selected?.text == "Earlier synthetic clip", "Single click must select its row")
        precondition(pasted.isEmpty, "Single click must not paste")
        click(432, count: 1)
        settle(0.04)
        click(432, count: 2)
        settle(0.6)
        precondition(pasted.count == 1, "Double-click must paste exactly once")
        precondition(library.selected?.id == pasted.first, "Paste must use the clicked row")
        precondition(result.string(forType: .string) == "Latest synthetic clip", "Wrong clipboard content")
        print("PASS: actual row single-click selects; double-click pastes the clicked clip exactly once")
    }
}

private extension ClipboardBridge {
    static func exerciseNativePaste(pid: pid_t, output: URL) {
        guard AXIsProcessTrusted() else {
            print("SKIP: Accessibility permission is unavailable for the signed test helper")
            exit(77)
        }
        guard let destination = NSRunningApplication(processIdentifier: pid),
              destination.executableURL?.lastPathComponent == "PolymathPasteTarget"
        else { fatalError("Only the synthetic destination can receive test input") }
        destination.activate(options: [.activateIgnoringOtherApps])
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.5))
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else {
            print("SKIP: synthetic editor did not obtain focus; clipboard left untouched")
            exit(77)
        }
        let board = NSPasteboard.general
        let originalCount = board.changeCount
        var saved: [NSPasteboardItem] = []
        var bytes = 0
        for item in board.pasteboardItems ?? [] {
            precondition(saved.count < 32 && item.types.count < 64)
            let copy = NSPasteboardItem()
            for type in item.types {
                guard let data = item.data(forType: type) else { fatalError("Cannot preserve clipboard") }
                bytes += data.count
                precondition(bytes <= 16 * 1024 * 1024, "Clipboard exceeds test snapshot budget")
                precondition(copy.setData(data, forType: type))
            }
            saved.append(copy)
        }
        precondition(board.changeCount == originalCount, "Clipboard changed; test aborted before writing")
        let bridge = ClipboardBridge(parentPID: 0, shortcut: "disabled", readShortcut: "disabled",
                                     readerShortcut: "disabled", captureEnabled: false)
        bridge.target = destination
        let marker = "Polymath synthetic clipboard paste"
        let clip = Clip(id: "synthetic-paste", kind: "Text", title: marker, text: marker,
                        source: "Test", copiedAt: Date(), pinned: false)
        bridge.paste(clip)
        let stagedCount = board.changeCount
        RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.8))
        let pasted = (try? String(contentsOf: output, encoding: .utf8)) == marker
        if board.changeCount == stagedCount && board.string(forType: .string) == marker {
            board.clearContents()
            precondition(saved.isEmpty || board.writeObjects(saved), "Clipboard restoration failed")
        } else {
            fatalError("Clipboard changed during test; newer clipboard preserved")
        }
        precondition(pasted, "Actual clipboard paste did not reach the synthetic native editor")
        print("PASS: production clipboard paste reaches the intended native editor; original clipboard restored")
    }
}
