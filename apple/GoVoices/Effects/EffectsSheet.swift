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
                SheetHeader(title: Wording.Window.effects, done: done)
            }
            WindowHeader {
                Wiring(control: effects.chain, chained: effects.chained, send: send)
            } trailing: {
                ResetButton(Wording.Effects.resetEffects, edited: effects.edited,
                            help: Wording.Effects.resetEffectsTip(effects.edited), size: .compact) { send(.resetEffects) }
                    .fixedSize()
            }
            Scroller {
                VStack(alignment: .leading, spacing: 0) {
                    EffectFlow(effects: effects, send: send)
                        .stage()
                    EffectSettings(groups: effects.groups, picked: picked, send: send)
                        .settingsRule()
                        .scrolledPage()
                }
            }
        }
        .goKeysWindow()
        #if os(macOS)
        .toolWindow(WindowSize.effects)
        #endif
    }
}

/// How the effects are wired, Split or Chain, in one line over the flow:
/// its label, its switch, and what it does now.
private struct Wiring: View {
    let control: ControlView
    let chained: Bool
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            CellLabel(text: control.label)
            ChoicePads(
                choices: control.choices.map { .init(value: $0.value, label: $0.label) },
                picked: control.value,
                size: .compact
            ) { send(control.set($0)) }
                .help(control.tooltip(Wording.choose))
                .accessibilityElement(children: .contain)
                .accessibilityLabel(control.label)
            Note(chained ? Wording.Effects.chain : Wording.Effects.split)
        }
    }
}

