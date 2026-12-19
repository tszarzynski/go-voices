import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// A knob for one setting: drag up or down to turn it (with ⇧, ten times
/// finer), or click it and step it with ↑ and ↓ (⇧ for ten); double-click
/// (or double-tap) or use its menu to reset it. While turning, it sends at
/// most every 40 ms, so a Bluetooth keyboard isn't flooded, then the final
/// value.
struct Knob: View {
    let control: ControlView
    /// Its label over it; off in a table, whose column says it.
    var labelled = true
    let set: (Int16) -> Void
    let reset: () -> Void

    /// A turn under way: where it's at, and how far the drag had gone when
    /// it got there, so ⇧ pressed or let go midway doesn't jump. Put back
    /// when the drag ends or the system cancels it.
    @GestureState private var turn: (at: Double, dragged: CGFloat)?
    @State private var throttle = Throttle()
    /// Clicked or turned: ↑ and ↓ step it.
    @FocusState private var focused: Bool

    static var size: CGFloat { GoKeys.s(44) }
    /// Points of drag for the whole range.
    private static let travel: CGFloat = 160
    /// How much finer a drag with ⇧ turns it.
    private static let fine = 0.1

    var body: some View {
        VStack(spacing: GoKeys.tight) {
            if labelled { CellLabel(text: control.label) }
            dial
                .frame(width: Self.size, height: Self.size)
                .contentShape(Circle())
                // Before the editor's scrolling, which would take the drag.
                .highPriorityGesture(drag)
                // Ended or cancelled by the system: the drag is a step.
                .endsStep(while: turn != nil, throttle: throttle)
                .onTapGesture(count: 2, perform: reset)
                .simultaneousGesture(TapGesture().onEnded { focused = true })
                .focusable()
                .focused($focused)
                // Its own sign of having the keyboard, not the system's ring.
                .focusEffectDisabled()
                .focusedValue(\.knob, focused)
                .onKeyPress(keys: [.upArrow, .downArrow]) { press in
                    let step = press.modifiers.contains(.shift) ? 10 : 1
                    nudge(press.key == .upArrow ? step : -step)
                    return .handled
                }
                .contextMenu {
                    // Leaving it to the sound: a choice of its own, not a turn.
                    if let sound = control.soundValue {
                        MenuToggle(Wording.Item.fromSound, on: isSound) { if !isSound { set(sound) } }
                        Divider()
                    }
                    Button(Wording.Item.reset, action: reset)
                }
            Text(control.text).goKeys(.readout, color: control.edited ? GoKeys.text : GoKeys.dim)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .help(control.tooltip(isSound
                ? "Drag up or down to set your own, with ⇧ for finer; or \(Wording.tap.lowercased()) it and use ↑ and ↓. "
                    + "\(Wording.doubleTap) to put it back."
                : control.soundValue == nil
                ? "Drag up or down to change it, with ⇧ for finer; or \(Wording.tap.lowercased()) it and use ↑ and ↓. "
                    + "\(Wording.doubleTap) to put it back."
                : "Drag up or down to change it, with ⇧ for finer; or \(Wording.tap.lowercased()) it and use ↑ and ↓. "
                    + "\(Wording.doubleTap) to put it back; \(Wording.menu) for From Sound."))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(control.label)
        .accessibilityValue(control.text)
        .accessibilityAdjustableAction { direction in
            if let value = control.adjusted(direction) { set(value) }
        }
    }

    /// At From sound: the sound decides, so it shows no value of its own.
    private var isSound: Bool { control.soundValue == control.value }

    /// Where it turns from: at From sound, its lowest value, as it shows none.
    private var base: Double { isSound ? Double(control.min) : Double(control.value) }

    private var shown: Double { turn?.at ?? base }

    /// Steps it by `steps`, from where it is (at From sound, its lowest).
    private func nudge(_ steps: Int) {
        let value = Swift.min(Swift.max(Int(base) + steps, Int(control.min)), Int(control.max))
        set(Int16(value))
    }

    /// ⇧ held: a drag turns it finer.
    private static var isFine: Bool {
        #if os(macOS)
        NSEvent.modifierFlags.contains(.shift)
        #else
        false
        #endif
    }

    /// How far round, 0 to 1.
    private var fraction: Double {
        let span = Double(control.max) - Double(control.min)
        return span > 0 ? (shown - Double(control.min)) / span : 0
    }

    /// A ring of 270°, open at the bottom: the track, the value in red (dim
    /// at the keyboard's own), and a pointer.
    private var dial: some View {
        ZStack {
            // Brighter while it has the keyboard.
            Circle()
                .trim(from: 0, to: 0.75)
                .stroke(focused ? GoKeys.dim : GoKeys.line, style: StrokeStyle(lineWidth: GoKeys.s(4), lineCap: .round))
                .rotationEffect(.degrees(135))
            Circle()
                .trim(from: 0, to: 0.75 * fraction)
                .stroke(control.edited ? GoKeys.accent : GoKeys.dim,
                        style: StrokeStyle(lineWidth: GoKeys.s(4), lineCap: .round))
                .rotationEffect(.degrees(135))
            // At From sound, no value of its own: no pointer.
            Capsule()
                .fill(isSound && turn == nil ? Color.clear : GoKeys.text)
                .frame(width: GoKeys.s(2.5), height: Self.size * 0.3)
                .offset(y: -Self.size * 0.17)
                .rotationEffect(.degrees(-135 + 270 * fraction))
        }
        .padding(GoKeys.joined)
        .background(Circle().fill(GoKeys.control))
    }

    private var drag: some Gesture {
        DragGesture(minimumDistance: 1)
            .updating($turn) { gesture, turn, _ in
                // From where the last step left it: ⇧ can change midway.
                let (at, dragged) = turn ?? (base, 0)
                let span = Double(control.max) - Double(control.min)
                let moved = gesture.translation.height - dragged
                let scale = Self.isFine ? Self.fine : 1
                let value = (at - moved / Self.travel * span * scale)
                    .clamped(Double(control.min), Double(control.max))
                turn = (value, gesture.translation.height)
                throttle { set(Int16(value.rounded())) }
            }
            .onEnded { _ in
                throttle.flush()
                focused = true
            }
    }
}

/// Sends at most every 40 ms while a drag goes on, so a Bluetooth keyboard
/// isn't flooded; `flush` sends the last one held back, when it ends. One
/// held back for another `key` (a bar left for the next) is sent first.
@MainActor
final class Throttle {
    private var last = Date.distantPast
    private var held: (() -> Void)?
    private var heldKey = 0

