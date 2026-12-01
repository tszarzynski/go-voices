import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// The keyboard's keys across a width: which key is where, and where each
/// key is. Every key strip, bar and map draws on one.
struct KeyAxis {
    let first: Int
    let last: Int

    init(first: UInt8, last: UInt8) {
        self.first = Int(first)
        self.last = Int(last)
    }

    var count: Int { last - first + 1 }

    /// A key brought onto the keyboard: one past an end is at that end.
    func clamp(_ note: Int) -> Int { min(max(note, first), last) }

    /// Where a key's left edge is.
    func x(_ note: Int, width: CGFloat) -> CGFloat {
        CGFloat(note - first) / CGFloat(count) * width
    }

    /// The key at `x`.
    func note(at x: CGFloat, width: CGFloat) -> Int {
        first + min(max(Int(x / width * CGFloat(count)), 0), count - 1)
    }

    /// One key's width.
    func keyWidth(_ width: CGFloat) -> CGFloat { width / CGFloat(count) }
}

/// Dragging a range of keys drawn as a band: a part's lane, a layer's
/// keys. Near either end, the drag moves that end; on the band, the whole
/// range, its width kept.
struct RangeGrip {
    enum Grip: Equatable {
        case low, high
        /// The whole band, from where its ends were.
        case band(low: Int, high: Int)
    }

    let keyboard: KeyAxis
    /// Its ends as drawn: on the keyboard.
    let low: Int
    let high: Int

    /// How near an end a drag must start to move it.
    static var reach: CGFloat { GoKeys.s(14) }
    /// How far a drag must go before it moves anything: a finger's tap
    /// wobbles a little, and should stay a tap.
    static var slop: CGFloat { GoKeys.s(6) }

    init(keyboard: KeyAxis, low: UInt8, high: UInt8) {
        self.keyboard = keyboard
        self.low = keyboard.clamp(Int(low))
        self.high = keyboard.clamp(Int(high))
    }

    /// The band's left and right edges.
    func edges(width: CGFloat) -> (from: CGFloat, to: CGFloat) {
        (keyboard.x(low, width: width), keyboard.x(high + 1, width: width))
    }

    /// What a drag starting at `x` takes: an end near it, else the band if
    /// it's on it.
    func grab(at x: CGFloat, width: CGFloat) -> Grip? {
        let (from, to) = edges(width: width)
        let near = [(Grip.low, abs(x - from)), (Grip.high, abs(x - to))]
            .filter { $0.1 <= Self.reach }
            .min { $0.1 < $1.1 }
        if let near { return near.0 }
        return (from ... to).contains(x) ? .band(low: low, high: high) : nil
    }

    /// Whether a drag with `grip` has gone far enough to move it: the
    /// band, a whole key at least, so a tap on it stays a tap.
    func moves(_ grip: Grip, by moved: CGFloat, width: CGFloat) -> Bool {
        guard abs(moved) > Self.slop else { return false }
        if case .band = grip { return target(grip, at: 0, moved: moved, width: width) != 0 }
        return true
    }

    /// How a drag of a range goes where it's drawn: the lanes, where a tap
    /// picks the part, so even an end waits for a drag; or a layer's strip,
    /// where a drag starting off the band brings the nearer end.
    struct Rule {
        var endsWait = false
        var offBandTakesNearerEnd = false
    }

    /// A drag's next step under `rule`, from `held` (what it took, and the
    /// key or keys it was at): what's held and where now, or nil if nothing
    /// changes. The one range drag the lanes and the strips share.
    func step(_ gesture: DragGesture.Value, width: CGFloat, held: (grip: Grip, at: Int)?, rule: Rule) -> (grip: Grip, at: Int)? {
        let grip: Grip
        if let held {
            grip = held.grip
        } else if let found = grab(at: gesture.startLocation.x, width: width) {
            grip = found
        } else if rule.offBandTakesNearerEnd {
            grip = gesture.startLocation.x < edges(width: width).from ? .low : .high
        } else {
            return nil
        }
        if held == nil {
            let isBand = if case .band = grip { true } else { false }
            if (isBand || rule.endsWait), !moves(grip, by: gesture.translation.width, width: width) {
                return nil
            }
        }
        let at = target(grip, at: gesture.location.x, moved: gesture.translation.width, width: width)
        return at == held?.at ? nil : (grip, at)
    }

    /// The range's ends after a step: an end at its key, or the band moved.
    func ends(_ grip: Grip, at: Int, low: Int, high: Int) -> (low: Int, high: Int) {
        switch grip {
        case .low: (at, high)
        case .high: (low, at)
        case let .band(from, to): (from + at, to + at)
        }
    }

    /// The key an end is dragged to, or the keys the band is moved by.
    func target(_ grip: Grip, at x: CGFloat, moved: CGFloat, width: CGFloat) -> Int {
        // An end sits between keys: the key on its side of the line.
        let half = keyboard.keyWidth(width) / 2
        switch grip {
        case .low: return keyboard.note(at: x + half, width: width)
        case .high: return keyboard.note(at: x - half, width: width)
        case let .band(from, to):
            // Whole keys, keeping the band on the keyboard.
            let keys = Int((moved / keyboard.keyWidth(width)).rounded())
            return min(max(keys, keyboard.first - from), keyboard.last - to)
        }
    }
}

/// The marks at a band's ends that say they can be dragged.
struct GripMarks: View {
    let color: Color

    var body: some View {
        HStack {
            Rectangle().fill(color).frame(width: 2)
            Spacer(minLength: 0)
            Rectangle().fill(color).frame(width: 2)
        }
        .padding(.vertical, GoKeys.s(6))
        .padding(.horizontal, GoKeys.s(3))
        .allowsHitTesting(false)
    }
}

extension View {
    /// On the Mac, the pointer over a band says what a drag would do: a
    /// resize arrow at its ends, an open hand on it.
    func rangeCursor(_ grip: @escaping (CGFloat) -> RangeGrip.Grip?) -> some View {
        #if os(macOS)
        onContinuousHover { phase in
            switch phase {
            case let .active(point):
                switch grip(point.x) {
                case .low, .high: NSCursor.resizeLeftRight.set()
                case .band: NSCursor.openHand.set()
                case nil: NSCursor.arrow.set()
                }
            case .ended:
                NSCursor.arrow.set()
            }
        }
        #else
        self
        #endif
    }
}
