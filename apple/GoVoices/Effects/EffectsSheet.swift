import App
import SwiftUI

/// Every effect in one place: how each part's sound flows through them,
/// drawn as the Layers diagram is, and the settings of the block picked
/// beneath. A window on the Mac (closed by its own button, so no Done), a
/// sheet elsewhere.
struct EffectsSheet: View {
    let effects: EffectsView
    let send: (Event) -> Void
    var done: (() -> Void)?

    /// Effect 1, 2 and 3.
    private var effectBlocks: [EffectBlockView] { effects.units + [effects.keyboard] }
    /// The effect, chorus or reverb picked, whose settings show.
    private var picked: EffectBlockView? {
        (effectBlocks + effects.sends).first(where: \.selected)
    }

    var body: some View {
        VStack(spacing: 0) {
            // The Mac's window has its title in its title bar.
            if let done {
                SheetHeader(title: "Effects", done: done)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: GoKeys.section) {
                    Wiring(control: effects.chain, chained: effects.chained, edited: effects.edited, send: send)
                    EffectFlow(effects: effects, send: send)
                    EffectSettings(groups: effects.groups, picked: picked, others: effectBlocks.filter { $0.block != picked?.block }, send: send)
                        .settingsRule()
                }
                .padding([.horizontal, .bottom], GoKeys.page)
                .padding(.top, done == nil ? GoKeys.page : 0)
            }
        }
        .background(GoKeys.panel)
        .tint(GoKeys.accent)
        #if os(macOS)
        .frame(minWidth: 860, idealWidth: 940, minHeight: 520, idealHeight: 760)
        #endif
    }
}

/// How the effects are wired, Split or Chain, in one line over the flow:
/// its label, its switch, and what it does now.
private struct Wiring: View {
    let control: ControlView
    let chained: Bool
    /// Anything to reset: Reset All Effects.
    let edited: Bool
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.page) {
            CellLabel(text: control.label)
            // Its own width: two short choices fit as joined buttons.
            ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                .fixedSize(horizontal: true, vertical: false)
            Text(chained ? Self.chain : Self.split)
                .goKeys(.detail, color: GoKeys.dim)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
            Button("Reset All Effects") { if edited { send(.resetEffects) } }
                .buttonStyle(FlatButtonStyle())
                // Faded, not disabled, so its tooltip still shows.
                .inactive(!edited)
                .help(tip(
                    edited
                        ? "Effect 1, 2 and 3, the chorus, the reverb and Split or Chain back as the keyboard has them."
                        : "Nothing changed: the effects are as the keyboard has them.",
                    "Each part's effect and sends stay: Reset Part puts those back. Right-click an effect to reset it alone."
                ))
                .fixedSize()
        }
    }

    static let split = "Effect 1 and 2 side by side, each for the parts set to it; then the keyboard effect, on every part."
    static let chain = "Effect 1, then 2, then 3: a part joins at the effect it's set to and goes on through the rest."
}

/// The settings of the block picked: an effect's type in one line, label
/// beside its menu, then its settings' cards packed in rows.
struct EffectSettings: View {
    let groups: [GroupView]
    /// The effect picked, to reset or copy beside its type.
    var picked: EffectBlockView?
    /// The other effects, to copy it to.
    var others: [EffectBlockView] = []
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            if let type = typeCard {
                EffectTypeCard(group: type, picked: picked, others: others, send: send)
                ControlGrid(groups: Array(groups.dropFirst()), packed: true, send: send)
            } else {
                ControlGrid(groups: groups, packed: true, send: send)
            }
        }
    }

    /// The first card, if it's an effect's type alone.
    private var typeCard: GroupView? {
        guard let first = groups.first, first.controls.count == 1,
              case .part(.effectType) = first.controls[0].setting
        else { return nil }
        return first
    }
}

