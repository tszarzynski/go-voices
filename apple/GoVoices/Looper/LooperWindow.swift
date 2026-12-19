import App
import SwiftUI

#if os(macOS)
/// The looper, as a simple session: a P-6 on USB records its granular
/// notes into clips, a track of clips for each GO:KEYS part and a column
/// for each scene. Each track in three columns: its name on a pad, lit while
/// selected; its clips, on the page, the main thing; its buttons, bare.
///
/// The core redraws once a bar at most; between, the beat dots and each
/// lane's line count on by themselves from the bar's `ClockView`, in a
/// timeline of their own, so nothing else redraws as the music plays.
struct LooperWindow: View {
    let looper: LooperView
    /// The parts' sounds, for each track's name.
    let zones: [ZoneView]
    let send: (Event) -> Void

    static let id = "looper"

    @Environment(\.dismissWindow) private var dismissWindow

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
            VStack(spacing: GoKeys.gap) {
                SceneRow(names: looper.scenes, send: send)
                    .equatable()
                ForEach(Array(looper.tracks.enumerated()), id: \.offset) { index, track in
                    let part = UInt8(index)
                    TrackLane(
                        part: part,
                        track: track,
                        zone: zones.first { $0.part == part },
                        lengths: looper.lengths,
                        selected: selection == part,
                        cursor: target == part ? cursor : nil,
                        clock: looper.clock,
                        p6: looper.connected,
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
            .padding(GoKeys.section)
        }
        .toolWindow(WindowSize.looper)
        .goKeysWindow(on: GoKeys.background)
        .focusable()
        .focusEffectDisabled()
        .focused($focused)
        .onAppear {
            // Switched off (in About): not shown, as when reopened at launch.
            guard looper.on else { return dismissWindow(id: Self.id) }
            focused = true
            // An armed part to start on, as the P-6 plays it.
            selection = looper.tracks.firstIndex { $0.armed }.map(UInt8.init)
        }
        .onChange(of: looper.on) { _, on in
            if !on { dismissWindow(id: Self.id) }
        }
        .nameAlert("Rename Clip", item: $renaming, name: $draft, message: "Shown in its slot. Empty for none.") { clip, name in
            send(.loop(.nameClip(track: clip.part, scene: clip.scene, name: name)))
        }
        .onTapGesture { focused = true }
        .onKeyPress(action: key)
    }

    /// The keys: 1–8 launch scenes; ↑ ↓ select a part and ← → move the clip
    /// cursor on it, Return launching that clip and ⌫ deleting it; R
    /// records, O overdubs, D doubles the clip, F makes it a one-shot (a
    /// fill), Q quantises it (or undoes that), C captures what was just
    /// played into it (or the first empty slot), A arms the part (⇧A
    /// with the others), N names the clip, K records the part from the
    /// GO:KEYS (or the P-6 again), S stops the part (⇧S all), M
    /// mutes it; G switches the granular sound; Space starts or stops the
    /// app's own clock, with no P-6; Esc selects none.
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
        case .space where !looper.connected:
            return loop(.play(!looper.playing))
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
        case "d": return loop(.double(track: selected, scene: UInt8(cursor)))
        case "f": return loop(.playOnce(track: selected, scene: UInt8(cursor)))
        case "q": return loop(.quantise(track: selected, scene: UInt8(cursor)))
        case "k": return loop(.fromKeys(selected))
        default: return .ignored
        }
    }
}

/// What leads: the P-6, its state, the beat and its granular sound; or,
/// with none, the app's own clock at the keyboard's tempo, started here.
private struct LooperHeader: View, Equatable {
    let looper: LooperView
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool { a.looper == b.looper }

