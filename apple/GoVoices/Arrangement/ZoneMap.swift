import App
import SwiftUI

/// The arrangement, the screen's centre: one lane per part across the
/// keyboard's keys, each part a band from its lowest to its highest key,
/// the selected one lit and twice as tall, with its sound's star and Edit. Tap a band
/// to pick sounds for that part, double-tap to edit it; drag either end to
/// move that end, or the middle to move the whole band. Each part's keys
/// move on their own: overlapping bands are layered.
struct ZoneMap: View {
    let layout: LayoutView
    /// The selected part's sound.
    let current: CurrentView?
    /// The Edit panel is open.
    let editorOpen: Bool
    let send: (Event) -> Void

    private var keyboard: KeyAxis { KeyAxis(first: layout.first, last: layout.last) }

    // Every row (the lanes, Add part and the keyboard) a row high, a gap
    // apart.
    var body: some View {
        VStack(spacing: GoKeys.gap) {
            ForEach(layout.zones, id: \.part) { zone in
                ZoneLane(zone: zone, current: zone.editing ? current : nil, others: layout.zones.filter { $0.part != zone.part },
                         canAdd: layout.canAdd, editorOpen: editorOpen, keyboard: keyboard, send: send)
            }
            if layout.canAdd {
                AddPartLane(send: send)
            }
            // Right under the lanes, so their ends line up with keys.
            KeyRuler(ticks: layout.ticks, keyboard: keyboard)
        }
        .fixedSize(horizontal: false, vertical: true)
    }
}

/// `+ Add part`, an empty lane under the parts: adds a part on every key,
/// over the others.
struct AddPartLane: View {
    let send: (Event) -> Void

