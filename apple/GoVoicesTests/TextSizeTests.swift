import App
import AppKit
@testable import GoVoices
import SwiftUI
import Testing

extension WindowTests {
    /// Another Text Size lays the main window out at once, as resizing it does.
    @MainActor
    struct TextSizeTests {
        /// Narrow enough for the Edit panel's width to hang on the Text Size,
        /// and wide enough for both.
        private static let size = NSSize(width: 1082, height: 880)

        @Test func laidOutAtOnce() async throws {
            let bridge = FfiBridge()
            _ = bridge.update(try Event.toggleEditor.bincodeSerialize())
            let view = try ViewModel.bincodeDeserialize(input: bridge.view())
            #expect(view.editor != nil)

            // The size drawn, put back (the core keeps the person's own;
            // setting it here saves nothing).
            let size = Appearance.shared.size
            defer { Appearance.shared.size = size }

            for (from, to) in [(TextSize.comfortable, TextSize.compact), (.compact, .comfortable)] {
                Appearance.shared.size = from
                let window = NSWindow(contentRect: NSRect(origin: .zero, size: Self.size), styleMask: [.titled, .resizable], backing: .buffered, defer: false)
                window.isReleasedWhenClosed = false
                let host = NSHostingView(rootView: BrowserScreen(view: view) { _ in })
                window.contentView = host
                window.setContentSize(Self.size)
                _ = try await picture(of: host)

                Appearance.shared.size = to
                let changed = try await picture(of: host)
                window.setContentSize(NSSize(width: Self.size.width + 20, height: Self.size.height))
                _ = try await picture(of: host)
                window.setContentSize(Self.size)
                #expect(try await picture(of: host) == changed, "\(from) to \(to)")
            }
        }

        private func picture(of host: NSView) async throws -> Data {
            for _ in 0 ..< 5 {
                host.layoutSubtreeIfNeeded()
                try await Task.sleep(for: .milliseconds(50))
            }
            let drawn = try #require(host.bitmapImageRepForCachingDisplay(in: host.bounds))
            host.cacheDisplay(in: host.bounds, to: drawn)
            return try #require(drawn.tiffRepresentation)
        }
    }
}
