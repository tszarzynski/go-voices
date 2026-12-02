import App
import SwiftUI

/// How the sound flows, in three sections joined by arrows: the layer
/// picker (a pad per layer, and All); the layer picked's own blocks, its
/// path (wave → pitch → filter → amp) with what moves it beneath; and
/// the whole sound's, the mix and the red pad, where the path runs on to.
/// Pads and blocks alike are silver, lit in the lane's colour when picked.
/// Click a block to show its settings.
struct FlowDiagram: View {
    let layers: LayersView
    let send: (Event) -> Void

    private var gap: CGFloat { FlowGrid.gap }
    private var inset: CGFloat { FlowSection.inset }
    /// The diagram's width, for its columns.
    @State private var width: CGFloat = 0
    #if os(iOS)
    @Environment(\.horizontalSizeClass) private var sizeClass
    #endif

    /// The least width its blocks read at: narrower (an iPhone upright), it
    /// scrolls across.
    private static var least: CGFloat { GoKeys.s(680) }

    /// The whole sound's column, inside its border: as wide as a block of
    /// the layer's, five columns across the diagram's two sections.
    private var column: CGFloat {
        max((width - 4 * inset - 4 * gap) / 5, GoKeys.s(100))
    }

    var body: some View {
        #if os(iOS)
        if sizeClass == .compact {
            ScrollView(.horizontal) { diagram.frame(width: Self.least) }
        } else {
            diagram
        }
        #else
        diagram
        #endif
    }

    private var diagram: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .top, spacing: 0) {
                // On the blocks' grid: a layer's pad over each block of the
                // path, All over the whole sound's column.
                HStack(spacing: 0) {
                    HStack(spacing: gap) {
                        ForEach(layers.cards, id: \.layer) { card in
                            LayerTab(card: card, paste: layers.paste, send: send)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    AllTab(on: layers.all, send: send)
                        .frame(width: column)
                        .padding(.leading, 2 * inset + gap)
                }
                .fixedSize(horizontal: false, vertical: true)
                .frame(maxWidth: .infinity, alignment: .leading)
                .flowSection()
                .transformAnchorPreference(key: BlockBounds.self, value: .bounds) { $0["picker"] = $1 }
            }
            // Both sections' blocks in shared rows; their borders drawn
            // round them from where the blocks are.
            LayerFrame(layers: layers, column: column, send: send)
                .padding(inset)
                .padding(.top, gap)
        }
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
        .overlayPreferenceValue(BlockBounds.self) { bounds in
            GeometryReader { proxy in
                arrow(bounds: bounds, in: proxy)
            }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(layers.flow)
    }

    /// Round `blocks`, a section's border: an inset out from them.
    private func border(_ blocks: [BlockView], bounds: [String: Anchor<CGRect>], in proxy: GeometryProxy) -> CGRect? {
        blocks.compactMap { bounds[$0.name].map { proxy[$0] } }
            .reduce(nil) { union, rect in union?.union(rect) ?? rect }
            .map { $0.insetBy(dx: -inset, dy: -inset) }
    }

    /// The layer's section and the whole sound's, in their dotted borders;
    /// from the picker down into the layer's blocks, border to border, in
    /// the blocks' middle; and the amp's way on to the whole sound's, level
    /// with the amp however tall its row grows.
    private func arrow(bounds: [String: Anchor<CGRect>], in proxy: GeometryProxy) -> some View {
        let from = bounds["picker"].map { proxy[$0] }
        let to = border(layers.path + layers.movers, bounds: bounds, in: proxy)
        let whole = border(layers.shared, bounds: bounds, in: proxy)
        let amp = layers.path.last.flatMap { bounds[$0.name] }.map { proxy[$0] }
        return ZStack {
            ForEach([to, whole].compactMap(\.self), id: \.minX) { rect in
                RoundedRectangle(cornerRadius: GoKeys.radius * 2)
                    .stroke(Dotted.line, style: Dotted.style)
                    .frame(width: rect.width, height: rect.height)
                    .position(x: rect.midX, y: rect.midY)
            }
            if let from, let to {
                FlowArrow(
                    from: CGPoint(x: to.midX, y: from.maxY + 2),
                    to: CGPoint(x: to.midX, y: to.minY - 2)
                )
            }
            if let to, let whole, let amp {
                FlowArrow(
                    from: CGPoint(x: to.maxX + 2, y: amp.midY),
                    to: CGPoint(x: whole.minX - 2, y: amp.midY)
                )
            }
        }
    }
}

/// The diagram's grid: one gap between every block, pad and section,
/// across and down (an arrow's length).
@MainActor
enum FlowGrid {
    static var gap: CGFloat { GoKeys.s(22) }
    /// Between the two rows of blocks: as far apart as the picker's pads
    /// are from the first row, across the two borders between them.
    static var rows: CGFloat { gap + 2 * FlowSection.inset }
}

/// The layer picker's type and size: each pad led by its wave, as a part
/// lane by its sound, every pad (All too) as tall.
@MainActor
enum PickerType {
    static var wave: Font { .ui(15, weight: .semibold, relativeTo: .headline) }
    static var height: CGFloat { GoKeys.s(56) }
}

/// One of the diagram's three sections (the layer picker, the layer's
/// blocks, the whole sound's): a little inset, in a light dotted border.
struct FlowSection: ViewModifier {
    static var inset: CGFloat { GoKeys.s(10) }

    func body(content: Content) -> some View {
        content
            .padding(Self.inset)
            .overlay {
                RoundedRectangle(cornerRadius: GoKeys.radius * 2)
                    .stroke(Dotted.line, style: Dotted.style)
            }
    }
}

extension View {
    func flowSection() -> some View { modifier(FlowSection()) }
}

/// The app's one dotted line: small silver dots, for the diagram's lines,
/// chevrons and frames, the settings' edge, and the outlines of Add part
/// and the picked layer.
enum Dotted {
    static let width: CGFloat = 1.5
    static var style: StrokeStyle { StrokeStyle(lineWidth: width, lineCap: .round, dash: [0.1, 4]) }
    /// Every dotted thing is silver: lines, chevrons, frames, outlines.
    static var line: Color { Pad.silver.base }
}
