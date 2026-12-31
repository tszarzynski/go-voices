#if os(macOS)
import AppKit

/// Keeps the text cursor from blinking in a full screen window. Its blink
/// is an animation that asks for 10 frames a second, and in full screen
/// macOS shows the whole window at that rate: with the cursor in the search
/// field, as the app starts, everything scrolled at 10 frames a second in
/// place of 120. In an ordinary window it blinks as usual.
@MainActor
final class SteadyCursor {
    static let shared = SteadyCursor()

    /// The window in front, watched for the field being typed in.
    private var focus: NSKeyValueObservation?
    /// That field's cursor in full screen: macOS has it blink again after
    /// each key typed.
    private var blinks: [NSKeyValueObservation] = []
    /// The cursors made steady, to have blink again: no others are touched.
    private let steadied = NSHashTable<NSTextInsertionIndicator>.weakObjects()

    /// Watches the app's windows, from its start.
    func watch() {
        let center = NotificationCenter.default
        for name in [NSWindow.didBecomeKeyNotification, NSWindow.didEnterFullScreenNotification, NSWindow.didExitFullScreenNotification] {
            center.addObserver(self, selector: #selector(changed), name: name, object: nil)
        }
    }

    @objc private func changed(_ note: Notification) {
        guard let window = note.object as? NSWindow, window.isKeyWindow else { return }
        update(in: window)
        focus = window.observe(\.firstResponder) { [weak self] window, _ in
            // The field makes its cursor just after it's given the focus.
            DispatchQueue.main.async { self?.update(in: window) }
        }
    }

    private func update(in window: NSWindow) {
        set(steady: Self.isFullScreen(window), in: window)
    }

    /// Full screen, or a sheet or popover over a window that is.
    private static func isFullScreen(_ window: NSWindow) -> Bool {
        window.styleMask.contains(.fullScreen) || (window.sheetParent ?? window.parent).map(isFullScreen) ?? false
    }

    func set(steady: Bool, in window: NSWindow) {
        blinks = []
        guard let text = window.firstResponder as? NSTextView else { return }
        // A field's text is typed in an editor the window lends it.
        let field = text.isFieldEditor ? text.delegate as? NSView : text
        let cursors = field.map(Self.cursors) ?? []
        guard steady else {
            for cursor in cursors where steadied.contains(cursor) {
                steadied.remove(cursor)
                // One macOS has hidden stays so.
                if cursor.displayMode == .visible { cursor.displayMode = .automatic }
            }
            return
        }
        for cursor in cursors { steadied.add(cursor) }
        blinks = cursors.map { cursor in
            cursor.observe(\.displayMode, options: .initial) { cursor, _ in
                // Hidden is left alone: macOS hides it over selected text. Not
                // "if automatic": a new one is in a state of its own (100).
                MainActor.assumeIsolated {
                    if cursor.displayMode != .hidden, cursor.displayMode != .visible { cursor.displayMode = .visible }
                }
            }
        }
    }

    static func cursors(in view: NSView) -> [NSTextInsertionIndicator] {
        view.subviews.flatMap { ($0 as? NSTextInsertionIndicator).map { [$0] } ?? cursors(in: $0) }
    }
}
#endif