    var body: some View {
        WindowHeader {
            Text(looper.connected ? "P-6" : "GO:KEYS").goKeys(.part)
            // Its state, read only, in the same place either way.
            Text(state).goKeys(.readout, color: GoKeys.dim)
            if looper.connected {
                // The P-6 leads: its tempo, read only.
                Text("· \(Wording.bpm(looper.bpm))").goKeys(.readout, color: GoKeys.dim)
                BeatDots(clock: looper.clock)
            } else {
                // The app's own clock: started and set here.
                play
                tempo
                BeatDots(clock: looper.clock)
            }
        } trailing: {
            // Settings, apart from the transport: the P-6's granular sound
            // or the click, then launch.
            Group { if looper.connected { granular } else { click } }
                .padding(.trailing, GoKeys.section)
            Quantise(beats: looper.quantise, choices: looper.quantises) { send(.loop(.setQuantise($0))) }
        }
    }

    /// The P-6's own granular sound, a switch. Arming a track for the P-6
    /// switches it off.
    private var granular: some View {
        let on = looper.granular
        return HeaderSwitch(label: "Granular", on: on) { send(.loop(.setGranular(!on))) }
            .help(tip(
                on ? "Granular: on. The P-6's own granular sound is heard." : "Granular: off. The P-6's own granular sound is silent; its notes still play the armed track.",
                looper.connected ? "\(Wording.tap) to switch it \(on ? "off" : "on"). Arming a track for the P-6 switches it off." : "Connect the P-6 first."
            ))
    }

    /// With no P-6: the app's own clock, started and stopped here, at the
    /// keyboard's tempo.
    private var play: some View {
        let on = looper.playing
        // An action, saying what it does; whether it's playing is the
        // readout's to say.
        return Button(on ? "Stop" : "Play") { send(.loop(.play(!on))) }
            .buttonStyle(PadButtonStyle(size: .compact))
            .help(tip(
                on ? "Playing, at the keyboard's tempo." : "Plays the loops, at the keyboard's tempo. A P-6 connected leads instead.",
                "\(Wording.tap), or press Space, to \(on ? "stop" : "start")."
            ))
    }

    /// The keyboard's tempo, as Devices sets it: a beat a minute at a time.
    private var tempo: some View {
        let bpm = Int(looper.bpm)
        func set(_ value: Int) { send(.setControl(control: .tempo, value: Int16(value))) }
        return PadStepper(
            text: Wording.bpm(looper.bpm),
            size: .compact,
            down: looper.bpm > looper.slowest ? { set(bpm - 1) } : nil,
            up: looper.bpm < looper.fastest ? { set(bpm + 1) } : nil
        )
        .help(tip("Tempo: the keyboard's, as in Devices, for the loops and its effects.", "\(Wording.tap) − or + for a beat a minute slower or faster."))
    }


    /// The click, on the Mac: each beat while playing, louder on a bar's
    /// first. A switch.
    private var click: some View {
        let on = looper.click
        return HeaderSwitch(label: "Click", on: on) { send(.loop(.click(!on))) }
            .help(tip(
                on ? "Click: on. Each beat ticks on the Mac while the loops play, louder on a bar's first." : "Click: off. A tick on the Mac each beat, to play in time with.",
                "\(Wording.tap) to switch it \(on ? "off" : "on")."
            ))
    }

    private var state: String { looper.playing ? "Playing" : "Stopped" }
}

/// A setting in the header that's off or on, as the settings cards' switches:
/// its name as a label, then a pad that says Off or On, silver while on.
private struct HeaderSwitch: View {
    let label: String
    let on: Bool
    let action: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            CellLabel(text: label)
            SwitchPad(name: label, on: on, size: .compact, action: action)
        }
    }
}

