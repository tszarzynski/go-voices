import App
import SwiftUI

#if os(macOS)
/// The looper, as a simple session: a P-6 on USB records its granular
/// notes into clips, a track of clips for each GO:KEYS part and a column
/// for each scene. Drawn as the part lanes are: a silver lane a track, the
/// selected one lit and larger.
///
/// The core redraws once a bar at most; between, the beat dots and each
/// lane's line count on by themselves from the bar's `ClockView`, in a
/// timeline of their own, so nothing else redraws as the music plays.
struct LooperWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "looper"

    /// The scene of the clip cursor on the selected part: ← → move it,
    /// Return launches it.
    @State private var cursor = 0
    /// The selected part: drawn larger, with the clip cursor; the keys
    /// act on it. Only the window's: arming is what the P-6 plays.
    @State private var selection: UInt8?
    /// The clip being renamed, as (part, scene), and its name so far.
    @State private var renaming: (part: UInt8, scene: UInt8)?
    @State private var draft = ""
    @FocusState private var focused: Bool

    private var looper: LooperView { view.looper }
    private var scenes: Int { looper.tracks.first?.clips.count ?? 0 }
    /// The part the keys act on.
    private var target: UInt8? { selection }

    private func rename(_ part: UInt8, _ scene: UInt8) {
        let clips = looper.tracks[Int(part)].clips
        guard Int(scene) < clips.count, clips[Int(scene)].state != .empty else { return }
        draft = clips[Int(scene)].name
        renaming = (part, scene)
    }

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
                SceneRow(names: looper.scenes, send: send)
                    .equatable()
                ForEach(Array(looper.tracks.enumerated()), id: \.offset) { index, track in
                    let part = UInt8(index)
                    TrackLane(
                        part: part,
                        track: track,
                        zone: view.layout.zones.first { $0.part == part },
                        lengths: looper.lengths,
                        selected: selection == part,
                        cursor: target == part ? cursor : nil,
                        clock: looper.clock,
                        pick: { picked, scene in
                            selection = picked
                            if let scene { cursor = scene }
                        },
                        rename: { scene in rename(part, scene) },
                        send: send
                    )
                    .equatable()
                }
                Spacer(minLength: 0)
            }
            .padding(GoKeys.page)
        }
        .frame(minWidth: 980, minHeight: 520)
        .background(GoKeys.background)
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onAppear {
            focused = true
            // An armed part to start on, as the P-6 plays it.
            selection = looper.tracks.firstIndex { $0.armed }.map(UInt8.init)
        }
        .alert("Name Clip", isPresented: Binding(get: { renaming != nil }, set: { if !$0 { renaming = nil } })) {
            TextField("Name", text: $draft)
            Button("Name") {
                if let (part, scene) = renaming { send(.loop(.nameClip(track: part, scene: scene, name: draft))) }
                renaming = nil
            }
            .keyboardShortcut(.defaultAction)
            Button("Cancel", role: .cancel) { renaming = nil }
        } message: {
            Text("Shown in its slot; empty for none.")
        }
        .onTapGesture { focused = true }
        .onKeyPress(action: key)
    }

    /// The keys: 1–8 launch scenes; ↑ ↓ select a part and ← → move the clip
    /// cursor on it, Return launching that clip and ⌫ clearing it; R
    /// records, O overdubs, D doubles the clip, F makes it a one-shot (a
    /// fill), Q quantises it (or undoes that), C captures what was just
    /// played into it (or the first empty slot), A arms the part (⇧A
    /// with the others), N names the clip, K records the part from the
    /// GO:KEYS (or the P-6 again), S stops the part (⇧S all), M
    /// mutes it, I makes it MIDI only; G switches the granular sound; Esc selects none.
    private func key(_ press: KeyPress) -> KeyPress.Result {
        let selected = target
        let parts = looper.tracks.count
        let shift = press.modifiers.contains(.shift)
        guard press.modifiers.subtracting([.shift, .numericPad, .function]).isEmpty else { return .ignored }
        func loop(_ event: LoopEvent) -> KeyPress.Result {
            send(.loop(event))
            return .handled
        }
        switch press.key {
        case .escape:
            selection = nil
            return .handled
        case .upArrow:
            selection = UInt8(max(Int(selected ?? UInt8(parts)) - 1, 0))
            return .handled
        case .downArrow:
            selection = selected.map { UInt8(min(Int($0) + 1, parts - 1)) } ?? 0
            return .handled
        case .leftArrow:
            cursor = max(cursor - 1, 0)
            return .handled
        case .rightArrow:
            cursor = min(cursor + 1, scenes - 1)
            return .handled
        case .return:
            guard let selected else { return .ignored }
            return loop(.launch(track: selected, scene: UInt8(cursor)))
        case .delete, .deleteForward:
            guard let selected else { return .ignored }
            return loop(.clear(track: selected, scene: UInt8(cursor)))
        default: break
        }
        let character = press.characters.lowercased()
        if let digit = Int(character), (1...scenes).contains(digit), !shift {
            return loop(.launchScene(UInt8(digit - 1)))
        }
        switch character {
        case "g": return loop(.setGranular(!looper.granular))
        case "s" where shift: return loop(.stopAll)
        default: break
        }
        guard let selected else { return .ignored }
        switch character {
        case "r": return loop(.recordClip(track: selected, scene: UInt8(cursor)))
        case "s": return loop(.stop(selected))
        case "c": return loop(.capture(track: selected, scene: UInt8(cursor)))
        case "a": return loop(.arm(track: selected, add: shift))
        case "n":
            rename(selected, UInt8(cursor))
            return .handled
        case "m": return loop(.mute(selected))
        case "o": return loop(.overdub(selected))
        case "i": return loop(.midiOnly(selected))
        case "d": return loop(.double(track: selected, scene: UInt8(cursor)))
        case "f": return loop(.playOnce(track: selected, scene: UInt8(cursor)))
        case "q": return loop(.quantise(track: selected, scene: UInt8(cursor)))
        case "k": return loop(.fromKeys(selected))
        default: return .ignored
        }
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
            Quantise(beats: looper.quantise, choices: looper.quantises) { send(.loop(.setQuantise($0))) }
            Button { timing.toggle() } label: {
                Image(systemName: "slider.horizontal.3")
                    .font(.system(size: GoKeys.t(13), weight: .semibold))
                    .foregroundStyle(timing ? GoKeys.text : GoKeys.dim)
                    .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                    .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .help(tip("Timing: the Bluetooth delays, set once by ear.", "Click to set them."))
            .popover(isPresented: $timing, arrowEdge: .bottom) { timingSheet.padding(GoKeys.page) }
        }
    }

    /// Shown with the timing button.
    @State private var timing = false

    /// The Bluetooth delays, each set by ear.
    private var timingSheet: some View {
        VStack(alignment: .leading, spacing: GoKeys.gap) {
            Text(caps: "Timing").font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
                .foregroundStyle(GoKeys.dim)
            Stepper(
                onIncrement: { send(.loop(.setDelay(looper.delayMs &+ 1))) },
                onDecrement: { send(.loop(.setDelay(looper.delayMs > 0 ? looper.delayMs - 1 : 0))) }
            ) {
                Text("Loops play \(looper.delayMs) ms early").goKeys(.readout, color: GoKeys.text)
            }
            .fixedSize()
            .help(tip("How early loop notes go, for the Bluetooth delay.", "Raise it if loops lag the P-6, lower it if they rush."))
            Stepper(
                onIncrement: { send(.loop(.setInputDelay(looper.inputDelayMs &+ 1))) },
                onDecrement: { send(.loop(.setInputDelay(looper.inputDelayMs > 0 ? looper.inputDelayMs - 1 : 0))) }
            ) {
                Text("Keys record \(looper.inputDelayMs) ms earlier").goKeys(.readout, color: GoKeys.text)
            }
            .fixedSize()
            .help(tip(
                "How late the GO:KEYS' notes come: parts recording the keys are recorded that much earlier.",
                "Raise it if what you record from the keys plays back late, lower it if early."
            ))
        }
    }

    private var transport: String {
        guard looper.connected else { return "Not connected" }
        return looper.playing ? "Playing · \(looper.bpm) BPM" : "Stopped · \(looper.bpm) BPM"
    }
}