/// An effect's type: its label, then its menu beside it, in one line,
/// with what the effect is for under them; at the right, Copy to and
/// Reset for the effect.
struct EffectTypeCard: View {
    let group: GroupView
    /// The effect it's the type of: Reset and Copy to, at the right.
    var picked: EffectBlockView?
    var others: [EffectBlockView] = []
    let send: (Event) -> Void

    var body: some View {
        let control = group.controls[0]
        Card(title: group.title) {
            VStack(alignment: .leading, spacing: GoKeys.gap) {
                HStack(spacing: GoKeys.page) {
                    CellLabel(text: control.label)
                    ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                        .frame(width: GoKeys.s(260))
                    Spacer(minLength: 0)
                    if let picked, case .unit = picked.block {
                        actions(picked)
                    }
                }
                if !group.note.isEmpty {
                    Text(group.note).goKeys(.detail, color: GoKeys.dim)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            .padding(GoKeys.page)
        }
    }
}

/// Opens Effects: its window on the Mac, its sheet elsewhere.
struct EffectsButton<Label: View>: View {
    let send: (Event) -> Void
    @ViewBuilder let label: Label
    #if os(macOS)
    @Environment(\.openWindow) private var openWindow
    #endif

    var body: some View {
        Button {
            #if os(macOS)
            openWindow(id: EffectsWindow.id)
            #else
            send(.showEffects(true))
            #endif
        } label: {
            label
        }
    }
}

#if os(macOS)
/// The Effects window: the core builds its view only while it's open.
struct EffectsWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "effects"

    var body: some View {
        Group {
            if let effects = view.effectsSheet {
                EffectsSheet(effects: effects, send: send)
            } else {
                GoKeys.panel.frame(minWidth: 860, minHeight: 520)
            }
        }
        .onAppear { send(.showEffects(true)) }
        .onDisappear { send(.showEffects(false)) }
    }
}
#endif

/// The flow, left to right: the parts; Effect 1, Effect 2, or no effect;
/// the keyboard effect, on every part; then out, with the chorus and
/// reverb, which each part's sends reach, beside it. A line joins each
/// part to its effect. In a chain, Effect 1, 2 and 3 one after another,
/// a part passing beside those before the one it joins at.
private struct EffectFlow: View {
    let effects: EffectsView
    let send: (Event) -> Void

    /// Between the blocks down a column: closer than the Layers
    /// diagram's, to leave the settings room.
    private var gap: CGFloat { GoKeys.s(12) }
    /// The lines' room between two columns.
    private var join: CGFloat { FlowGrid.gap * 3 }

