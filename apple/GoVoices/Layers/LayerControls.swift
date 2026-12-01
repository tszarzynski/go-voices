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
    /// Its line; filled faintly below.
    var color = Pad.silver.base
    /// In its own dark inset, as a card draws it; bare in a block.
    var framed = true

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
                // Filled in a card; a bare line in a block.
                .fill(color.opacity(framed ? 0.15 : 0))
                line.stroke(color, style: StrokeStyle(lineWidth: framed ? 2 : 1.5, lineJoin: .round))
            }
        }
        .padding(framed ? GoKeys.gap : 0)
        .background(framed ? GoKeys.inset : .clear, in: RoundedRectangle(cornerRadius: GoKeys.radius))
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
/// an off layer's lane says so, with its switch. Keys outside the part's
/// are shaded: a layer sounds only where both meet. Click a lane to pick
/// its layer, whose fades and exact values are in the cards below.
struct LayerRanges: View {
    let cards: [LayerCardView]
    let keyboard: KeyAxis
    let ticks: [NoteTick]
    /// The sound picks layers by velocity: else the velocity lanes are
    /// faded, as they count for nothing.
    let velocityLayers: Bool
    /// How layers 1 & 2, then 3 & 4, combine.
    let pairs: [PairView]
    /// The part's keys.
    let part: KeysView
    let send: (Event) -> Void

