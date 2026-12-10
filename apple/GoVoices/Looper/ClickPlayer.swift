import AVFoundation

/// The looper's click, on the Mac: each beat the core asks for, played at
/// its time on the host clock (the one the loop notes are sent on), a
/// higher tick on a bar's first.
final class ClickPlayer: @unchecked Sendable {
    static let shared = ClickPlayer()

    private let engine = AVAudioEngine()
    private let player = AVAudioPlayerNode()
    private let lock = NSLock()
    private var buffers: (beat: AVAudioPCMBuffer, bar: AVAudioPCMBuffer)?

    /// Plays a click at `micros` on the host clock: at once, if that's
    /// already past.
    func play(atMicros micros: UInt64, accent: Bool) {
        lock.lock()
        defer { lock.unlock() }
        guard let buffers = start() else { return }
        let when = AVAudioTime(hostTime: MidiShell.hostTime(micros))
        player.scheduleBuffer(accent ? buffers.bar : buffers.beat, at: when)
    }

    /// Drops the clicks scheduled and still to come: the clock stopped, or
    /// the click switched off.
    func drop() {
        lock.lock()
        defer { lock.unlock() }
        guard buffers != nil else { return }
        player.stop()
        if engine.isRunning { player.play() }
    }

    /// The engine running and the two ticks made: the first time, and
    /// again at the output's rate if it's stopped since (the output
    /// changed, say).
    private func start() -> (beat: AVAudioPCMBuffer, bar: AVAudioPCMBuffer)? {
        if let buffers, engine.isRunning { return buffers }
        let rate = engine.outputNode.outputFormat(forBus: 0).sampleRate
        guard rate > 0, let format = AVAudioFormat(standardFormatWithSampleRate: rate, channels: 1),
              let beat = Self.tick(hz: 1_000, level: 0.35, format: format),
              let bar = Self.tick(hz: 1_600, level: 0.5, format: format)
        else { return nil }
        if player.engine == nil { engine.attach(player) }
        engine.connect(player, to: engine.mainMixerNode, format: format)
        do {
            try engine.start()
        } catch {
            return nil
        }
        player.play()
        buffers = (beat, bar)
        return buffers
    }

    /// A short sine tick, fading fast: 30 ms.
    private static func tick(hz: Double, level: Float, format: AVAudioFormat) -> AVAudioPCMBuffer? {
        let frames = AVAudioFrameCount(format.sampleRate * 0.03)
        guard let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: frames),
              let samples = buffer.floatChannelData?[0]
        else { return nil }
        buffer.frameLength = frames
        for frame in 0..<Int(frames) {
            let t = Double(frame) / format.sampleRate
            samples[frame] = level * Float(sin(2 * .pi * hz * t) * exp(-t * 150))
        }
        return buffer
    }
}