/// Launch quantise: clips and scenes start at the next half bar, bar or
/// two bars.
private struct Quantise: View {
    let beats: UInt8
    let choices: [UInt8]
    let set: (UInt8) -> Void

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            Text("Launch").goKeys(.readout, color: GoKeys.dim)
            ForEach(choices, id: \.self) { value in
                Button { set(value) } label: {
                    // In bars, of four beats.
                    Text(value < 4 ? "½" : "\(value / 4)")
                        .goKeys(.readout, color: beats == value ? GoKeys.text : GoKeys.dim)
                        .frame(width: GoKeys.s(16), height: GoKeys.s(18))
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .focusEffectDisabled()
            }
            Text("bar").goKeys(.readout, color: GoKeys.dim)
        }
        .help(tip("When clips and scenes start: the next half bar, bar or two bars.", "Click ½, 1 or 2."))
    }
}

extension ClockView {
    /// Where the P-6 is at `date` (a timeline's), in ticks since Start,
    /// counted on from the bar's first tick at its tempo then. The date is
    /// put on the shell's clock (microseconds) as it is now, not once:
    /// the two drift apart, over sleep say.
    func ticks(at date: Date) -> Double {
        let micros = Double(MidiShell.nowMicros()) + date.timeIntervalSinceNow * 1_000_000
        return Double(position) + max(micros - Double(atUs), 0) / Double(max(tickUs, 1))
    }

