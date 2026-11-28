// On-demand native speech: bounded streaming playback and owned runtime cleanup.
import Foundation
import AVFoundation
import Darwin

final class Speech: NSObject, URLSessionDataDelegate {
    let runtime = Process()
    let engine = AVAudioEngine()
    let player = AVAudioPlayerNode()
    let pace = AVAudioUnitTimePitch()
    let finished = DispatchSemaphore(value: 0)
    let slots = DispatchSemaphore(value: 20) // At most two seconds of queued PCM.
    let lock = NSLock()
    let state: URL
    let owner: pid_t
    var session: URLSession?
    var task: URLSessionDataTask?
    var stopped = false
    var networkEnded = false
    var pending = 0
    var result: Int32 = 0
    var bytes = Data()
    var headerRead = false
    var playing = false
    var watchdog: DispatchSourceTimer?
    var signals: [DispatchSourceSignal] = []
    let format = AVAudioFormat(standardFormatWithSampleRate: 24000, channels: 1)!

    init(state: URL, owner: pid_t, rate: Float) {
        self.state = state; self.owner = owner
        super.init()
        engine.attach(player); engine.attach(pace)
        engine.connect(player, to: pace, format: format)
        engine.connect(pace, to: engine.mainMixerNode, format: format)
        pace.rate = min(1.3, max(0.6, rate)); pace.pitch = 0
    }
    func isStopped() -> Bool {
        lock.lock(); defer { lock.unlock() }; return stopped
    }
    func report(_ phase: String, _ message: String = "") {
        let value: [String: Any] = ["phase": phase, "message": message]
        if let data = try? JSONSerialization.data(withJSONObject: value) {
            try? data.write(to: state, options: .atomic)
            chmod(state.path, 0o600)
        }
    }
    func finish(_ error: String? = nil) {
        lock.lock()
        if stopped { lock.unlock(); return }
        stopped = true; result = error == nil ? 0 : 1
        lock.unlock()
        task?.cancel(); session?.invalidateAndCancel()
        player.stop(); engine.stop()
        if runtime.isRunning {
            runtime.terminate()
            let deadline = Date().addingTimeInterval(1)
            while runtime.isRunning && Date() < deadline { usleep(10_000) }
            if runtime.isRunning { kill(runtime.processIdentifier, SIGKILL) }
            runtime.waitUntilExit()
        }
        report(error == nil ? "finished" : "error", error ?? "")
        finished.signal()
    }
    func start(text: String, voice: String, binary: String) throws {
        report("preparing")
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        guard fd >= 0 else { throw failure("Could not allocate the local speech port.") }
        var address = sockaddr_in()
        address.sin_len = UInt8(MemoryLayout<sockaddr_in>.size)
        address.sin_family = sa_family_t(AF_INET)
        address.sin_addr.s_addr = inet_addr("127.0.0.1")
        let bound = withUnsafePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        var length = socklen_t(MemoryLayout<sockaddr_in>.size)
        let named = withUnsafeMutablePointer(to: &address) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { getsockname(fd, $0, &length) }
        }
        close(fd)
        guard bound == 0, named == 0 else { throw failure("Could not allocate the local speech port.") }
        let port = UInt16(bigEndian: address.sin_port)
        runtime.executableURL = URL(fileURLWithPath: binary)
        runtime.arguments = ["serve", "--host", "127.0.0.1", "--port", String(port),
                             "--language", "english_18m_2026-10", "--default-voice", voice]
        runtime.standardOutput = FileHandle.nullDevice
        runtime.standardError = FileHandle.standardError
        for number in [SIGTERM, SIGINT] {
            signal(number, SIG_IGN)
            let source = DispatchSource.makeSignalSource(signal: number, queue: .global())
            source.setEventHandler { self.finish() }; source.resume(); signals.append(source)
        }
        // Serialize launch with cancellation so Stop cannot leave a newly spawned child.
        lock.lock()
        if stopped { lock.unlock(); return }
        do { try runtime.run(); lock.unlock() }
        catch { lock.unlock(); throw error }
        let timer = DispatchSource.makeTimerSource(queue: .global())
        timer.schedule(deadline: .now(), repeating: .milliseconds(100))
        timer.setEventHandler {
            if kill(self.owner, 0) != 0 && errno != EPERM { self.finish() }
            else if !self.runtime.isRunning && !self.isStopped() {
                self.finish("The fast voice engine stopped unexpectedly.")
            }
        }
        timer.resume(); watchdog = timer
        let configuration = URLSessionConfiguration.ephemeral
        configuration.timeoutIntervalForRequest = 30
        configuration.timeoutIntervalForResource = 3600
        let queue = OperationQueue(); queue.maxConcurrentOperationCount = 1
        session = URLSession(configuration: configuration, delegate: self, delegateQueue: queue)
        DispatchQueue.global().async {
            let deadline = Date().addingTimeInterval(30)
            let healthSession = URLSession(configuration: .ephemeral)
            defer { healthSession.invalidateAndCancel() }
            while !self.isStopped() && Date() < deadline {
                let ready = DispatchSemaphore(value: 0)
                var ok = false
                let health = healthSession.dataTask(with: URL(string: "http://127.0.0.1:\(port)/health")!) { _, response, _ in
                    ok = (response as? HTTPURLResponse)?.statusCode == 200; ready.signal()
                }
                health.resume()
                if ready.wait(timeout: .now() + 0.3) == .success && ok { break }
                health.cancel(); usleep(20_000)
            }
            if self.isStopped() { return }
            if Date() >= deadline { self.finish("Fast voice setup timed out. Check the local model files."); return }
            var request = URLRequest(url: URL(string: "http://127.0.0.1:\(port)/tts")!)
            request.httpMethod = "POST"
            request.setValue("application/x-www-form-urlencoded", forHTTPHeaderField: "Content-Type")
            var form = URLComponents(); form.queryItems = [URLQueryItem(name: "text", value: text)]
            request.httpBody = form.percentEncodedQuery?.replacingOccurrences(of: "+", with: "%2B").data(using: .utf8)
            self.task = self.session?.dataTask(with: request); self.task?.resume()
        }
    }
    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask,
                    didReceive response: URLResponse,
                    completionHandler: @escaping (URLSession.ResponseDisposition) -> Void) {
        guard (response as? HTTPURLResponse)?.statusCode == 200 else {
            completionHandler(.cancel); finish("The fast voice could not generate this passage."); return
        }
        completionHandler(.allow)
    }
    func urlSession(_ session: URLSession, dataTask: URLSessionDataTask, didReceive data: Data) {
        if isStopped() { return }
        bytes.append(data)
        if !headerRead {
            if bytes.count < 44 { return }
            let h = [UInt8](bytes.prefix(44))
            guard String(bytes: h[0..<4], encoding: .ascii) == "RIFF",
                  String(bytes: h[8..<12], encoding: .ascii) == "WAVE",
                  String(bytes: h[36..<40], encoding: .ascii) == "data",
                  h[20] == 1, h[21] == 0, h[22] == 1, h[23] == 0,
                  Array(h[24..<28]) == [192, 93, 0, 0], h[34] == 16, h[35] == 0 else {
                finish("The fast voice returned an unsupported audio format."); return
            }
            bytes.removeFirst(44); headerRead = true
        }
        while bytes.count >= 2 && !isStopped() {
            while slots.wait(timeout: .now() + 0.1) != .success { if isStopped() { return } }
            if isStopped() { return }
            let count = min(bytes.count / 2, 2400)
            guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(count)),
                  let samples = buffer.floatChannelData?[0] else {
                finish("Could not allocate speech playback."); return
            }
            let raw = [UInt8](bytes.prefix(count * 2)); bytes.removeFirst(count * 2)
            for i in 0..<count {
                let sample = Int16(bitPattern: UInt16(raw[i * 2]) | UInt16(raw[i * 2 + 1]) << 8)
                samples[i] = min(0.98, max(-0.98, Float(sample) / 32768 * 4))
            }
            buffer.frameLength = AVAudioFrameCount(count)
            lock.lock(); pending += 1; lock.unlock()
            player.scheduleBuffer(buffer, completionCallbackType: .dataPlayedBack) { _ in
                self.slots.signal()
                self.lock.lock(); self.pending -= 1
                let end = self.networkEnded && self.pending == 0
                self.lock.unlock()
                if end { DispatchQueue.global().async { self.finish() } }
            }
            if !playing {
                do { try engine.start(); player.play(); playing = true; report("speaking") }
                catch { finish("Could not open the audio output: \(error.localizedDescription)") }
            }
        }
    }
    func urlSession(_ session: URLSession, task: URLSessionTask, didCompleteWithError error: Error?) {
        if isStopped() { return }
        if let error { finish("Speech streaming failed: \(error.localizedDescription)"); return }
        lock.lock(); networkEnded = true; let drained = pending == 0; lock.unlock()
        if !playing { finish("The fast voice produced no audio.") }
        else if drained { finish() }
    }
}
func failure(_ message: String) -> NSError { NSError(domain: "PolymathSpeech", code: 1, userInfo: [NSLocalizedDescriptionKey: message]) }
let args = Array(CommandLine.arguments.dropFirst())
func value(_ key: String) -> String? { args.firstIndex(of: key).flatMap { $0 + 1 < args.count ? args[$0 + 1] : nil } }
guard let textPath = value("--text"), let voice = value("--voice"), let state = value("--state"),
      let ownerText = value("--parent-pid"), let owner = Int32(ownerText), owner > 1 else { exit(2) }
let speech = Speech(state: URL(fileURLWithPath: state), owner: owner, rate: Float(value("--rate") ?? "0.85") ?? 0.85)
do {
    let text = try String(contentsOfFile: textPath, encoding: .utf8)
    guard !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, text.count <= 50_000 else {
        throw failure("Select a passage of up to 50,000 characters for the fast voice.")
    }
    let binary = URL(fileURLWithPath: CommandLine.arguments[0]).deletingLastPathComponent().appendingPathComponent("PolymathPocketRuntime").path
    try speech.start(text: text, voice: voice, binary: binary)
    speech.finished.wait()
    exit(speech.result)
} catch {
    speech.finish(error.localizedDescription); exit(1)
}
