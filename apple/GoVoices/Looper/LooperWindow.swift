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
    /// Whether it's on the screen, however it was opened.
    @MainActor static private(set) var isShown = false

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
    private var target: UInt8? { rows.first { $0 == selection } }

    /// The tracks that can be selected, top to bottom: those in use. ↑ ↓
    /// pass over the rest.
    private var rows: [UInt8] { looper.tracks.indices.map { UInt8($0) }.filter(inUse) }

    /// Whether a track shows its name and buttons: there's a part to play
    /// it, or, with none, something on it still to stop, disarm or unmute.
    private func inUse(_ part: UInt8) -> Bool {
        let track = looper.tracks[Int(part)]
        return zones.contains { $0.part == part } || track.armed || track.muted
            || track.clips.contains { $0.state != .empty }
    }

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
                        inUse: inUse(part),
                        lengths: looper.lengths,
                        selected: target == part,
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
            Self.isShown = true
            send(.showLooper(true))
            focused = true
            // An armed part to start on, as the P-6 plays it.
            selection = looper.tracks.firstIndex { $0.armed }.map(UInt8.init)
        }
        .onDisappear {
            Self.isShown = false
            send(.showLooper(false))
        }
        // Its row gone blank (its part removed, say): not selected again
        // when it's back.
        .onChange(of: rows) { selection = target }
        .onChange(of: looper.on) { _, on in
            if !on { dismissWindow(id: Self.id) }
        }
        .nameAlert(Wording.Looper.renameClip, item: $renaming, name: $draft, message: Wording.Looper.renameClipMessage) { clip, name in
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
            selection = rows.last { $0 < selected ?? .max } ?? selected
            return .handled
        case .downArrow:
            selection = rows.first { row in selected.map { row > $0 } ?? true } ?? selected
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
            // Whose clock it follows, only when not its own: the P-6's, so
            // there's no Play. Apart from the transport, as the settings on
            // the right are from each other.
            if looper.connected {
                Text(Wording.p6).goKeys(.part)
                    .padding(.trailing, GoKeys.section)
            }
            // The app's own clock is started here; a P-6 starts itself.
            if !looper.connected { play }
            // Moving while it plays, resting while stopped: the state's
            // only sign with a P-6, so said to VoiceOver.
            BeatDots(clock: looper.clock)
                .accessibilityElement()
                .accessibilityLabel(Wording.Looper.state(playing: looper.playing))
            if looper.connected {
                // The P-6 leads: its tempo, read only.
                Text(Wording.bpm(looper.bpm)).goKeys(.readout, color: GoKeys.dim)
            } else {
                tempo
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
        return HeaderSwitch(label: Wording.Looper.granular, on: on) { send(.loop(.setGranular(!on))) }
            .help(Wording.Looper.granularTip(on, connected: looper.connected))
    }

    /// With no P-6: the app's own clock, started and stopped here, at the
    /// keyboard's tempo.
    private var play: some View {
        let on = looper.playing
        // An action, saying what it does; whether it's playing, the beat
        // dots show.
        return Button(Wording.Looper.play(on)) { send(.loop(.play(!on))) }
            .buttonStyle(PadButtonStyle(size: .compact))
            .help(Wording.Looper.playTip(on))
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
        .help(Wording.Looper.tempoTip)
    }

    /// The click, on the Mac: each beat while playing, louder on a bar's
    /// first. A switch.
    private var click: some View {
        let on = looper.click
        return HeaderSwitch(label: Wording.Looper.click, on: on) { send(.loop(.click(!on))) }
            .help(Wording.Looper.clickTip(on))
    }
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
            CellLabel(text: Wording.Looper.launch)
            // In bars, of four beats.
            ChoicePads(
                choices: choices.map { .init(value: $0, label: $0 < 4 ? Wording.Looper.halfBar : Wording.bars(Int($0 / 4))) },
                picked: beats,
                size: .compact,
                set: set
            )
        }
        .help(Wording.Looper.launchTip)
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

    private var dot: CGFloat { GoKeys.dot }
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
            CellLabel(text: Wording.Looper.scenes)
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
                    .help(Wording.Looper.sceneTip(scene, title: title))
                }
            }
            .nameAlert(
                Wording.Looper.renameScene, item: $renaming, name: $name,
                placeholder: Wording.Looper.scene(renaming ?? 0), message: Wording.Looper.renameSceneMessage
            ) { scene, name in send(.loop(.nameScene(scene: UInt8(scene), name: name))) }
            Button { send(.loop(.stopAll)) } label: {
                Text(caps: Wording.Looper.stopClips).goKeysType(.label)
            }
            .buttonStyle(PadButtonStyle(on: false, size: .compact))
            .frame(width: Columns.buttons, alignment: .trailing)
            .help(Wording.Looper.stopClipsTip)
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
    /// Whether its name and buttons show, and it can be selected; if not,
    /// its slots alone, which do nothing.
    let inUse: Bool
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
        a.part == b.part && a.track == b.track && a.inUse == b.inUse && a.lengths == b.lengths && (a.zone == nil) == (b.zone == nil) && a.zone?.sound == b.zone?.sound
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
            // The name's and the buttons' room kept when they don't show,
            // so the clips line up.
            ZStack {
                Color.clear
                if inUse { name }
            }
            .frame(width: Columns.name)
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
            .allowsHitTesting(inUse)
            .accessibilityHidden(!inUse)
            ZStack(alignment: .trailing) {
                Color.clear
                if inUse { buttons }
            }
            .frame(width: Columns.buttons)
        }
        .frame(height: Columns.row)
        // No part to play it: its slots alone, faded, the grid whole
        // (with its name and buttons only if it's in use).
        .opacity(zone == nil ? GoKeys.off : 1)
    }

    /// Its name: the part's number, sound and category, and under them
    /// where it records from and how long; on the page, or on its lit pad
    /// while selected. Click to select it.
    private var name: some View {
        VStack(alignment: .leading, spacing: 0) {
            PartHeading(
                part: part, sound: zone.map { Wording.sound($0.sound) } ?? Wording.Looper.noPart, category: zone?.category ?? "",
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
        .help(Wording.Looper.trackTip(part, armed: track.armed, selected: selected))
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
    private var recordTip: String { Wording.Looper.recordTip(recording: recording, cursor: false) }

    private var cursorRecordTip: String { Wording.Looper.recordTip(recording: recording, cursor: true) }

    private var armTip: String { Wording.Looper.armTip(armed: track.armed, fromKeys: track.fromKeys) }

    private var captureTip: String { Wording.Looper.captureTip }

    private var stopTip: String { Wording.Looper.stopTip }

    /// Its length, as the menu and lane say it.
    private static func lengthName(_ bars: UInt8) -> String {
        switch bars {
        case 0: Wording.Looper.anyLength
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
            Section(Wording.Looper.source) {
                MenuChoice(title: Wording.p6, selected: !track.fromKeys) {
                    if track.fromKeys { send(.loop(.fromKeys(part))) }
                }
                MenuChoice(title: Wording.Looper.keysSource(part), selected: track.fromKeys) {
                    if !track.fromKeys { send(.loop(.fromKeys(part))) }
                }
            }
        }
        Section(Wording.Looper.length) {
            ForEach(lengths + [0], id: \.self) { bars in
                MenuChoice(title: bars == 0 ? Wording.Looper.anyLengthItem : Self.lengthName(bars), selected: track.length == bars) {
                    send(.loop(.setLength(track: part, bars: bars)))
                }
            }
        }
    }

    /// Its source and length, as the parts lanes say theirs: "From P-6 ·
    /// Any length"; with no P-6, the length alone, the source always the
    /// keys.
    private var settingsText: String {
        Wording.Looper.settings(fromKeys: p6 ? track.fromKeys : nil, length: track.length)
    }

    private var muteTip: String { Wording.Looper.muteTip(track.muted) }

    private var recording: Bool { track.state == .armed || track.state == .recording }
    private var overdubbing: Bool { track.clips.contains { $0.overdub } }

    private var overdubTip: String { Wording.Looper.overdubTip(overdubbing) }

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
                Button(clip.quantised ? Wording.Looper.undoQuantise : Wording.Looper.quantise) {
                    send(.loop(.quantise(track: part, scene: scene)))
                }
            }
            if clip.canDouble {
                Button(Wording.Looper.double) { send(.loop(.double(track: part, scene: scene))) }
            }
            if clip.state != .empty {
                Button(Wording.Looper.recordAgain) { send(.loop(.recordClip(track: part, scene: scene))) }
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

    private var help: String { Wording.Looper.slotTip(clip, armed: armed, ready: ready) }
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