    /// [`ticks(at:)`] in beats.
    func beats(at date: Date) -> Double {
        ticks(at: date) / Double(max(ticksPerBeat, 1))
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
            let beats = clock.beats(at: timeline.date)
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
            }
            .padding(.horizontal, GoKeys.gap)
        }
        .frame(height: GoKeys.row)
        .opacity(connected ? 1 : GoKeys.disabled)
        .help(tip(
            on ? "The P-6's own granular sound: heard." : "The P-6's own granular sound: off; its notes still play the armed track.",
            "Click to switch it \(on ? "off" : "on"). Selecting a track switches it off."
        ))
    }
}

/// The widths that line the clip slots up under the scenes: the part's
/// name on the left, its buttons on the right.
private enum Columns {
    @MainActor static var name: CGFloat { GoKeys.s(230) }
    @MainActor static var buttons: CGFloat { GoKeys.s(40) * 6 + GoKeys.gap * 5 }
}

/// The scenes, above the clip slots: each launches its clips on every
/// track at the next bar; Stop All stops every track then.
private struct SceneRow: View, Equatable {
    /// The scenes' names; "" for none, shown as its number.
    let names: [String]
    let send: (Event) -> Void

    /// The scene being renamed, and the name typed so far.
    @State private var renaming: Int?
    @State private var name = ""

    nonisolated static func == (a: Self, b: Self) -> Bool { a.names == b.names }

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Text(caps: "Scenes")
                .font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
                .foregroundStyle(GoKeys.dim)
                .frame(width: Columns.name - GoKeys.gap, alignment: .leading)
                .padding(.leading, GoKeys.gap)
            HStack(spacing: GoKeys.tight) {
                ForEach(Array(names.enumerated()), id: \.offset) { scene, title in
                    Button { send(.loop(.launchScene(UInt8(scene)))) } label: {
                        HStack(spacing: GoKeys.tight) {
                            Image(systemName: "play.fill").font(.system(size: GoKeys.t(9))).foregroundStyle(GoKeys.text)
                            Text(title.isEmpty ? "\(scene + 1)" : title)
                                .goKeys(.readout, color: GoKeys.text)
                                .lineLimit(1)
                        }
                        .padding(.horizontal, GoKeys.tight)
                        .frame(maxWidth: .infinity, minHeight: GoKeys.s(24))
                        .background(GoKeys.panel, in: RoundedRectangle(cornerRadius: GoKeys.radius))
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .focusEffectDisabled()
                    .contextMenu {
                        Button("Rename…") {
                            name = title
                            renaming = scene
                        }
                    }
                    .help(tip(
                        "Scene \(scene + 1)\(title.isEmpty ? "" : ", \(title)"): its clip on every track.",
                        "Click, or press \(scene + 1), to play them; tracks with none stop. Right-click to rename it."
                    ))
                }
            }
            .alert("Scene name", isPresented: Binding(get: { renaming != nil }, set: { if !$0 { renaming = nil } })) {
                TextField("Scene \((renaming ?? 0) + 1)", text: $name)
                Button("Rename") {
                    if let renaming { send(.loop(.nameScene(scene: UInt8(renaming), name: name))) }
                }
                Button("Cancel", role: .cancel) {}
            } message: {
                Text("Leave it empty for its number.")
            }
            Button { send(.loop(.stopAll)) } label: {
                Text(caps: "Stop All").font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
            }
            .buttonStyle(FlatButtonStyle(on: false, compact: true))
            .frame(width: Columns.buttons, alignment: .trailing)
            .help(tip("Stops every track.", "Click, or press ⇧S, to stop them at the next bar."))
        }
        .padding(.trailing, GoKeys.gap)
    }
}

