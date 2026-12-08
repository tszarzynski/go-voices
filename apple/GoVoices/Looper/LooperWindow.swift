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
                GranularLane(on: looper.granular, connected: looper.connected) {
                    send(.loop(.setGranular(!looper.granular)))
                }
                .equatable()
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
    /// The shell's clock (microseconds) less the wall clock's, taken once:
    /// turns a timeline's date into the clock the core's times are on.
    private static let offset = Date().timeIntervalSince1970 * 1_000_000 - Double(MidiShell.nowMicros())

    /// Where the P-6 is at `date` (a timeline's), in ticks since Start,
    /// counted on from the bar's first tick at its tempo then.
    func ticks(at date: Date) -> Double {
        let micros = date.timeIntervalSince1970 * 1_000_000 - Self.offset
        return Double(position) + max(micros - Double(atUs), 0) / Double(max(tickUs, 1))
    }
}

/// Four beat dots and one that jumps from each to the next, landing on the
/// beat, as the GO:KEYS' Loop Mix shows it.
private struct BeatDots: View {
    let clock: ClockView

    private var dot: CGFloat { GoKeys.s(6) }
    private var step: CGFloat { GoKeys.s(14) }
    private var hop: CGFloat { GoKeys.s(8) }

    var body: some View {
        TimelineView(.animation) { timeline in
            let beats = clock.ticks(at: timeline.date) / 24
            let phase = beats - beats.rounded(.down)
            let from = Int(beats) % 4
            let x = (CGFloat(from) + CGFloat(from == 3 ? -3 : 1) * CGFloat(phase)) * step
            ZStack(alignment: .bottomLeading) {
                HStack(spacing: step - dot) {
                    ForEach(0..<4, id: \.self) { _ in
                        Circle().fill(GoKeys.faint).frame(width: dot, height: dot)
                    }
                }
                Circle()
                    .fill(GoKeys.text)
                    .frame(width: dot, height: dot)
                    .offset(x: x, y: -sin(.pi * phase) * hop)
            }
        }
        .frame(width: dot + step * 3, height: dot + hop, alignment: .bottomLeading)
        .accessibilityHidden(true)
    }
}

/// The P-6's own granular sound, as a lane above the tracks: lit while
/// it's heard. Clicking it switches it; selecting a track switches it off.
private struct GranularLane: View, Equatable {
    let on: Bool
    let connected: Bool
    let toggle: () -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool { a.on == b.on && a.connected == b.connected }

    private var pad: Pad { on ? GoKeys.look.lit : .silver }

