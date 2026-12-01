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
                    ? tip("\(follow.label) follows the modulation: pressing the red pad moves this layer.", "Click so it ignores it.")
                    : tip("\(follow.label) ignores the modulation (the red pad).", "Click so it follows it."))
                .accessibilityLabel(follow.label)
                .accessibilityValue(follow.on ? "Follows the modulation" : "Ignores the modulation")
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

extension WaveRowView {
    /// Which wave: its group and number.
    var wave: [UInt16] { [group, number] }
}

/// The mix's lanes: each layer's keys and the velocities it plays at, as
/// the part lanes show parts. Drag an end, or the middle to move both; a
/// lane's fades taper its ends. Pairs of layers sit under how they combine;
/// an off layer's lane says so, with its switch. Click a lane to pick its
/// layer, whose fades and exact values are in the cards below.
struct LayerRanges: View {
    let cards: [LayerCardView]
    let keyboard: KeyAxis
    let ticks: [NoteTick]
    /// The sound picks layers by velocity: else the velocity lanes are
    /// faded, as they count for nothing.
    let velocityLayers: Bool
    /// How layers 1 & 2, then 3 & 4, combine.
    let pairs: [String]
    let send: (Event) -> Void

    private static var velocities: KeyAxis { KeyAxis(first: 1, last: 127) }
    private static var number: CGFloat { GoKeys.s(28) }
    private static var velocityWidth: CGFloat { GoKeys.s(130) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            ForEach(0 ..< 2, id: \.self) { pair in
                // The pair's heading; the velocity lanes' over the first.
                HStack(spacing: GoKeys.page) {
                    Text(caps: "\(pair == 0 ? "1 & 2" : "3 & 4") · \(pairs.indices.contains(pair) ? pairs[pair] : "")")
                        .goKeys(.label, color: GoKeys.dim)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Text(caps: pair == 0 ? "Velocity" : "")
                        .goKeys(.label, color: GoKeys.dim)
                        .frame(width: Self.velocityWidth)
                }
                .padding(.top, pair == 0 ? 0 : GoKeys.gap)
                ForEach(cards.filter { $0.layer / 2 == UInt8(pair) }, id: \.layer) { card in
                    LayerLane(card: card, keyboard: keyboard, velocities: Self.velocities,
                              velocityLayers: velocityLayers, number: Self.number,
                              velocityWidth: Self.velocityWidth, send: send)
                }
            }
            // The keys under the lanes, and the velocities' scale.
            HStack(spacing: GoKeys.page) {
                Color.clear.frame(width: Self.number, height: 1)
                KeyRuler(ticks: ticks, keyboard: keyboard)
                HStack {
                    Text("1").goKeys(.readout, color: GoKeys.dim)
                    Spacer(minLength: 0)
                    Text("127").goKeys(.readout, color: GoKeys.dim)
                }
                .frame(width: Self.velocityWidth)
            }
        }
    }
}

/// One layer's lane in the mix: its keys and its velocities, or Off.
private struct LayerLane: View {
    let card: LayerCardView
    let keyboard: KeyAxis
    let velocities: KeyAxis
    let velocityLayers: Bool
    let number: CGFloat
    let velocityWidth: CGFloat
    let send: (Event) -> Void

    @AppStorage(Look.key) private var look = Look.red