    var body: some View {
        Button { send(.addPart) } label: {
            HStack(spacing: GoKeys.tight) {
                Image(systemName: "plus").font(.system(size: GoKeys.t(10), weight: .bold))
                Text("Add part").font(GoKeysText.name.font)
                Spacer(minLength: 0)
            }
            .foregroundStyle(GoKeys.dim)
            .padding(.horizontal, GoKeys.gap)
            .frame(maxWidth: .infinity, minHeight: GoKeys.row, maxHeight: GoKeys.row)
            .overlay {
                DottedOutline()
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(tip("A new part, on every key, over the others.", "Click to add it."))
        .accessibilityHint("Adds a part on every key, over the others")
    }
}

/// The octaves marked under the lanes, drawn on a keyboard.
struct KeyRuler: View {
    let ticks: [NoteTick]
    let keyboard: KeyAxis

    var body: some View {
        GeometryReader { proxy in
            let width = proxy.size.width
            let key = keyboard.keyWidth(width)
            ZStack(alignment: .topLeading) {
                Rectangle().fill(GoKeys.keys)
                // Black keys over the white.
                ForEach(keyboard.first ... keyboard.last, id: \.self) { note in
                    if [1, 3, 6, 8, 10].contains(note % 12) {
                        Rectangle().fill(GoKeys.keysBlack)
                            .frame(width: key, height: proxy.size.height * 0.5)
                            .offset(x: keyboard.x(note, width: width))
                    }
                }
                // Under the black keys; the last kept inside the end.
                ForEach(ticks, id: \.note) { tick in
                    Text(tick.label)
                        .goKeys(.tick, color: GoKeys.keysBlack)
                        .fixedSize()
                        .offset(
                            x: min(keyboard.x(Int(tick.note), width: width) + 2, width - GoKeys.t(18)),
                            y: proxy.size.height * 0.52
                        )
                }
            }
        }
        .frame(height: GoKeys.row)
        .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        .accessibilityHidden(true)
    }
}

/// One part's lane: its band, over the keys it plays.
struct ZoneLane: View {
    let zone: ZoneView
    /// Its sound, if it's the selected part's.
    let current: CurrentView?
    /// The other parts, to copy its settings to.
    let others: [ZoneView]
    /// Room for another part, to duplicate this one.
    let canAdd: Bool
    let editorOpen: Bool
    let keyboard: KeyAxis
    let send: (Event) -> Void

    /// With other parts, it can be heard alone.
    private var soloable: Bool { !others.isEmpty }
    /// Silent: muted, or another part soloed.
    private var silent: Bool { zone.muted || others.contains { $0.soloed } }

    /// What's being dragged, and the key it's on, while dragging.
    @State private var dragging: (grip: RangeGrip.Grip, at: Int)?
    /// When the band was last tapped, for a double tap.
    @State private var tapped: Date?

    private var range: RangeGrip { RangeGrip(keyboard: keyboard, low: zone.low, high: zone.high) }

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            ZStack(alignment: .topLeading) {
                // Keys the part doesn't play: nothing drawn, still a drag
                // target.
                Color.clear
                band(in: size)
            }
            .contentShape(Rectangle())
            .gesture(drag(in: size))
            .rangeCursor { range.grab(at: $0, width: size.width) }
        }
        // The selected part twice as tall: its sound on two lines, and Edit.
        .frame(height: zone.editing ? GoKeys.row * 2 + GoKeys.gap : GoKeys.row)
        .contextMenu {
            Button("Edit \(zone.title)") { send(.openEditor(zone.part)) }
            Button(zone.muted ? "Unmute \(zone.title)" : "Mute \(zone.title)") { send(.mutePart(zone.part)) }
            if soloable {
                Button(zone.soloed ? "Unsolo \(zone.title)" : "Solo \(zone.title)") { send(.soloPart(zone.part)) }
            }
            if soloable {
                Button(zone.midiOnly ? "Play \(zone.title) from the Keys" : "Play \(zone.title) from MIDI Only") {
                    send(.midiOnlyPart(zone.part))
                }
                .disabled(!zone.midiOnly && !zone.canMidiOnly)
            }
            Button("Duplicate \(zone.title)") { send(.duplicatePart(zone.part)) }
                .disabled(!canAdd)
            copyMenu
            if let remove = zone.remove {
                Button(remove, role: .destructive) { send(.removePart(zone.part)) }
            }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(zone.title), \(zone.sound)")
        .accessibilityValue(zone.keys)
        .accessibilityAddTraits(zone.editing ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { send(.editPart(zone.part)) }
        .accessibilityAction(named: "Edit") { send(.openEditor(zone.part)) }
        .accessibilityAction(named: zone.muted ? "Unmute" : "Mute") { send(.mutePart(zone.part)) }
        .accessibilityAction(named: zone.soloed ? "Unsolo" : "Solo") { send(.soloPart(zone.part)) }
        .accessibilityAction(named: zone.midiOnly ? "Play from the keys" : "Play from MIDI only") {
            send(.midiOnlyPart(zone.part))
        }
        .accessibilityActions {
            if canAdd {
                Button("Duplicate \(zone.title)") { send(.duplicatePart(zone.part)) }
            }
            ForEach(others, id: \.part) { other in
                Button("Copy Settings to \(name(other))") { copy(to: other) }
            }
            if let current {
                Button(current.favourite ? "Remove from Favourites" : "Add to Favourites") {
                    send(.toggleFavourite(current.id))
                }
            }
        }
    }

    /// Copy Settings to, with each other part: its Part-tab settings, not
    /// its sound, layers or keys. None with only one part.
    @ViewBuilder
    private var copyMenu: some View {
        if !others.isEmpty {
            Menu("Copy Settings to") {
                ForEach(others, id: \.part) { other in
                    Button(name(other)) { copy(to: other) }
                }
            }
        }
    }

    private func copy(to other: ZoneView) {
        send(.copyPartSettings(from: zone.part, to: other.part))
    }

    /// Another part by its number, as on its lane, and its sound's name.
    private func name(_ other: ZoneView) -> String {
        "[\(other.part + 1)] \(other.sound)"
    }

    private func band(in size: CGSize) -> some View {
        let (from, to) = range.edges(width: size.width)
        // The selected part lit, as the keyboard's display; the others in
        // its silver pads.
        let pad: Pad = zone.editing ? GoKeys.look.lit : .silver
        let dim = pad.dim
        return ZStack(alignment: .leading) {
            // The lane's tooltip on its fill, not around the lane: there it
            // would hide its buttons' own.
            PadFill(pad: pad)
                .help(tip(
                    "\(zone.title): \(zone.sound) · \(zone.keys).",
                    "Click to pick its sound; double-click to edit it. Drag an end to set its keys, or the middle to move them."
                ))
            if zone.editing {
                selected(pad)
            } else {
                line(pad)
            }
            GripMarks(color: dim)
        }
        .frame(width: max(to - from, 4), height: size.height)
        .clipped()
        // Muted, or another part soloed: faded, so it reads as off at a
        // glance.
        .opacity(silent ? GoKeys.off : 1)
        .offset(x: from)
    }

    /// The selected part: its sound, category and star over its keys; Edit
    /// at its end.
    private func selected(_ pad: Pad) -> some View {
        HStack(spacing: GoKeys.gap) {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
                    Text(number).goKeys(.readout, color: pad.dim)
                    // The strips' own type, larger: it leads, without
                    // competing with the preset's title.
                    Text(zone.sound)
                        .font(.ui(21, weight: .semibold, relativeTo: .title3))
                        .foregroundStyle(pad.text)
                        .lineLimit(1)
                        .layoutPriority(2)
                    if !zone.category.isEmpty {
                        Text(zone.category).goKeys(.detail, color: pad.dim).lineLimit(1)
                    }
                    if let current {
                        StarButton(on: current.favourite, color: current.favourite ? pad.text : pad.dim) {
                            send(.toggleFavourite(current.id))
                        }
                    }
                }
                Text(keys)
                    .goKeys(.readout, color: dragging == nil ? pad.dim : pad.text)
                    .lineLimit(1)
            }
            Spacer(minLength: 0)
            Button { send(.toggleEditor) } label: {
                Text(caps: "Edit").font(GoKeysText.label.font).tracking(GoKeysText.label.tracking)
            }
            .buttonStyle(OutlineButtonStyle(pad: pad, on: editorOpen))
            .keyboardShortcut("e", modifiers: .command)
            .help(editorOpen
                ? tip("The Edit panel, open for this part.", "Click, or press ⌘E, to close it.")
                : tip("This part's settings, its sound's and its layers'.", "Click, or press ⌘E, to edit them."))
            .accessibilityLabel("Edit")
            .accessibilityAddTraits(editorOpen ? .isSelected : [])
            if soloable {
                midiButton(pad)
                soloButton(pad)
            }
            muteButton(pad)
        }
        .padding(.leading, GoKeys.page)
        // Clear of the end's grip.
        .padding(.trailing, GoKeys.page + GoKeys.tight)
    }

