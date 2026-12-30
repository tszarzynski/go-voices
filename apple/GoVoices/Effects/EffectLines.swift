import App
import SwiftUI

/// A line of the diagram, from one block to another.
struct FlowLink {
    let from: CGRect
    let to: CGRect
    /// An arrow into `to`; none where the line runs on past an effect.
    var arrow = true
    /// `from` is a lane the line runs on through: it leaves from where it
    /// came in, not from beyond it.
    var through = false
    /// On the path picked out: the part picked's, or the parts' through
    /// the effect picked.
    var lit = false
}

/// The lines across one gap between columns, in square steps, each stretch
/// drawn once. Lines into one block meet on an upright bus that leads in
/// with one arrow, each block's bus apart; lines out of one block (when
/// it's the gap's only source) leave as one stub onto a bus that branches
/// to each. A line crossing a bus it doesn't join breaks it. Off the
/// path picked out, lines fade.
struct FlowLines: View {
    let links: [FlowLink]
    /// A path is picked out: lines off it fade.
    var dim = false

    private struct Drawing {
        var lines: [(CGPoint, CGPoint)] = []
        var arrows: [(CGPoint, CGPoint)] = []
    }

    var body: some View {
        let (all, lit) = layout()
        // Where a line crosses an upright it doesn't join, the upright
        // breaks, so a crossing doesn't read as a join.
        let across = (all.lines + all.arrows).filter { abs($0.0.y - $0.1.y) < 0.5 }
        // The path picked drawn once, at full strength; the rest, without
        // it, faded.
        let rest = Drawing(
            lines: all.lines.flatMap { without(lit.lines + lit.arrows, from: $0) },
            arrows: all.arrows.filter { arrow in !lit.arrows.contains { $0 == arrow } }
        )
        ZStack {
            draw(rest, across: across).opacity(dim ? GoKeys.faded : 1)
            draw(lit, across: across)
        }
    }

    private func draw(_ drawing: Drawing, across: [(CGPoint, CGPoint)]) -> some View {
        let rounded = Corners.rounded(lines: bridged(drawing.lines, across: across), arrows: drawing.arrows)
        return ZStack {
            path(rounded).stroke(Dotted.line, style: Dotted.style)
            ForEach(Array(rounded.arrows.enumerated()), id: \.offset) { _, arrow in
                FlowArrow(from: arrow.0, to: arrow.1)
            }
        }
    }

    /// `line` without the stretches any of `others` lies along: what's
    /// left of it, in pieces.
    private func without(_ others: [(CGPoint, CGPoint)], from line: (CGPoint, CGPoint)) -> [(CGPoint, CGPoint)] {
        let level = abs(line.0.y - line.1.y) < 0.5
        let along = { (p: CGPoint) in level ? p.x : p.y }
        let at = level ? line.0.y : line.0.x
        let point = { (v: CGFloat) in level ? CGPoint(x: v, y: at) : CGPoint(x: at, y: v) }
        var pieces = [(min(along(line.0), along(line.1)), max(along(line.0), along(line.1)))]
        for other in others {
            let same = level ? abs(other.0.y - other.1.y) < 0.5 && abs(other.0.y - at) < 0.5
                : abs(other.0.x - other.1.x) < 0.5 && abs(other.0.x - at) < 0.5
            guard same else { continue }
            let (low, high) = (min(along(other.0), along(other.1)), max(along(other.0), along(other.1)))
            pieces = pieces.flatMap { piece -> [(CGFloat, CGFloat)] in
                guard low < piece.1, high > piece.0 else { return [piece] }
                return [(piece.0, low), (high, piece.1)].filter { $0.1 - $0.0 >= 1 }
            }
        }
        return pieces.map { (point($0.0), point($0.1)) }
    }

    private func path(_ drawing: Corners.Rounded) -> Path {
        Path { path in
            for line in drawing.lines {
                path.move(to: line.0)
                path.addLine(to: line.1)
            }
            for arc in drawing.arcs {
                path.move(to: arc.from)
                path.addArc(tangent1End: arc.corner, tangent2End: arc.to, radius: arc.radius)
            }
        }
    }

