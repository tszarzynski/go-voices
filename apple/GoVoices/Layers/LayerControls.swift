import App
import SwiftUI

/// The step LFO's steps as bars up or down from a centre line, as a step
/// sequencer draws them: drag across them to draw a pattern.
struct StepBars: View {
    let steps: [ControlView]
    let send: (Event) -> Void

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let width = size.width / CGFloat(max(steps.count, 1))
            ZStack(alignment: .topLeading) {
                RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.background)
                Rectangle().fill(GoKeys.dim.opacity(0.4))
                    .frame(height: 1)
                    .offset(y: size.height / 2)
                ForEach(Array(steps.enumerated()), id: \.offset) { index, step in
                    let share = CGFloat(step.value) / CGFloat(max(step.max, 1))
                    let height = abs(share) * (size.height / 2 - GoKeys.tight)
                    Rectangle()
                        .fill(step.edited ? GoKeys.text : GoKeys.keys)
                        .frame(width: max(width - 3, 1), height: max(height, 1))
                        .offset(
                            x: CGFloat(index) * width + 1.5,
                            y: share >= 0 ? size.height / 2 - height : size.height / 2
                        )
                }
            }
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0).onChanged { drag in
                // Floored: a drag just left of the bars is no step.
                let index = Int((drag.location.x / width).rounded(.down))
                guard steps.indices.contains(index) else { return }
                let step = steps[index]
                let share = (size.height / 2 - drag.location.y) / (size.height / 2)
                let value = Int16((share * CGFloat(step.max)).rounded())
                let clamped = min(max(value, step.min), step.max)
                if clamped != step.value { send(step.set(clamped)) }
            })
        }
        .frame(height: GoKeys.s(110))
        .help(tip(
            "The step LFO's 16 steps. An LFO plays them when its wave is Step; how far they move the pitch, filter … is its depth.",
            "Drag across them to draw a pattern."
        ))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Steps")
        .accessibilityValue(steps.map { $0.text }.joined(separator: ", "))
    }
}

/// The Sound tab: the whole sound's character, how its layers combine and
/// its glide. (What the red pad moves is a block of the Layers tab's
/// diagram, with the LFOs.)
struct SoundContent: View {
    let sound: SoundView
    let send: (Event) -> Void

    var body: some View {
        if let status = sound.status {
            EmptyMessage(text: status.message)
        } else {
            ControlGrid(groups: sound.whole, send: send)
        }
    }
}

/// A layer, following the red pad or not: a pad to switch it, its name
/// and its wave; dimmed while the layer doesn't play.
struct FollowRow: View {
    let follow: FollowView
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Button(follow.on ? "Follows" : "Ignores") { send(.toggleFollowsModulation(follow.layer)) }
                .buttonStyle(EditPadStyle(on: follow.on))
                .help(follow.on
                    ? tip("\(follow.label) follows the red pad: pressing it moves this layer.", "Click so it ignores it.")
                    : tip("\(follow.label) ignores the red pad.", "Click so it follows it."))
                .accessibilityLabel(follow.label)
                .accessibilityValue(follow.on ? "Follows the red pad" : "Ignores the red pad")
            Text(caps: follow.label).goKeys(.label, color: GoKeys.dim)
            Text(follow.wave).goKeys(.name).lineLimit(1)
            if !follow.plays {
                Text("off").goKeys(.detail, color: GoKeys.dim)
            }
            Spacer(minLength: 0)
        }
        .opacity(follow.plays ? 1 : GoKeys.disabled)
    }
}

/// The selected layer's wave: step through waves with ‹ ›, or choose one
/// from the list.
struct WaveRow: View {
    let wave: WaveView
    let send: (Event) -> Void