/// Launch quantise: clips and scenes start at the next half bar, bar or
/// two bars.
private struct Quantise: View {
    let beats: UInt8
    let choices: [UInt8]
    let set: (UInt8) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            CellLabel(text: "Launch")
            ToggleGroup {
                ForEach(choices, id: \.self) { value in
                    // In bars, of four beats.
                    Button(value < 4 ? "½ bar" : Wording.bars(Int(value / 4))) { set(value) }
                        .buttonStyle(PadButtonStyle(on: beats == value, size: .compact, choice: true))
                        .accessibilityAddTraits(beats == value ? .isSelected : [])
                }
            }
            .fixedSize()
        }
        .help(tip("When clips and scenes start: the next half bar, bar or two bars.", "\(Wording.tap) ½, 1 or 2."))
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
    /// None while stopped: the dots resting on the first beat.
    let clock: ClockView?

    private var dot: CGFloat { GoKeys.s(6) }
    private var step: CGFloat { GoKeys.s(14) }
    private var hop: CGFloat { GoKeys.s(8) }

    var body: some View {
        TimelineView(.animation(paused: clock == nil)) { timeline in
            let beats = clock?.beats(at: timeline.date) ?? 0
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
        // As tall as a dot, so the resting dots sit on the header's line;
        // the hop rises above it.
        .frame(width: dot + step * 3, height: dot, alignment: .bottomLeading)
        .accessibilityHidden(true)
    }
}

/// The widths that line the clip slots up under the scenes: the part's
/// name on the left, its buttons on the right.
/// A track's three columns, the scenes' over them: its name, its clips,
/// its buttons.
private enum Columns {
    /// As wide as the buttons, so the clips sit in the middle.
    @MainActor static var name: CGFloat { buttons }
    /// A track's height: one line, the round buttons' and a little, so
    /// its clips are wide pads.
    @MainActor static var row: CGFloat { GoKeys.s(44) }
    @MainActor static var buttonGap: CGFloat { GoKeys.gap }
    /// Six round buttons, as the keyboard's beside its pads.
    @MainActor static var buttons: CGFloat { GoKeys.s(40) * 6 + buttonGap * 5 }
}

/// The scenes, above the clip slots: each launches its clips on every
/// track at the next bar; Stop Clips stops every track then.
private struct SceneRow: View, Equatable {
    /// The scenes' names; "" for none, shown as its number.
    let names: [String]
    let send: (Event) -> Void

    /// The scene being renamed, and the name typed so far.
    @State private var renaming: Int?
    @State private var name = ""

    nonisolated static func == (a: Self, b: Self) -> Bool { a.names == b.names }

    /// How far a scene's name shrinks to fit.
    private static let shrink = 0.75

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            // Against the buttons it names, not over the tracks' names.
            CellLabel(text: "Scenes")
                .frame(width: Columns.name, alignment: .trailing)
            HStack(spacing: GoKeys.tight) {
                ForEach(Array(names.enumerated()), id: \.offset) { scene, title in
                    Button { send(.loop(.launchScene(UInt8(scene)))) } label: {
                        HStack(spacing: GoKeys.tight) {
                            Image(systemName: Symbol.play).icon(.mark)
                            Text(title.isEmpty ? "\(scene + 1)" : title)
                        }
                        // A long name shrinks a little before it's cut.
                        .minimumScaleFactor(Self.shrink)
                        .frame(maxWidth: .infinity)
                    }
                    // A pad: launching changes the song. Silver, as the
                    // clips it heads.
                    .buttonStyle(PadButtonStyle(size: .compact, pad: .silver))
                    .contextMenu {
                        Button(Wording.Item.rename) {
                            name = title
                            renaming = scene
                        }
                    }
                    .help(tip(
                        "Scene \(scene + 1)\(title.isEmpty ? "" : ", \(title)"): its clip on every track.",
                        "\(Wording.tap), or press \(scene + 1), to play them; tracks with none stop, unless all its clips are fills (play once and go back), which play over the rest. \(Wording.menuFirst) to rename it."
                    ))
                }
            }
            .nameAlert(
                "Rename Scene", item: $renaming, name: $name,
                placeholder: "Scene \((renaming ?? 0) + 1)", message: "Empty for its number."
            ) { scene, name in send(.loop(.nameScene(scene: UInt8(scene), name: name))) }
            Button { send(.loop(.stopAll)) } label: {
                Text(caps: "Stop Clips").goKeysType(.label)
            }
            .buttonStyle(PadButtonStyle(on: false, size: .compact))
            .frame(width: Columns.buttons, alignment: .trailing)
            .help(tip("Stops every track.", "\(Wording.tap), or press ⇧S, to stop them at the next bar."))
        }
    }
}