    private static var velocities: KeyAxis { KeyAxis(first: 1, last: 127) }
    private static var number: CGFloat { GoKeys.s(28) }
    private static var velocityWidth: CGFloat { GoKeys.s(130) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            ForEach(0 ..< 2, id: \.self) { pair in
                // The pair's heading; the velocity lanes' over the first.
                HStack(spacing: GoKeys.page) {
                    HStack(spacing: GoKeys.gap) {
                        let combines = pairs.indices.contains(pair) ? pairs[pair] : nil
                        Text(caps: "\(pair == 0 ? "1 & 2" : "3 & 4") · \(combines?.label ?? "")")
                            .goKeys(.label, color: GoKeys.dim)
                        if combines?.partlyApart == true {
                            Text("Plays as Separate where only one of them sounds")
                                .goKeys(.detail, color: GoKeys.dim)
                                .lineLimit(1)
                                .truncationMode(.tail)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    Text(caps: pair == 0 ? "Velocity" : "")
                        .goKeys(.label, color: GoKeys.dim)
                        .frame(width: Self.velocityWidth)
                }
                .padding(.top, pair == 0 ? 0 : GoKeys.gap)
                ForEach(cards.filter { $0.layer / 2 == UInt8(pair) }, id: \.layer) { card in
                    LayerLane(card: card, keyboard: keyboard, velocities: Self.velocities,
                              velocityLayers: velocityLayers, part: part, number: Self.number,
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
    let part: KeysView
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
                    text: card.keys,
                    within: (Int(part.low), Int(part.high)),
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
                .help(tip("The keys \(card.label) plays. Shaded keys are outside the part's: no layer sounds there.", "Drag an end, or the middle to move both. Double-click to put them back."))
                RangeBand(
                    axis: velocities, low: card.velocityLow, high: card.velocityHigh,
                    fadeLow: card.velocityFadeLow, fadeHigh: card.velocityFadeHigh, pad: pad,
                    text: "\(card.velocityLow)–\(card.velocityHigh)",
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
    /// Its range in words, on the band where it fits: `Up to B3`, `1–127`.
    var text = ""
    /// Values outside these are shaded: out of play.
    var within: (low: Int, high: Int)?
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
                Text(text).goKeys(.readout, color: pad.text)
                    .lineLimit(1)
                    .fixedSize()
                    .padding(.horizontal, GoKeys.gap)
                    .frame(width: max(to - from, 4), height: GoKeys.s(18), alignment: .leading)
                    .clipped()
                    .offset(x: from)
                    .allowsHitTesting(false)
                if let within {
                    let left = x(within.low)
                    let right = x(within.high + 1)
                    GoKeys.panel.opacity(0.7).frame(width: max(left, 0))
                    GoKeys.panel.opacity(0.7).frame(width: max(width - right, 0)).offset(x: right)
                }
            }
            .contentShape(Rectangle())
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { gesture in
                        guard let step = grip.step(from: gesture.startLocation.x, to: gesture.location.x, width: width, held: dragging) else { return }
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

/// One of the sound's other routes: what drives it, then each thing it
/// moves, how far and on which layers (only sources the GO:KEYS sends).
struct RouteRow: View {
    let route: RouteView

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            Text(route.source).goKeys(.name)
            ForEach(Array(route.moves.enumerated()), id: \.offset) { _, move in
                Text("→ \(move.target) \(signed(move.amount)) · \(layers(move.layers))")
                    .goKeys(.readout, color: GoKeys.dim)
            }
        }
        .accessibilityElement(children: .combine)
    }

    private func signed(_ amount: Int16) -> String {
        amount > 0 ? "+\(amount)" : "−\(-amount)"
    }

    private func layers(_ layers: [UInt8]) -> String {
        switch layers.count {
        case 0: "no layer follows"
        case 4: "every layer"
        case 1: "layer \(layers[0] + 1)"
        default: "layers " + layers.map { String($0 + 1) }.joined(separator: ", ")
        }
    }
}

/// What the red pad moves, as a table across the card: a column for each
/// of its four targets, `Target` and `Amount` named once at the left; then
/// the layers that follow it, by name and wave, as pads to switch. Its note
/// under them. (In small views: a compiler can't type-check it as one.)
struct ModulationCard: View {
    let groups: [GroupView]
    let follows: [FollowView]
    let send: (Event) -> Void

    static var labels: CGFloat { GoKeys.s(80) }

    var body: some View {
        ForEach(groups, id: \.title) { group in
            Card(title: group.title) {
                VStack(alignment: .leading, spacing: GoKeys.page) {
                    if !group.controls.isEmpty {
                        TargetTable(controls: group.controls, send: send)
                    }
                    if !follows.isEmpty {
                        FollowingRow(follows: follows, send: send)
                    }
                    if !group.note.isEmpty {
                        Text(group.note).goKeys(.detail, color: GoKeys.dim)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(GoKeys.page)
            }
        }
    }
}

/// The red pad's targets, a column each: their number, then a row of
/// targets and a row of amounts.
private struct TargetTable: View {
    /// Target 1, Amount 1, Target 2 … in pairs.
    let controls: [ControlView]
    let send: (Event) -> Void

    private struct Column: Identifiable {
        let id: Int
        let target: ControlView
        let amount: ControlView
    }

    private var columns: [Column] {
        stride(from: 0, to: controls.count - 1, by: 2).map {
            Column(id: $0 / 2 + 1, target: controls[$0], amount: controls[$0 + 1])
        }
    }

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: GoKeys.page, verticalSpacing: GoKeys.gap) {
            GridRow {
                Color.clear.frame(width: ModulationCard.labels, height: 1)
                ForEach(columns) { column in
                    Text("\(column.id)").goKeys(.readout, color: GoKeys.dim)
                        .frame(maxWidth: .infinity)
                }
            }
            GridRow {
                CellLabel(text: "Target")
                ForEach(columns) { column in
                    target(column.target)
                }
            }
            GridRow {
                CellLabel(text: "Amount")
                ForEach(columns) { column in
                    amount(column.amount)
                }
            }
        }
    }

    private func target(_ control: ControlView) -> some View {
        ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
            .opacity(control.active ? 1 : GoKeys.disabled)
    }

    private func amount(_ control: ControlView) -> some View {
        Knob(control: control, labelled: false) { send(control.set($0)) } reset: { send(control.reset) }
            .opacity(control.active ? 1 : GoKeys.disabled)
    }
}

/// The layers that follow the red pad, by name and wave: a pad each to
/// switch, faded while the layer's off.
private struct FollowingRow: View {
    let follows: [FollowView]
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.page) {
            CellLabel(text: "Following")
                .frame(width: ModulationCard.labels, alignment: .leading)
            ForEach(follows, id: \.layer) { follow in
                pad(follow)
            }
        }
    }

    private func pad(_ follow: FollowView) -> some View {
        let name = follow.plays ? follow.wave : "off"
        let what = "\(follow.label) (\(follow.wave))"
        let help = follow.on
            ? tip("\(what) follows the red pad: pressing it moves this layer.", "Click so it ignores it.")
            : tip("\(what) ignores the red pad.", "Click so it follows it.")
        return Button {
            send(.toggleFollowsModulation(follow.layer))
        } label: {
            Text("\(follow.layer + 1) · \(name)")
                .lineLimit(1)
                .minimumScaleFactor(0.8)
                .frame(maxWidth: .infinity)
        }
        .buttonStyle(EditPadStyle(on: follow.on))
        .opacity(follow.plays ? 1 : GoKeys.disabled)
        .help(help)
        .accessibilityLabel(follow.label)
        .accessibilityValue(follow.on ? "Follows the modulation" : "Ignores the modulation")
    }
}