    func callAsFunction(key: Int = 0, _ send: @escaping () -> Void) {
        if key != heldKey { flush() }
        heldKey = key
        let now = Date()
        guard now.timeIntervalSince(last) >= 0.04 else {
            held = send
            return
        }
        last = now
        held = nil
        send()
    }

    func flush() {
        held?()
        held = nil
    }
}

/// The one small caps label: a cell's over its knob or choice, a row's
/// (Scenes, Launch, Wiring), a passage's in a diagram. One line, shrunk a
/// little rather than cut short.
struct CellLabel: View {
    let text: String

    var body: some View {
        Text(caps: text).goKeys(.label, color: GoKeys.dim)
            .lineLimit(1)
            .minimumScaleFactor(0.75)
    }
}

/// A switch's pad, as the settings cards' are: Off or On, silver while on,
/// for a setting that's only on or off. Its name goes beside it, as a label
/// or its row's title.
struct SwitchPad: View {
    /// The setting's name, for VoiceOver.
    let name: String
    let on: Bool
    var size = PadButtonStyle.Size.regular
    let action: () -> Void

    var body: some View {
        Button(on ? Wording.Item.on : Wording.off, action: action)
            .buttonStyle(PadButtonStyle(on: on, size: size, choice: true))
            .accessibilityLabel(name)
            .accessibilityValue(on ? Wording.Item.on : Wording.off)
    }
}

/// The one note: small print under settings, a row or a switch, wrapping
/// as long as it needs.
struct Note: View {
    let text: String