/// A track, in three columns: its part's name, quiet on the page (lit on
/// a pad while it's the track selected, the only thing that is); its clip
/// slots, the GO:KEYS' dotted pads, under the scenes; then its round
/// buttons, as the keyboard's beside its pads. Every track one line, as
/// tall as the next. Clicking the name selects it.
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
    /// Whether a P-6 is there: with none, every track records the keys.
    let p6: Bool
    /// Selects a part (or none), with the cursor on a clip of it if one's
    /// given.
    let pick: (UInt8?, Int?) -> Void
    /// Names a clip of it.
    let rename: (UInt8) -> Void
    let send: (Event) -> Void

    nonisolated static func == (a: Self, b: Self) -> Bool {
        a.part == b.part && a.track == b.track && a.lengths == b.lengths && a.zone?.sound == b.zone?.sound
            && a.zone?.category == b.zone?.category && a.selected == b.selected
            && a.cursor == b.cursor && a.p6 == b.p6 && (a.idle || a.clock == b.clock)
    }

    /// How much of the wine pad shows behind a name not selected.
    private static let faint = 0.45

    /// The name's pad: lit while selected, the only thing that is.
    private var pad: Pad { Pad.picked(selected) }

    /// Whether nothing on it moves with the clock.
    private nonisolated var idle: Bool { track.state == .empty || track.state == .stopped }

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            name
            HStack(spacing: GoKeys.tight) {
                ForEach(Array(track.clips.enumerated()), id: \.offset) { scene, clip in
                    ClipSlot(
                        clip: clip, clock: clock, cursor: cursor == scene,
                        part: part, scene: UInt8(scene), free: track.length == 0, armed: track.armed,
                        pick: { pick(part, scene) }, rename: { rename(UInt8(scene)) }, send: send
                    )
                }
            }
            // Muted: its clips faded; Mute and the rest stay as they are.
            .opacity(track.muted ? GoKeys.off : 1)
            buttons.frame(width: Columns.buttons, alignment: .trailing)
        }
        .frame(height: Columns.row)
        // No part to play it: all faded.
        .opacity(zone == nil ? GoKeys.off : 1)
    }

    /// Its name: the part's number, sound and category, and under them
    /// where it records from and how long; on the page, or on its lit pad
    /// while selected. Click to select it.
    private var name: some View {
        VStack(alignment: .leading, spacing: 0) {
            PartHeading(
                part: part, sound: zone?.sound ?? "No part", category: zone?.category ?? "",
                faded: zone == nil, pad: selected ? pad : nil
            )
            Text(settingsText).goKeys(.readout, color: selected ? pad.dim : GoKeys.dim)
                .lineLimit(1)
        }
        // Muted: faded; selected, not, as faded on the lit pad it's muddy,
        // and Mute lit and its clips faded say it.
        .opacity(track.muted && !selected ? GoKeys.off : 1)
        .allowsHitTesting(false)
        .padding(.horizontal, GoKeys.page)
        .frame(width: Columns.name, alignment: .leading)
        .frame(maxHeight: .infinity)
        // A faint wine pad, so the wine of its buttons shows this end
        // too; selected, its lit pad.
        .background { PadFill(pad: selected ? pad : .wine).opacity(selected ? 1 : Self.faint) }
        .contentShape(Rectangle())
        .onTapGesture { pick(selected ? nil : part, nil) }
        .contextMenu { inputMenu }
        .help(tip(
            "Part \(Wording.number(Int(part)))'s track" + (track.armed ? ": armed." : "."),
            (selected ? "\(Wording.tap), or press Esc, to deselect." : "\(Wording.tap) to select it: the keys act on it.")
                + " \(Wording.menuFirst) for its source and length."
        ))
    }

    /// Arm, Record, Capture, Overdub, Stop and Mute, round on the page,
    /// the same on every track. Record and Capture use the clip cursor
    /// on the track selected.
    private var buttons: some View {
        let stoppable = !idle
        return HStack(spacing: Columns.buttonGap) {
            icon(Symbol.arm, lit: track.armed) {
                send(.loop(.arm(track: part, add: NSEvent.modifierFlags.contains(.command))))
            }
            .help(armTip)
            icon(Symbol.record, lit: recording, fill: GoKeys.accent) {
                send(.loop(cursor.map { .recordClip(track: part, scene: UInt8($0)) } ?? .record(part)))
            }
            .help(cursor == nil ? recordTip : cursorRecordTip)
            icon(Symbol.capture, lit: false) {
                send(.loop(.capture(track: part, scene: UInt8(cursor ?? 0))))
            }
            .help(captureTip)
            icon(Symbol.overdub, lit: overdubbing) { send(.loop(.overdub(part))) }
                .disabled(track.state != .playing)
                .help(overdubTip)
            icon(Symbol.stop, lit: false) { send(.loop(.stop(part))) }
                .disabled(!stoppable)
                .help(stopTip)
            icon(Symbol.mute(track.muted), lit: track.muted) { send(.loop(.mute(part))) }
                .help(muteTip)
        }
    }

    /// The length for its next recording, in bars.
    private var recordTip: String {
        recording
            ? tip("Record: recording, or waiting for the next bar.", "\(Wording.tap), or press R, to end it at the next bar line and play it; before it starts, to cancel it.")
            : tip(
                "Record: records into this part's first empty slot from the next bar, for its Length, or with Any length until you press Record again (up to 8 bars).",
                "\(Wording.tap), or press R. \(Wording.menuFirst) the part for its source and length."
            )
    }

    private var cursorRecordTip: String {
        recording
            ? tip("Record: recording, or waiting for the next bar.", "\(Wording.tap), or press R, to end it at the next bar line and play it; pressed within a beat after one, it ends at that one. Before it starts, this cancels it.")
            : tip(
                "Record: records into the slot under the cursor (the lighter one) from the next bar, over its clip if it has one, for its Length, or with Any length until you press Record again (up to 8 bars).",
                "\(Wording.tap), or press R. ← → move the cursor."
            )
    }

    private var armTip: String {
        let does = track.fromKeys
            ? "\(Wording.tapping) an empty slot records its part on the GO:KEYS"
            : "the P-6 plays it live, and \(Wording.tapping) an empty slot records it"
        return track.armed
            ? tip("Arm: armed, so \(does).", "\(Wording.tap), or press A, to disarm it.")
            : tip(
                "Arm: \(does). Arming it disarms the other parts with the same source.",
                "\(Wording.tap), or press A. ⌘-\(Wording.tap.lowercased()), or ⇧A, to arm it as well as the others."
            )
    }

    private var captureTip: String {
        tip(
            "Capture MIDI: makes a clip of what you just played, without pressing Record. It runs from the bar line your phrase began on (after a bar or more of silence) to the nearest bar line, up to 8 bars, goes in the slot under the cursor (or the first empty one) and plays straight away, in time.",
            "\(Wording.tap), or press C, just after the phrase."
        )
    }

    private var stopTip: String {
        tip("Stop: stops this part's clip at the next launch point; a recording ends at the next bar line and is kept.", "\(Wording.tap), or press S.")
    }

    /// Its length, as the menu and lane say it.
    private static func lengthName(_ bars: UInt8) -> String {
        switch bars {
        case 0: "Any length"
        default: Wording.bars(Int(bars))
        }
    }

    /// The lane's right-click menu: where it records from and how long.
    /// Its settings, as its buttons have them, then its source and length.
    @ViewBuilder private var inputMenu: some View {
        MenuToggle(Wording.Item.arm, on: track.armed) { send(.loop(.arm(track: part, add: false))) }
        MenuToggle(Wording.Item.mute, on: track.muted) { send(.loop(.mute(part))) }
        Divider()
        // With no P-6, every track records the keys: nothing to choose.
        if p6 {
            Section("Source") {
                MenuChoice(title: "P-6", selected: !track.fromKeys) {
                    if track.fromKeys { send(.loop(.fromKeys(part))) }
                }
                MenuChoice(title: "GO:KEYS, part \(Wording.number(Int(part)))", selected: track.fromKeys) {
                    if !track.fromKeys { send(.loop(.fromKeys(part))) }
                }
            }
        }
        Section("Length") {
            ForEach(lengths + [0], id: \.self) { bars in
                MenuChoice(title: bars == 0 ? "Any Length (Press Record to End)" : Self.lengthName(bars), selected: track.length == bars) {
                    send(.loop(.setLength(track: part, bars: bars)))
                }
            }
        }
    }

    /// Its source and length, as the parts lanes say theirs: "From P-6 ·
    /// Any length", "From GO:KEYS · 4-bar loops".
    private var settingsText: String {
        let length = track.length == 0 ? "Any length" : "\(track.length)-bar loops"
        return "From \(track.fromKeys ? "GO:KEYS" : "P-6") · \(length)"
    }

    private var muteTip: String {
        track.muted
            ? tip("Mute: muted. Its clips keep running in time, unheard.", "\(Wording.tap), or press M, to hear it again.")
            : tip("Mute: silences this part's clips; they keep running in time.", "\(Wording.tap), or press M.")
    }

    private var recording: Bool { track.state == .armed || track.state == .recording }
    private var overdubbing: Bool { track.clips.contains { $0.overdub } }

    private var overdubTip: String {
        overdubbing
            ? tip("Overdub: on. What you play is added to the playing clip, pass after pass.", "\(Wording.tap), or press O, to stop overdubbing.")
            : tip("Overdub: adds what you play on top of the playing clip, pass after pass; its length stays.", "\(Wording.tap), or press O. Only while a clip plays.")
    }

    /// A round button on the page, as the keyboard's: filled while on,
    /// cream or `fill`.
    private func icon(_ name: String, lit: Bool, fill: Color? = nil, action: @escaping () -> Void) -> some View {
        LaneButton(symbol: name, pad: nil, on: lit, round: true, lit: fill, action: action)
    }
}