    /// Every line, and those of the links picked out (over the same
    /// buses).
    private func layout() -> (Drawing, Drawing) {
        var all = Drawing()
        var lit = Drawing()
        guard let first = links.first else { return (all, lit) }
        let sources = distinct(links.map(\.from))
        let targets = distinct(links.map(\.to))
        let left = sources.map(\.maxX).max()! + 2
        let right = targets.map(\.minX).min()! - 2
        let picked = { (from: CGRect?, to: CGRect?) in
            links.contains { $0.lit && (from == nil || $0.from == from) && (to == nil || $0.to == to) }
        }
        if sources.count == 1, targets.count > 1 {
            // Out of one block: a stub, then a branch to each.
            let x = (left + right) / 2
            let y = first.from.midY
            let stub = (CGPoint(x: left, y: y), CGPoint(x: x, y: y))
            all.lines.append(stub)
            bus(at: x, through: targets.map(\.midY) + [y], into: &all)
            let litTargets = targets.filter { picked(nil, $0) }
            if !litTargets.isEmpty {
                lit.lines.append(stub)
                bus(at: x, through: litTargets.map(\.midY) + [y], into: &lit)
            }
            for target in targets {
                let arrow = (CGPoint(x: x, y: target.midY), CGPoint(x: target.minX - 2, y: target.midY))
                all.arrows.append(arrow)
                if picked(nil, target) { lit.arrows.append(arrow) }
            }
            return (all, lit)
        }
        // Into each target: its sources onto a bus, one arrow in. Each
        // target's bus apart from the others, from the top down.
        let ordered = targets.sorted { $0.midY < $1.midY }
        for (index, target) in ordered.enumerated() {
            let into = distinct(links.filter { $0.to == target }.map(\.from))
            let litInto = into.filter { picked($0, target) }
            let y = target.midY
            // Into a line running on: met, not pointed at.
            let arrow = links.contains { $0.to == target && $0.arrow }
            let end = { (from: CGPoint, lighted: Bool) in
                let to = CGPoint(x: target.minX - (arrow ? 2 : 0), y: y)
                if arrow { all.arrows.append((from, to)) } else { all.lines.append((from, to)) }
                if lighted {
                    if arrow { lit.arrows.append((from, to)) } else { lit.lines.append((from, to)) }
                }
            }
            if into.count == 1, abs(into[0].midY - y) < 1 {
                end(CGPoint(x: start(into[0]), y: y), !litInto.isEmpty)
                continue
            }
            let x = left + (right - left) * CGFloat(index + 1) / CGFloat(ordered.count + 1)
            for source in into {
                let line = (CGPoint(x: start(source), y: source.midY), CGPoint(x: x, y: source.midY))
                all.lines.append(line)
                if litInto.contains(source) { lit.lines.append(line) }
            }
            bus(at: x, through: into.map(\.midY) + [y], into: &all)
            if !litInto.isEmpty {
                bus(at: x, through: litInto.map(\.midY) + [y], into: &lit)
            }
            end(CGPoint(x: x, y: y), !litInto.isEmpty)
        }
        return (all, lit)
    }

    /// `lines` with each upright broken where a level line of `across`
    /// passes through it (not one ending on it): a small gap either side.
    private func bridged(_ lines: [(CGPoint, CGPoint)], across: [(CGPoint, CGPoint)]) -> [(CGPoint, CGPoint)] {
        let gap = GoKeys.s(5)
        return lines.flatMap { line -> [(CGPoint, CGPoint)] in
            guard abs(line.0.x - line.1.x) < 0.5 else { return [line] }
            let x = line.0.x
            let (low, high) = (min(line.0.y, line.1.y), max(line.0.y, line.1.y))
            let crossings = across.compactMap { level -> CGFloat? in
                let (from, to) = (min(level.0.x, level.1.x), max(level.0.x, level.1.x))
                let y = level.0.y
                return from < x - 0.5 && to > x + 0.5 && y > low + 0.5 && y < high - 0.5 ? y : nil
            }
            .sorted()
            guard !crossings.isEmpty else { return [line] }
            var pieces: [(CGPoint, CGPoint)] = []
            var top = low
            for y in crossings {
                if y - gap > top { pieces.append((CGPoint(x: x, y: top), CGPoint(x: x, y: y - gap))) }
                top = y + gap
            }
            if high > top { pieces.append((CGPoint(x: x, y: top), CGPoint(x: x, y: high))) }
            return pieces
        }
    }

    /// Where a line out of `source` starts: past it, or for a lane it runs
    /// on through, where it came in.
    private func start(_ source: CGRect) -> CGFloat {
        links.contains { $0.from == source && $0.through } ? source.minX : source.maxX + 2
    }

    /// An upright line at `x` through every one of `ys`.
    private func bus(at x: CGFloat, through ys: [CGFloat], into drawing: inout Drawing) {
        guard let low = ys.min(), let high = ys.max(), high - low >= 1 else { return }
        drawing.lines.append((CGPoint(x: x, y: low), CGPoint(x: x, y: high)))
    }

    /// Each block once, in order.
    private func distinct(_ rects: [CGRect]) -> [CGRect] {
        rects.reduce(into: []) { found, rect in
            if !found.contains(rect) { found.append(rect) }
        }
    }
}