/// The settings of the block picked: an effect's type in one line, label
/// beside its menu, then its settings' cards packed in rows.
struct EffectSettings: View {
    let groups: [GroupView]
    /// The effect picked, to reset beside its type.
    var picked: EffectBlockView?
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            if let type = typeCard {
                EffectTypeCard(group: type, picked: picked, send: send)
                // No grid with nothing in it: its gap would still show.
                if groups.count > 1 {
                    ControlGrid(groups: Array(groups.dropFirst()), packed: true, send: send)
                }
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
/// with what the effect is for under them; at the right, Reset for the
/// effect.
struct EffectTypeCard: View {
    let group: GroupView
    /// The effect it's the type of: Reset, at the right.
    var picked: EffectBlockView?
    let send: (Event) -> Void

    var body: some View {
        let control = group.controls[0]
        // The effect being edited leads, larger than its settings' cards,
        // as a part's name leads its editor; its Reset beside it.
        VStack(alignment: .leading, spacing: GoKeys.gap) {
            HStack(alignment: .firstTextBaseline, spacing: GoKeys.page) {
                Text(group.title).goKeys(.part).accessibilityAddTraits(.isHeader)
                Spacer(minLength: 0)
                if let picked, case .unit = picked.block {
                    actions(picked)
                }
            }
            // As tall as any settings card, its line in the middle.
            Well(minHeight: GoKeys.settingsHeight, alignment: .leading) {
                VStack(alignment: .leading, spacing: GoKeys.gap) {
                    HStack(spacing: GoKeys.page) {
                        CellLabel(text: control.label)
                        ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                            .frame(width: GoKeys.s(260))
                        Spacer(minLength: 0)
                    }
                    // Its own height: the menu mustn't take the taller
                    // well's and sit above its label.
                    .fixedSize(horizontal: false, vertical: true)
                    if !group.note.isEmpty {
                        Note(group.note)
                    }
                }
                .padding(GoKeys.page)
            }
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
    let effects: EffectsView?
    let send: (Event) -> Void

    static let id = "effects"

    var body: some View {
        Group {
            if let effects {
                EffectsSheet(effects: effects, send: send)
            } else {
                Color.clear.toolWindow(WindowSize.effects).goKeysWindow()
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
    private var gap: CGFloat { GoKeys.page }
    /// The lines' room between two columns.
    private var join: CGFloat { FlowGrid.gap * 3 }

    var body: some View {
        HStack(alignment: .center, spacing: join) {
            column {
                ForEach(effects.parts, id: \.part) { part in
                    PartBlock(part: part, routes: effects.routes, send: send)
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
                    label: Wording.Effects.dry, key: Self.dry, used: true,
                    help: Wording.Effects.dryHelp
                )
                if let reverb = effects.sends.last {
                    blockButton(reverb)
                }
            }
            Out()
                .frame(width: GoKeys.s(64))
        }
        .fixedSize(horizontal: false, vertical: true)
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
                label: Wording.Effects.noEffect, key: Self.straight, used: effects.parts.contains { $0.route == .keyboard },
                help: Wording.Effects.noEffectHelp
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
                rect(to).map { FlowLink(from: start, to: $0, arrow: to != Self.past1, lit: on(from, to)) }
            }
        }
        // Out of a lane the line runs on from where it came in.
        let lanes = [Self.past1, Self.past2]
        let link = { (source: String, target: String) in
            rect(source).flatMap { from in
                rect(target).map {
                    FlowLink(from: from, to: $0, through: lanes.contains(source), lit: on(source, target))
                }
            }
        }
        let one = EffectBlockButton.key(.unit(.one))
        let two = EffectBlockButton.key(.unit(.two))
        let three = EffectBlockButton.key(.unit(.keyboard))
        // Into the third: side by side from Effect 1, 2 and straight on; in
        // a chain, Effect 1 into 2, then 2 into 3, the parts that join
        // later passing beside.
        let middle: [[FlowLink]] = chained
            ? [
                [link(one, two), joins { $0.route == .two } ? link(Self.past1, two) : nil,
                 joins { $0.route == .keyboard } ? link(Self.past1, Self.past2).map { FlowLink(from: $0.from, to: $0.to, arrow: false, through: true, lit: $0.lit) } : nil]
                    .compactMap { $0 },
                [link(two, three), joins { $0.route == .keyboard } ? link(Self.past2, three) : nil].compactMap { $0 },
            ]
            : [[one, Self.straight, two].compactMap { link($0, three) }]
        let ends = effects.sends.map { EffectBlockButton.key($0.block) } + [Self.dry]
        let fanned = ends.compactMap { end in
            rect(end).flatMap { to in keyboard.map { FlowLink(from: $0, to: to, lit: on(keyboardKey, end)) } }
        }
        let gathered = ends.compactMap { end in
            rect(end).flatMap { from in out.map { FlowLink(from: from, to: $0, lit: on(end, Out.key)) } }
        }
        // Effect 1's and 2's own sends, past the keyboard effect. (The
        // keyboard effect's already has its lines to the chorus and reverb.)
        let sent = effects.units.flatMap { unit in
            unit.feeds.compactMap { target in
                rect(EffectBlockButton.key(unit.block)).flatMap { from in
                    rect(EffectBlockButton.key(target)).map { FlowLink(from: from, to: $0) }
                }
            }
        }
        return ZStack {
            ForEach(Array(([routes] + middle + [fanned, gathered]).enumerated()), id: \.offset) { _, links in
                FlowLines(links: links, dim: !lit.isEmpty)
            }
            if let keyboard {
                SendWiring(links: sent, middle: keyboard.midY)
                    .opacity(lit.isEmpty ? 1 : GoKeys.faded)
            }
        }
    }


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
        let after = effects.sends.map { EffectBlockButton.key($0.block) }
            + [EffectBlockButton.key(.unit(.keyboard)), Self.dry, Out.key]
        return Set([PartBlock.key(part.part)] + part.through.map(Self.key) + after)
    }

    /// Where `part` goes first: its effect's block, or past or straight on.
    private func key(route part: EffectPartView) -> String {
        part.through.first.map(Self.key) ?? Self.straight
    }

    /// A stop's place in the diagram.
    private static func key(_ stop: FlowStop) -> String {
        switch stop {
        case .unit(let unit): EffectBlockButton.key(.unit(unit))
        case .pastEffect1: past1
        case .pastEffect2: past2
        case .straight: straight
        }
    }
}

/// A part, as a block: its sound and its sends. Click to show its effect
/// and sends below; right-click to pick its effect.
private struct PartBlock: View {
    let part: EffectPartView
    /// The effects it can go through, for its menu.
    let routes: [ChoiceView]
    let send: (Event) -> Void

    static func key(_ part: UInt8) -> String { "part-\(part)" }

    var body: some View {
        Button { send(.showEffectBlock(.part(part.part))) } label: {
            BlockFace(
                symbol: Symbol.keyboard, name: part.title, summary: Wording.sound(part.sound), detail: part.sends,
                selected: part.selected, edited: part.edited
            )
        }
        .diagramBlock(key: Self.key(part.part), faded: part.muted)
        // Its effect: one of three, ticked.
        .contextMenu {
            Section(Wording.Effects.effect) {
                ForEach(routes, id: \.value) { choice in
                    MenuChoice(title: choice.label, selected: part.effect == choice.value) {
                        send(.showEffectBlock(.part(part.part)))
                        send(.setControl(control: .effect, value: choice.value))
                    }
                }
            }
        }
        .help(Wording.Effects.partTip(part.title, sound: part.sound, sends: part.sends))
        .accessibilityLabel(part.title)
        .accessibilityValue(Wording.Effects.partValue(sound: part.sound, sends: part.sends, edited: part.edited))
        .selectedTrait(part.selected)
    }
}

/// A multi-effect, the chorus or the reverb: click to show its settings
/// below. Faded while it does nothing.
private struct EffectBlockButton: View {
    let block: EffectBlockView
    /// The other effects, to copy an effect to.
    let others: [EffectBlockView]
    let send: (Event) -> Void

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
        case .unit(.keyboard): Symbol.keyboardEffect
        case .unit: Symbol.effects
        case .chorus: Symbol.chorus
        case .reverb: Symbol.reverb
        case .part: Symbol.keyboard
        }
    }

    /// Effect 1, 2 or 3 (the keyboard effect), not the chorus or reverb.
    private var isEffect: Bool {
        if case .unit = block.block { return true }
        return false
    }

    @ViewBuilder private var menu: some View {
        if case let .unit(from) = block.block {
            Menu(Wording.Item.copyTo) {
                ForEach(others, id: \.block) { other in
                    if case let .unit(to) = other.block {
                        Button(other.name) { send(.copyEffect(from: from, to: to)) }
                    }
                }
            }
            .disabled(!block.copyable)
            Divider()
        }
        Button(Wording.Item.reset) { send(.resetEffect(block.block)) }
            .disabled(!block.resettable)
    }

    var body: some View {
        Button { send(.showEffectBlock(block.block)) } label: {
            BlockFace(
                symbol: symbol, name: block.name, summary: block.summary, detail: block.detail,
                selected: block.selected, edited: block.edited
            )
        }
        .diagramBlock(key: Self.key(block.block), faded: !block.on)
        .contextMenu { menu }
        .help(Wording.Effects.blockTip(block.name, summary: block.summary, copyable: isEffect))
        .accessibilityLabel(block.name)
        .accessibilityValue(
            Wording.list([block.summary, block.detail, block.edited ? Wording.changed : ""])
        )
        .selectedTrait(block.selected)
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
        CellLabel(text: label)
            .frame(maxWidth: .infinity, minHeight: GoKeys.row)
            .overlay { DottedOutline() }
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
            .frame(maxWidth: .infinity, minHeight: GoKeys.target, maxHeight: GoKeys.target)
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
            Image(systemName: Symbol.output)
                .icon(.round)
            CellLabel(text: Wording.Effects.out)
        }
        .foregroundStyle(GoKeys.dim)
        .frame(maxWidth: .infinity, minHeight: GoKeys.s(48))
        .overlay { DottedOutline() }
        .anchorPreference(key: BlockBounds.self, value: .bounds) { [Self.key: $0] }
        .accessibilityHidden(true)
    }
}

extension EffectTypeCard {
    /// Reset, as Reset Part is beside the Edit panel's tabs. Faded, not
    /// disabled, so its tooltip still says why.
    @ViewBuilder func actions(_ effect: EffectBlockView) -> some View {
        ResetButton(Wording.Effects.reset(effect.name), edited: effect.resettable,
                    help: Wording.Effects.resetTip(effect.name, type: effect.summary, resettable: effect.resettable)) {
            send(.resetEffect(effect.block))
        }
        .fixedSize()
    }
}
