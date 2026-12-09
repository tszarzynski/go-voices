import App
import SwiftUI

/// Steps as bars, as a step sequencer draws them: drag across them to draw
/// a pattern. Each bar rises or falls from `from`: the step LFO's and a
/// step pan's middle, the bottom for steps that can't go below nothing
/// (the slicer's).
struct StepBars: View {
    let steps: [ControlView]
    var from: Int16 = 0
    /// What the steps are, for the tooltip: the step LFO's when empty.
    var about = ""
    let send: (Event) -> Void

    @State private var throttle = Throttle()

    /// From the bottom: higher is more.
    private var rising: Bool { steps.allSatisfy { $0.min >= from } }

    /// How to draw them; for an effect's steps, what they do too.
    private var hint: String {
        if !about.isEmpty { return "\(Wording.drawSteps). \(about)" }
        return rising ? Wording.risingStepsHint : Wording.stepsHint
    }

    var body: some View {
        if about.isEmpty {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                graph
                caption.lineLimit(1)
            }
        } else {
            // An effect's steps take the card's width: what they do beside
            // them, not under, for less height.
            HStack(alignment: .center, spacing: GoKeys.page) {
                graph.frame(maxWidth: GoKeys.s(560))
                caption
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }

    private var caption: some View {
        Text(hint).goKeys(.detail, color: GoKeys.dim)
            .minimumScaleFactor(0.8)
            .accessibilityHidden(true)
    }

    /// The bars in a dark inset, as the envelopes' shapes. The drag is the
    /// bars' own, inside the inset's padding: its location maps to them.
    private var graph: some View {
        GeometryReader { proxy in
            let size = proxy.size
            let width = size.width / CGFloat(max(steps.count, 1))
            let low = steps.first?.min ?? 0
            let high = max(steps.first?.max ?? 1, low + 1)
            // Where a value is drawn, top to bottom.
            let top = GoKeys.tight
            let bottom = rising ? size.height : size.height - GoKeys.tight
            let y = { (value: Int16) in
                bottom - CGFloat(value - low) / CGFloat(high - low) * (bottom - top)
            }
            let line = y(from)
            ZStack(alignment: .topLeading) {
                Rectangle().fill(GoKeys.dim.opacity(0.4))
                    .frame(height: 1)
                    .offset(y: min(line, size.height - 1))
                ForEach(Array(steps.enumerated()), id: \.element.setting) { index, step in
                    let tip = y(step.value)
                    Rectangle()
                        .fill(step.edited ? GoKeys.text : GoKeys.keys)
                        .frame(width: max(width - 3, 1), height: max(abs(line - tip), 1))
                        .offset(x: CGFloat(index) * width + 1.5, y: min(min(line, tip), size.height - 1))
                }
            }
            // The whole graph takes the drag: the bars and the line alone
            // would leave only a strip along the top to hit.
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0)
                .onChanged { drag in
                    // Floored: a drag just left of the bars is no step.
                    let index = Int((drag.location.x / width).rounded(.down))
                    guard steps.indices.contains(index) else { return }
                    let step = steps[index]
                    let share = (bottom - drag.location.y) / (bottom - top)
                    let value = Int16((CGFloat(low) + share * CGFloat(high - low)).rounded())
                    let clamped = min(max(value, step.min), step.max)
                    if clamped != step.value { throttle { send(step.set(clamped)) } }
                }
                .onEnded { _ in throttle.flush() })
        }
        .padding(GoKeys.gap)
        .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .frame(height: GoKeys.s(110))
        .help(tip(
            about.isEmpty
                ? "The step LFO's 16 steps. An LFO plays them when its wave is Step; how far they move the pitch, filter … is its depth."
                : "The 16 steps, played at the rate. \(about)",
            hint
        ))
        // For VoiceOver, a step each to swipe up or down.
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Steps")
        .accessibilityChildren {
            HStack(spacing: 0) {
                ForEach(Array(steps.enumerated()), id: \.element.setting) { index, step in
                    Rectangle()
                        .accessibilityLabel("Step \(index + 1)")
                        .accessibilityValue(step.text)
                        .accessibilityAdjustableAction { direction in
                            if let value = step.adjusted(direction) { send(step.set(value)) }
                        }
                }
            }
        }
    }
}