/// A clip slot, a pad as the keyboard's Loop Mix pads on its panel:
/// empty, unlit; a loop, the GO:KEYS' silver pad with its name and
/// length; playing, brighter, with its line going round, as a pad
/// button lights while on; recording, the brighter red. Waiting
/// for the bar (queued, armed) it blinks with the beat. Right-click to
/// delete it.
private struct ClipSlot: View {
    let clip: ClipView
    let clock: ClockView?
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
                    RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.selectedText.opacity(Self.cursorTint))
                }
                label
            }
            .overlay(alignment: .bottom) {
                if let clock, let (from, length) = line(clock) {
                    LoopLine(clock: clock, from: from, length: length, color: ink)
                    .padding(.horizontal, GoKeys.tight)
                    .padding(.bottom, Self.lineInset)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .contextMenu {
            // Rename — its settings, ticked — what changes it — Delete.
            if clip.state != .empty, clip.state != .armed, clip.state != .recording {
                Button(Wording.Item.rename) { rename() }
                Divider()
            }
            if clip.editable {
                MenuToggle(Wording.Item.playOnce, on: clip.playback != .loops) { send(.loop(.playOnce(track: part, scene: scene))) }
                if clip.playback != .loops {
                    MenuToggle(Wording.Item.thenStop, on: clip.playback == .stops) { send(.loop(.thenStop(track: part, scene: scene))) }
                }
            }
            if clip.state == .playing {
                MenuToggle(Wording.Item.overdub, on: clip.overdub) { send(.loop(.overdub(part))) }
            }
            if clip.editable || clip.state == .playing {
                Divider()
            }
            if clip.editable {
                Button(clip.quantised ? "Undo Quantise" : "Quantise") {
                    send(.loop(.quantise(track: part, scene: scene)))
                }
            }
            if clip.canDouble {
                Button("Double") { send(.loop(.double(track: part, scene: scene))) }
            }
            if clip.state != .empty {
                Button("Record Again") { send(.loop(.recordClip(track: part, scene: scene))) }
                Divider()
                Button(Wording.Item.delete, role: .destructive) { send(.loop(.clear(track: part, scene: scene))) }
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
    /// Playing, but the P-6 is stopped: it plays again from its Start.
    private var ready: Bool { clock == nil && [.playing, .ending].contains(clip.state) }

    @ViewBuilder private var fill: some View {
        switch clip.state {
        // Empty, barely there: a clip stands out from it.
        case .empty: PadFill(pad: .unlit)
        case .stopped, .queued: PadFill(pad: .silver)
        // Heard: brighter; waiting for the P-6 to start, as stopped.
        case .playing, .ending: PadFill(pad: .silver).brightness(ready ? 0 : Self.glow)
        case .armed, .recording: RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.accent)
        }
    }

    /// How much brighter a heard clip's pad is.
    private static let glow = 0.15
    /// Its line's distance from its foot.
    @MainActor private static var lineInset: CGFloat { GoKeys.joined }
    /// How much the cursor lightens the slot it's on.
    private static let cursorTint = 0.25
    /// A loop: on a silver pad.
    private var silver: Bool { [.stopped, .queued, .playing, .ending].contains(clip.state) }

    /// Its words, line and marks: dark on silver, light otherwise.
    private var ink: Color { silver ? Pad.silver.text : GoKeys.text }
    /// Its length, under a name: dim on its fill.
    private var dimInk: Color { silver ? Pad.silver.dim : GoKeys.dim }

    private var playing: Bool { [.playing, .ending].contains(clip.state) }

    /// One layout for every state, small, so the pads lead: marks and
    /// name along the top; at the foot, its length, or the bar it's on.
    @ViewBuilder private var label: some View {
        if clip.state != .empty {
            VStack(alignment: .leading, spacing: 0) {
                HStack(spacing: GoKeys.tight) {
                    if [.armed, .recording].contains(clip.state) || clip.overdub {
                        Image(systemName: Symbol.record).icon(.mark)
                            .foregroundStyle(clip.overdub ? GoKeys.accent : GoKeys.text)
                    } else if playing {
                        Image(systemName: Symbol.play).icon(.mark).foregroundStyle(ink)
                    }
                    if !clip.name.isEmpty {
                        Text(clip.name).goKeys(.readout, color: ink).lineLimit(1)
                    }
                    Spacer(minLength: 0)
                    if clip.playback != .loops {
                        // A one-shot: plays once, then goes back or stops.
                        Image(systemName: clip.playback == .stops ? Symbol.onceThenStop : Symbol.once).icon(.mark).foregroundStyle(ink)
                    }
                }
                Spacer(minLength: 0)
                if clip.state != .armed { position }
            }
            .padding(.horizontal, GoKeys.tight)
            .padding(.top, GoKeys.tight)
            // Room for its line under it.
            .padding(.bottom, Self.lineInset + GoKeys.tight)
        }
    }

    /// Its length; recording, or heard, the bar it's on: of how many, or,
    /// recording free, alone.
    @ViewBuilder private var position: some View {
        let bars = Int(clip.bars)
        if let clock, let from = clip.from, clip.state == .recording || (playing && !ready) {
            TimelineView(.animation(minimumInterval: 1 / 10)) { timeline in
                let ticks = clock.ticks(at: timeline.date) - Double(from)
                let into = clip.state == .recording ? ticks : ticks.truncatingRemainder(dividingBy: Double(max(clip.length, 1)))
                let bar = min(max(Int(into / Double(max(clock.ticksPerBar, 1))) + 1, 1), max(bars, 1))
                Text(free && clip.state == .recording ? "\(bar)" : "\(bar)/\(bars)")
                    .goKeys(.readout, color: clip.state == .recording ? GoKeys.text : dimInk)
            }
        } else {
            Text(Wording.bars(bars)).goKeys(.readout, color: dimInk).lineLimit(1)
        }
    }

    private var help: String {
        switch clip.state {
        case .empty where armed: tip("An empty slot, on an armed part.", "\(Wording.tap) to record here from the next bar.")
        case .empty: tip("An empty slot: its part isn't armed.", "\(Wording.tap) to stop the part, at the next bar; arm it to record here.")
        case .stopped where clip.playback == .stops: tip("A \(clip.bars)-bar ending: it plays once, then its part stops.", "\(Wording.tap) to play it from the next bar; \(Wording.menu) to make it go back to what played instead.")
        case .stopped where clip.playback != .loops: tip("A \(clip.bars)-bar one-shot: it plays once, then its part goes back to what it played.", "\(Wording.tap) to play it from the next bar. Press F, or \(Wording.menu), to make it loop.")
        case .stopped: tip((clip.name.isEmpty ? "" : "\(clip.name): ") + "a \(clip.bars)-bar loop.", "\(Wording.tap) to play it from the next bar. Press F, or \(Wording.menu), to make it play once; \(Wording.menu) to double or delete it.")
        case .queued: tip("Plays from the next launch point, as its line fills.", "\(Wording.menuFirst) to delete it.")
        case .armed: tip("Records once its line fills: at the next launch point, or the one after if that's under half of one away, to count in. A note played just before counts as on it.", "\(Wording.tap) to cancel.")
        case .recording: tip("Recording: the number is the bar it's on, of how many with a set length.", "\(Wording.tap), or press R, to end it at the next bar line and play it; S to end it and stop.")
        case .playing where clip.overdub: tip("Overdubbing: the P-6's notes are added on top.", "Press O, or \(Wording.menu), to stop overdubbing.")
        case .playing where ready: tip("Ready: plays from the top when the P-6 starts.", "\(Wording.menuFirst) to stop it, overdub later, double or delete it.")
        case .playing where clip.playback == .stops: tip("Playing once, then its part stops.", "\(Wording.menuFirst) to make it go back to what played instead.")
        case .playing where clip.playback != .loops: tip("Playing once, then its part goes back to what it played.", "Press F, or \(Wording.menu), to keep it looping.")
        case .playing: tip("Playing \(clip.bars) bars.", "Press O, or \(Wording.menu), to overdub; D, or \(Wording.menu), to double it; \(Wording.menu) to record again or delete it.")
        case .ending: tip("Stops at the next bar.", "\(Wording.tap) to keep it playing.")
        }
    }
}

/// Its content shown on the beat and faint off it, while the P-6 plays.
private struct Blink<Content: View>: View {
    let clock: ClockView?

    /// How faint it is off the beat.
    private static var offBeat: Double { 0.35 }
    @ViewBuilder let content: () -> Content

    var body: some View {
        if let clock {
            TimelineView(.animation(minimumInterval: 1 / 15)) { timeline in
                let beat = clock.beats(at: timeline.date)
                content().opacity(beat - beat.rounded(.down) < 0.5 ? 1 : Self.offBeat)
            }
        } else {
            content().opacity(GoKeys.off)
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
