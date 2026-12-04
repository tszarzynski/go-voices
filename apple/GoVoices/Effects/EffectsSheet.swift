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

    var body: some View {
        VStack(spacing: 0) {
            // The Mac's window has its title in its title bar.
            if let done {
                SheetHeader(title: "Effects", done: done)
            }
            ScrollView {
                VStack(alignment: .leading, spacing: GoKeys.section) {
                    Wiring(control: effects.chain, send: send)
                    EffectFlow(effects: effects, send: send)
                    EffectSettings(groups: effects.groups, send: send).settingsRule()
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
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.page) {
            CellLabel(text: control.label)
            ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                .frame(width: GoKeys.s(120))
            Text(EffectFlow.chained(control) ? Self.chain : Self.split)
                .goKeys(.detail, color: GoKeys.dim)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: 0)
        }
    }

    static let split = "Effect 1 and 2 side by side, each for the parts set to it; then the keyboard effect, on every part."
    static let chain = "Effect 1, then 2, then 3: a part joins at the effect it's set to and goes on through the rest."
}

/// The settings of the block picked: an effect's type in one line, label
/// beside its menu, then its settings' cards packed in rows.
struct EffectSettings: View {
    let groups: [GroupView]
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            if let type = typeCard {
                EffectTypeCard(group: type, send: send)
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
/// with what the effect is for under them.
struct EffectTypeCard: View {
    let group: GroupView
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
            if chained {
                chain
            } else {
                split
            }
            // The keyboard effect's sound goes out as it is (dry) between
            // the chorus and reverb, which the parts' sends feed.
            column {
                if let chorus = effects.sends.first {
                    EffectBlockButton(block: chorus, send: send)
                }
                Passage(
                    label: "Dry", key: Self.dry, used: true,
                    help: "The sound as it comes out of the effects, without the chorus or reverb."
                )
                if let reverb = effects.sends.last {
                    EffectBlockButton(block: reverb, send: send)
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

    static func chained(_ control: ControlView) -> Bool { control.value == 10 }
    private var chained: Bool { Self.chained(effects.chain) }

    /// Whether any part's route matches.
    private func joins(_ matches: (EffectPartView) -> Bool) -> Bool {
        effects.parts.contains(where: matches)
    }

    /// Effect 1, then 2, then 3, a passage beside each of the first two
    /// for the parts that join after it.
    @ViewBuilder private var chain: some View {
        let late = joins { $0.route != .one }
        let last = joins { $0.route == .keyboard }
        column {
            if let one = effects.units.first {
                EffectBlockButton(block: one, send: send)
            }
            Passage(
                label: "Past 1", key: Self.past1, used: late,
                help: "Parts set to Effect 2, or Effect 3 only, pass Effect 1 by."
            )
        }
        column {
            if let two = effects.units.last {
                EffectBlockButton(block: two, send: send)
            }
            Passage(
                label: "Past 2", key: Self.past2, used: last,
                help: "Parts set to Effect 3 only pass Effect 2 by."
            )
        }
        column {
            EffectBlockButton(block: effects.keyboard, send: send)
        }
    }

    /// Effect 1 and 2 side by side, no effect between them, then the
    /// keyboard effect.
    @ViewBuilder private var split: some View {
        // Parts with no effect pass between Effect 1 and 2, as the dry
        // sound passes between the chorus and reverb.
        column {
            if let one = effects.units.first {
                EffectBlockButton(block: one, send: send)
            }
            Passage(
                label: "No effect", key: Self.straight, used: effects.parts.contains { $0.route == .keyboard },
                help: "Parts set to no effect go straight to the keyboard effect."
            )
            if let two = effects.units.last {
                EffectBlockButton(block: two, send: send)
            }
        }
        column {
            EffectBlockButton(block: effects.keyboard, send: send)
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
        let keyboard = rect(EffectBlockButton.key(.unit(.keyboard)))
        let out = rect(Out.key)
        let routes = effects.parts.compactMap { part in
            rect(PartBlock.key(part.part)).flatMap { from in rect(key(route: part)).map { Link(from: from, to: $0) } }
        }
        let link = { (from: String, to: String) in rect(from).flatMap { from in rect(to).map { Link(from: from, to: $0) } } }
        let one = EffectBlockButton.key(.unit(.one))
        let two = EffectBlockButton.key(.unit(.two))
        let three = EffectBlockButton.key(.unit(.keyboard))
        // Into the third: side by side from Effect 1, 2 and straight on; in
        // a chain, Effect 1 into 2, then 2 into 3, the parts that join
        // later passing beside.
        let middle: [[Link]] = chained
            ? [
                [link(one, two), joins { $0.route == .two } ? link(Self.past1, two) : nil,
                 joins { $0.route == .keyboard } ? link(Self.past1, Self.past2) : nil].compactMap { $0 },
                [link(two, three), joins { $0.route == .keyboard } ? link(Self.past2, three) : nil].compactMap { $0 },
            ]
            : [[one, Self.straight, two].compactMap { link($0, three) }]
        let last = (effects.sends.map { EffectBlockButton.key($0.block) } + [Self.dry]).compactMap(rect)
        let fanned = last.compactMap { to in keyboard.map { Link(from: $0, to: to) } }
        let gathered = last.compactMap { from in out.map { Link(from: from, to: $0) } }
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
                Lines(links: links)
            }
            if let keyboard {
                SendWiring(links: sent, middle: keyboard.midY)
            }
        }
    }

    /// A block's least height: lower than the Layers diagram's.
    static var height: CGFloat { GoKeys.s(56) }

    static let straight = "straight"
    static let dry = "dry"
    static let past1 = "past-1"
    static let past2 = "past-2"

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
}

/// The lines across one gap between columns, in square steps, each stretch
/// drawn once. Lines into one block meet on an upright bus that leads in
/// with one arrow; lines out of one block (when it's the gap's only
/// source) leave as one stub onto a bus that branches to each.
private struct Lines: View {
    let links: [Link]

    private struct Drawing {
        var lines: [(CGPoint, CGPoint)] = []
        var arrows: [(CGPoint, CGPoint)] = []
    }

    var body: some View {
        let drawing = layout()
        ZStack {
            Path { path in
                for line in drawing.lines {
                    path.move(to: line.0)
                    path.addLine(to: line.1)
                }
            }
            .stroke(Dotted.line, style: Dotted.style)
            ForEach(Array(drawing.arrows.enumerated()), id: \.offset) { _, arrow in
                FlowArrow(from: arrow.0, to: arrow.1)
            }
        }
    }

    private func layout() -> Drawing {
        var drawing = Drawing()
        guard let first = links.first else { return drawing }
        let sources = distinct(links.map(\.from))
        let targets = distinct(links.map(\.to))
        let left = sources.map(\.maxX).max()! + 2
        let right = targets.map(\.minX).min()! - 2
        if sources.count == 1, targets.count > 1 {
            // Out of one block: a stub, then a branch to each.
            let x = (left + right) / 2
            let y = first.from.midY
            drawing.lines.append((CGPoint(x: left, y: y), CGPoint(x: x, y: y)))
            bus(at: x, through: targets.map(\.midY) + [y], into: &drawing)
            for target in targets {
                drawing.arrows.append((CGPoint(x: x, y: target.midY), CGPoint(x: target.minX - 2, y: target.midY)))
            }
            return drawing
        }
        // Into each target: its sources onto a bus, one arrow in. Each
        // target's bus a little apart, from the top down.
        let ordered = targets.sorted { $0.midY < $1.midY }
        for (index, target) in ordered.enumerated() {
            let into = distinct(links.filter { $0.to == target }.map(\.from))
            let y = target.midY
            if into.count == 1, abs(into[0].midY - y) < 1 {
                drawing.arrows.append((CGPoint(x: into[0].maxX + 2, y: y), CGPoint(x: target.minX - 2, y: y)))
                continue
            }
            let x = left + (right - left) * CGFloat(index + 1) / CGFloat(ordered.count + 1)
            for source in into {
                drawing.lines.append((CGPoint(x: source.maxX + 2, y: source.midY), CGPoint(x: x, y: source.midY)))
            }
            bus(at: x, through: into.map(\.midY) + [y], into: &drawing)
            drawing.arrows.append((CGPoint(x: x, y: y), CGPoint(x: target.minX - 2, y: y)))
        }
        return drawing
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
        .help(tip("\(block.name): \(block.summary).", "\(Wording.tap) to show its settings below."))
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