/// The selected layer's wave: step through waves with ‹ ›, or choose one
/// from the list.
struct WaveRow: View {
    let wave: WaveView
    var title = "Waveform"
    /// The next wave (true) or the one before.
    var step: (Bool) -> Event = { .stepWave($0) }
    /// Opens the picker.
    var choose: Event = .searchWaves("")
    var fills = false
    let send: (Event) -> Void

    var body: some View {
        Card(title: title, fills: fills, minHeight: GoKeys.settingsHeight, alignment: .leading) {
            WaveStepper(name: wave.name, detail: wave.detail) { send(step($0)) } choose: { send(choose) }
                .fixedSize(horizontal: false, vertical: true)
                .padding(GoKeys.page)
        }
    }
}

/// The one way to pick a wave, for a layer and a drum key: ‹ › to step
/// through the list, its name and number, and Choose… for the whole list.
/// Faded while `on` is false: the wave's switched off.
struct WaveStepper: View {
    let name: String
    let detail: String
    var on = true
    /// The next wave (true) or the one before.
    let step: (Bool) -> Void
    let choose: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            ToggleGroup {
                Button { step(false) } label: { Image(systemName: Symbol.back) }
                    .buttonStyle(PadButtonStyle(size: .square))
                    .help(tip("The wave before, in the list.", "\(Wording.tap) to use it."))
                    .accessibilityLabel("Previous wave")
                Button { step(true) } label: { Image(systemName: Symbol.forward) }
                    .buttonStyle(PadButtonStyle(size: .square))
                    .help(tip("The next wave, in the list.", "\(Wording.tap) to use it."))
                    .accessibilityLabel("Next wave")
            }
            .fixedSize()
            .inactive(!on)
            VStack(alignment: .leading, spacing: 0) {
                Text(name).goKeys(.row).lineLimit(1)
                Text(detail).goKeys(.readout, color: GoKeys.dim).lineLimit(1)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .inactive(!on)
            Button("Choose…", action: choose)
                .buttonStyle(PadButtonStyle())
                .help(tip("Every wave the keyboard has.", "\(Wording.tap) to search them by name and choose one."))
                .fixedSize()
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
extension View {
    /// The wave picker as a sheet over this view, while `shown`: the Edit
    /// panel's, or an editor window's. Closing it ends the choosing.
    func wavePicker(_ waves: WavePickerView?, shown: Bool, send: @escaping (Event) -> Void) -> some View {
        sheet(isPresented: Binding(get: { shown }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }
}

struct WavePicker: View {
    let picker: WavePickerView
    let send: (Event) -> Void

    /// What's typed: the core's search, so showing it sends nothing.
    @State private var query: String
    @FocusState private var focused: Bool

    init(picker: WavePickerView, send: @escaping (Event) -> Void) {
        self.picker = picker
        self.send = send
        _query = State(initialValue: picker.query)
    }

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
        case let .key(wave, control): .setKeyControl(wave: wave, control: control, value: value)
        case let .route(route, part): .setRoute(route: route, part: part, value: value)
        }
    }

    /// The event that puts it back.
    var reset: Event {
        switch setting {
        case let .part(control): .resetControl(control)
        case let .layer(control): .resetLayerControl(control)
        case let .key(wave, control): .resetKeyControl(wave: wave, control: control)
        case let .route(route, part): .resetRoutePart(route: route, part: part)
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
    /// The pairs of layers, and how each combines.
    let pairs: [PairView]
    /// The part's keys.
    let part: KeysView
    let send: (Event) -> Void

    private static var velocities: KeyAxis { KeyAxis(first: 1, last: 127) }
    private static var number: CGFloat { GoKeys.s(28) }
    private static var velocityWidth: CGFloat { GoKeys.s(130) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            ForEach(Array(pairs.enumerated()), id: \.element.layers) { index, pair in
                heading(pair, first: index == 0)
                ForEach(cards.filter { pair.layers.contains($0.layer) }, id: \.layer) { card in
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

    /// A pair's heading, `1 & 2 · Separate`; the velocity lanes' over the
    /// first.
    private func heading(_ pair: PairView, first: Bool) -> some View {
        HStack(spacing: GoKeys.page) {
            HStack(spacing: GoKeys.gap) {
                Text(caps: "\(pair.layers.map { String($0 + 1) }.joined(separator: " & ")) · \(pair.label)")
                    .goKeys(.label, color: GoKeys.dim)
                if pair.partlyApart {
                    Text("Plays as Separate where only one of them sounds")
                        .goKeys(.detail, color: GoKeys.dim)
                        .lineLimit(1)
                        .truncationMode(.tail)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            Text(caps: first ? "Velocity" : "")
                .goKeys(.label, color: GoKeys.dim)
                .frame(width: Self.velocityWidth)
        }
        .padding(.top, first ? 0 : GoKeys.gap)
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

    @ScaledMetric(relativeTo: .caption) private var height: CGFloat = 18

    private var pad: Pad { Pad.picked(card.chosen) }

    var body: some View {
        HStack(spacing: GoKeys.page) {
            Text("[\(card.layer + 1)]").goKeys(.readout, color: GoKeys.dim)
                .frame(width: number, alignment: .leading)
            if card.on {
                keys
                velocityBand
            } else {
                off
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(card.label)
        .accessibilityValue(card.on ? card.detail : Wording.off)
    }

    private var keys: some View {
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
        .help(keysHelp)
    }

    private var velocityBand: some View {
        RangeBand(
            axis: velocities, low: card.velocityLow, high: card.velocityHigh,
            fadeLow: card.velocityFadeLow, fadeHigh: card.velocityFadeHigh, pad: pad,
            text: "\(card.velocityLow)–\(card.velocityHigh)",
            change: { low, high in
                pick()
                send(.setLayerVelocities(low: UInt8(low), high: UInt8(high)))
            },
            tap: pick
        )
        .frame(width: velocityWidth)
        .inactive(!velocityLayers)
        .help(velocityHelp)
    }

    /// Off: nothing it plays matters; its switch, here.
    private var off: some View {
        HStack(spacing: GoKeys.tight) {
            // Light on the panel, as on a wine pad.
            Button {
                send(.toggleLayer(card.layer))
            } label: { Image(systemName: Symbol.power) }
.buttonStyle(IconButtonStyle(pad: .wine, on: true, height: GoKeys.s(height)))
            .help(tip("\(card.label) is off.", "\(Wording.tap) to switch it on."))
            Text(Wording.off).goKeys(.readout, color: GoKeys.dim)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .frame(height: GoKeys.s(height))
    }

    private var keysHelp: String {
        tip("The keys \(card.label) plays. Shaded keys are outside the part's: no layer sounds there.",
            "Drag an end, or the middle to move both. \(Wording.doubleTap) to put them back.")
    }

    private var velocityHelp: String {
        tip(velocityLayers
            ? "How hard you play for \(card.label) to sound."
            : "Velocities count only with Velocity layers On, in Combining below.",
            "Drag an end, or the middle to move both.")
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

    /// What's held and where it's got to, while dragging; put back when
    /// the drag ends or the system cancels it.
    @GestureState private var dragging: (grip: RangeGrip.Grip, at: Int)?
    @ScaledMetric(relativeTo: .caption) private var height: CGFloat = 18

    var body: some View {
        GeometryReader { proxy in
            let width = proxy.size.width
            let grip = RangeGrip(keyboard: axis, low: low, high: high)
            ZStack(alignment: .topLeading) {
                band(grip: grip, width: width)
                if let within { shade(within, width: width) }
            }
            .contentShape(Rectangle())
            .gesture(drag(grip: grip, width: width))
            .simultaneousGesture(TapGesture(count: 2).onEnded { reset?() })
            .rangeCursor { grip.grab(at: $0, width: width) }
        }
        .frame(height: GoKeys.s(height))
    }

    /// Where `value` is across `width`.
    private func x(_ value: Int, width: CGFloat) -> CGFloat {
        axis.x(axis.clamp(value), width: width)
    }

    /// Its lane, its fades tapering into it, the band and its range.
    @ViewBuilder
    private func band(grip: RangeGrip, width: CGFloat) -> some View {
        let (from, to) = grip.edges(width: width)
        let span: CGFloat = max(to - from, 4)
        let fadeFrom: CGFloat = x(Int(low) - Int(fadeLow), width: width)
        let fadeTo: CGFloat = x(Int(high) + 1 + Int(fadeHigh), width: width)
        // Its lane, so every range reads as its own.
        RoundedRectangle(cornerRadius: GoKeys.radius).fill(GoKeys.dim.opacity(0.15))
        Rectangle()
            .fill(LinearGradient(colors: [pad.base.opacity(0), pad.base], startPoint: .leading, endPoint: .trailing))
            .frame(width: max(from - fadeFrom, 0))
            .offset(x: fadeFrom)
        Rectangle()
            .fill(LinearGradient(colors: [pad.base, pad.base.opacity(0)], startPoint: .leading, endPoint: .trailing))
            .frame(width: max(fadeTo - to, 0))
            .offset(x: to)
        RoundedRectangle(cornerRadius: GoKeys.radius).fill(pad.base)
            .frame(width: span)
            .offset(x: from)
        GripMarks(color: pad.dim)
            .frame(width: span)
            .offset(x: from)
        Text(text).goKeys(.readout, color: pad.text)
            .lineLimit(1)
            .fixedSize()
            .padding(.horizontal, GoKeys.gap)
            .frame(width: span, height: GoKeys.s(height), alignment: .leading)
            .clipped()
            .offset(x: from)
            .allowsHitTesting(false)
    }

    /// Out of play: either side of `within`, shaded.
    @ViewBuilder
    private func shade(_ within: (low: Int, high: Int), width: CGFloat) -> some View {
        let left: CGFloat = x(within.low, width: width)
        let right: CGFloat = x(within.high + 1, width: width)
        GoKeys.panel.opacity(0.7).frame(width: max(left, 0))
        GoKeys.panel.opacity(0.7).frame(width: max(width - right, 0)).offset(x: right)
    }

    /// Drags an end or the band; a tap picks (a drag has picked already).
    private func drag(grip: RangeGrip, width: CGFloat) -> some Gesture {
        DragGesture(minimumDistance: 0)
            .updating($dragging) { gesture, dragging, _ in
                guard let step = grip.step(from: gesture.startLocation.x, to: gesture.location.x, width: width, held: dragging) else { return }
                dragging = step
                let ends = grip.ends(step.grip, at: step.at, low: grip.low, high: grip.high)
                change(ends.low, ends.high)
            }
            .onEnded { _ in tap() }
    }
}

/// One of the sound's other routes, to edit: what drives it, then a
/// column for each of its four targets (what it moves, how far), and a row
/// for each layer: Off, On or Reverse. Laid out as the red pad's card.
struct RouteCard: View {
    let route: RouteView
    let send: (Event) -> Void

    var body: some View {
        Card(title: route.title, minHeight: GoKeys.settingsHeight) {
            VStack(alignment: .leading, spacing: GoKeys.page) {
                HStack(spacing: GoKeys.page) {
                    CellLabel(text: "From")
                        .frame(width: ModulationCard.labels, alignment: .leading)
                    ChoiceCell(control: route.source, labelled: false) { send(route.source.set($0)) }
                        .frame(maxWidth: GoKeys.s(220))
                    Spacer()
                    Button(Wording.Item.remove, role: .destructive) { send(.removeRoute(route.route)) }
                        .buttonStyle(.borderless)
                        .help(tip("Takes this route away: nothing drives it and it moves nothing.", "\(Wording.tap) to remove it."))
                }
                RouteTable(targets: route.targets, send: send)
                if !route.note.isEmpty {
                    Text(route.note).goKeys(.detail, color: GoKeys.dim)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(GoKeys.page)
        }
        .contextMenu {
            Button(Wording.Item.remove, role: .destructive) { send(.removeRoute(route.route)) }
        }
    }
}

/// A route's targets, a column each: their number, a row of targets, a row
/// of amounts, then a row for each layer's switch.
private struct RouteTable: View {
    let targets: [RouteTargetView]
    let send: (Event) -> Void

    private var columns: [(id: Int, target: RouteTargetView)] {
        targets.enumerated().map { (id: $0.offset + 1, target: $0.element) }
    }

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: GoKeys.page, verticalSpacing: GoKeys.gap) {
            GridRow {
                Color.clear.frame(width: ModulationCard.labels, height: 1)
                ForEach(columns, id: \.id) { column in
                    Text("\(column.id)").goKeys(.readout, color: GoKeys.dim)
                        .frame(maxWidth: .infinity)
                }
            }
            GridRow {
                CellLabel(text: "Target")
                ForEach(columns, id: \.id) { column in
                    let control = column.target.target
                    ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                }
            }
            GridRow {
                CellLabel(text: "Amount")
                ForEach(columns, id: \.id) { column in
                    let control = column.target.amount
                    Knob(control: control, labelled: false) { send(control.set($0)) } reset: { send(control.reset) }
                        .inactive(!control.active)
                }
            }
            ForEach(0..<(targets.first?.layers.count ?? 0), id: \.self) { layer in
                GridRow {
                    CellLabel(text: "Layer \(layer + 1)")
                    ForEach(columns, id: \.id) { column in
                        LayerSwitch(control: column.target.layers[layer], send: send)
                    }
                }
            }
        }
    }
}

/// Whether a layer follows a route's target: a click steps it Off, On,
/// Reverse.
private struct LayerSwitch: View {
    let control: ControlView
    let send: (Event) -> Void

    var body: some View {
        Button {
            send(control.set((control.value + 1) % 3))
        } label: {
            Text(control.text)
                .lineLimit(1)
                .frame(maxWidth: .infinity)
        }
        .buttonStyle(.bordered)
        .tint(control.value == 0 ? nil : GoKeys.accent)
        .inactive(!control.active)
        .disabled(!control.active)
        .help(tip("\(control.label): \(control.text). Reverse moves it the other way.", "\(Wording.tap) for Off, On, Reverse in turn."))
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
        ForEach(groups, id: \.key) { group in
            Card(title: group.title, minHeight: GoKeys.settingsHeight) {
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
            .inactive(!control.active)
    }

    private func amount(_ control: ControlView) -> some View {
        Knob(control: control, labelled: false) { send(control.set($0)) } reset: { send(control.reset) }
            .inactive(!control.active)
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
            ? tip("\(what) follows the red pad: pressing it moves this layer.", "\(Wording.tap) so it ignores it.")
            : tip("\(what) ignores the red pad.", "\(Wording.tap) so it follows it.")
        return Button {
            send(.toggleFollowsModulation(follow.layer))
        } label: {
            Text("\(follow.layer + 1) · \(name)")
                .lineLimit(1)
                .minimumScaleFactor(0.8)
                .frame(maxWidth: .infinity)
        }
        .buttonStyle(PadButtonStyle(on: follow.on, choice: true))
        .inactive(!follow.plays)
        .help(help)
        .accessibilityLabel(follow.label)
        .accessibilityValue(follow.on ? "Follows the modulation" : "Ignores the modulation")
    }
}
