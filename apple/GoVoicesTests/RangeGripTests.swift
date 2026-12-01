@testable import GoVoices
import XCTest

/// Dragging a band on a lane (a part's keys, a layer's keys or velocities):
/// the one piece of interaction logic the shell keeps.
final class RangeGripTests: XCTestCase {
    /// Ten keys over 1,000 points: each key 100 wide, so the reach and
    /// slop (a few points) are well inside one key.
    private let axis = KeyAxis(first: 0, last: 9)
    private let width: CGFloat = 1000
    /// The band from key 3 to key 5: drawn from 300 to 600.
    private var grip: RangeGrip { RangeGrip(keyboard: axis, low: 3, high: 5) }

    func testADragTakesTheNearerEndTheBandOrNothing() {
        XCTAssertEqual(grip.grab(at: 302, width: width), .low)
        XCTAssertEqual(grip.grab(at: 598, width: width), .high)
        XCTAssertEqual(grip.grab(at: 450, width: width), .band(low: 3, high: 5))
        XCTAssertNil(grip.grab(at: 100, width: width), "off the band")
    }

    func testATapMovesNothing() {
        // A finger's wobble, on an end or the band: it stays a tap, which
        // picks the part or layer.
        XCTAssertNil(grip.step(from: 302, to: 304, width: width, held: nil))
        XCTAssertNil(grip.step(from: 450, to: 453, width: width, held: nil))
    }

    func testAnEndGoesToTheNearestKeyBoundary() {
        // The low end let go at 130: nearest the line at 100, so key 1.
        let step = grip.step(from: 302, to: 130, width: width, held: nil)
        XCTAssertEqual(step?.grip, .low)
        XCTAssertEqual(step?.at, 1)
        // Held, it follows; the same key again changes nothing.
        let next = grip.step(from: 302, to: 40, width: width, held: step)
        XCTAssertEqual(next?.at, 0)
        XCTAssertNil(grip.step(from: 302, to: 20, width: width, held: next))
    }

    func testTheBandMovesByWholeKeysAndStaysOnTheKeyboard() {
        let step = grip.step(from: 450, to: 660, width: width, held: nil)
        XCTAssertEqual(step?.grip, .band(low: 3, high: 5))
        XCTAssertEqual(step?.at, 2, "210 points: two keys")
        let ends = grip.ends(.band(low: 3, high: 5), at: 2, low: 3, high: 5)
        XCTAssertEqual(ends.low, 5)
        XCTAssertEqual(ends.high, 7)
        // Far past the top: stopped with its top on the last key.
        let far = grip.step(from: 450, to: 2000, width: width, held: nil)
        XCTAssertEqual(far?.at, 4)
    }
}