    var body: some View {
        let pad: Pad = card.chosen ? look.lit : .silver
        HStack(spacing: GoKeys.page) {
            Text("[\(card.layer + 1)]").goKeys(.readout, color: GoKeys.dim)
                .frame(width: number, alignment: .leading)
            if card.on {
                RangeBand(
                    axis: keyboard, low: card.low, high: card.high,
                    fadeLow: card.fadeLow, fadeHigh: card.fadeHigh, pad: pad,
                    change: { low, high in
                        pick()
                        send(.setLayerKeys(low: UInt8(low), high: UInt8(high)))
                    },
                    tap: pick,
                    reset: {
                        pick()
                        send(.resetLayerKeys)
                    }
                )
                .help(tip("The keys \(card.label) plays.", "Drag an end, or the middle to move both. Double-click to put them back."))
                RangeBand(
                    axis: velocities, low: card.velocityLow, high: card.velocityHigh,
                    fadeLow: card.velocityFadeLow, fadeHigh: card.velocityFadeHigh, pad: pad,
                    change: { low, high in
                        pick()
                        // The end moving away first, so neither holds the
                        // other back.
                        let ends: [(LayerControl, Int)] = low > Int(card.velocityHigh)
                            ? [(.velocityHigh, high), (.velocityLow, low)]
                            : [(.velocityLow, low), (.velocityHigh, high)]
                        for (control, value) in ends {
                            send(.setLayerControl(control: control, value: Int16(value)))
                        }
                    },
                    tap: pick
                )
                .frame(width: velocityWidth)
                .opacity(velocityLayers ? 1 : 0.4)
                .help(tip(velocityLayers
                    ? "How hard you play for \(card.label) to sound."
                    : "Velocities count only with Velocity layers On, in Combining below.",
                    "Drag an end, or the middle to move both."))
            } else {
                // Off: nothing it plays matters; its switch, here.
                HStack(spacing: GoKeys.tight) {
                    Button { send(.toggleLayer(card.layer)) } label: {
                        Image(systemName: "power")
                            .font(.system(size: GoKeys.t(11), weight: .semibold))
                            .foregroundStyle(GoKeys.text)
                            .frame(width: GoKeys.s(24), height: GoKeys.s(18))
                            .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .help(tip("\(card.label) is off.", "Click to switch it on."))
                    Text("Off").goKeys(.readout, color: GoKeys.dim)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .frame(height: GoKeys.s(18))
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(card.label)
        .accessibilityValue(card.on ? card.detail : "Off")
    }

    /// Picks this layer, so a drag sets its ranges.
    private func pick() {
        if !card.chosen { send(.selectLayer(card.layer)) }
    }
}

/// A range on an axis, as a part lane's band: drag an end, or the middle to
/// move both; a tap picks. Its fades taper its ends.
private struct RangeBand: View {
    let axis: KeyAxis
    let low: UInt8
    let high: UInt8
    let fadeLow: UInt8
    let fadeHigh: UInt8
    let pad: Pad
    let change: (Int, Int) -> Void
    let tap: () -> Void
    /// Double-click: the range put back, if it can be.
    var reset: (() -> Void)?

    @State private var dragging: (grip: RangeGrip.Grip, at: Int)?

    var body: some View {
        GeometryReader { proxy in
            let width = proxy.size.width
            let grip = RangeGrip(keyboard: axis, low: low, high: high)
            let (from, to) = grip.edges(width: width)
            let x = { (value: Int) in axis.x(axis.clamp(value), width: width) }
            ZStack(alignment: .topLeading) {
                // Its lane, so every range reads as its own.
                RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.dim.opacity(0.15))
                // The fades: tapering into the band.
                Rectangle()
                    .fill(LinearGradient(colors: [pad.base.opacity(0), pad.base], startPoint: .leading, endPoint: .trailing))
                    .frame(width: max(from - x(Int(low) - Int(fadeLow)), 0))
                    .offset(x: x(Int(low) - Int(fadeLow)))
                Rectangle()
                    .fill(LinearGradient(colors: [pad.base, pad.base.opacity(0)], startPoint: .leading, endPoint: .trailing))
                    .frame(width: max(x(Int(high) + 1 + Int(fadeHigh)) - to, 0))
                    .offset(x: to)
                RoundedRectangle(cornerRadius: GoKeys.radius).fill(pad.base)
                    .frame(width: max(to - from, 4))
                    .offset(x: from)
                GripMarks(color: pad.dim)
                    .frame(width: max(to - from, 4))
                    .offset(x: from)
            }
            .contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { gesture in
                        guard let step = grip.step(gesture, width: width, held: dragging, rule: .init(endsWait: true)) else { return }
                        dragging = step
                        let ends = grip.ends(step.grip, at: step.at, low: grip.low, high: grip.high)
                        change(ends.low, ends.high)
                    }
                    .onEnded { _ in
                        if dragging == nil { tap() }
                        dragging = nil
                    }
            )
            .simultaneousGesture(TapGesture(count: 2).onEnded { reset?() })
            .rangeCursor { grip.grab(at: $0, width: width) }
        }
        .frame(height: GoKeys.s(18))
    }
}
