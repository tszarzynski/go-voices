import SwiftUI

/// The app's one scroll view: every scrolling area is one, so how they
/// scroll, and how their scroll bars look, is set here once. Scroll
/// position, geometry and `ScrollViewReader` reach it as a `ScrollView`'s.
struct Scroller<Content: View>: View {
    let axes: Axis.Set
    /// Whether it takes all the room it's given, whatever's in it. Then
    /// what scrolls into view doesn't have the whole window measured again
    /// at each frame, too slow for a smooth scroll: the main window's all do.
    let fills: Bool
    @ViewBuilder let content: Content

    /// Its own width, scroll bar and all.
    @State private var width: CGFloat?

    init(_ axes: Axis.Set = .vertical, fills: Bool = false, @ViewBuilder content: () -> Content) {
        self.axes = axes
        self.fills = fills
        self.content = content()
    }

    var body: some View {
        if fills {
            // An overlay's size is never asked for by what's around it.
            Color.clear.overlay { scroll }
        } else {
            scroll
        }
    }

    private var scroll: some View {
        ScrollView(axes) {
            content.environment(\.scrollerWidth, axes == .vertical ? width : nil)
        }
        .withoutEdgeEffect()
        .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { width = $0 }
    }
}

extension EnvironmentValues {
    /// The width of the vertical `Scroller` it's in, scroll bar and all.
    @Entry var scrollerWidth: CGFloat?
}

/// Insets what a `Scroller` holds. Offered less than the Scroller's width,
/// a scroll bar that's always shown has taken the rest: the right inset is
/// `besideBar` then, not added whole to the bar's room; else `trailing`.
/// Worked out from the width offered, as it's laid out, never from whether
/// it scrolls: the inset can change that, and the two would go round.
struct ScrolledInset: SwiftUI.Layout {
    let scroller: CGFloat?
    let leading: CGFloat
    let trailing: CGFloat
    let besideBar: CGFloat
    var vertical: CGFloat = 0

    /// Both sides' insets in `width`.
    private func sides(_ width: CGFloat?) -> CGFloat {
        guard let width, let scroller, width < scroller - 1 else { return leading + trailing }
        return leading + besideBar
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let sides = sides(proposal.width)
        let inner = ProposedViewSize(
            width: proposal.width.map { max($0 - sides, 0) }, height: proposal.height.map { max($0 - 2 * vertical, 0) }
        )
        let size = subviews.first?.sizeThatFits(inner) ?? .zero
        return CGSize(width: size.width + sides, height: size.height + 2 * vertical)
    }

    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        let sides = sides(proposal.width)
        subviews.first?.place(
            at: CGPoint(x: bounds.minX + leading, y: bounds.minY + vertical),
            proposal: ProposedViewSize(width: max(bounds.width - sides, 0), height: max(bounds.height - 2 * vertical, 0))
        )
    }
}

private struct ScrolledPage: ViewModifier {
    @Environment(\.scrollerWidth) private var scroller

    func body(content: Content) -> some View {
        ScrolledInset(
            scroller: scroller, leading: GoKeys.page, trailing: GoKeys.page, besideBar: GoKeys.tight, vertical: GoKeys.page
        ) { content }
    }
}

extension View {
    /// The page's inset round what a `Scroller` holds, less on the right
    /// where a scroll bar has its own room there.
    @ViewBuilder func scrolledPage(_ on: Bool = true) -> some View {
        if on { modifier(ScrolledPage()) } else { self }
    }
}

private extension View {
    /// Without the blur macOS 26 adds where content scrolls under an edge:
    /// the panels end plainly there, and it's more to draw at each frame.
    @ViewBuilder func withoutEdgeEffect() -> some View {
        if #available(macOS 26, iOS 26, *) {
            scrollEdgeEffectHidden(true, for: .all)
        } else {
            self
        }
    }
}
