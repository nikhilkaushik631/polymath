// Video-only QR camera helper. No files, audio, network or background capture.
import AVFoundation
import CoreImage
import Foundation
import ImageIO
import UniformTypeIdentifiers
import Darwin

let arguments = Array(CommandLine.arguments.dropFirst())
guard arguments == ["--self-test"] || arguments == ["--camera-stream"] ||
        (arguments.count == 3 && arguments[0] == "--camera-stream" && arguments[1] == "--device") else {
    exit(2)
}
signal(SIGPIPE, SIG_IGN)
let outputLock = NSLock()

@Sendable func packet(_ kind: UInt8, _ payload: Data) {
    guard !payload.isEmpty, payload.count <= (kind == 70 ? 4 * 1024 * 1024 : 64 * 1024) else { return }
    var length = UInt32(payload.count).bigEndian
    var output = Data([kind])
    withUnsafeBytes(of: &length) { output.append(contentsOf: $0) }
    output.append(payload)
    outputLock.lock()
    defer { outputLock.unlock() }
    do { try FileHandle.standardOutput.write(contentsOf: output) } catch { exit(0) }
}

@Sendable func message(_ type: String, _ text: String) {
    if let json = try? JSONSerialization.data(withJSONObject: ["type": type, "message": text]) { packet(74, json) }
}

func jpeg(_ image: CGImage) -> Data? {
    let data = NSMutableData()
    guard let destination = CGImageDestinationCreateWithData(data, UTType.jpeg.identifier as CFString, 1, nil) else { return nil }
    CGImageDestinationAddImage(destination, image, [kCGImageDestinationLossyCompressionQuality: 0.85] as CFDictionary)
    guard CGImageDestinationFinalize(destination) else { return nil }
    return data as Data
}

// Parent EOF stops this helper even if the application exits unexpectedly.
DispatchQueue.global().async {
    _ = readLine()
    exit(0)
}

// The synthetic path does not enumerate devices or request camera permission.
if arguments == ["--self-test"] {
    let context = CIContext()
    let white = CIImage(color: CIColor(red: 1, green: 1, blue: 1)).cropped(to: CGRect(x: 0, y: 0, width: 320, height: 240))
    message("status", "Synthetic camera frame")
    if let image = context.createCGImage(white, from: white.extent), let data = jpeg(image) { packet(70, data) }
    dispatchMain()
}

final class Capture: NSObject, AVCaptureVideoDataOutputSampleBufferDelegate {
    let session = AVCaptureSession()
    let queue = DispatchQueue(label: "local.polymath.qr-camera")
    let context = CIContext(options: [.cacheIntermediates: false])
    var lastFrame = 0.0
    var lastDeliveredFrame = 0.0
    var watchdog: DispatchSourceTimer?

    func start(deviceID: String?) {
        let types: [AVCaptureDevice.DeviceType]
        if #available(macOS 14.0, *) { types = [.builtInWideAngleCamera, .external] }
        else { types = [.builtInWideAngleCamera, .externalUnknown] }
        let devices = AVCaptureDevice.DiscoverySession(deviceTypes: types, mediaType: .video, position: .unspecified).devices
        if let json = try? JSONSerialization.data(withJSONObject: ["type": "devices", "devices": devices.map { ["id": $0.uniqueID, "name": $0.localizedName] }] as [String: Any]) { packet(74, json) }
        let device: AVCaptureDevice?
        if let id = deviceID { device = devices.first { $0.uniqueID == id } }
        else { device = AVCaptureDevice.default(for: .video) ?? devices.first }
        guard let device = device else { message("error", "No camera is available. Open or paste an image instead."); exit(1) }
        do {
            let input = try AVCaptureDeviceInput(device: device)
            let output = AVCaptureVideoDataOutput()
            output.alwaysDiscardsLateVideoFrames = true
            output.videoSettings = [kCVPixelBufferPixelFormatTypeKey as String: kCVPixelFormatType_32BGRA]
            output.setSampleBufferDelegate(self, queue: queue)
            session.beginConfiguration()
            if session.canSetSessionPreset(.hd1280x720) { session.sessionPreset = .hd1280x720 }
            else if session.canSetSessionPreset(.medium) { session.sessionPreset = .medium }
            guard session.canAddInput(input), session.canAddOutput(output) else {
                session.commitConfiguration()
                message("error", "This camera cannot provide video frames.")
                exit(1)
            }
            session.addInput(input)
            session.addOutput(output)
            session.commitConfiguration()
            NotificationCenter.default.addObserver(forName: AVCaptureSession.runtimeErrorNotification, object: session, queue: nil) { _ in
                message("error", "Camera capture stopped. Open an image or try starting the camera again.")
                exit(1)
            }
            for notification in [AVCaptureSession.wasInterruptedNotification, AVCaptureSession.didStopRunningNotification] {
                NotificationCenter.default.addObserver(forName: notification, object: session, queue: nil) { _ in
                    message("error", "Camera capture was interrupted. Open an image or start the camera again.")
                    exit(1)
                }
            }
            lastFrame = ProcessInfo.processInfo.systemUptime
            lastDeliveredFrame = lastFrame
            session.startRunning()
            guard session.isRunning else { message("error", "Could not start the camera."); exit(1) }
            let timer = DispatchSource.makeTimerSource(queue: queue)
            timer.schedule(deadline: .now() + 5, repeating: 5)
            timer.setEventHandler { [weak self] in
                guard let self = self else { return }
                if ProcessInfo.processInfo.systemUptime - self.lastDeliveredFrame > 15 {
                    message("error", "No camera frames arrived. Check the camera connection and try again.")
                    exit(1)
                }
            }
            watchdog = timer
            timer.resume()
            message("status", "Camera active — point it at a QR code")
        } catch {
            message("error", "Could not open camera: \(error.localizedDescription)")
            exit(1)
        }
    }

    func captureOutput(_ output: AVCaptureOutput, didOutput sample: CMSampleBuffer, from connection: AVCaptureConnection) {
        let now = ProcessInfo.processInfo.systemUptime
        guard now - lastFrame >= 0.2, let buffer = CMSampleBufferGetImageBuffer(sample) else { return }
        lastFrame = now
        autoreleasepool {
            var image = CIImage(cvPixelBuffer: buffer)
            let scale = min(1.0, min(1280 / image.extent.width, 720 / image.extent.height))
            if scale < 1 { image = image.transformed(by: CGAffineTransform(scaleX: scale, y: scale)) }
            if let cgImage = context.createCGImage(image, from: image.extent), let data = jpeg(cgImage), data.count <= 4 * 1024 * 1024 {
                packet(70, data)
                lastDeliveredFrame = ProcessInfo.processInfo.systemUptime
            }
        }
    }
}

let capture = Capture()
message("status", "Waiting for camera permission")
AVCaptureDevice.requestAccess(for: .video) { allowed in
    guard allowed else {
        message("error", "Camera permission was denied. Open an image, or allow Polymath camera access in macOS Privacy & Security.")
        exit(1)
    }
    capture.queue.async { capture.start(deviceID: arguments.count == 3 ? arguments[2] : nil) }
}
dispatchMain()
