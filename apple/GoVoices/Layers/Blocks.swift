import App
import SwiftUI

/// The blocks, in two rows: the layer picked's path (wave → pitch →
/// filter → amp) then the mix, and beneath, what moves the layer and the
/// red pad. Each row is one row across both sections, as tall as its
/// tallest block, so the whole sound's blocks line up with the layer's.
/// Each mover is joined by a dotted line to what it moves.
struct LayerFrame: View {
    let layers: LayersView
    /// The whole sound's column: as wide as one of the layer's blocks.
    let column: CGFloat
    let send: (Event) -> Void

    /// Between the layer's section and the whole sound's: both borders'
    /// insets and the arrow between them.
    static var join: CGFloat { 2 * FlowSection.inset + FlowGrid.gap }

    private var mix: BlockView? { layers.shared.first { $0.section == .mix } }
    private var pad: BlockView? { layers.shared.first { $0.section == .modulation } }

    var body: some View {
        VStack(alignment: .leading, spacing: FlowGrid.rows) {
            HStack(spacing: 0) {
                ForEach(Array(layers.path.enumerated()), id: \.element.name) { index, block in
                    if index > 0 { Wire() }
                    BlockButton(block: block, send: send)
                }
                shared(mix)
            }
            .fixedSize(horizontal: false, vertical: true)
            // Under the path's blocks, column by column: every block as
            // wide, the columns past the movers left empty.
            HStack(spacing: 0) {
                HStack(spacing: FlowGrid.gap) {
                    ForEach(layers.movers, id: \.name) { block in
                        BlockButton(block: block, send: send)
                    }
                    ForEach(layers.movers.count ..< max(layers.path.count, layers.movers.count), id: \.self) { _ in
                        Color.clear.frame(maxWidth: .infinity, maxHeight: 1)
                    }
                }
                shared(pad)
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

    /// A block of the whole sound's, across the join from the layer's.
    @ViewBuilder
    private func shared(_ block: BlockView?) -> some View {
        if let block {
            Color.clear.frame(width: Self.join, height: 1)
            BlockButton(block: block, send: send).frame(width: column)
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
        .stroke(Dotted.line, style: Dotted.style)
    }
}

/// The diagram's type: a block's main settings, larger than the rest.
@MainActor
enum BlockType {
    static var summary: Font { .ui(16, weight: .semibold, relativeTo: .headline) }
    /// Every block's least height, in both diagrams (a layer's pad, a
    /// path block, a mover, an effect, a part); a row is as tall as its
    /// tallest, and larger text makes it taller.
    static var height: CGFloat { GoKeys.s(56) }
}

extension View {
    /// The one block surface, for every block and pad of both diagrams:
    /// the page inset, at least `BlockType.height` and as tall as its row,
    /// on `pad`'s colour (faded by `fade`), its corners rounded.
    func blockSurface(_ pad: Pad, fade: Double = 1) -> some View {
        padding(GoKeys.page)
            .frame(maxWidth: .infinity, minHeight: BlockType.height, maxHeight: .infinity, alignment: .topLeading)
            .background(pad.base.opacity(fade), in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
    }
}

/// What a block moves or what moves it, at its foot: a small arrow, then
/// the words, on one line.
struct LinkLabel: LabelStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: GoKeys.tight) {
            configuration.icon.icon(.mark)
            configuration.title.goKeysType(.detail)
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
            .accessibilityLabel(Wording.changed)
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

/// Every arrow of the diagram, any way it points: a dotted line with an
/// open head at its middle, dotted as the line is.
struct FlowArrow: View {
    let from: CGPoint
    let to: CGPoint

    var body: some View {
        // Long enough for its dots: a dot at the tip and two along each side.
        let head = GoKeys.s(7)
        let length = max(hypot(to.x - from.x, to.y - from.y), 1)
        // Along the arrow, and across it.
        let (ux, uy) = ((to.x - from.x) / length, (to.y - from.y) / length)
        // The head's tip a little past the middle, so the chevron sits on it.
        let tip = CGPoint(x: (from.x + to.x) / 2 + ux * head / 2, y: (from.y + to.y) / 2 + uy * head / 2)
        let base = CGPoint(x: tip.x - ux * head, y: tip.y - uy * head)
        ZStack {
            Path { path in
                path.move(to: from)
                path.addLine(to: to)
            }
            .stroke(Dotted.line, style: Dotted.style)
            // Each side drawn from the tip, so both start on a dot there.
            Path { path in
                path.move(to: tip)
                path.addLine(to: CGPoint(x: base.x - uy * head, y: base.y + ux * head))
                path.move(to: tip)
                path.addLine(to: CGPoint(x: base.x + uy * head, y: base.y - ux * head))
            }
            .stroke(Dotted.line, style: Dotted.style)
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
        case .amp: Symbol.output
        case .lfo1, .lfo2: "point.topleft.down.to.point.bottomright.curvepath"
        case .step: "chart.bar"
        case .mix: "arrow.triangle.merge"
        case .modulation: "hand.point.up.left"
        }
    }
}

/// A block's face, as both diagrams (Layers, Effects) draw it: its symbol
/// and name, its summary, more of it, then anything of its own; at least
/// `BlockType.height` (`blockSurface`), and as tall as its row. Plain silver, lit while
/// picked, marked when changed.
struct BlockFace<Extra: View>: View {
    let symbol: String
    let name: String
    let summary: String
    var detail = ""
    let selected: Bool
    let edited: Bool
    /// Under the rest, in the block's colours.
    @ViewBuilder var extra: (Pad) -> Extra

    var body: some View {
        let pad = Pad.picked(selected)
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            HStack(spacing: GoKeys.tight) {
                Image(systemName: symbol)
                    .icon(.control)
                    .foregroundStyle(pad.dim)
                Text(caps: name).goKeys(.label, color: pad.dim)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
                Spacer(minLength: 0)
                if edited {
                    ChangedDot(pad: pad)
                }
            }
            // Its main settings lead, on one line; the rest smaller.
            Text(summary).font(BlockType.summary).foregroundStyle(pad.text)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
            if !detail.isEmpty {
                Text(detail).goKeys(.readout, color: pad.dim)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
            extra(pad)
        }
        .blockSurface(pad)
    }
}

extension BlockFace where Extra == EmptyView {
    init(
        symbol: String, name: String, summary: String, detail: String = "", selected: Bool, edited: Bool
    ) {
        self.init(
            symbol: symbol, name: name, summary: summary, detail: detail, selected: selected, edited: edited
        ) { _ in
            EmptyView()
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
        Button { send(.showSection(block.section)) } label: {
            BlockFace(
                symbol: block.symbol, name: block.name, summary: block.summary, detail: block.detail,
                selected: block.selected, edited: block.edited
            ) { pad in
                // The amp's envelope, drawn small, as its card draws it.
                if !block.shape.isEmpty {
                    EnvelopeShape(points: block.shape, color: pad.dim, framed: false)
                        .frame(height: GoKeys.s(18))
                }
                Spacer(minLength: 0)
                if !block.link.isEmpty {
                    Label(block.link, systemImage: Symbol.moves)
                        .labelStyle(LinkLabel())
                        .foregroundStyle(pad.text)
                }
            }
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [block.name: $0] }
        .contextMenu {
            Button(Wording.Item.reset) { send(.resetSection(block.section)) }
                .disabled(!block.edited)
        }
        .help(tip("\(block.name): \(Texts.shared.blocks[block.name] ?? "").", "\(Wording.tap) to show its settings below; \(Wording.menu) to reset \(resetScope)."))
        .accessibilityLabel(block.name)
        .accessibilityValue(
            [block.summary, block.detail, block.link, block.edited ? Wording.changed : ""]
                .filter { !$0.isEmpty }.joined(separator: ", ")
        )
        .accessibilityAddTraits(block.selected ? .isSelected : [])
    }
}
