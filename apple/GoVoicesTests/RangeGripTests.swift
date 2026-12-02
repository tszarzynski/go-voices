@testable import GoVoices
import Foundation
import Testing

/// Dragging a band on a lane (a part's keys, a layer's keys or velocities):
/// the one piece of interaction logic the shell keeps.
@MainActor
struct RangeGripTests {
    /// Ten keys over 1,000 points: each key 100 wide, so the reach and
    /// slop (a few points) are well inside one key.
    private let width: CGFloat = 1000
    /// The band from key 3 to key 5: drawn from 300 to 600.
    private let grip = RangeGrip(keyboard: KeyAxis(first: 0, last: 9), low: 3, high: 5)

    @Test("A drag takes the nearer end, the band, or nothing", arguments: [
        (302, RangeGrip.Grip.low),
        (598, .high),
        (450, .band(low: 3, high: 5)),
        (100, nil), // off the band
    ] as [(CGFloat, RangeGrip.Grip?)])
    func grab(at x: CGFloat, takes grip: RangeGrip.Grip?) {
        #expect(self.grip.grab(at: x, width: width) == grip)
    }

    /// A finger's wobble, on an end or the band: it stays a tap, which
    /// picks the part or layer.
    @Test("A tap moves nothing", arguments: [(302, 304), (450, 453)] as [(CGFloat, CGFloat)])
    func tap(from start: CGFloat, to x: CGFloat) {
        #expect(grip.step(from: start, to: x, width: width, held: nil) == nil)
    }

    @Test("An end goes to the nearest key boundary")
    func endToBoundary() {
        // The low end let go at 130: nearest the line at 100, so key 1.
        let step = grip.step(from: 302, to: 130, width: width, held: nil)
        #expect(step?.grip == .low)
        #expect(step?.at == 1)
        // Held, it follows; the same key again changes nothing.
        let next = grip.step(from: 302, to: 40, width: width, held: step)
        #expect(next?.at == 0)
        #expect(grip.step(from: 302, to: 20, width: width, held: next) == nil)
    }

    @Test("The band moves by whole keys and stays on the keyboard")
    func bandMoves() {
        let step = grip.step(from: 450, to: 660, width: width, held: nil)
        #expect(step?.grip == .band(low: 3, high: 5))
        #expect(step?.at == 2, "210 points: two keys")
        let ends = grip.ends(.band(low: 3, high: 5), at: 2, low: 3, high: 5)
        #expect(ends.low == 5)
        #expect(ends.high == 7)
        // Far past the top: stopped with its top on the last key.
        #expect(grip.step(from: 450, to: 2000, width: width, held: nil)?.at == 4)
    }
}