/// The diagram's square corners rounded: wherever two lines meet end to
/// end at a right angle, and nothing else meets there, both are cut short
/// and an arc joins them. Where lines branch, the corner stays square.
@MainActor
enum Corners {
    struct Arc {
        let from: CGPoint
        let corner: CGPoint
        let to: CGPoint
        let radius: CGFloat
    }

    struct Rounded {
        var lines: [(CGPoint, CGPoint)]
        var arrows: [(CGPoint, CGPoint)]
        var arcs: [Arc]
    }

    private struct Segment {
        var a: CGPoint
        var b: CGPoint
        let arrow: Bool

        var level: Bool { abs(a.y - b.y) < 0.5 }
        var length: CGFloat { hypot(b.x - a.x, b.y - a.y) }

        /// Whether `point` is on it, at an end or between.
        func has(_ point: CGPoint) -> Bool {
            let (low, high) = level ? (min(a.x, b.x), max(a.x, b.x)) : (min(a.y, b.y), max(a.y, b.y))
            let (along, across, line) = level ? (point.x, point.y, a.y) : (point.y, point.x, a.x)
            return abs(across - line) < 0.5 && along > low - 0.5 && along < high + 0.5
        }
    }

    static var radius: CGFloat { GoKeys.panelRadius }

    static func rounded(lines: [(CGPoint, CGPoint)], arrows: [(CGPoint, CGPoint)]) -> Rounded {
        var segments = lines.map { Segment(a: $0.0, b: $0.1, arrow: false) }
            + arrows.map { Segment(a: $0.0, b: $0.1, arrow: true) }
        segments.removeAll { $0.length < 0.5 }
        let same = { (p: CGPoint, q: CGPoint) in abs(p.x - q.x) < 0.5 && abs(p.y - q.y) < 0.5 }
        var arcs: [Arc] = []
        for i in segments.indices {
            for end in [false, true] {
                let corner = end ? segments[i].b : segments[i].a
                let meeting = segments.indices.filter { $0 != i && segments[$0].has(corner) }
                guard meeting.count == 1, let j = meeting.first, j > i,
                      segments[i].level != segments[j].level
                else { continue }
                let other = same(segments[j].a, corner) ? false : same(segments[j].b, corner) ? true : nil
                guard let other else { continue }
                let r = min(radius, segments[i].length / 2, segments[j].length / 2)
                let from = cut(&segments[i], atEnd: end, by: r)
                let to = cut(&segments[j], atEnd: other, by: r)
                arcs.append(Arc(from: from, corner: corner, to: to, radius: r))
            }
        }
        return Rounded(
            lines: segments.filter { !$0.arrow }.map { ($0.a, $0.b) },
            arrows: segments.filter(\.arrow).map { ($0.a, $0.b) },
            arcs: arcs
        )
    }

    /// Moves one end of `segment` `by` towards its other end: where it
    /// now ends.
    private static func cut(_ segment: inout Segment, atEnd end: Bool, by distance: CGFloat) -> CGPoint {
        let (moving, fixed) = end ? (segment.b, segment.a) : (segment.a, segment.b)
        let length = max(segment.length, 1)
        let point = CGPoint(
            x: moving.x + (fixed.x - moving.x) / length * distance,
            y: moving.y + (fixed.y - moving.y) / length * distance
        )
        if end { segment.b = point } else { segment.a = point }
        return point
    }
}

/// An effect's own sends, straight past the keyboard effect to the chorus
/// or reverb. Each leaves its block, and enters its target, a little off
/// the middle (away from the diagram's centre), clear of the main lines'
/// buses; they turn down or up just before the targets, onto one upright.
struct SendWiring: View {
    let links: [FlowLink]
    /// The diagram's centre, down: lines above it keep above, below below.
    let middle: CGFloat

    var body: some View {
        let offset = GoKeys.s(10)
        let side = { (rect: CGRect) in rect.midY < middle ? -offset : offset }
        let x = (links.map(\.to.minX).min() ?? 0) - GoKeys.s(10)
        ZStack {
            Path { path in
                for link in links {
                    let out = link.from.midY + side(link.from)
                    let into = link.to.midY + side(link.to)
                    path.move(to: CGPoint(x: link.from.maxX + 2, y: out))
                    path.addLine(to: CGPoint(x: x, y: out))
                    path.addLine(to: CGPoint(x: x, y: into))
                }
            }
            .stroke(Dotted.line, style: Dotted.style)
            ForEach(Array(links.enumerated()), id: \.offset) { _, link in
                let y = link.to.midY + side(link.to)
                FlowArrow(from: CGPoint(x: x, y: y), to: CGPoint(x: link.to.minX - 2, y: y))
            }
        }
    }
}