    var body: some View {
        HStack(alignment: .center, spacing: join) {
            column {
                ForEach(effects.parts, id: \.part) { part in
                    PartBlock(part: part, send: send)
                }
            }
            // Room for a bus to each place the parts go, apart.
            .padding(.trailing, GoKeys.s(18) * CGFloat(max(Set(effects.parts.map { key(route: $0) }).count - 1, 0)))
            if chained {
                chain
            } else {
                split
            }
            // The keyboard effect's sound goes out as it is (dry) between
            // the chorus and reverb, which the parts' sends feed.
            column {
                if let chorus = effects.sends.first {
                    blockButton(chorus)
                }
                Passage(
                    label: "Dry", key: Self.dry, used: true,
                    help: "The sound as it comes out of the effects, without the chorus or reverb."
                )
                if let reverb = effects.sends.last {
                    blockButton(reverb)
                }
            }
            Out()
                .frame(width: GoKeys.s(64))
        }
        .fixedSize(horizontal: false, vertical: true)
        .padding(.vertical, GoKeys.page)
        .backgroundPreferenceValue(BlockBounds.self) { bounds in
            GeometryReader { proxy in
                lines(bounds: bounds, in: proxy)
            }
            .allowsHitTesting(false)
            .accessibilityHidden(true)
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel(effects.flow)
    }

    private var chained: Bool { effects.chained }

    /// A block, with the other effects to copy it to.
    private func blockButton(_ block: EffectBlockView) -> some View {
        let effectsAll = effects.units + [effects.keyboard]
        return EffectBlockButton(
            block: block, others: effectsAll.filter { $0.block != block.block }, send: send
        )
    }

    /// Whether any part's route matches.
    private func joins(_ matches: (EffectPartView) -> Bool) -> Bool {
        effects.parts.contains(where: matches)
    }

    /// Effect 1, then 2, then 3, a line running on beneath each of the
    /// first two for the parts that join after it.
    @ViewBuilder private var chain: some View {
        column { lane(Self.past1) { effects.units.first.map { blockButton($0) } } }
        column { lane(Self.past2) { effects.units.last.map { blockButton($0) } } }
        // Its lane unused, for the three to line up.
        column { lane(Self.past3) { blockButton(effects.keyboard) } }
    }

    /// An effect with the lane beside it for the parts that join later: on
    /// the side those parts are, so their lines don't cross the others'.
    /// Room on both sides, so the effects stay level with the parts.
    @ViewBuilder private func lane(_ key: String, @ViewBuilder effect: () -> some View) -> some View {
        RunOn(key: laneAbove ? key : nil)
        effect()
        RunOn(key: laneAbove ? nil : key)
    }

    /// Whether the first part to join late is above the first to join at
    /// Effect 1.
    private var laneAbove: Bool {
        let late = effects.parts.firstIndex { $0.route != .one }
        let early = effects.parts.firstIndex { $0.route == .one }
        guard let late else { return false }
        return early.map { late < $0 } ?? true
    }

    /// Effect 1 and 2 side by side, no effect between them, then the
    /// keyboard effect.
    @ViewBuilder private var split: some View {
        // Parts with no effect pass between Effect 1 and 2, as the dry
        // sound passes between the chorus and reverb.
        column {
            if let one = effects.units.first {
                blockButton(one)
            }
            Passage(
                label: "No effect", key: Self.straight, used: effects.parts.contains { $0.route == .keyboard },
                help: "Parts set to no effect go straight to the keyboard effect."
            )
            if let two = effects.units.last {
                blockButton(two)
            }
        }
        column {
            blockButton(effects.keyboard)
        }
    }

    /// A column, its blocks as tall as their contents (not the
    /// diagram), centred down it.
    private func column(@ViewBuilder _ content: () -> some View) -> some View {
        VStack(spacing: gap) { content() }
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity)
    }

