import AppKit
import AVFoundation
import SwiftUI

private final class ReadingDisplay: ObservableObject {
    @Published var phase = "idle"
    @Published var voice = "Read aloud"
    @Published var message = "Preparing voice"
    @Published var levels: [Float] = []
    @Published var duration: Double = 0
    @Published var reduceMotion = false
    var started = Date()
    var audioPath: String?
    var revision = 0
}

private struct SpeechScope: View {
    @ObservedObject var display: ReadingDisplay
    @Environment(\.accessibilityReduceMotion) private var systemReduceMotion

    var body: some View {
        let still = display.reduceMotion || systemReduceMotion
        TimelineView(.animation(minimumInterval: still ? 1 : 1 / 24,
                                paused: display.phase == "idle" || display.phase == "error")) { tick in
            let elapsed = max(0, tick.date.timeIntervalSince(display.started))
            Canvas { context, size in
                let middle = size.height / 2
                var grid = Path()
                for fraction in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    let x = size.width * fraction
                    grid.move(to: CGPoint(x: x, y: 0)); grid.addLine(to: CGPoint(x: x, y: size.height))
                }
                grid.move(to: CGPoint(x: 0, y: middle)); grid.addLine(to: CGPoint(x: size.width, y: middle))
                context.stroke(grid, with: .color(ClipStyle.accent.opacity(0.13)), lineWidth: 0.5)
                let count = 64
                let spacing = size.width / Double(count)
                for bar in 0..<count {
                    var amplitude: Double = 0.05
                    var opacity = 0.8
                    if display.phase == "preparing" {
                        // Loading motion is distinct from the measured speech waveform.
                        let phase = still ? 0 : elapsed * 2.4
                        amplitude = 0.10 + 0.14 * (1 + sin(Double(bar) * 0.20 - phase))
                        opacity = 0.3 + 0.45 * pow((1 + sin(Double(bar) * 0.12 - phase)) / 2, 3)
                    } else if !display.levels.isEmpty, display.duration > 0 {
                        let time = still
                            ? Double(bar) / Double(count) * display.duration
                            : max(0, elapsed - 2.25) + Double(bar) / Double(count) * 3
                        let index = min(display.levels.count - 1,
                                        max(0, Int(time / display.duration * Double(display.levels.count))))
                        amplitude = min(1, sqrt(Double(display.levels[index])) * 2.6)
                        opacity = time > elapsed ? 0.22 : 0.95
                    }
                    let height = max(2, amplitude * (size.height - 5))
                    let rect = CGRect(x: Double(bar) * spacing, y: middle - height / 2,
                                      width: max(1, spacing - 2), height: height)
                    context.fill(Path(roundedRect: rect, cornerRadius: 1.2),
                                 with: .color(ClipStyle.accent.opacity(opacity)))
                }
            }
            .overlay(alignment: .bottomLeading) {
                HStack {
                    Text(display.phase == "preparing" ? "Preparing voice" : display.phase == "error" ? "Needs attention" : "Reading aloud")
                    Spacer()
                    Text(time(elapsed) + (display.duration > 0 ? " / " + time(display.duration) : ""))
                        .monospacedDigit()
                }
                .font(.system(size: 11, weight: .medium))
                .foregroundColor(ClipStyle.muted)
                .offset(y: 21)
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(display.phase == "preparing" ? "Preparing the selected voice" : "Speech waveform")
    }

    private func time(_ seconds: Double) -> String {
        let value = Int(max(0, display.duration > 0 ? min(seconds, display.duration) : seconds))
        return String(format: "%d:%02d", value / 60, value % 60)
    }
}

private struct ReadingPanelView: View {
    @ObservedObject var display: ReadingDisplay
    let stop: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 9) {
                Image(systemName: "waveform").font(.system(size: 15, weight: .medium))
                    .foregroundColor(ClipStyle.accent)
                VStack(alignment: .leading, spacing: 3) {
                    Text("Read aloud").font(.system(size: 13, weight: .semibold))
                    Text(display.voice).font(.system(size: 11.5))
                        .foregroundColor(ClipStyle.muted).lineLimit(1).truncationMode(.tail)
                }
                Spacer(minLength: 8)
                Button(action: stop) {
                    HStack(spacing: 6) {
                        Image(systemName: display.phase == "error" ? "xmark" : "stop.fill")
                            .font(.system(size: 9, weight: .semibold))
                        Text(display.phase == "error" ? "Close" : "Stop")
                            .font(.system(size: 12, weight: .semibold))
                    }
                    .frame(width: 76, height: 44)
                    .background(ClipStyle.accent.opacity(0.12), in: RoundedRectangle(cornerRadius: 9))
                    .overlay(RoundedRectangle(cornerRadius: 9).stroke(ClipStyle.accent.opacity(0.3)))
                }
                .buttonStyle(.plain)
                .help("Stop reading aloud")
                .accessibilityLabel(display.phase == "error" ? "Close read aloud" : "Stop reading aloud")
            }
            SpeechScope(display: display).frame(height: 43).padding(.bottom, 19)
            if display.phase == "error" {
                Text(display.message).font(.system(size: 11.5)).foregroundColor(ClipStyle.text)
                    .lineLimit(2).help(display.message)
            }
        }
        .foregroundColor(ClipStyle.text)
        .padding(16)
        .frame(width: 360)
        .background(ClipStyle.background, in: RoundedRectangle(cornerRadius: 16))
        .overlay(RoundedRectangle(cornerRadius: 16).stroke(ClipStyle.border, lineWidth: 1))
        .preferredColorScheme(.dark)
    }
}

