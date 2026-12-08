import App
import SwiftUI

#if os(macOS)
/// The looper, for playing live: a P-6 on USB records its granular notes,
/// and each track plays them back on its GO:KEYS part. A tall lane a track
/// with big round buttons, as the parts editor's selected lane; keys for
/// everything (1–7, R, M, ⌫, G, Esc).
///
/// The core redraws once a bar at most; between, the header's jumping dot
/// and each lane's beats count on by themselves from the bar's
/// `ClockView`, each one Canvas in a timeline of its own, so nothing else
/// redraws as the music plays.
struct LooperWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "looper"

    @FocusState private var focused: Bool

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
        .frame(minWidth: 760, minHeight: 640)
        .background(GoKeys.background)
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onAppear { focused = true }
        .onKeyPress(action: key)
    }

    /// The keys: 1–7 select a track (again for none), R records it, M
    /// mutes it, ⌫ clears it, G switches the granular sound, Esc selects
    /// none.
    private func key(_ press: KeyPress) -> KeyPress.Result {
        guard press.modifiers.isEmpty || press.modifiers == .shift else { return .ignored }
        let selected = looper.selected
        switch press.key {
        case .escape: send(.loop(.select(nil)))
        case .delete, .deleteForward:
            guard let selected else { return .ignored }
            send(.loop(.clear(selected)))
        default:
            switch press.characters.lowercased() {
            case let digit where ("1"..."7").contains(digit) && digit.count == 1:
                let part = UInt8(digit)! - 1
                send(.loop(.select(selected == part ? nil : part)))
            case "r":
                guard let selected else { return .ignored }
                send(.loop(.record(selected)))
            case "m":
                guard let selected else { return .ignored }
                send(.loop(.mute(selected)))
            case "g": send(.loop(.setGranular(!looper.granular)))
            default: return .ignored
            }
        }
        return .handled
    }
}

/// The P-6: its state and the jumping beat, its granular sound, and the
/// delay.
private struct LooperHeader: View, Equatable {
    let looper: LooperView
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool { a.looper == b.looper }

