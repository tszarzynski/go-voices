import App
import SwiftUI

/// The layer picked's own blocks: its path (wave → pitch → filter → amp,
/// the amp's wire running on to the mix) and, beneath, what moves it and
/// its range, each mover joined by a dotted line to what it moves.
struct LayerFrame: View {
    let layers: LayersView
    let send: (Event) -> Void

    var body: some View {
        // Each row as tall as its tallest block, so a row lines up.
        VStack(alignment: .leading, spacing: FlowGrid.rows) {
            HStack(spacing: 0) {
                ForEach(Array(layers.path.enumerated()), id: \.element.name) { index, block in
                    if index > 0 { Wire() }
                    BlockButton(block: block, send: send)
                }
            }
            .fixedSize(horizontal: false, vertical: true)
            // Under the path's blocks, column by column: every block as
            // wide, the columns past the movers left empty.
            HStack(spacing: FlowGrid.gap) {
                ForEach(layers.movers, id: \.name) { block in
                    BlockButton(block: block, send: send)
                }
                ForEach(layers.movers.count ..< max(layers.path.count, layers.movers.count), id: \.self) { _ in
                    Color.clear.frame(maxWidth: .infinity, maxHeight: 1)
                }
            }
            .fixedSize(horizontal: false, vertical: true)
        }
        .overlayPreferenceValue(BlockBounds.self) { bounds in
            GeometryReader { proxy in
                movement(bounds: bounds, in: proxy)
            }
            // Drawn afresh whenever what the movers move changes (a reset
            // too), not only when the blocks move.
            .id(layers.movers.map(\.targets))
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
    }

    /// The dotted lines from each mover to what it moves: up to a block of
    /// the path, or (the step LFO) over to the LFO that plays it.
    private func movement(bounds: [String: Anchor<CGRect>], in proxy: GeometryProxy) -> some View {
        let blocks = layers.path + layers.movers
        let lines: [(from: CGRect, to: CGRect, sideways: Bool)] = layers.movers.flatMap { mover in
            mover.targets.compactMap { target -> (CGRect, CGRect, Bool)? in
                guard let to = blocks.first(where: { $0.section == target }),
                      let fromBounds = bounds[mover.name], let toBounds = bounds[to.name] else { return nil }
                let sideways = layers.movers.contains { $0.section == target }
                return (proxy[fromBounds], proxy[toBounds], sideways)
            }
        }
        return Path { path in
            for line in lines {
                let start = CGPoint(x: line.from.midX, y: line.from.minY)
                if line.sideways {
                    // Over the top of the row, to the LFO beside it.
                    let end = CGPoint(x: line.to.midX, y: line.to.minY)
                    let lift = GoKeys.s(20)
                    path.move(to: start)
                    path.addCurve(
                        to: end,
                        control1: CGPoint(x: start.x, y: start.y - lift),
                        control2: CGPoint(x: end.x, y: end.y - lift)
                    )
                } else {
                    let end = CGPoint(x: line.to.midX, y: line.to.maxY)
                    let middle = (start.y + end.y) / 2
                    path.move(to: start)
                    path.addCurve(
                        to: end,
                        control1: CGPoint(x: start.x, y: middle),
                        control2: CGPoint(x: end.x, y: middle)
                    )
                }
            }
        }
        .stroke(GoKeys.look.lit.base.opacity(0.9), style: Dotted.style)
    }
}

/// The diagram's type: a block's main settings, larger than the rest.
@MainActor
enum BlockType {
    static var summary: Font { .ui(16, weight: .semibold, relativeTo: .headline) }
    /// Every block's least height, path and movers alike, so the rows
    /// match; larger text makes a row taller.
    static var height: CGFloat { GoKeys.s(88) }
}

/// What a block moves or what moves it, at its foot: a small arrow, then
/// the words, on one line.
struct LinkLabel: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: GoKeys.tight) {
            configuration.icon.font(.system(size: GoKeys.t(9), weight: .bold))
            configuration.title.font(GoKeysText.detail.font)
                .lineLimit(2)
                .minimumScaleFactor(0.75)
        }
    }
}

/// A changed mark on a pad: a dot in the pad's own dark text colour.
struct ChangedDot: View {
    let pad: Pad

    var body: some View {
        Circle().fill(pad.text)
            .frame(width: GoKeys.s(6), height: GoKeys.s(6))
            .accessibilityLabel("Changed")
    }
}

/// The line between two blocks of the path, with an arrow along it.
struct Wire: View {
    var body: some View {
        GeometryReader { proxy in
            let y = proxy.size.height / 2
            FlowArrow(from: CGPoint(x: 2, y: y), to: CGPoint(x: proxy.size.width - 2, y: y))
        }
        .frame(width: FlowGrid.gap)
        .accessibilityHidden(true)
    }
}

