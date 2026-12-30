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
                ForEach(Array(layers.path.enumerated()), id: \.element.section) { index, block in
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
                    ForEach(layers.movers, id: \.section) { block in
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

extension BlockView {
    /// Its symbol in the diagram.
    var symbol: String {
        switch section {
        case .wave: Symbol.wave
        case .pitch: Symbol.pitch
        case .filter: Symbol.filter
        case .amp: Symbol.output
        case .lfo1, .lfo2: Symbol.lfo
        case .step: Symbol.stepLFO
        case .mix: Symbol.mix
        case .modulation: Symbol.modulation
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
        .diagramBlock(key: block.name)
        .contextMenu {
            Button(Wording.Item.reset) { send(.resetSection(block.section)) }
                .disabled(!block.edited)
        }
        // What its reset puts back: the whole sound's blocks whole, a layer's
        // on the layers selected.
        .help(Wording.Layers.blockTip(block.name, about: Texts.shared.blocks[block.section] ?? "", wholeSound: block.resetsWholeSound))
        .accessibilityLabel(block.name)
        .accessibilityValue(Wording.list([block.summary, block.detail, block.link, block.edited ? Wording.changed : ""]))
        .selectedTrait(block.selected)
    }
}