    var body: some View {
        Card(title: "Waveform") {
            HStack(spacing: GoKeys.gap) {
                ToggleGroup {
                    Button { send(.stepWave(false)) } label: { Image(systemName: "chevron.left") }
                        .buttonStyle(EditPadStyle(icon: true))
                        .help(tip("The wave before, in the list.", "Click to use it."))
                        .accessibilityLabel("Previous wave")
                    Button { send(.stepWave(true)) } label: { Image(systemName: "chevron.right") }
                        .buttonStyle(EditPadStyle(icon: true))
                        .help(tip("The next wave, in the list.", "Click to use it."))
                        .accessibilityLabel("Next wave")
                }
                .fixedSize()
                VStack(alignment: .leading, spacing: 0) {
                    Text(wave.name).goKeys(.row).lineLimit(1)
                    Text(wave.detail).goKeys(.readout, color: GoKeys.dim).lineLimit(1)
                }
                Spacer(minLength: GoKeys.gap)
                Button("Choose…") { send(.searchWaves("")) }
                    .buttonStyle(EditPadStyle())
                    .help(tip("Every wave the keyboard has.", "Click to search them by name and choose one."))
            }
            .padding(GoKeys.page)
        }
    }
}

/// An envelope's shape: the points (0–1000 across and up) joined, and
/// filled below.
struct EnvelopeShape: View {
    let points: [PointView]

    var body: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let at = { (point: PointView) in
                CGPoint(
                    x: CGFloat(point.x) / 1000 * size.width,
                    y: size.height - CGFloat(point.y) / 1000 * size.height
                )
            }
            let line = Path { path in
                guard let first = points.first else { return }
                path.move(to: at(first))
                for point in points.dropFirst() { path.addLine(to: at(point)) }
            }
            ZStack {
                Path { path in
                    path.addPath(line)
                    path.addLine(to: CGPoint(x: size.width, y: size.height))
                    path.addLine(to: CGPoint(x: 0, y: size.height))
                    path.closeSubpath()
                }
                .fill(Pad.silver.base.opacity(0.15))
                line.stroke(Pad.silver.base, style: StrokeStyle(lineWidth: 2, lineJoin: .round))
            }
        }
        .padding(GoKeys.gap)
        .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .accessibilityHidden(true)
    }
}

/// Every wave a layer can have: search, and tap one to hear it on the
/// selected layer; the list stays open to try others.
struct WavePicker: View {
    let picker: WavePickerView
    let send: (Event) -> Void

    @State private var query = ""
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: 0) {
            // As the keyboard sheet and the sound list's search field.
            SheetHeader(title: "Waves") { send(.searchWaves(nil)) }
            SearchBox(text: $query, prompt: picker.prompt, focused: $focused) {}
                .onChange(of: query) { _, query in send(.searchWaves(query)) }
                .padding([.horizontal, .bottom], GoKeys.page)
            ScrollViewReader { proxy in
                ScrollView {
                    LazyVStack(spacing: 0) {
                        if let empty = picker.empty { EmptyMessage(text: empty) }
                        // As the sound list: a row high, the one in use
                        // outlined.
                        // By wave: picking one changes only which is current.
                        ForEach(picker.rows, id: \.wave) { row in
                            Button { send(.setWave(group: row.group, number: row.number)) } label: {
                                HStack {
                                    Text(row.name)
                                        .goKeys(.row, color: row.current ? GoKeys.selectedText : GoKeys.text)
                                        .fontWeight(row.current ? .semibold : .regular)
                                    Spacer(minLength: GoKeys.gap)
                                    Text(row.detail).goKeys(.readout, color: GoKeys.dim)
                                }
                                .frame(height: GoKeys.row)
                                .padding(.horizontal, GoKeys.page)
                                .selectedRim(row.current)
                                .contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .id(row.wave)
                            .accessibilityAddTraits(row.current ? .isSelected : [])
                        }
                    }
                    .padding(.bottom, GoKeys.page)
                }
                .onAppear {
                    if let current = picker.rows.first(where: \.current) { proxy.scrollTo(current.wave, anchor: .center) }
                }
            }
        }
        .background(GoKeys.panel)
        .tint(GoKeys.accent)
        .onAppear { query = picker.query }
        #if os(macOS)
        .frame(minWidth: 420, minHeight: 520)
        #endif
    }
}

extension ControlView {
    /// The event that sets this control to `value`.
    func set(_ value: Int16) -> Event {
        switch setting {
        case let .part(control): .setControl(control: control, value: value)
        case let .layer(control): .setLayerControl(control: control, value: value)
        }
    }

    /// The event that puts it back.
    var reset: Event {
        switch setting {
        case let .part(control): .resetControl(control)
        case let .layer(control): .resetLayerControl(control)
        }
    }
}