    /// The lines, gap by gap: from each part to its effect (or straight
    /// on); from Effect 1, 2 and straight on into the keyboard effect;
    /// from it to the chorus, dry and reverb; from those out.
    private func lines(bounds: [String: Anchor<CGRect>], in proxy: GeometryProxy) -> some View {
        let rect = { (name: String) in bounds[name].map { proxy[$0] } }
        let lit = litKeys
        let on = { (from: String, to: String) in lit.contains(from) && lit.contains(to) }
        let keyboardKey = EffectBlockButton.key(.unit(.keyboard))
        let keyboard = rect(keyboardKey)
        let out = rect(Out.key)
        let routes = effects.parts.compactMap { part in
            let to = key(route: part)
            let from = PartBlock.key(part.part)
            return rect(from).flatMap { start in
                rect(to).map { Link(from: start, to: $0, arrow: to != Self.past1, lit: on(from, to)) }
            }
        }
        // Out of a lane the line runs on from where it came in.
        let lanes = [Self.past1, Self.past2]
        let link = { (source: String, target: String) in
            rect(source).flatMap { from in
                rect(target).map {
                    Link(from: from, to: $0, through: lanes.contains(source), lit: on(source, target))
                }
            }
        }
        let one = EffectBlockButton.key(.unit(.one))
        let two = EffectBlockButton.key(.unit(.two))
        let three = EffectBlockButton.key(.unit(.keyboard))
        // Into the third: side by side from Effect 1, 2 and straight on; in
        // a chain, Effect 1 into 2, then 2 into 3, the parts that join
        // later passing beside.
        let middle: [[Link]] = chained
            ? [
                [link(one, two), joins { $0.route == .two } ? link(Self.past1, two) : nil,
                 joins { $0.route == .keyboard } ? link(Self.past1, Self.past2).map { Link(from: $0.from, to: $0.to, arrow: false, through: true, lit: $0.lit) } : nil]
                    .compactMap { $0 },
                [link(two, three), joins { $0.route == .keyboard } ? link(Self.past2, three) : nil].compactMap { $0 },
            ]
            : [[one, Self.straight, two].compactMap { link($0, three) }]
        let ends = effects.sends.map { EffectBlockButton.key($0.block) } + [Self.dry]
        let fanned = ends.compactMap { end in
            rect(end).flatMap { to in keyboard.map { Link(from: $0, to: to, lit: on(keyboardKey, end)) } }
        }
        let gathered = ends.compactMap { end in
            rect(end).flatMap { from in out.map { Link(from: from, to: $0, lit: on(end, Out.key)) } }
        }
        // Effect 1's and 2's own sends, past the keyboard effect. (The
        // keyboard effect's already has its lines to the chorus and reverb.)
        let sent = effects.units.flatMap { unit in
            unit.feeds.compactMap { target in
                rect(EffectBlockButton.key(unit.block)).flatMap { from in
                    rect(EffectBlockButton.key(target)).map { Link(from: from, to: $0) }
                }
            }
        }
        return ZStack {
            ForEach(Array(([routes] + middle + [fanned, gathered]).enumerated()), id: \.offset) { _, links in
                Lines(links: links, dim: !lit.isEmpty)
            }
            if let keyboard {
                SendWiring(links: sent, middle: keyboard.midY)
                    .opacity(lit.isEmpty ? 1 : Lines.faded)
            }
        }
    }

    /// A block's least height: lower than the Layers diagram's.
    static var height: CGFloat { GoKeys.s(56) }

    static let straight = "straight"
    static let dry = "dry"
    static let past1 = "past-1"
    static let past2 = "past-2"
    static let past3 = "past-3"

    /// The blocks on the path picked out: the part picked's, from it to
    /// out; or with Effect 1 or 2 picked, every part's through it. None
    /// with anything else picked: nothing fades.
    private var litKeys: Set<String> {
        if let part = effects.parts.first(where: \.selected) {
            return path(part)
        }
        guard let unit = effects.units.first(where: \.selected) else { return [] }
        let key = EffectBlockButton.key(unit.block)
        return effects.parts.map(path).filter { $0.contains(key) }.reduce(into: []) { $0.formUnion($1) }
    }

    /// Every block `part`'s sound passes, from it to out.
    private func path(_ part: EffectPartView) -> Set<String> {
        let one = EffectBlockButton.key(.unit(.one))
        let two = EffectBlockButton.key(.unit(.two))
        let through: [String] = switch (part.route, chained) {
        case (.one, true): [one, two]
        case (.two, true): [Self.past1, two]
        case (_, true): [Self.past1, Self.past2]
        default: [key(route: part)]
        }
        let after = effects.sends.map { EffectBlockButton.key($0.block) }
            + [EffectBlockButton.key(.unit(.keyboard)), Self.dry, Out.key]
        return Set([PartBlock.key(part.part)] + through + after)
    }

    /// Where `part` goes: its effect's block, or straight on. (Swift's
    /// `App` hides the core's `Unit` by name, so it isn't named.)
    private func key(route part: EffectPartView) -> String {
        switch (part.route, chained) {
        case (.one, true): EffectBlockButton.key(.unit(.one))
        case (_, true): Self.past1
        case (.keyboard, false): Self.straight
        default: EffectBlockButton.key(.unit(part.route))
        }
    }
}

/// A line of the diagram, from one block to another.
private struct Link {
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
private struct Lines: View {
    let links: [Link]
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
            draw(rest, across: across).opacity(dim ? Self.faded : 1)
            draw(lit, across: across)
        }
    }

