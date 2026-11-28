import AppKit
import Carbon

// Target only the explicitly owned test process, never Launch Services' choice
// of another running application with the same bundle identifier.
guard CommandLine.arguments.count == 3,
      let pid = Int32(CommandLine.arguments[1]), pid > 1,
      NSRunningApplication(processIdentifier: pid) != nil else {
    fputs("Usage: send_open_event PID FILE|--reopen|--quit\n", stderr)
    exit(2)
}
let operation = CommandLine.arguments[2]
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