    init(_ text: String) { self.text = text }

    var body: some View {
        Text(text).goKeys(.detail, color: GoKeys.dim)
            .fixedSize(horizontal: false, vertical: true)
    }
}

/// Said beside a preset changed since it was saved.
struct EditedMark: View {
    var body: some View {
        Text(caps: "Edited").goKeys(.label, color: GoKeys.accent)
    }
}

/// A preset that came with the app but isn't published yet: only a build
/// from source has them. Dim, beside the name, as Edited.
struct DraftMark: View {
    var body: some View {
        Text(caps: Wording.draft).goKeys(.label, color: GoKeys.dim)
    }
}

/// A setting with choices, as one grid cell: its label, then joined
/// buttons where they fit, or a menu, at the height of a knob's dial so the
/// cells of a row line up.
struct ChoiceCell: View {
    let control: ControlView
    /// Its label over it; off in a table, whose column says it.
    var labelled = true
    let set: (Int16) -> Void

    var body: some View {
        VStack(spacing: GoKeys.tight) {
            if labelled { CellLabel(text: control.label) }
            switch control.kind {
            case .steps:
                stepper
            case let .toggle(on, next):
                // Two choices: one pad that switches between them, silver
                // on the second (On), as the keyboard's buttons.
                Button { set(next) } label: {
                    Text(control.text).minimumScaleFactor(0.8)
                }
                .buttonStyle(PadButtonStyle(on: on, choice: true))
                .help(control.tooltip("\(Wording.tap) to switch."))
                .accessibilityValue(control.text)
                .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
            case .curves:
                CurveMenu(control: control, set: set)
                    .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
            case .knob, .choices:
                ViewThatFits(in: .horizontal) {
                    ToggleGroup {
                        ForEach(control.choices, id: \.value) { choice in
                            Button(choice.label) { set(choice.value) }
                                .buttonStyle(PadButtonStyle(on: choice.value == control.value, choice: true))
                                .accessibilityAddTraits(choice.value == control.value ? .isSelected : [])
                        }
                    }
                    .fixedSize()
                    .help(control.tooltip(Wording.choose))
                    FlatMenu(title: control.text, label: control.label, help: control.tooltip(Wording.choose)) {
                        // A long list (an effect's types) under headings:
                        // each run of one group as a section.
                        ForEach(Array(groups.enumerated()), id: \.offset) { _, group in
                            Section(group.name) {
                                ForEach(group.choices, id: \.value) { choice in
                                    MenuChoice(title: choice.label, selected: choice.value == control.value) {
                                        set(choice.value)
                                    }
                                }
                            }
                        }
                    }
                }
                .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
            }
            // Room for a value's line, as under a knob: a card of choices
            // alone is as tall as one with knobs.
            if labelled {
                Text(verbatim: " ").goKeys(.readout).hidden().accessibilityHidden(true)
            }
        }
        .frame(maxHeight: .infinity, alignment: .top)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(control.label)
    }

    /// The choices in runs of one group each, in order: one run, unnamed,
    /// for choices without groups.
    private var groups: [(name: String, choices: [ChoiceView])] {
        control.choices.reduce(into: []) { runs, choice in
            if let last = runs.indices.last, runs[last].name == choice.group {
                runs[last].choices.append(choice)
            } else {
                runs.append((choice.group, [choice]))
            }
        }
    }

