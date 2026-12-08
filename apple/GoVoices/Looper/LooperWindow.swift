import App
import SwiftUI

#if os(macOS)
/// The looper: a P-6 on USB records its granular notes, and each track
/// plays them back on its GO:KEYS part. Drawn as the part lanes are: a
/// silver lane a track, the selected one lit.
///
/// The core redraws once a bar at most; between, the beat dots and each
/// lane's line count on by themselves from the bar's `ClockView`, in a
/// timeline of their own, so nothing else redraws as the music plays.
struct LooperWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "looper"

    private var looper: LooperView { view.looper }

    var body: some View {
        VStack(spacing: 0) {
            LooperHeader(looper: looper, send: send)
                .equatable()
                .padding(GoKeys.page)
                .background(GoKeys.panel)
            VStack(spacing: GoKeys.gap) {
                ForEach(Array(looper.tracks.enumerated()), id: \.offset) { index, track in
                    let part = UInt8(index)
                    TrackLane(
                        part: part,
                        track: track,
                        zone: view.layout.zones.first { $0.part == part },
                        selected: looper.selected == part,
                        clock: looper.clock,
                        send: send
                    )
                    .equatable()
                }
                Spacer(minLength: 0)
            }
            .padding(GoKeys.page)
        }
        .frame(minWidth: 640, minHeight: 420)
        .background(GoKeys.background)
        // Esc: no track, the P-6's notes no longer played.
        .onExitCommand { send(.loop(.select(nil))) }
    }
}

/// The P-6: its state and the beat, its granular sound, and the delay.
private struct LooperHeader: View, Equatable {
    let looper: LooperView
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool { a.looper == b.looper }

    var body: some View {
        HStack(spacing: GoKeys.gap * 2) {
            Text("P-6").goKeys(.title)
            Text(transport).goKeys(.readout, color: GoKeys.dim)
            if let clock = looper.clock {
                BeatDots(clock: clock)
            }
            Spacer()
            Button { send(.loop(.setGranular(!looper.granular))) } label: {
                Text(caps: "Granular").font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
            }
            .buttonStyle(FlatButtonStyle(on: looper.granular, compact: true))
            .disabled(!looper.connected)
            .help(tip(
                looper.granular ? "The P-6's granular sound is on." : "The P-6's granular sound is off: its notes still play the tracks.",
                "Click to switch it \(looper.granular ? "off" : "on"). Selecting a track switches it off."
            ))
            Stepper(
                onIncrement: { send(.loop(.setDelay(looper.delayMs &+ 1))) },
                onDecrement: { send(.loop(.setDelay(looper.delayMs > 0 ? looper.delayMs - 1 : 0))) }
            ) {
                Text("Delay \(looper.delayMs) ms").goKeys(.readout, color: GoKeys.dim)
            }
            .fixedSize()
            .help(tip("How early loop notes go, for the Bluetooth delay.", "Raise it if loops lag the P-6, lower it if they rush."))
        }
    }

    private var transport: String {
        guard looper.connected else { return "Not connected" }
        return looper.playing ? "Playing · \(looper.bpm) BPM" : "Stopped · \(looper.bpm) BPM"
    }
}

extension ClockView {
    /// Where the P-6 is now, in ticks since Start, counted on from the
    /// bar's first tick at its tempo then.
    var ticksNow: Double {
        let since = Double(Int64(bitPattern: MidiShell.nowMicros() &- atUs))
        return Double(position) + max(since, 0) / Double(max(tickUs, 1))
    }
}

/// The bar's four beats, the one the P-6 is on lit.
private struct BeatDots: View {
    let clock: ClockView

    var body: some View {
        TimelineView(.animation) { _ in
            let beat = Int(clock.ticksNow / 24) % 4
            HStack(spacing: GoKeys.tight) {
                ForEach(0..<4, id: \.self) { index in
                    Circle()
                        .fill(index == beat ? GoKeys.text : GoKeys.faint)
                        .frame(width: GoKeys.s(6), height: GoKeys.s(6))
                }
            }
        }
        .accessibilityHidden(true)
    }
}

/// A track, on its part's lane: the part's number, sound and category,
/// what it's doing, then its length, Record, Mute and Clear. A line along
/// its foot goes round with the loop. Clicking it selects it.
private struct TrackLane: View, Equatable {
    let part: UInt8
    let track: TrackView
    let zone: ZoneView?
    let selected: Bool
    let clock: ClockView?
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool {
        a.part == b.part && a.track == b.track && a.zone?.sound == b.zone?.sound
            && a.zone?.category == b.zone?.category && a.selected == b.selected
            && (a.track.from == nil || a.clock == b.clock)
    }