/// A track, on its part's lane: the part's number, sound and category,
/// its clip slots under the scenes, then Record, Stop and Mute. The
/// selected lane is larger, with round buttons, as the parts editor's.
/// Clicking the lane selects it.
private struct TrackLane: View, Equatable {
    let part: UInt8
    let track: TrackView
    let zone: ZoneView?
    /// The lengths it can record, in bars, besides free.
    let lengths: [UInt8]
    let selected: Bool
    /// The clip cursor's scene, if it's on this part.
    let cursor: Int?
    let clock: ClockView?
    /// Selects a part (or none), with the cursor on a clip of it if one's
    /// given.
    let pick: (UInt8?, Int?) -> Void
    /// Names a clip of it.
    let rename: (UInt8) -> Void
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool {
        a.part == b.part && a.track == b.track && a.lengths == b.lengths && a.zone?.sound == b.zone?.sound
            && a.zone?.category == b.zone?.category && a.selected == b.selected
            && a.cursor == b.cursor && (a.idle || a.clock == b.clock)
    }

    private var pad: Pad { selected ? GoKeys.look.lit : .silver }

    /// Whether nothing on it moves with the clock.
    private nonisolated var idle: Bool { track.state == .empty || track.state == .stopped }

    var body: some View {
        ZStack {
            PadFill(pad: pad)
                .onTapGesture {
                    pick(selected ? nil : part, nil)
                }
                .contextMenu { inputMenu }
                .help(tip(
                    "Part \(part + 1)'s track" + (track.armed ? ": armed." : "."),
                    (selected ? "Click, or press Esc, to deselect." : "Click to select it: the keys act on it.")
                        + " Right-click for its source and length."
                ))
            HStack(spacing: GoKeys.gap) {
                (selected ? AnyView(bigName) : AnyView(lineName))
                    .frame(width: Columns.name - GoKeys.gap, alignment: .leading)
                HStack(spacing: GoKeys.tight) {
                    ForEach(Array(track.clips.enumerated()), id: \.offset) { scene, clip in
                        ClipSlot(
                            clip: clip, clock: clock, pad: pad, cursor: cursor == scene,
                            part: part, scene: UInt8(scene), free: track.length == 0, armed: track.armed,
                            pick: { pick(part, scene) }, rename: { rename(UInt8(scene)) }, send: send
                        )
                    }
                }
                .padding(.vertical, selected ? GoKeys.page : GoKeys.tight)
                buttons.frame(width: Columns.buttons, alignment: .trailing)
            }
            .padding(.leading, selected ? GoKeys.page : GoKeys.gap)
            .padding(.trailing, GoKeys.gap)
        }
        .frame(height: selected ? GoKeys.row * 2 + GoKeys.gap : GoKeys.row)
        .opacity(track.muted ? GoKeys.off : 1)
    }