    /// Its keys, and its octave shift if it has one: `From C4 · Oct +1`.
    /// Played only from MIDI, the channel that plays it instead.
    private var keys: String {
        if zone.midiOnly { return "MIDI only · Channel \(zone.part + 1)" }
        return switch zone.octave {
        case 0: zone.keys
        case let shift: "\(zone.keys) · Oct \(shift > 0 ? "+" : "−")\(abs(shift))"
        }
    }

    /// Its number, `[1]`: the key that selects it.
    private var number: String { "[\(zone.part + 1)]" }

    /// Another part, on one line: its sound and category, and its keys.
    private func line(_ pad: Pad) -> some View {
        HStack(spacing: GoKeys.gap) {
            Text(number).goKeys(.readout, color: pad.dim)
            Text(zone.sound)
                .font(GoKeysText.name.font)
                .foregroundStyle(pad.text)
                .lineLimit(1)
                .layoutPriority(2)
            if !zone.category.isEmpty {
                Text(zone.category).goKeys(.detail, color: pad.dim).lineLimit(1)
            }
            Spacer(minLength: 0)
            // The core's words for its keys, updated as it moves.
            Text(keys)
                .goKeys(.readout, color: dragging == nil ? pad.dim : pad.text)
                .lineLimit(1)
                .layoutPriority(dragging == nil ? 0 : 3)
            if soloable {
                midiIcon(pad)
                soloIcon(pad)
            }
            muteIcon(pad)
        }
        .padding(.leading, GoKeys.gap)
        // Clear of the end's grip.
        .padding(.trailing, GoKeys.gap)
    }

