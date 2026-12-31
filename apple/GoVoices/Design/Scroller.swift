import SwiftUI
#if os(macOS)
import AppKit
#endif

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

    /// There's more down it than shows, so it has a scroll bar.
    @State private var scrolls = false
    #if os(macOS)
    /// Scroll bars always shown (a mouse, or System Settings), each in room
    /// of its own; else over the content while it scrolls.
    @State private var barsShown = NSScroller.preferredScrollerStyle == .legacy
    #else
    private let barsShown = false
    #endif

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
            content.environment(\.scrollBarBeside, barsShown && scrolls && axes.contains(.vertical))
        }
        .withoutEdgeEffect()
        .onScrollGeometryChange(for: Bool.self) { $0.contentSize.height > $0.containerSize.height } action: { _, more in
            scrolls = more
        }
        #if os(macOS)
        .onReceive(NotificationCenter.default.publisher(for: NSScroller.preferredScrollerStyleDidChangeNotification)) { _ in
            barsShown = NSScroller.preferredScrollerStyle == .legacy
        }
        #endif
    }
}

extension EnvironmentValues {
    /// In a `Scroller` whose scroll bar has taken room beside the content:
    /// the content's right inset is less, not added to the bar's room.
    @Entry var scrollBarBeside = false
}

private struct ScrolledPage: ViewModifier {
    @Environment(\.scrollBarBeside) private var barBeside

    func body(content: Content) -> some View {
        content
            .padding([.leading, .vertical], GoKeys.page)
            .padding(.trailing, barBeside ? GoKeys.tight : GoKeys.page)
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
