import AppKit
@testable import GoVoices
import SwiftUI
import Testing

extension WindowTests {
    @MainActor
    struct RowListTests {
        private struct Row: Identifiable { let id: Int }

        /// A row that says so when its view is given another row.
        private struct Watched: View {
            let row: Int
            let reused: () -> Void

            var body: some View {
                Text("\(row)")
                    .onChange(of: row) { reused() }
            }
        }

        private final class Count { var reused = 0 }

        private let count = Count()
        private let window: NSWindow
        private let host: NSHostingView<AnyView>

        init() {
            window = NSWindow(contentRect: NSRect(x: 0, y: 0, width: 300, height: 400), styleMask: [.titled], backing: .buffered, defer: false)
            window.isReleasedWhenClosed = false
            host = NSHostingView(rootView: AnyView(EmptyView()))
            window.contentView = host
        }

        private func list(_ rows: some Sequence<Int>, current: Int?, ownViews: Bool? = nil) async throws {
            let count = count
            host.rootView = AnyView(RowList(lines: rows.map { .row(Row(id: $0)) }, id: \.id, current: current, ownViews: ownViews) { row in
                Watched(row: row.id) { count.reused += 1 }
            })
            try await settle()
        }

        private func settle() async throws {
            host.layoutSubtreeIfNeeded()
            try await Task.sleep(for: .milliseconds(600))
            host.layoutSubtreeIfNeeded()
        }

        private func scroller(in view: NSView) -> NSScrollView? {
            (view as? NSScrollView) ?? view.subviews.lazy.compactMap { scroller(in: $0) }.first
        }

        private var offset: CGFloat { scroller(in: host)?.contentView.bounds.minY ?? -1 }

        /// The list scrolls to a row that becomes the current one, and stays put
        /// when it's the rows round it that change.
        @Test func scrollsOnlyToAnotherCurrentRow() async throws {
            try await list(0..<500, current: 300)
            #expect(offset == 0)
            try await list(100..<500, current: 300)
            #expect(offset == 0)
            try await list(100..<500, current: 400)
            #expect(offset > 0)
        }

        /// With a view of its own, a row's view is never given another row as
        /// the list scrolls, so what's focused stays the row it was.
        @Test func ownViewsAreNeverAnotherRows() async throws {
            try await list(0..<500, current: nil, ownViews: true)
            try await list(0..<500, current: 250, ownViews: true)
            #expect(offset > 0)
            #expect(count.reused == 0)
        }
    }
}
