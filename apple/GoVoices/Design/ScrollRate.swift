#if os(macOS)
import AppKit
import QuartzCore

/// Asks for the screen's full rate (120 frames a second on a ProMotion
/// one) while anything scrolls, until it comes to rest. In a full screen
/// window macOS lets the rate fall to 60 unless it's asked, however little
/// there is to draw.
@MainActor
final class ScrollRate: NSObject {
    static let shared = ScrollRate()

    /// Runs only while scrolling: it's there for the rate it asks for.
    private var link: CADisplayLink?

    /// Watches every scroll view of the app, from its start.
    func watch() {
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(began), name: NSScrollView.willStartLiveScrollNotification, object: nil)
        center.addObserver(self, selector: #selector(ended), name: NSScrollView.didEndLiveScrollNotification, object: nil)
    }

    @objc private func began(_ note: Notification) {
        guard let view = note.object as? NSScrollView, let screen = view.window?.screen else { return }
        let most = Float(screen.maximumFramesPerSecond)
        guard most > 60 else { return }
        link?.invalidate()
        let link = view.displayLink(target: self, selector: #selector(tick))
        link.preferredFrameRateRange = CAFrameRateRange(minimum: min(80, most), maximum: most, preferred: most)
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    @objc private func ended(_: Notification) {
        link?.invalidate()
        link = nil
    }

    @objc private func tick(_: CADisplayLink) {}
}
#endif