    var body: some View {
        HStack(spacing: GoKeys.gap * 2) {
            Text("P-6").goKeys(.title)
            Text(transport).goKeys(.readout, color: GoKeys.dim)
            JumpingBeat(clock: looper.clock)
            Spacer()
            Button { send(.loop(.setGranular(!looper.granular))) } label: {
                Text(caps: "Granular").font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
            }
            .buttonStyle(FlatButtonStyle(on: looper.granular))
            .disabled(!looper.connected)
            .help(tip(
                looper.granular ? "The P-6's granular sound is on." : "The P-6's granular sound is off: its notes still play the tracks.",
                "Click, or press G, to switch it \(looper.granular ? "off" : "on"). Selecting a track switches it off."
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
        return looper.playing ? "\(looper.bpm) BPM" : "Stopped"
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

/// Four beat dots and a dot that jumps from one to the next, landing on
/// each beat, as the GO:KEYS' Loop Mix shows it.
private struct JumpingBeat: View {
    let clock: ClockView?

    private var dot: CGFloat { GoKeys.s(8) }
    private var step: CGFloat { GoKeys.s(22) }
    private var hop: CGFloat { GoKeys.s(12) }

    var body: some View {
        TimelineView(.animation(paused: clock == nil)) { _ in
            Canvas { context, size in
                let base = size.height - dot / 2
                for index in 0..<4 {
                    let centre = CGPoint(x: dot / 2 + CGFloat(index) * step, y: base)
                    context.fill(Self.circle(centre, dot * 0.7), with: .color(GoKeys.faint))
                }
                guard let clock else { return }
                let beats = clock.ticksNow / 24
                let phase = beats - beats.rounded(.down)
                let from = Int(beats) % 4
                let to = (from + 1) % 4
                let x = dot / 2 + (CGFloat(from) + (CGFloat(to) - CGFloat(from)) * phase) * step
                let y = base - sin(.pi * phase) * hop
                context.fill(Self.circle(CGPoint(x: x, y: y), dot), with: .color(GoKeys.text))
            }
        }
        .frame(width: dot + step * 3, height: dot + hop)
        .accessibilityHidden(true)
    }

    static func circle(_ centre: CGPoint, _ size: CGFloat) -> Path {
        Path(ellipseIn: CGRect(x: centre.x - size / 2, y: centre.y - size / 2, width: size, height: size))
    }
}

/// A track, on its part's tall lane: the part's number, sound, category
/// and state; its loop's beats; the length; Record, Mute and Clear.
/// Clicking the lane selects it.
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
            && a.clock == b.clock
    }

    private var pad: Pad { selected ? GoKeys.look.lit : .silver }
    private var recording: Bool { track.state == .armed || track.state == .recording }

    var body: some View {
        ZStack {
            PadFill(pad: pad)
                .onTapGesture { send(.loop(.select(selected ? nil : part))) }
                .help(tip(
                    selected ? "The P-6 plays part \(part + 1) live, and records here." : "Part \(part + 1)'s track.",
                    selected ? "Click, or press Esc, to stop." : "Click, or press \(part + 1), to play the P-6 live on this part and record here."
                ))
            HStack(spacing: GoKeys.page) {
                Text("\(part + 1)")
                    .font(.ui(28, weight: .semibold, relativeTo: .title))
                    .foregroundStyle(pad.dim)
                    .frame(width: GoKeys.s(28))
                VStack(alignment: .leading, spacing: GoKeys.tight) {
                    Text(zone?.sound ?? "No part")
                        .font(.ui(21, weight: .semibold, relativeTo: .title3))
                        .foregroundStyle(zone == nil ? pad.dim : pad.text)
                        .lineLimit(1)
                    HStack(spacing: GoKeys.gap) {
                        StateText(track: track, clock: clock, color: recording ? GoKeys.accent : pad.text)
                        if let category = zone?.category, !category.isEmpty {
                            Text(category).goKeys(.detail, color: pad.dim).lineLimit(1)
                        }
                    }
                }
                .allowsHitTesting(false)
                Spacer(minLength: GoKeys.gap)
                LoopBeats(track: track, clock: clock, lit: pad.text, unlit: pad.dim)
                    .allowsHitTesting(false)
                lengths
                round(recording ? "record.circle.fill" : "record.circle", on: recording) { send(.loop(.record(part))) }
                    .help(tip(
                        recording ? "Recording, or waiting for the next bar." : "Records the P-6 on this part, from the next bar.",
                        recording ? "Click to cancel." : "Click, or select it and press R; the old loop plays until then."
                    ))
                round(track.muted ? "speaker.slash.fill" : "speaker.wave.2.fill", on: track.muted) { send(.loop(.mute(part))) }
                    .opacity(track.state == .empty ? GoKeys.disabled : 1)
                    .disabled(track.state == .empty)
                    .help(tip(track.muted ? "Muted." : "Mutes this loop.", "Click, or select it and press M."))
                round("xmark", on: false) { send(.loop(.clear(part))) }
                    .opacity(track.state == .empty ? GoKeys.disabled : 1)
                    .disabled(track.state == .empty)
                    .help(tip("Forgets this loop.", "Click, or select it and press ⌫."))
            }
            .padding(.horizontal, GoKeys.page)
        }
        .frame(height: GoKeys.row * 2 + GoKeys.gap)
        .opacity(track.muted ? GoKeys.off : 1)
    }

    /// The loop's length for its next recording: 1, 2, 4 or 8 bars, one
    /// pad each.
    private var lengths: some View {
        HStack(spacing: GoKeys.tight) {
            ForEach([UInt8(1), 2, 4, 8], id: \.self) { bars in
                Button("\(bars)") { send(.loop(.setBars(track: part, bars: bars))) }
                    .buttonStyle(FlatButtonStyle(on: track.bars == bars, compact: true))
            }
        }
        .disabled(track.state == .recording)
        .help(tip("The loop's length in bars, for its next recording.", "Click a length."))
    }

    /// A big round button, as the parts editor's Edit and Mute.
    private func round(_ name: String, on: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: name).font(.system(size: GoKeys.t(16), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: on))
    }
}

/// What a track is doing; armed, the beats until it records, counted down.
private struct StateText: View {
    let track: TrackView
    let clock: ClockView?
    let color: Color

    var body: some View {
        if track.state == .armed, let clock {
            TimelineView(.animation(minimumInterval: 0.05)) { _ in
                let left = 4 - Int(clock.ticksNow / 24) % 4
                Text("Records in \(left)").goKeys(.readout, color: color)
            }
        } else {
            Text(label).goKeys(.readout, color: color)
        }
    }

    private var label: String {
        switch track.state {
        case .empty: "Empty"
        case .armed: "Next bar"
        case .recording: "Recording"
        case .playing: track.muted ? "Muted" : "Playing"
        }
    }
}

/// A dot for each beat of the loop, a gap between bars: those gone by this
/// time round lit, the one it's on larger. Recording, they fill red.
private struct LoopBeats: View {
    let track: TrackView
    let clock: ClockView?
    let lit: Color
    let unlit: Color

    private var beats: Int { Int(track.length / 24) }
    private var dot: CGFloat { GoKeys.s(7) }
    private var step: CGFloat { GoKeys.s(beats > 16 ? 9 : 12) }
    private var bar: CGFloat { GoKeys.s(6) }

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: clock == nil || track.from == nil)) { _ in
            Canvas { context, size in
                let now = current
                let y = size.height / 2
                for index in 0..<beats {
                    let x = dot / 2 + CGFloat(index) * step + CGFloat(index / 4) * bar
                    let gone = now.map { index <= $0 } ?? false
                    let size = now == index ? dot * 1.5 : dot
                    let color = track.state == .recording ? (gone ? GoKeys.accent : unlit.opacity(0.5))
                        : (gone ? lit : unlit.opacity(0.5))
                    context.fill(
                        Path(ellipseIn: CGRect(x: x - size / 2, y: y - size / 2, width: size, height: size)),
                        with: .color(color)
                    )
                }
            }
        }
        .frame(width: dot * 1.5 + CGFloat(beats - 1) * step + CGFloat((beats - 1) / 4) * bar, height: dot * 1.5)
        .opacity(track.state == .empty ? 0.4 : 1)
        .accessibilityHidden(true)
    }

    /// The beat of the loop it's on, if it's playing or recording.
    private var current: Int? {
        guard let clock, let from = track.from else { return nil }
        let into = clock.ticksNow - Double(from)
        guard into >= 0, track.length > 0 else { return nil }
        let ticks = track.state == .recording ? min(into, Double(track.length) - 1)
            : into.truncatingRemainder(dividingBy: Double(track.length))
        return Int(ticks / 24)
    }
}
#endif