    /// A run of numbers (an octave): − and + either side of the value, as
    /// the keyboard's own buttons step it. Neither while it varies (every
    /// layer at once): there's no value to step from.
    private var stepper: some View {
        let at = control.choices.firstIndex { $0.value == control.value }
        // The choice `by` from the value, if there's one.
        let next = { (by: Int) -> ChoiceView? in
            guard let at, control.choices.indices.contains(at + by) else { return nil }
            return control.choices[at + by]
        }
        return PadStepper(
            text: control.text, edited: control.edited,
            down: next(-1).map { choice in { set(choice.value) } },
            up: next(1).map { choice in { set(choice.value) } }
        )
        .help(control.tooltip("\(Wording.tap) − or + to step it."))
        .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
    }
}

/// − and + either side of a value, as the keyboard's own buttons step
/// one: an octave; the P-6's timing. A step there's no room for is off.
struct PadStepper: View {
    let text: String
    /// Set away from where it starts: full strength; else dim.
    var edited = true
    /// Its pads' size: square, or compact in a header of compact pads.
    var size = PadButtonStyle.Size.square
    let down: (() -> Void)?
    let up: (() -> Void)?

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Button("−") { down?() }
                .buttonStyle(PadButtonStyle(size: size))
                .disabled(down == nil)
            Text(text).goKeys(.readout, color: edited ? GoKeys.text : GoKeys.dim)
                .frame(minWidth: GoKeys.s(24))
            Button("+") { up?() }
                .buttonStyle(PadButtonStyle(size: size))
                .disabled(up == nil)
        }
    }
}

/// Groups of settings, each a card of equal cells: a knob or a choice
/// takes a cell; an envelope's shape takes two. Every
/// card is as wide and its cells as wide, so knobs line up down the page.
struct ControlGrid: View {
    let groups: [GroupView]
    /// Each card's symbol, if any.
    var icon: (GroupView) -> String? = { _ in nil }
    /// As many cards to a row as fit at their settings' width, each row
    /// filled and its cards as tall as each other (the Effects window's
    /// many small cards), rather than in pairs.
    var packed = false
    let send: (Event) -> Void

    var body: some View {
        if packed {
            CardRows(
                gap: GoKeys.page,
                lineGap: GoKeys.section,
                cell: GoKeys.cell,
                cellGap: GoKeys.page,
                inset: GoKeys.page
            ) {
                ForEach(groups, id: \.key) { group in
                    card(group, fills: true).layoutValue(key: CardCells.self, value: Self.cells(group))
                }
            }
        } else {
            pairs
        }
    }

    /// How many cells a card's settings take in one line: none for a
    /// card that takes a row (an envelope's, steps).
    private static func cells(_ group: GroupView) -> Int {
        guard group.envelope.isEmpty, group.steps.isEmpty else { return 0 }
        // A knob a cell; a choice as wide as it's laid out in a card.
        return group.controls.map { $0.kind == .knob ? 1 : $0.span }.reduce(0, +)
    }