    /// How far lines off the path picked fade.
    static let faded = 0.3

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

    static var radius: CGFloat { GoKeys.s(12) }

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
private struct SendWiring: View {
    let links: [Link]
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

/// A part, as a block: its sound and its sends. Click to show its effect
/// and sends below; right-click to pick its effect.
private struct PartBlock: View {
    let part: EffectPartView
    let send: (Event) -> Void

    static func key(_ part: UInt8) -> String { "part-\(part)" }

    var body: some View {
        Button { send(.showEffectBlock(.part(part.part))) } label: {
            BlockFace(
                symbol: "pianokeys", name: part.title, summary: part.sound, detail: part.sends,
                selected: part.selected, edited: part.edited, height: EffectFlow.height
            )
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        .opacity(part.muted ? EffectBlockButton.idle : 1)
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [Self.key(part.part): $0] }
        .contextMenu {
            ForEach(Array(["Effect 1", "Effect 2", "No effect"].enumerated()), id: \.offset) { value, label in
                Button(label) {
                    send(.showEffectBlock(.part(part.part)))
                    send(.setControl(control: .effect, value: Int16(value)))
                }
            }
        }
        .help(tip(
            "\(part.title): \(part.sound), \(part.sends).",
            "\(Wording.tap) to set its effect and sends below; \(Wording.menu) to pick its effect."
        ))
        .accessibilityLabel(part.title)
        .accessibilityValue("\(part.sound), \(part.sends)\(part.edited ? ", changed" : "")")
        .accessibilityAddTraits(part.selected ? .isSelected : [])
    }
}

/// A multi-effect, the chorus or the reverb: click to show its settings
/// below. Faded while it does nothing.
private struct EffectBlockButton: View {
    let block: EffectBlockView
    /// The other effects, to copy an effect to.
    let others: [EffectBlockView]
    let send: (Event) -> Void

    /// How far a block that does nothing fades.
    static let idle = 0.6

    static func key(_ block: EffectBlock) -> String {
        switch block {
        case let .part(part): PartBlock.key(part)
        case let .unit(unit): "unit-\(unit)"
        case .chorus: "chorus"
        case .reverb: "reverb"
        }
    }

    private var symbol: String {
        switch block.block {
        case .unit(.keyboard): "dial.medium"
        case .unit: "wand.and.rays"
        case .chorus: "water.waves"
        case .reverb: "dot.radiowaves.right"
        case .part: "pianokeys"
        }
    }

    /// Effect 1, 2 or 3 (the keyboard effect), not the chorus or reverb.
    private var isEffect: Bool {
        if case .unit = block.block { return true }
        return false
    }

    @ViewBuilder private var menu: some View {
        Button("Reset \(block.name)") { send(.resetEffect(block.block)) }
            .disabled(!block.edited)
        if case let .unit(from) = block.block {
            Menu("Copy \(block.name) to") {
                ForEach(others, id: \.name) { other in
                    if case let .unit(to) = other.block {
                        Button(other.name) { send(.copyEffect(from: from, to: to)) }
                    }
                }
            }
            .disabled(!block.copyable)
        }
    }

    var body: some View {
        Button { send(.showEffectBlock(block.block)) } label: {
            BlockFace(
                symbol: symbol, name: block.name, summary: block.summary, detail: block.detail,
                selected: block.selected, edited: block.edited, height: EffectFlow.height
            )
        }
        .buttonStyle(.plain)
        .focusEffectDisabled()
        // Faded less than a setting: its name and summary still read.
        .opacity(block.on ? 1 : Self.idle)
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [Self.key(block.block): $0] }
        .contextMenu { menu }
        .help(tip(
            "\(block.name): \(block.summary).",
            "\(Wording.tap) to show its settings below; \(Wording.menu) to reset\(isEffect ? " or copy" : "") it."
        ))
        .accessibilityLabel(block.name)
        .accessibilityValue(
            [block.summary, block.detail, block.edited ? "Changed" : ""].filter { !$0.isEmpty }.joined(separator: ", ")
        )
        .accessibilityAddTraits(block.selected ? .isSelected : [])
    }
}

/// Where the sound passes on without an effect: a dotted outline, as Add
/// part's. Faded while nothing goes this way.
private struct Passage: View {
    let label: String
    let key: String
    let used: Bool
    let help: String

