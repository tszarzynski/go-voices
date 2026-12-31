import App
import SwiftUI

// The parts both diagrams (Layers, Effects) draw with: the blocks' type,
// face, a block button's plainness, the wires and arrows, and where each
// block is.

/// The diagram's blocks' sizes (their main settings' type is the
/// `summary` text role).
@MainActor
enum BlockType {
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
            .frame(width: GoKeys.dot, height: GoKeys.dot)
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
                    // One size whatever the symbol, so the names line up
                    // from block to block.
                    .frame(width: GoKeys.t(18), height: GoKeys.t(16))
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
            Text(summary).goKeys(.summary, color: pad.text)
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

extension View {
    /// A diagram block's button, for the Layers and the Effects diagrams:
    /// plain, its bounds kept under `key` for the lines drawn to it, and
    /// faded while `faded` (less than a setting: its name still reads).
    @MainActor func diagramBlock(key: String, faded: Bool = false) -> some View {
        buttonStyle(.plain)
            .focusEffectDisabled()
            .opacity(faded ? GoKeys.off : 1)
            .anchorPreference(key: BlockBounds.self, value: .bounds) { [key: $0] }
    }
}