    /// The selected lane's name, as the parts editor's: the number, the
    /// sound large, and under it what it's doing and the length.
    private var bigName: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
                Text("[\(part + 1)]").goKeys(.readout, color: pad.dim)
                Text(zone?.sound ?? "No part")
                    .font(.ui(21, weight: .semibold, relativeTo: .title3))
                    .foregroundStyle(zone == nil ? pad.dim : pad.text)
                    .lineLimit(1)
            }
            .allowsHitTesting(false)
            inputLabel(style: .readout, always: true).allowsHitTesting(false)
        }
    }

    /// A lane's name on one line: the number, the sound, its category.
    private var lineName: some View {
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
            inputLabel(style: .detail, always: false)
        }
        .allowsHitTesting(false)
    }

    /// Record, Stop and Mute: round on the selected lane, icons on others.
    @ViewBuilder private var buttons: some View {
        let stoppable = !idle
        let muteIcon = track.muted ? "speaker.slash.fill" : "speaker.wave.2.fill"
        HStack(spacing: GoKeys.gap) {
            if selected {
                round(Self.armIcon, on: track.armed) { send(.loop(.arm(track: part, add: NSEvent.modifierFlags.contains(.command)))) }
                    .help(armTip)
                round(recording ? "record.circle.fill" : "record.circle", on: recording) {
                    send(.loop(cursor.map { .recordClip(track: part, scene: UInt8($0)) } ?? .record(part)))
                }
                .help(cursorRecordTip)
                round("arrow.down.to.line.circle", on: false) {
                    send(.loop(.capture(track: part, scene: UInt8(cursor ?? 0))))
                }
                .help(captureTip)
                round("plus.circle", on: overdubbing) { send(.loop(.overdub(part))) }
                    .opacity(track.state == .playing ? 1 : GoKeys.disabled)
                    .disabled(track.state != .playing)
                    .help(overdubTip)
                round("stop.fill", on: false) { send(.loop(.stop(part))) }
                    .opacity(stoppable ? 1 : GoKeys.disabled)
                    .disabled(!stoppable)
                    .help(stopTip)
                round(muteIcon, on: track.muted) { send(.loop(.mute(part))) }
                    .help(muteTip)
            } else {
                icon(Self.armIcon, lit: track.armed, tint: track.armed ? GoKeys.accent : nil) {
                    send(.loop(.arm(track: part, add: NSEvent.modifierFlags.contains(.command))))
                }
                .help(armTip)
                icon(recording ? "record.circle.fill" : "record.circle", lit: recording, tint: recording ? GoKeys.accent : nil) {
                    send(.loop(.record(part)))
                }
                .help(recordTip)
                icon("stop.fill", lit: false) { send(.loop(.stop(part))) }
                    .opacity(stoppable ? 1 : GoKeys.off)
                    .disabled(!stoppable)
                    .help(stopTip)
                icon(muteIcon, lit: track.muted) { send(.loop(.mute(part))) }
                    .help(muteTip)
            }
        }
    }

    /// The length for its next recording, in bars.
    private var recordTip: String {
        tip(
            recording ? "Recording, or waiting for the next bar." : "Records into this part's first empty slot, from the next bar: its length, or (Free) until you end it. Right-click the part for its source and length.",
            recording ? "Click to end it at the next bar line (before it starts: to cancel)." : "Click to record, and again to end it; or click an empty slot."
        )
    }

    private var cursorRecordTip: String {
        tip(
            "Records into the slot under the cursor (the lighter one), from the next bar, over its loop if it has one: its length, or (Free) as many bars as you play, up to 8.",
            "Click, or press R, to start; again to end it at the next bar line (pressed within a beat after one, it ends at that one). ← → move the cursor."
        )
    }

    /// Arm: listening to its source.
    private static let armIcon = "dot.radiowaves.left.and.right"

    private var armTip: String {
        tip(
            track.armed
                ? (track.fromKeys ? "Armed: an empty slot clicked records its part on the GO:KEYS." : "Armed: the P-6 plays it live, and an empty slot clicked records it.")
                : "Arms it, instead of the other parts of its source (the P-6 or the GO:KEYS): \(track.fromKeys ? "an empty slot clicked records its part on the GO:KEYS" : "the P-6 plays it live, and an empty slot clicked records it").",
            track.armed ? "Click, or press A, to disarm it." : "Click, or press A; ⌘-click, or ⇧A, to arm it with the others."
        )
    }

    private var captureTip: String {
        tip(
            "Makes a clip of what you just played, no Record needed: from the bar line your phrase began at (after a bar or more of silence) to the nearest bar line, up to 8 bars. It goes in the slot under the cursor, or the first empty one, and plays at once, in time.",
            "Click, or press C, just after the phrase's last bar."
        )
    }

    private var stopTip: String { tip("Stops this track; a recording ends at the next bar line and is kept.", "Click, or press S, to stop it at the next bar.") }

    /// The P-6's notes are heard live on it while it's selected or
    /// records, unless it's MIDI only (as the parts editor's).
    private var monitored: Bool { !track.fromKeys && !track.midiOnly }

    /// Its length, as the menu and lane say it.
    private static func lengthName(_ bars: UInt8) -> String {
        switch bars {
        case 0: "Free"
        case 1: "1 bar"
        default: "\(bars) bars"
        }
    }

    /// The lane's right-click menu: where it records from, whether the
    /// P-6 is heard as it plays, and how long it records.
    @ViewBuilder private var inputMenu: some View {
        Section("Source") {
            Toggle("P-6", isOn: Binding(get: { !track.fromKeys }, set: { _ in
                if track.fromKeys { send(.loop(.fromKeys(part))) }
            }))
            Toggle("GO:KEYS, part \(part + 1)", isOn: Binding(get: { track.fromKeys }, set: { _ in
                if !track.fromKeys { send(.loop(.fromKeys(part))) }
            }))
        }
        Section {
            Toggle("Monitor the P-6", isOn: Binding(get: { monitored }, set: { _ in send(.loop(.midiOnly(part))) }))
                .disabled(track.fromKeys)
        }
        Section("Length") {
            ForEach(lengths + [0], id: \.self) { bars in
                Toggle(bars == 0 ? "Free: until Record again" : Self.lengthName(bars), isOn: Binding(
                    get: { track.length == bars },
                    set: { _ in send(.loop(.setLength(track: part, bars: bars))) }
                ))
            }
        }
    }

    /// One of its settings, as an icon and a word.
    private func setting(_ icon: String, _ name: String, style: GoKeysText) -> some View {
        HStack(spacing: GoKeys.tight) {
            Image(systemName: icon).font(.system(size: GoKeys.t(11), weight: .semibold))
            Text(name).goKeys(style, color: pad.dim).lineLimit(1)
        }
        .foregroundStyle(pad.dim)
    }

    /// Its source, monitoring and length: on the selected lane all of
    /// them, on others only what's not as a new track has it.
    @ViewBuilder private func inputLabel(style: GoKeysText, always: Bool) -> some View {
        HStack(spacing: GoKeys.gap) {
            if track.fromKeys {
                setting("pianokeys", "GO:KEYS", style: style)
            } else if always {
                setting("cable.connector", "P-6", style: style)
            }
            if track.midiOnly && !track.fromKeys {
                setting("speaker.slash", "Monitor off", style: style)
            }
            if always || track.length != 0 {
                setting("repeat", Self.lengthName(track.length), style: style)
            }
        }
    }

    private var muteTip: String { tip(track.muted ? "Muted." : "Mutes this track.", "Click to \(track.muted ? "unmute" : "mute") it.") }

    /// A big round button, as the parts editor's selected lane has.
    private func round(_ name: String, on: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: name).font(.system(size: GoKeys.t(14), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: on))
    }

    private var recording: Bool { track.state == .armed || track.state == .recording }
    private var overdubbing: Bool { track.clips.contains { $0.overdub } }

    private var overdubTip: String {
        overdubbing
            ? tip("Overdubbing: the P-6's notes are added to the playing clip, pass after pass.", "Click, or press O, to stop.")
            : tip("Adds the P-6's notes on top of the playing clip, from now; its length stays.", "Click, or press O.")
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

/// A clip slot: empty, faint; a loop, filled, its length in bars; playing,
/// solid with its line going round; recording, red. Waiting for the bar
/// (queued, armed) it blinks with the beat. Right-click to clear it.
private struct ClipSlot: View {
    let clip: ClipView
    let clock: ClockView?
    let pad: Pad
    /// Whether the clip cursor is on it: drawn lighter.
    let cursor: Bool
    let part: UInt8
    let scene: UInt8
    /// Whether its track records until Record's pressed again, not a
    /// set length.
    let free: Bool
    /// Whether its track's armed: empty, it records when clicked, else
    /// it's the track's stop button.
    let armed: Bool
    /// Puts the cursor on it.
    let pick: () -> Void
    /// Names it.
    let rename: () -> Void
    let send: (Event) -> Void

    var body: some View {
        Button {
            pick()
            send(.loop(.launch(track: part, scene: scene)))
        } label: {
            ZStack {
                if waiting {
                    Blink(clock: clock) { fill }
                } else {
                    fill
                }
                if cursor {
                    RoundedRectangle(cornerRadius: GoKeys.radius).fill(Color.white.opacity(0.25))
                }
                label
            }
            .overlay(alignment: .bottom) {
                if let clock, let (from, length) = line(clock) {
                    // Light, so it shows on the record colour too.
                    LoopLine(clock: clock, from: from, length: length, color: GoKeys.text)
                    .padding(.horizontal, GoKeys.tight)
                    .padding(.bottom, GoKeys.s(3))
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .contextMenu {
            if clip.state == .playing {
                Button(clip.overdub ? "Stop Overdubbing" : "Overdub") { send(.loop(.overdub(part))) }
            }
            if clip.editable {
                Button(clip.quantised ? "Undo Quantise" : "Quantise") {
                    send(.loop(.quantise(track: part, scene: scene)))
                }
                Toggle("Play Once", isOn: Binding(
                    get: { clip.once },
                    set: { _ in send(.loop(.playOnce(track: part, scene: scene))) }
                ))
            }
            if clip.canDouble {
                Button("Double") { send(.loop(.double(track: part, scene: scene))) }
            }
            if clip.state != .empty, clip.state != .armed, clip.state != .recording {
                Button("Rename…") { rename() }
            }
            if clip.state != .empty {
                Button("Record Again") { send(.loop(.recordClip(track: part, scene: scene))) }
                Button("Clear", role: .destructive) { send(.loop(.clear(track: part, scene: scene))) }
            }
        }
        .help(help)
    }

    private var waiting: Bool { clip.state == .queued || clip.state == .armed }

    /// Where its line counts from and how long it is, in ticks: its loop
    /// as it plays or records; waiting to, the time to its launch point.
    private func line(_ clock: ClockView) -> (UInt32, UInt32)? {
        // Recording free, as long as it's let run: a bar at a time.
        if free, clip.state == .recording, let from = clip.from { return (from, clock.ticksPerBar) }
        // Counting in: from Record to where it records.
        if clip.state == .armed, let countIn = clip.countIn, countIn.to > countIn.from {
            return (countIn.from, countIn.to - countIn.from)
        }
        if let from = clip.from { return (from, clip.length) }
        return waiting ? (0, clock.quantum) : nil
    }
    private var lit: Bool {
        [.recording, .armed].contains(clip.state) || ready == false && [.playing, .ending].contains(clip.state)
    }

    /// Playing, but the P-6 is stopped: it plays again from its Start.
    private var ready: Bool { clock == nil && [.playing, .ending].contains(clip.state) }

    private var fill: some View {
        RoundedRectangle(cornerRadius: GoKeys.radius).fill(color)
    }

    private var color: Color {
        switch clip.state {
        case .empty: pad.dim.opacity(0.12)
        case .stopped, .queued: pad.dim.opacity(0.4)
        case .playing, .ending: ready ? pad.dim.opacity(0.4) : pad.text.opacity(0.85)
        case .armed, .recording: GoKeys.accent
        }
    }

    @ViewBuilder private var label: some View {
        switch clip.state {
        case .empty: EmptyView()
        case .recording:
            HStack(spacing: GoKeys.tight) {
                Image(systemName: "record.circle.fill").font(.system(size: GoKeys.t(11))).foregroundStyle(GoKeys.text)
                if let clock, let from = clip.from {
                    // The bar it's on: its length, if ended now; of how many,
                    // with a set length.
                    TimelineView(.animation(minimumInterval: 1 / 10)) { timeline in
                        let ticks = clock.ticks(at: timeline.date) - Double(from)
                        let bar = min(max(Int(ticks / Double(max(clock.ticksPerBar, 1))) + 1, 1), Int(clip.bars))
                        Text(free ? "\(bar)" : "\(bar)/\(clip.bars)")
                            .goKeys(.readout, color: GoKeys.text)
                    }
                }
            }
        case .armed:
            Image(systemName: "record.circle.fill").font(.system(size: GoKeys.t(11))).foregroundStyle(GoKeys.text)
        case .playing where clip.overdub:
            HStack(spacing: GoKeys.tight) {
                Image(systemName: "record.circle.fill").font(.system(size: GoKeys.t(11))).foregroundStyle(GoKeys.accent)
                Text(clip.name.isEmpty ? "\(clip.bars)" : clip.name).goKeys(.readout, color: GoKeys.text).lineLimit(1)
            }
        default:
            HStack(spacing: GoKeys.tight) {
                if lit || ready {
                    Image(systemName: "play.fill").font(.system(size: GoKeys.t(9)))
                        .foregroundStyle(ready ? pad.text : GoKeys.text)
                }
                Text(clip.name.isEmpty ? "\(clip.bars)" : clip.name)
                    .goKeys(.readout, color: lit ? GoKeys.text : pad.text)
                    .lineLimit(1)
                if clip.once {
                    // A one-shot: plays once.
                    Image(systemName: "1.circle").font(.system(size: GoKeys.t(10)))
                        .foregroundStyle(lit ? GoKeys.text : pad.text)
                }
            }
        }
    }

    private var help: String {
        switch clip.state {
        case .empty where armed: tip("An empty slot, on an armed part.", "Click to record here from the next bar.")
        case .empty: tip("An empty slot: its part isn't armed.", "Click to stop the part, at the next bar; arm it to record here.")
        case .stopped where clip.once: tip("A \(clip.bars)-bar one-shot: it plays once, then its part goes back to what it played.", "Click to play it from the next bar. Press F, or right-click, to make it loop.")
        case .stopped: tip((clip.name.isEmpty ? "" : "\(clip.name): ") + "a \(clip.bars)-bar loop.", "Click to play it from the next bar. Press F, or right-click, to make it play once; right-click to double or clear it.")
        case .queued: tip("Plays from the next launch point, as its line fills.", "Right-click to clear it.")
        case .armed: tip("Records once its line fills: at the next launch point, or the one after if that's under half of one away, to count in. A note played just before counts as on it.", "Click to cancel.")
        case .recording: tip("Recording: the number is the bar it's on, of how many with a set length.", "Click, or press R, to end it at the next bar line and play it; S to end it and stop.")
        case .playing where clip.overdub: tip("Overdubbing: the P-6's notes are added on top.", "Press O, or right-click, to stop overdubbing.")
        case .playing where ready: tip("Ready: plays from the top when the P-6 starts.", "Right-click to stop it, overdub later, double or clear it.")
        case .playing where clip.once: tip("Playing once, then its part goes back to what it played.", "Press F, or right-click, to keep it looping.")
        case .playing: tip("Playing \(clip.bars) bars.", "Press O, or right-click, to overdub; D, or right-click, to double it; right-click to record again or clear it.")
        case .ending: tip("Stops at the next bar.", "Click to keep it playing.")
        }
    }
}

/// Its content shown on the beat and faint off it, while the P-6 plays.
private struct Blink<Content: View>: View {
    let clock: ClockView?
    @ViewBuilder let content: () -> Content

    var body: some View {
        if let clock {
            TimelineView(.animation(minimumInterval: 1 / 15)) { timeline in
                let beat = clock.beats(at: timeline.date)
                content().opacity(beat - beat.rounded(.down) < 0.5 ? 1 : 0.35)
            }
        } else {
            content().opacity(0.6)
        }
    }
}

/// The line along a lane's foot: how far round its loop is (recording: how
/// much is recorded), counted on from the clock each frame and drawn as a
/// scale, so no layout runs as it moves.
private struct LoopLine: View {
    let clock: ClockView
    let from: UInt32
    let length: UInt32
    let color: Color

    var body: some View {
        TimelineView(.animation) { timeline in
            Rectangle()
                .fill(color)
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
        return CGFloat(into.truncatingRemainder(dividingBy: loop) / loop)
    }
}
#endif