    private var pairs: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            ForEach(rows, id: \.first.key) { row in
                if let second = row.second {
                    // Two small cards side by side where they fit.
                    ViewThatFits(in: .horizontal) {
                        // As tall as each other: the taller's height.
                        HStack(alignment: .top, spacing: GoKeys.page) {
                            card(row.first, fills: true)
                            card(second, fills: true)
                        }
                        .fixedSize(horizontal: false, vertical: true)
                        VStack(alignment: .leading, spacing: GoKeys.section) {
                            card(row.first)
                            card(second)
                        }
                    }
                } else {
                    card(row.first)
                }
            }
        }
    }

    /// The groups in rows: a large one (an envelope, steps, or more
    /// than five settings) alone, small ones in pairs.
    private var rows: [(first: GroupView, second: GroupView?)] {
        var rows: [(first: GroupView, second: GroupView?)] = []
        var waiting: GroupView?
        for group in groups {
            if Self.isLarge(group) {
                if let small = waiting { rows.append((small, nil)); waiting = nil }
                rows.append((group, nil))
            } else if let small = waiting {
                rows.append((small, group))
                waiting = nil
            } else {
                waiting = group
            }
        }
        if let small = waiting { rows.append((small, nil)) }
        return rows
    }

    private static func isLarge(_ group: GroupView) -> Bool {
        group.controls.count > 5 || !group.envelope.isEmpty || !group.steps.isEmpty
    }

    private func card(_ group: GroupView, fills: Bool = false) -> some View {
        Card(title: group.title, icon: icon(group), fills: fills, minHeight: GoKeys.settingsHeight) {
            // An envelope's shape across the top, its stages under it.
            if !group.envelope.isEmpty {
                EnvelopeShape(points: group.envelope)
                    .frame(height: GoKeys.s(84))
                    .padding([.horizontal, .top], GoKeys.page)
            }
            // A value's line has room under its digits: a little less
            // below, so the card looks even.
            GridLayout(minCell: GoKeys.cell, gap: GoKeys.page, lineGap: GoKeys.gap) { cells(group) }
                .padding([.horizontal, .top], GoKeys.page)
                .padding(.bottom, GoKeys.gap)
            // Steps say theirs under their bars, with how to draw them.
            if !group.note.isEmpty, group.steps.isEmpty {
                Note(group.note)
                    .padding(.horizontal, GoKeys.page)
                    .padding(.bottom, GoKeys.page)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: fills ? .infinity : nil, alignment: .topLeading)
    }

    /// A group's controls and its steps, as grid cells. One that does
    /// nothing as the sound is set is dimmed, still to be set.
    @ViewBuilder
    private func cells(_ group: GroupView) -> some View {
        ForEach(group.controls, id: \.setting) { control in
            if control.kind == .knob {
                Knob(control: control) { send(control.set($0)) } reset: { send(control.reset) }
                    .inactive(!control.active)
                    .layoutValue(key: GridLineStart.self, value: group.lines.contains(control.setting))
            } else {
                // A menu takes two cells, room for its value and label; a
                // two-way pad one.
                ChoiceCell(control: control) { send(control.set($0)) }
                    .inactive(!control.active)
                    .layoutValue(key: GridSpan.self, value: control.span)
                    .layoutValue(key: GridLineStart.self, value: group.lines.contains(control.setting))
            }
        }
        if !group.steps.isEmpty {
            // An effect's (with a note) across the card, the note beside it.
            StepBars(steps: group.steps, from: group.stepsFrom, about: group.note, send: send)
                .layoutValue(key: GridSpan.self, value: group.note.isEmpty ? 6 : 64)
        }
    }
}

/// A tooltip in two parts: what something is or does, then, after an
/// empty line, how to use it (click, drag …).
func tip(_ what: String, _ how: String) -> String {
    "\(what)\n\n\(how)"
}

extension ControlView {
    /// Its tooltip: what it does to the sound, then how to change it.
    @MainActor
    func tooltip(_ how: String) -> String {
        let help = Texts.shared.settings[setting] ?? ""
        let what = help.isEmpty ? "\(label)." : "\(label): \(help)"
        return tip(active ? what : "\(what)\n\nDoes nothing with the settings as they are now.", how)
    }

    /// How many grid cells it takes: a few short choices side by side (as
    /// joined buttons), else a menu or a stepper; a two-way pad one.
    var span: Int {
        // Three short choices, or four very short: joined buttons in three
        // cells. More: a menu, as wide as any other.
        let letters = choices.map(\.label.count).reduce(0, +)
        switch kind {
        case .toggle: return 1
        case .choices where choices.count == 3 || (choices.count == 4 && letters <= 16): return 3
        default: return 2
        }
    }

    /// Its value a VoiceOver swipe up or down sets: a 32nd of its range.
    func adjusted(_ direction: AccessibilityAdjustmentDirection) -> Int16? {
        let step = Swift.max(1, Int16((Int(max) - Int(min)) / 32))
        switch direction {
        case .increment: return Swift.min(max, value + step)
        case .decrement: return Swift.max(min, value - step)
        @unknown default: return nil
        }
    }
}

extension GroupView {
    /// What tells it from the others: its first setting (titles can repeat).
    var key: Setting? { controls.first?.setting ?? steps.first?.setting }
}

extension View {
    /// Faded while it does nothing with the settings as they are, or can't
    /// be used yet.
    func inactive(_ inactive: Bool) -> some View {
        opacity(inactive ? GoKeys.disabled : 1)
    }
}

/// How many cells a `CardRows` card's settings take in one line; 0 for a
/// card that takes a row to itself.
struct CardCells: LayoutValueKey {
    static let defaultValue = 0
}