/// The selected layer's keys, drawn as a part's on the arrangement: a
/// silver pad over the same keyboard, its fades shading off either side.
/// Drag an end to move it, or the middle to move both; drag from a key off
/// the pad to bring the nearer end there. At the keyboard's ends, a range
/// takes in every key past them too. Double-click (or the menu) puts both
/// ends back.
struct KeyRangeStrip: View {
    let range: KeyRangeView
    let keyboard: KeyAxis
    let ticks: [NoteTick]
    let send: (Event) -> Void

    /// What's being dragged, and where to, while dragging.
    @State private var dragging: (grip: RangeGrip.Grip, at: Int)?

    private var grip: RangeGrip {
        RangeGrip(keyboard: keyboard, low: UInt8(clamping: range.low.value), high: UInt8(clamping: range.high.value))
    }

    var body: some View {
        VStack(spacing: GoKeys.gap) {
            GeometryReader { proxy in
                band(in: proxy.size)
                    .contentShape(Rectangle())
                    .gesture(drag(in: proxy.size))
                    .simultaneousGesture(TapGesture(count: 2).onEnded(reset))
                    .rangeCursor { grip.grab(at: $0, width: proxy.size.width) }
            }
            .frame(height: GoKeys.row)
            KeyRuler(ticks: ticks, keyboard: keyboard)
        }
        .frame(maxHeight: .infinity, alignment: .top)
        .help(tip(
            "The keys this layer plays.",
            "Drag an end to set it, or the middle to move both. Double-click to put them back."
        ))
        .contextMenu { Button("Reset keys", action: reset) }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("Keys")
        .accessibilityValue(range.text)
    }

    private func reset() { send(.resetLayerKeys) }

    /// The pad from the lowest key to the highest, its fades either side,
    /// with the keys in words on it and grips at its ends.
    private func band(in size: CGSize) -> some View {
        let width = size.width
        let key = keyboard.keyWidth(width)
        let (from, to) = grip.edges(width: width)
        let below = min(CGFloat(range.fadeLow) * key, from)
        let above = min(CGFloat(range.fadeHigh) * key, width - to)
        let silver = Pad.silver.base
        return ZStack(alignment: .topLeading) {
            if below > 0 {
                LinearGradient(colors: [silver.opacity(0), silver.opacity(0.6)], startPoint: .leading, endPoint: .trailing)
                    .frame(width: below, height: size.height)
                    .offset(x: from - below)
            }
            if above > 0 {
                LinearGradient(colors: [silver.opacity(0.6), silver.opacity(0)], startPoint: .leading, endPoint: .trailing)
                    .frame(width: above, height: size.height)
                    .offset(x: to)
            }
            ZStack(alignment: .leading) {
                PadFill(pad: .silver)
                Text(range.text)
                    .goKeys(.readout, color: Pad.silver.text)
                    .lineLimit(1)
                    .padding(.horizontal, GoKeys.gap)
                GripMarks(color: Pad.silver.dim)
                // Changed from the sound's: a red rim, as a changed knob's ring.
                if range.low.edited || range.high.edited {
                    RoundedRectangle(cornerRadius: GoKeys.radius)
                        .strokeBorder(GoKeys.accent, lineWidth: 2)
                }
            }
            .frame(width: max(to - from, 4), height: size.height)
            .offset(x: from)
        }
        .frame(width: width, height: size.height, alignment: .topLeading)
        .clipped()
    }

    private func drag(in size: CGSize) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .onChanged { gesture in
                // Off the pad or on an end, the end comes at once; the band
                // only once it's dragged a key.
                guard let step = grip.step(gesture, width: size.width, held: dragging, rule: .init(offBandTakesNearerEnd: true)) else { return }
                dragging = step
                switch step.grip {
                case .low: send(.setLayerControl(control: .keyLow, value: Int16(step.at)))
                case .high: send(.setLayerControl(control: .keyHigh, value: Int16(step.at)))
                // Both ends in one change, so neither holds the other back.
                case let .band(from, to): send(.setLayerKeys(low: UInt8(from + step.at), high: UInt8(to + step.at)))
                }
            }
            .onEnded { _ in dragging = nil }
    }
}

extension WaveRowView {
    /// Which wave: its group and number.
    var wave: [UInt16] { [group, number] }
}
