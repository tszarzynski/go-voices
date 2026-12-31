import AppKit
@testable import GoVoices
import SwiftUI
import Testing

extension WindowTests {
    /// The right inset of what a `Scroller` holds.
    @MainActor
    struct ScrollerTests {
        private final class Seen { var width: CGFloat = 0 }

        private let seen = Seen()
        private let window: NSWindow
        private let host: NSHostingView<AnyView>

        init() {
            window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 300, height: 400), styleMask: [.titled], backing: .buffered, defer: false)
            window.isReleasedWhenClosed = false
            host = NSHostingView(rootView: AnyView(EmptyView()))
            window.contentView = host
        }

        /// The width left for a page's content, `height` tall.
        private func content(height: CGFloat) -> some View {
            let seen = seen
            return Color.clear.frame(height: height)
                .onGeometryChange(for: CGFloat.self) { $0.size.width } action: { seen.width = $0 }
                .scrolledPage()
        }

        private func width(_ view: some View) async throws -> CGFloat {
            host.rootView = AnyView(view)
            for _ in 0 ..< 10 {
                host.layoutSubtreeIfNeeded()
                try await Task.sleep(for: .milliseconds(20))
            }
            return seen.width
        }

        @Test("Offered less than its scroller's width, the right inset is less: a bar has the rest")
        func besideABar() async throws {
            let width = try await width(content(height: 50).environment(\.scrollerWidth, 317))
            #expect(abs(width - (300 - GoKeys.page - GoKeys.tight)) < 0.5)
        }

        @Test("With nothing to scroll, both sides are the page's")
        func noBar() async throws {
            let width = try await width(Scroller { content(height: 50) })
            #expect(abs(width - (300 - 2 * GoKeys.page)) < 0.5)
        }

        @Test("Scrolling, the inset fits the bars this Mac shows")
        func scrolling() async throws {
            let width = try await width(Scroller { content(height: 2000) })
            let style = NSScroller.preferredScrollerStyle
            let bar = style == .legacy ? NSScroller.scrollerWidth(for: .regular, scrollerStyle: style) : 0
            let right = style == .legacy ? GoKeys.tight : GoKeys.page
            #expect(abs(width - (300 - bar - GoKeys.page - right)) < 0.5)
        }
    }
}
