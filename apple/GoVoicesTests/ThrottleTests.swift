@testable import GoVoices
import Testing

/// Sending at most every 40 ms while dragging: what's held back is sent,
/// never lost.
@MainActor
struct ThrottleTests {
    @Test("A stroke across bars sends each bar's last value")
    func eachKeyKeepsItsLast() {
        let throttle = Throttle()
        var sent: [String] = []
        // Within 40 ms of each other: all but the first are held back.
        throttle(key: 1) { sent.append("bar 1: 10") }
        throttle(key: 2) { sent.append("bar 2: 20") }
        throttle(key: 2) { sent.append("bar 2: 25") }
        throttle(key: 3) { sent.append("bar 3: 30") }
        throttle.flush()
        #expect(sent == ["bar 1: 10", "bar 2: 25", "bar 3: 30"])
    }

    @Test("One control's run sends only its last value held back")
    func oneKeySendsItsLast() {
        let throttle = Throttle()
        var sent: [Int] = []
        for value in 1...5 { throttle { sent.append(value) } }
        throttle.flush()
        #expect(sent == [1, 5])
    }
}
