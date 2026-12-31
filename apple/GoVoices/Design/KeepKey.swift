#if os(macOS)
import AppKit

/// Opens a window without it taking the keyboard: macOS gives a window it
/// opens the keys, so the one that had them takes them back, once, when
/// that happens. The new window stays in front.
@MainActor
enum KeepKey {
    /// How long a window may take to open.
    private static let wait = Duration.seconds(1)
    private static var watching: NSObjectProtocol?
    /// Gives up after `wait`: this opening's alone, ended with it.
    private static var timer: Task<Void, Never>?

    static func keep(opening open: () -> Void) {
        // Under an alert just answered, the window it's on.
        let key = NSApplication.shared.keyWindow
        let had = key?.sheetParent ?? key
        stop()
        watching = NotificationCenter.default.addObserver(
            forName: NSWindow.didBecomeKeyNotification, object: nil, queue: .main
        ) { note in
            let key = (note.object as? NSWindow).map(ObjectIdentifier.init)
            MainActor.assumeIsolated {
                guard let had, key != ObjectIdentifier(had) else { return }
                stop()
                // Once it's done becoming key.
                DispatchQueue.main.async { had.makeKey() }
            }
        }
        open()
        // Given back already, as it opened: nothing to give up on.
        guard watching != nil else { return }
        timer = Task {
            try? await Task.sleep(for: wait)
            if !Task.isCancelled { stop() }
        }
    }

    private static func stop() {
        watching.map(NotificationCenter.default.removeObserver)
        watching = nil
        timer?.cancel()
        timer = nil
    }
}
#endif