    var body: some View {
        Text(caps: label).goKeys(.label, color: GoKeys.dim)
            .frame(maxWidth: .infinity, minHeight: GoKeys.s(32))
            .overlay {
                RoundedRectangle(cornerRadius: GoKeys.radius)
                    .stroke(Dotted.line, style: Dotted.style)
            }
            .inactive(!used)
            .anchorPreference(key: BlockBounds.self, value: .bounds) { [key: $0] }
            .help(help)
    }
}

/// Room beside an effect for a chain's line to run on past it, for the
/// parts that join after it: the line is drawn with the others.
private struct RunOn: View {
    /// None for the room on the side not used.
    let key: String?

    var body: some View {
        Color.clear
            .frame(maxWidth: .infinity, minHeight: GoKeys.s(24), maxHeight: GoKeys.s(24))
            .anchorPreference(key: BlockBounds.self, value: .bounds) { bounds in
                key.map { [$0: bounds] } ?? [:]
            }
            .accessibilityHidden(true)
    }
}

/// The keyboard's output, where everything ends.
private struct Out: View {
    static let key = "out"

    var body: some View {
        VStack(spacing: GoKeys.tight) {
            Image(systemName: "speaker.wave.2")
                .font(.system(size: GoKeys.t(14), weight: .semibold))
            Text(caps: "Out").goKeys(.label, color: GoKeys.dim)
        }
        .foregroundStyle(GoKeys.dim)
        .frame(maxWidth: .infinity, minHeight: GoKeys.s(48))
        .overlay {
            RoundedRectangle(cornerRadius: GoKeys.radius)
                .stroke(Dotted.line, style: Dotted.style)
        }
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [Self.key: $0] }
        .accessibilityHidden(true)
    }
}

extension EffectTypeCard {
    /// Copy to and Reset, as Reset Part is beside the Edit panel's tabs.
    /// Faded, not disabled, so their tooltips still say why.
    @ViewBuilder func actions(_ effect: EffectBlockView) -> some View {
        Menu {
            ForEach(others, id: \.name) { other in
                if case let .unit(from) = effect.block, case let .unit(to) = other.block {
                    Button(other.name) { send(.copyEffect(from: from, to: to)) }
                }
            }
        } label: {
            // Drawn as Reset's pad: a menu doesn't take a button style.
            Text("Copy to")
                .padding(.horizontal, GoKeys.gap)
                .frame(minWidth: EditPadStyle.width, minHeight: EditPadStyle.height)
                .modifier(PadFace(pad: .wine, pressed: false))
        }
        .menuStyle(.button)
        .menuIndicator(.hidden)
        .buttonStyle(.plain)
        .fixedSize()
        .allowsHitTesting(effect.copyable)
        .inactive(!effect.copyable)
        .help(effect.copyable
            ? tip("Give another effect \(effect.name)'s type and every setting.", "Click to pick which.")
            : tip("\(effect.name) has no type of its own to copy: it's left to the sound, or off.", "Pick a type first."))
        Button("Reset \(effect.name)") { if effect.edited { send(.resetEffect(effect.block)) } }
            .buttonStyle(EditPadStyle())
            .fixedSize()
            .inactive(!effect.edited)
            .help(effect.edited
                ? tip("\(effect.name)'s type, settings, controls and sends back as the keyboard has them.", "Click to reset it.")
                : tip("\(effect.name) is as the keyboard has it.", "Change a setting to reset it later."))
    }
}
