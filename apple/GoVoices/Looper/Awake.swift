import Foundation

/// Keeps the app from napping while the looper's own clock runs: a hidden
/// app's timers can otherwise come seconds late.
final class Awake: @unchecked Sendable {
    static let shared = Awake()

    private let lock = NSLock()
    private var activity: NSObjectProtocol?

    /// Held while `on`; let go once it's not.
    func set(_ on: Bool) {
        lock.lock()
        defer { lock.unlock() }
        if on, activity == nil {
            activity = ProcessInfo.processInfo.beginActivity(
                options: [.userInitiated, .latencyCritical],
                reason: "The Looper's clock is running."
            )
        } else if !on, let held = activity {
            ProcessInfo.processInfo.endActivity(held)
            activity = nil
        }
    }
}