    /// Mutes the part, or unmutes it: a round outline like Edit's, filled
    /// while it's muted.
    private func muteButton(_ pad: Pad) -> some View {
        Button { send(.mutePart(zone.part)) } label: {
            Image(systemName: speaker).font(.system(size: GoKeys.t(14), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: zone.muted))
        .mute(zone)
    }

    /// The same on another part's line: just the speaker, lit while muted.
    private func muteIcon(_ pad: Pad) -> some View {
        Button { send(.mutePart(zone.part)) } label: {
            Image(systemName: speaker)
                .font(.system(size: GoKeys.t(12), weight: .semibold))
                .foregroundStyle(zone.muted ? pad.text : pad.dim)
                .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .mute(zone)
    }

    /// Plays the part only from MIDI on its channel, not the keys, or from
    /// the keys again: a round outline like Mute's, filled while it's
    /// MIDI only.
    private func midiButton(_ pad: Pad) -> some View {
        Button { send(.midiOnlyPart(zone.part)) } label: {
            Image(systemName: Self.midi).font(.system(size: GoKeys.t(14), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: zone.midiOnly))
        // Faded, not disabled, so its tooltip still says why.
        .opacity(midiAvailable ? 1 : GoKeys.off)
        .midiOnly(zone)
    }

    /// The same on another part's line: just the plug, lit while MIDI only.
    private func midiIcon(_ pad: Pad) -> some View {
        Button { send(.midiOnlyPart(zone.part)) } label: {
            Image(systemName: Self.midi)
                .font(.system(size: GoKeys.t(12), weight: .semibold))
                .foregroundStyle(zone.midiOnly ? pad.text : pad.dim)
                .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .opacity(midiAvailable ? 1 : GoKeys.off)
        .midiOnly(zone)
    }

    /// It can be switched: it's MIDI only, or another part has the keys.
    private var midiAvailable: Bool { zone.midiOnly || zone.canMidiOnly }

    private static let midi = "cable.connector"

    /// Solos the part, the only one heard, or unsolos it: a round outline
    /// like Mute's, filled while it's soloed.
    private func soloButton(_ pad: Pad) -> some View {
        Button { send(.soloPart(zone.part)) } label: {
            Image(systemName: "headphones").font(.system(size: GoKeys.t(14), weight: .semibold))
        }
        .buttonStyle(OutlineButtonStyle(pad: pad, on: zone.soloed))
        .solo(zone)
    }

    /// The same on another part's line: just the headphones, lit while
    /// soloed.
    private func soloIcon(_ pad: Pad) -> some View {
        Button { send(.soloPart(zone.part)) } label: {
            Image(systemName: "headphones")
                .font(.system(size: GoKeys.t(12), weight: .semibold))
                .foregroundStyle(zone.soloed ? pad.text : pad.dim)
                .frame(width: GoKeys.s(24), height: GoKeys.s(24))
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .solo(zone)
    }

    /// How soon a second tap makes a double tap: on the Mac, its own
    /// double-click speed.
    private static var doubleTap: TimeInterval {
        #if os(macOS)
        NSEvent.doubleClickInterval
        #else
        0.35
        #endif
    }

    private var speaker: String { zone.muted ? "speaker.slash.fill" : "speaker.wave.2.fill" }

    private func drag(in size: CGSize) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { gesture in
                guard let step = range.step(from: gesture.startLocation.x, to: gesture.location.x, width: size.width, held: dragging) else { return }
                dragging = step
                let (low, high) = range.ends(step.grip, at: step.at, low: Int(zone.low), high: Int(zone.high))
                send(.setKeys(part: zone.part, low: UInt8(low), high: UInt8(high)))
            }
            .onEnded { _ in
                defer { dragging = nil }
                guard dragging == nil else { return }
                if let tapped, Date().timeIntervalSince(tapped) < Self.doubleTap {
                    self.tapped = nil
                    send(.openEditor(zone.part))
                } else {
                    tapped = Date()
                    send(.editPart(zone.part))
                }
            }
    }
}