    private var pad: Pad { selected ? GoKeys.look.lit : .silver }

    var body: some View {
        ZStack(alignment: .bottom) {
            PadFill(pad: pad)
                .onTapGesture { send(.loop(.select(selected ? nil : part))) }
                .help(tip(
                    selected ? "The P-6 plays part \(part + 1) live, and records here." : "Part \(part + 1)'s track.",
                    selected ? "Click, or press Esc, to stop." : "Click to play the P-6 live on this part and record here."
                ))
            content
            if let clock, let from = track.from {
                LoopLine(clock: clock, from: from, length: track.length, recording: recording, color: pad.text)
            }
        }
        .frame(height: GoKeys.row)
        .opacity(track.muted ? GoKeys.off : 1)
    }

    private var content: some View {
        HStack(spacing: GoKeys.gap) {
            Text("[\(part + 1)]").goKeys(.readout, color: pad.dim)
            Text(zone?.sound ?? "No part")
                .font(GoKeysText.name.font)
                .foregroundStyle(zone == nil ? pad.dim : pad.text)
                .lineLimit(1)
                .layoutPriority(2)
            if let category = zone?.category, !category.isEmpty {
                Text(category).goKeys(.detail, color: pad.dim).lineLimit(1)
            }
            Spacer(minLength: 0)
            Text(state).goKeys(.readout, color: track.state == .empty ? pad.dim : pad.text)
            Button { send(.loop(.setBars(track: part, bars: Self.next(after: track.bars)))) } label: {
                Text("\(track.bars) bar\(track.bars == 1 ? "" : "s")").goKeys(.readout, color: pad.dim)
            }
            .buttonStyle(.plain)
            .disabled(track.state == .recording)
            .help(tip("The loop's length, for its next recording.", "Click for 1, 2, 4 or 8 bars."))
            icon(recording ? "record.circle.fill" : "record.circle", lit: recording, tint: recording ? GoKeys.accent : nil) {
                send(.loop(.record(part)))
            }
            .help(tip(
                recording ? "Recording, or waiting for the next bar." : "Records the P-6 on this part, from the next bar.",
                recording ? "Click to cancel." : "Click to record; the old loop plays until then."
            ))
            icon(track.muted ? "speaker.slash.fill" : "speaker.wave.2.fill", lit: track.muted) {
                send(.loop(.mute(part)))
            }
            .opacity(track.state == .empty ? GoKeys.off : 1)
            .disabled(track.state == .empty)
            .help(tip(track.muted ? "Muted." : "Mutes this loop.", "Click to \(track.muted ? "unmute" : "mute") it."))
            icon("xmark", lit: false) { send(.loop(.clear(part))) }
                .opacity(track.state == .empty ? GoKeys.off : 1)
                .disabled(track.state == .empty)
                .help(tip("Forgets this loop.", "Click to clear it."))
        }
        .padding(.horizontal, GoKeys.gap)
    }

    private var recording: Bool { track.state == .armed || track.state == .recording }

    private var state: String {
        switch track.state {
        case .empty: "Empty"
        case .armed: "Next bar"
        case .recording: "Recording"
        case .playing: track.muted ? "Muted" : "Playing"
        }
    }

    /// A lane's icon button, as the lanes' Mute: lit while on.
    private func icon(_ name: String, lit: Bool, tint: Color? = nil, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: name)
                .font(.system(size: GoKeys.t(12), weight: .semibold))
                .foregroundStyle(tint ?? (lit ? pad.text : pad.dim))
                .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
    }

    private static func next(after bars: UInt8) -> UInt8 {
        let lengths: [UInt8] = [1, 2, 4, 8]
        let index = lengths.firstIndex(of: bars).map { ($0 + 1) % lengths.count } ?? 0
        return lengths[index]
    }
}

/// The line along a lane's foot: how far round its loop is (recording: how
/// much is recorded), counted on from the clock each frame and drawn as a
/// scale, so no layout runs as it moves.
private struct LoopLine: View {
    let clock: ClockView
    let from: UInt32
    let length: UInt32
    let recording: Bool
    let color: Color

    var body: some View {
        TimelineView(.animation) { _ in
            Rectangle()
                .fill(recording ? GoKeys.accent : color)
                .scaleEffect(x: fraction, anchor: .leading)
        }
        .frame(height: GoKeys.s(2))
        .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private var fraction: CGFloat {
        let into = clock.ticksNow - Double(from)
        guard into > 0, length > 0 else { return 0 }
        let loop = Double(length)
        return CGFloat(recording ? min(into / loop, 1) : into.truncatingRemainder(dividingBy: loop) / loop)
    }
}
#endif
