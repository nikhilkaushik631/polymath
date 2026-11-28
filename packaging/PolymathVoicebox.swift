// Keep the packaged speech runtime tied to its owner, including cold startup.
import Darwin
import Dispatch
import Foundation

let arguments = Array(CommandLine.arguments.dropFirst())
var owner: pid_t?
if let index = arguments.firstIndex(of: "--parent-pid") {
    guard index + 1 < arguments.count,
          let value = Int32(arguments[index + 1]), value > 1 else { exit(2) }
    owner = value
}
func alive(_ pid: pid_t) -> Bool {
    kill(pid, 0) == 0 || errno == EPERM
}
if let owner, !alive(owner) { exit(0) }

let stopped = DispatchSemaphore(value: 0)
signal(SIGTERM, SIG_IGN)
signal(SIGINT, SIG_IGN)
let termination = DispatchSource.makeSignalSource(signal: SIGTERM, queue: .global())
let interruption = DispatchSource.makeSignalSource(signal: SIGINT, queue: .global())
termination.setEventHandler { stopped.signal() }
interruption.setEventHandler { stopped.signal() }
termination.resume()
interruption.resume()

let runtime = URL(fileURLWithPath: CommandLine.arguments[0])
    .deletingLastPathComponent().appendingPathComponent("PolymathVoiceboxRuntime").path
var attributes: posix_spawnattr_t?
guard posix_spawnattr_init(&attributes) == 0 else { exit(1) }
defer { posix_spawnattr_destroy(&attributes) }
var defaults = sigset_t()
sigemptyset(&defaults)
sigaddset(&defaults, SIGTERM)
sigaddset(&defaults, SIGINT)
guard posix_spawnattr_setflags(&attributes, Int16(POSIX_SPAWN_SETPGROUP | POSIX_SPAWN_SETSIGDEF)) == 0,
      posix_spawnattr_setpgroup(&attributes, 0) == 0,
      posix_spawnattr_setsigdefault(&attributes, &defaults) == 0 else { exit(1) }
var argv = ([runtime] + arguments).map { strdup($0) } + [nil]
defer { for pointer in argv { free(pointer) } }
var envp = ProcessInfo.processInfo.environment.map { strdup($0.key + "=" + $0.value) } + [nil]
defer { for pointer in envp { free(pointer) } }
var child: pid_t = 0
let result = posix_spawn(&child, runtime, nil, &attributes, &argv, &envp)
guard result == 0 else {
    fputs("Could not start the local voice runtime (\(result)).\n", stderr)
    exit(1)
}
// The parent allows six seconds for shutdown. Observe the local listener closing
// so a slow Python/model teardown cannot outlive that deadline and orphan children.
let port: UInt16? = arguments.firstIndex(of: "--port").flatMap {
    $0 + 1 < arguments.count ? UInt16(arguments[$0 + 1]) : nil
}
func listening(_ port: UInt16) -> Bool {
    let socketFD = socket(AF_INET, SOCK_STREAM, 0)
    guard socketFD >= 0 else { return true }
    defer { close(socketFD) }
    var address = sockaddr_in()
    address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = port.bigEndian
    address.sin_addr.s_addr = inet_addr("127.0.0.1")
    return withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            connect(socketFD, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) == 0
        }
    }
}
var hadListener = false
var listenerFailures = 0
var status: Int32 = 0
while true {
    let waited = waitpid(child, &status, WNOHANG)
    if waited == child {
        exit((status & 0x7f) == 0 ? (status >> 8) & 0xff : 128 + (status & 0x7f))
    }
    if waited < 0 && errno != EINTR { exit(1) }
    if let port, port > 0 {
        if listening(port) { hadListener = true; listenerFailures = 0 }
        else if hadListener { listenerFailures += 1 }
    }
    if (owner.map { !alive($0) } ?? false) || listenerFailures >= 2
        || stopped.wait(timeout: .now()) == .success {
        // Only this runtime's explicitly created process group is signalled.
        kill(-child, SIGTERM)
        let deadline = Date().addingTimeInterval(2)
        while Date() < deadline && (kill(-child, 0) == 0 || errno == EPERM) {
            usleep(100_000)
        }
        if kill(-child, 0) == 0 || errno == EPERM { kill(-child, SIGKILL) }
        while waitpid(child, &status, 0) < 0 && errno == EINTR {}
        exit(0)
    }
    usleep(200_000)
}