/// Cards in two equal columns: a card takes one, or both if its settings
/// don't fit in one line in half the width (or it has a row to itself).
/// A card left alone in a row is joined by the next that fits beside it,
/// moved up (but never the last, the output); with none, it takes the
/// row. A row's cards are as tall as the
/// tallest.
struct CardRows: SwiftUI.Layout {
    /// Between the columns.
    var gap: CGFloat
    /// Between rows.
    var lineGap: CGFloat
    /// A setting's least width in a card, and the gap between settings.
    var cell: CGFloat
    var cellGap: CGFloat
    /// A card's own, either side of its settings.
    var inset: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let width = proposal.width.flatMap { $0.isFinite ? $0 : nil } ?? cell * 12
        let rows = rows(width: width, subviews: subviews)
        let height = rows.map(\.height).reduce(0, +) + lineGap * CGFloat(max(rows.count - 1, 0))
        return CGSize(width: width, height: height)
    }

    func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        var y = bounds.minY
        for row in rows(width: bounds.width, subviews: subviews) {
            var x = bounds.minX
            for index in row.members {
                subviews[index].place(
                    at: CGPoint(x: x, y: y),
                    proposal: ProposedViewSize(width: row.width, height: row.height)
                )
                x += row.width + gap
            }
            y += row.height + lineGap
        }
    }

    private struct Row {
        var members: [Int]
        /// Each card's.
        var width: CGFloat
        var height: CGFloat
    }

    private func rows(width: CGFloat, subviews: Subviews) -> [Row] {
        let half = (width - gap) / 2
        // Whether each card fits in a column: its settings in one line.
        let fits = subviews.map { subview -> Bool in
            let cells = CGFloat(subview[CardCells.self])
            return cells > 0 && cells * cell + (cells - 1) * cellGap + 2 * inset <= half
        }
        var waiting = Array(subviews.indices)
        var lines: [[Int]] = []
        while let first = waiting.first {
            waiting.removeFirst()
            guard fits[first] else {
                lines.append([first])
                continue
            }
            // The next card that fits beside it, moved up if need be; but
            // never the last (the output), which stays last.
            if let next = waiting.firstIndex(where: { fits[$0] }),
               next == 0 || next < waiting.count - 1 {
                lines.append([first, waiting.remove(at: next)])
            } else {
                lines.append([first])
            }
        }
        return lines.map { members in
            let each = members.count == 2 ? half : width
            let height = members
                .map { subviews[$0].sizeThatFits(ProposedViewSize(width: each, height: nil)).height }
                .max() ?? 0
            return Row(members: members, width: each, height: height)
        }
    }
}

/// Whether a `GridLayout` cell starts a new line, whatever room is left.
struct GridLineStart: LayoutValueKey {
    static let defaultValue = false
}

/// How many of a `GridLayout`'s columns a view takes: one, unless set.
struct GridSpan: LayoutValueKey {
    static let defaultValue = 1
}