/// Every arrow of the diagram, any way it points: a dotted line, then an
/// open head drawn with the dots' weight.
struct FlowArrow: View {
    let from: CGPoint
    let to: CGPoint

    var body: some View {
        let head = GoKeys.s(4)
        let length = max(hypot(to.x - from.x, to.y - from.y), 1)
        // Along the arrow, and across it.
        let (ux, uy) = ((to.x - from.x) / length, (to.y - from.y) / length)
        let base = CGPoint(x: to.x - ux * head, y: to.y - uy * head)
        ZStack {
            Path { path in
                path.move(to: from)
                path.addLine(to: CGPoint(x: base.x - ux * 2, y: base.y - uy * 2))
            }
            .stroke(Dotted.line, style: Dotted.style)
            Path { path in
                path.move(to: CGPoint(x: base.x - uy * head, y: base.y + ux * head))
                path.addLine(to: to)
                path.addLine(to: CGPoint(x: base.x + uy * head, y: base.y - ux * head))
            }
            .stroke(Dotted.line, style: StrokeStyle(lineWidth: Dotted.width, lineCap: .round, lineJoin: .round))
        }
        .accessibilityHidden(true)
    }
}

/// Where each block is, by name, for the diagram's lines.
struct BlockBounds: PreferenceKey {
    static let defaultValue: [String: Anchor<CGRect>] = [:]
    static func reduce(value: inout [String: Anchor<CGRect>], nextValue: () -> [String: Anchor<CGRect>]) {
        value.merge(nextValue()) { $1 }
    }
}

extension BlockView {
    /// Its symbol in the diagram.
    var symbol: String {
        switch section {
        case .wave: "waveform"
        case .pitch: "arrow.up.and.down"
        case .filter: "line.3.horizontal.decrease"
        case .amp: "speaker.wave.2"
        case .lfo1, .lfo2: "point.topleft.down.to.point.bottomright.curvepath"
        case .step: "chart.bar"
        case .mix: "arrow.triangle.merge"
        case .modulation: "hand.point.up.left"
        }
    }
}

/// One block of the diagram: its symbol and name, its summary, more of it,
/// and what moves it or what it moves; at least `BlockType.height`, and as
/// tall as its row. Plain silver, the part lanes' colour without their dots; lit in
/// the lane's colour while it's the part shown; marked when changed.
struct BlockButton: View {
    let block: BlockView
    let send: (Event) -> Void

    /// What its reset puts back: the whole sound's blocks whole, a layer's
    /// on the layers selected.
    private var resetScope: String {
        switch block.section {
        case .mix, .modulation: "it for the whole sound"
        default: "it on the layer selected, or every one with All"
        }
    }

    var body: some View {
        let pad = Pad.picked(block.selected)
        Button { send(.showSection(block.section)) } label: {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                HStack(spacing: GoKeys.tight) {
                    Image(systemName: block.symbol)
                        .font(.system(size: GoKeys.t(12), weight: .semibold))
                        .foregroundStyle(pad.dim)
                    Text(caps: block.name).goKeys(.label, color: pad.dim)
                        .lineLimit(1)
                    Spacer(minLength: 0)
                    if block.edited {
                        ChangedDot(pad: pad)
                    }
                }
                // Its main settings lead, on one line; the rest smaller.
                Text(block.summary).font(BlockType.summary).foregroundStyle(pad.text)
                    .lineLimit(1)
                    .minimumScaleFactor(0.7)
                if !block.detail.isEmpty {
                    Text(block.detail).goKeys(.readout, color: pad.dim)
                        .lineLimit(1)
                        .minimumScaleFactor(0.8)
                }
                // The amp's envelope, drawn small, as its card draws it.
                if !block.shape.isEmpty {
                    EnvelopeShape(points: block.shape, color: pad.dim, framed: false)
                        .frame(height: GoKeys.s(18))
                }
                Spacer(minLength: 0)
                if !block.link.isEmpty {
                    Label(block.link, systemImage: "arrow.turn.down.right")
                        .labelStyle(LinkLabel())
                        .foregroundStyle(pad.text)
                }
            }
            .frame(maxWidth: .infinity, minHeight: BlockType.height, maxHeight: .infinity, alignment: .topLeading)
            .padding(GoKeys.page)
            .background(pad.base, in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [block.name: $0] }
        .contextMenu {
            Button("Reset \(block.name)") { send(.resetSection(block.section)) }
                .disabled(!block.edited)
        }
        .help(tip("\(block.name): \(Texts.shared.blocks[block.name] ?? "").", "\(Wording.tap) to show its settings below; \(Wording.menu) to reset \(resetScope)."))
        .accessibilityLabel(block.name)
        .accessibilityValue(
            [block.summary, block.detail, block.link, block.edited ? "Changed" : ""]
                .filter { !$0.isEmpty }.joined(separator: ", ")
        )
        .accessibilityAddTraits(block.selected ? .isSelected : [])
    }
}