final class ReadAloudHUD {
    private let display = ReadingDisplay()
    private var panel: NSPanel?
    private var stop: () -> Void

    init(stop: @escaping () -> Void) { self.stop = stop }

    func update(_ payload: [String: Any]) {
        let phase = payload["phase"] as? String ?? "idle"
        if phase == "idle" { hide(); return }
        let path = payload["audioPath"] as? String
        let changed = display.phase != phase || display.audioPath != path
        display.phase = phase
        display.voice = payload["voice"] as? String ?? "Selected voice"
        display.message = payload["message"] as? String ?? ""
        display.reduceMotion = payload["reduceMotion"] as? Bool ?? false
        if changed {
            display.started = Date(); display.levels = []; display.duration = 0
            display.audioPath = path; display.revision += 1
            if let path { loadWaveform(path, revision: display.revision) }
        }
        if panel == nil {
            let panel = NSPanel(contentRect: NSRect(x: 0, y: 0, width: 360, height: 152),
                                styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
            panel.title = "Polymath Read Aloud"
            panel.level = .floating
            panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
            panel.isOpaque = false; panel.backgroundColor = .clear; panel.hasShadow = true
            panel.hidesOnDeactivate = false
            panel.contentView = NSHostingView(rootView: ReadingPanelView(display: display) { [weak self] in
                self?.stop(); self?.hide()
            })
            self.panel = panel
        }
        if let panel {
            let height: CGFloat = phase == "error" ? 194 : 152
            if panel.frame.height != height {
                let bottom = panel.frame.minY
                panel.setContentSize(NSSize(width: 360, height: height))
                panel.setFrameOrigin(NSPoint(x: panel.frame.minX, y: bottom))
            }
        }
        if let panel, !panel.isVisible {
            let screen = NSScreen.screens.first { $0.frame.contains(NSEvent.mouseLocation) } ?? NSScreen.main
            if let frame = screen?.visibleFrame {
                panel.setFrameOrigin(NSPoint(x: frame.maxX - panel.frame.width - 22, y: frame.minY + 22))
            }
            panel.orderFrontRegardless()
        }
    }

    func hide() {
        display.phase = "idle"; display.revision += 1
        display.levels = []; display.audioPath = nil; display.duration = 0
        panel?.orderOut(nil)
    }

    private func loadWaveform(_ path: String, revision: Int) {
        DispatchQueue.global(qos: .utility).async { [weak self] in
            guard let file = try? AVAudioFile(forReading: URL(fileURLWithPath: path),
                                             commonFormat: .pcmFormatFloat32, interleaved: false),
                  file.length > 0, file.processingFormat.sampleRate > 0,
                  let buffer = AVAudioPCMBuffer(pcmFormat: file.processingFormat, frameCapacity: 8192) else { return }
            let bins = 1024
            var energy = [Double](repeating: 0, count: bins)
            var counts = [Int](repeating: 0, count: bins)
            let duration = Double(file.length) / file.processingFormat.sampleRate
            while file.framePosition < file.length {
                let offset = file.framePosition
                do { try file.read(into: buffer) } catch { return }
                guard buffer.frameLength > 0, let samples = buffer.floatChannelData?[0] else { break }
                for index in 0..<Int(buffer.frameLength) {
                    let bucket = min(bins - 1, Int((offset + Int64(index)) * Int64(bins) / file.length))
                    energy[bucket] += Double(samples[index] * samples[index]); counts[bucket] += 1
                }
            }
            let values = energy.indices.map { Float(sqrt(energy[$0] / Double(max(1, counts[$0])))) }
            DispatchQueue.main.async {
                guard let self, self.display.revision == revision, self.display.audioPath == path else { return }
                self.display.levels = values; self.display.duration = duration
            }
        }
    }
}