    var body: some View {
        ZStack {
            PadFill(pad: pad)
                .onTapGesture { if connected { toggle() } }
            HStack(spacing: GoKeys.gap) {
                Text("[P-6]").goKeys(.readout, color: pad.dim).allowsHitTesting(false)
                Text("Granular")
                    .font(GoKeysText.name.font)
                    .foregroundStyle(pad.text)
                    .allowsHitTesting(false)
                Spacer(minLength: 0)
                Text(on ? "On" : "Off").goKeys(.readout, color: on ? pad.text : pad.dim)
                    .allowsHitTesting(false)
                Button(action: toggle) {
                    Image(systemName: on ? "speaker.wave.2.fill" : "speaker.slash.fill")
                        .font(.system(size: GoKeys.t(12), weight: .semibold))
                        .foregroundStyle(on ? pad.text : pad.dim)
                        .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
                .disabled(!connected)
                // Under the tracks' Mute: Clear's place left empty.
                Color.clear.frame(width: GoKeys.s(24), height: GoKeys.s(24))
            }
            .padding(.horizontal, GoKeys.gap)
        }
        .frame(height: GoKeys.row)
        .opacity(connected ? 1 : GoKeys.disabled)
        .help(tip(
            on ? "The P-6's own granular sound: heard." : "The P-6's own granular sound: off; its notes still play the selected track.",
            "Click to switch it \(on ? "off" : "on"). Selecting a track switches it off."
        ))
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
        ZStack {
            PadFill(pad: pad)
                .onTapGesture { send(.loop(.select(selected ? nil : part))) }
                .help(tip(
                    selected ? "The P-6 plays part \(part + 1) live, and records here." : "Part \(part + 1)'s track.",
                    selected ? "Click, or press Esc, to stop." : "Click to play the P-6 live on this part and record here."
                ))
            if selected { big } else { line }
        }
        .overlay(alignment: .bottom) {
            if let clock, let from = track.from {
                LoopLine(clock: clock, from: from, length: track.length, recording: recording, color: pad.text)
            }
        }
        .frame(height: selected ? GoKeys.row * 2 + GoKeys.gap : GoKeys.row)
        .opacity(track.muted ? GoKeys.off : 1)
    }

    /// The selected lane, as the parts editor's: its number and state, the
    /// sound large and its category, then the length and round buttons.
    private var big: some View {
        HStack(spacing: GoKeys.gap) {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
                    Text("[\(part + 1)]").goKeys(.readout, color: pad.dim)
                    Text(zone?.sound ?? "No part")
                        .font(.ui(21, weight: .semibold, relativeTo: .title3))
                        .foregroundStyle(zone == nil ? pad.dim : pad.text)
                        .lineLimit(1)
                        .layoutPriority(2)
                    if let category = zone?.category, !category.isEmpty {
                        Text(category).goKeys(.detail, color: pad.dim).lineLimit(1)
                    }
                }
                .allowsHitTesting(false)
                HStack(spacing: GoKeys.gap) {
                    Text(state).goKeys(.readout, color: pad.dim).allowsHitTesting(false)
                    lengths
                }
            }
            Spacer(minLength: 0)
            round(recording ? "record.circle.fill" : "record.circle", on: recording) { send(.loop(.record(part))) }
                .help(recordTip)
            round(track.muted ? "speaker.slash.fill" : "speaker.wave.2.fill", on: track.muted) { send(.loop(.mute(part))) }
                .opacity(track.state == .empty ? GoKeys.disabled : 1)
                .disabled(track.state == .empty)
                .help(muteTip)
            round("xmark", on: false) { send(.loop(.clear(part))) }
                .opacity(track.state == .empty ? GoKeys.disabled : 1)
                .disabled(track.state == .empty)
                .help(clearTip)
        }
        .padding(.horizontal, GoKeys.page)
    }

    /// The loop's length for its next recording, 1, 2, 4 or 8 bars.
    private var lengths: some View {
        HStack(spacing: 0) {
            ForEach([UInt8(1), 2, 4, 8], id: \.self) { bars in
                Button { send(.loop(.setBars(track: part, bars: bars))) } label: {
                    Text("\(bars)")
                        .goKeys(.readout, color: track.bars == bars ? pad.text : pad.dim)
                        .frame(width: GoKeys.s(16), height: GoKeys.s(18))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
            }
        }
        .disabled(track.state == .recording)
        .help(tip("The loop's length in bars, for its next recording.", "Click 1, 2, 4 or 8."))
    }

    private var recordTip: String {
        tip(
            recording ? "Recording, or waiting for the next bar." : "Records the P-6 on this part, from the next bar.",
            recording ? "Click to cancel." : "Click to record; the old loop plays until then."
        )
    }

    private var muteTip: String { tip(track.muted ? "Muted." : "Mutes this loop.", "Click to \(track.muted ? "unmute" : "mute") it.") }
    private var clearTip: String { tip("Forgets this loop.", "Click to clear it.") }

    /// A big round button, as the parts editor's selected lane has.
    private func round(_ name: String, on: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: name).font(.system(size: GoKeys.t(14), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: on))
    }

    /// A lane not selected: one line.
    private var line: some View {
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
            if track.state != .empty {
                Text(state).goKeys(.readout, color: recording ? GoKeys.accent : pad.text)
            }
            icon(recording ? "record.circle.fill" : "record.circle", lit: recording, tint: recording ? GoKeys.accent : nil) {
                send(.loop(.record(part)))
            }
            .help(recordTip)
            icon(track.muted ? "speaker.slash.fill" : "speaker.wave.2.fill", lit: track.muted) {
                send(.loop(.mute(part)))
            }
            .opacity(track.state == .empty ? GoKeys.off : 1)
            .disabled(track.state == .empty)
            .help(muteTip)
            icon("xmark", lit: false) { send(.loop(.clear(part))) }
                .opacity(track.state == .empty ? GoKeys.off : 1)
                .disabled(track.state == .empty)
                .help(clearTip)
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
        TimelineView(.animation) { timeline in
            Rectangle()
                .fill(recording ? GoKeys.accent : color)
                .scaleEffect(x: fraction(clock.ticks(at: timeline.date)), anchor: .leading)
        }
        .frame(height: GoKeys.s(2))
        .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }

    private func fraction(_ ticks: Double) -> CGFloat {
        let into = ticks - Double(from)
        guard into > 0, length > 0 else { return 0 }
        let loop = Double(length)
        return CGFloat(recording ? min(into / loop, 1) : into.truncatingRemainder(dividingBy: loop) / loop)
    }
}
#endif
