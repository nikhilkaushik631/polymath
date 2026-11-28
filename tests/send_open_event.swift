import AppKit
import Carbon

guard CommandLine.arguments.count == 3,
      let pid = Int32(CommandLine.arguments[1]) else {
    fputs("Usage: send_open_event PID FILE\n", stderr)
    exit(2)
}
let url = URL(fileURLWithPath: CommandLine.arguments[2])
let target = NSAppleEventDescriptor(processIdentifier: pid)
let event = NSAppleEventDescriptor(eventClass: AEEventClass(kCoreEventClass),
                                   eventID: AEEventID(kAEOpenDocuments),
                                   targetDescriptor: target,
                                   returnID: AEReturnID(kAutoGenerateReturnID),
                                   transactionID: AETransactionID(kAnyTransactionID))
let files = NSAppleEventDescriptor.list()
files.insert(NSAppleEventDescriptor(fileURL: url), at: 1)
event.setParam(files, forKeyword: AEKeyword(keyDirectObject))
do {
    _ = try event.sendEvent(options: .noReply, timeout: 5)
} catch {
    fputs("Document-open Apple event failed: \(error)\n", stderr)
    exit(1)
}