/// As many columns as fit at `minCell` or wider, filling the width. The
/// cells all have the height of the tallest; they wrap onto more lines only
/// when there are more than fit, and then share the lines out evenly (six
/// on five columns as three and three, not five and one).
struct GridLayout: SwiftUI.Layout {
    var minCell: CGFloat
    /// Between columns.
    var gap: CGFloat
    /// Between lines.
    var lineGap: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        // Asked how wide it could be (no width, or an infinite one): as
        // wide as its cells in one line (up to eight), so two small cards
        // can sit side by side.
        let cells = CGFloat(min(max(subviews.map { max($0[GridSpan.self], 1) }.reduce(0, +), 1), 8))
        let width = proposal.width.flatMap { $0.isFinite ? $0 : nil } ?? minCell * cells + gap * (cells - 1)
        return CGSize(width: width, height: frames(width: width, subviews: subviews).height)
    }

    func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        for (subview, frame) in zip(subviews, frames(width: bounds.width, subviews: subviews).frames) {
            subview.place(
                at: CGPoint(x: bounds.minX + frame.minX, y: bounds.minY + frame.minY),
                proposal: ProposedViewSize(frame.size)
            )
        }
    }

    private func frames(width: CGFloat, subviews: Subviews) -> (frames: [CGRect], height: CGFloat) {
        let columns = max(1, min(Int(((width + gap) / (minCell + gap)).rounded(.down)), 64))
        let cell = (width - gap * CGFloat(columns - 1)) / CGFloat(columns)
        let x = { (column: Int) in CGFloat(column) * (cell + gap) }
        let span = { (count: Int) in CGFloat(count) * cell + CGFloat(count - 1) * gap }
        let spans = subviews.map { min(max($0[GridSpan.self], 1), columns) }
        let cellHeight = zip(subviews, spans)
            .map { subview, count in subview.sizeThatFits(ProposedViewSize(width: span(count), height: nil)).height }
            .max() ?? 0

        // The line each cell starts, packing lines `wrap` columns wide.
        let starts = subviews.map { $0[GridLineStart.self] }
        func breaks(_ wrap: Int) -> [Bool] {
            var column = 0
            return zip(spans, starts).map { count, starts in
                let breaking = column > 0 && (starts || column + count > wrap)
                column = (breaking ? 0 : column) + count
                return breaking
            }
        }
        // No orphans: the narrowest lines that need no more of them than
        // the full width does.
        let lines = { (wrap: Int) in breaks(wrap).filter(\.self).count }
        let fewest = lines(columns)
        let wrap = ((spans.max() ?? 1) ... columns).first { lines($0) == fewest } ?? columns

        var frames: [CGRect] = []
        var line = 0
        var column = 0
        for (count, breaking) in zip(spans, breaks(wrap)) {
            if breaking {
                line += 1
                column = 0
            }
            let y = CGFloat(line) * (cellHeight + lineGap)
            frames.append(CGRect(x: x(column), y: y, width: span(count), height: cellHeight))
            column += count
        }
        return (frames, frames.last?.maxY ?? 0)
    }
}

extension Double {
    func clamped(_ low: Double, _ high: Double) -> Double { Swift.min(Swift.max(self, low), high) }
}

/// Tells the core a drag on a control ended, after its last change: Undo
/// takes back each drag on its own. Always the same, so the views reading
/// it aren't redrawn when the app's body runs again.
struct DragEnded: Equatable {
    let send: () -> Void

    func callAsFunction() { send() }

    static func == (_: Self, _: Self) -> Bool { true }
}

extension EnvironmentValues {
    @Entry var dragEnded = DragEnded {}
}

extension View {
    /// A drag on a control as one Undo step: once `held` (a gesture state,
    /// which the system puts back when the drag ends or is cancelled) goes
    /// false, what `throttle` holds back is sent, then the core is told the
    /// drag ended.
    ///
    /// With `letGo`, the end waits for the next turn of the main loop, so
    /// the gesture's own `onEnded` has run, whether the drag ended or the
    /// system cancelled it (then `onEnded` never runs); `letGo` lets go of
    /// the drag and says whether there was one to end (a press that moved
    /// nothing is no step).
    func endsStep(while held: Bool, throttle: Throttle? = nil, letGo: (() -> Bool)? = nil) -> some View {
        modifier(EndsStep(held: held, throttle: throttle, letGo: letGo))
    }
}

/// `endsStep(while:throttle:letGo:)`: every drag's end, in one place.
private struct EndsStep: ViewModifier {
    let held: Bool
    let throttle: Throttle?
    let letGo: (() -> Bool)?
    @Environment(\.dragEnded) private var dragEnded

    func body(content: Content) -> some View {
        content.onChange(of: held) { _, held in
            guard !held else { return }
            guard let letGo else {
                end()
                return
            }
            DispatchQueue.main.async {
                if letGo() { end() }
            }
        }
    }

    private func end() {
        throttle?.flush()
        dragEnded()
    }
}

extension FocusedValues {
    /// A knob has the keyboard: ↑ and ↓ are its, not the sound list's.
    @Entry var knob: Bool?
}
