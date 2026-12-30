import SwiftUI

/// The app's one scroll view: every scrolling area is one, so how they
/// scroll, and how their scroll bars look, is set here once. Scroll
/// position, geometry and `ScrollViewReader` reach it as a `ScrollView`'s.
struct Scroller<Content: View>: View {
    let axes: Axis.Set
    @ViewBuilder let content: Content

    init(_ axes: Axis.Set = .vertical, @ViewBuilder content: () -> Content) {
        self.axes = axes
        self.content = content()
    }

    var body: some View {
        ScrollView(axes) { content }
            .withoutEdgeEffect()
    }
}

private extension View {
    /// Without the blur macOS 26 adds where content scrolls under an edge:
    /// the panels end plainly there, and it slows a full screen window.
    @ViewBuilder func withoutEdgeEffect() -> some View {
        if #available(macOS 26, iOS 26, *) {
            scrollEdgeEffectHidden(true, for: .all)
        } else {
            self
        }
    }
}
