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
        ScrollView(axes) { content }
            .withoutEdgeEffect()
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
