#if os(macOS)
import AppKit
import ObjectiveC

extension NSScroller {
    /// The app's scroll bars: thin overlay ones that show while you scroll
    /// and fade after, whatever the Mac's "Show scroll bars" says. Full
    /// always-there bars stood out against the dark panels.
    @objc private class var goVoicesScrollerStyle: NSScroller.Style { .overlay }

    /// Every scroll view asks `preferredScrollerStyle` for its style, when
    /// made and when the setting changes: answered as overlay, once, here.
    static func useOverlayScrollers() {
        guard let preferred = class_getClassMethod(NSScroller.self, #selector(getter: NSScroller.preferredScrollerStyle)),
              let overlay = class_getClassMethod(NSScroller.self, #selector(getter: NSScroller.goVoicesScrollerStyle))
        else { return }
        method_exchangeImplementations(preferred, overlay)
    }
}
#endif
