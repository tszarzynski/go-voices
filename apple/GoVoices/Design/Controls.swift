import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// A knob for one setting: drag up or down to turn it, double-click (or
/// double-tap) or use its menu to reset it. While turning, it sends at most
/// every 40 ms, so a Bluetooth keyboard isn't flooded, then the final value.
struct Knob: View {
    let control: ControlView
    let set: (Int16) -> Void
    let reset: () -> Void

    @State private var turning: Double?
    @State private var start: Double = 0
    @State private var lastSent = Date.distantPast

    static var size: CGFloat { GoKeys.s(44) }
    /// Points of drag for the whole range.
    private static let travel: CGFloat = 160

    var body: some View {
        VStack(spacing: GoKeys.tight) {
            CellLabel(text: control.label)
            dial
                .frame(width: Self.size, height: Self.size)
                .contentShape(Circle())
                .gesture(drag)
                .onTapGesture(count: 2, perform: reset)
                .contextMenu { Button("Reset", action: reset) }
            Text(control.text).goKeys(.readout, color: control.edited ? GoKeys.text : GoKeys.dim)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .help(control.tooltip("Drag up or down to change it. Double-click to put it back."))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(control.label)
        .accessibilityValue(control.text)
        .accessibilityAdjustableAction { direction in
            let step = max(1, Int16((Int(control.max) - Int(control.min)) / 32))
            switch direction {
            case .increment: set(min(control.max, control.value + step))
            case .decrement: set(max(control.min, control.value - step))
            @unknown default: break
            }
        }
    }

    private var shown: Double { turning ?? Double(control.value) }

    /// How far round, 0 to 1.
    private var fraction: Double {
        let span = Double(control.max) - Double(control.min)
        return span > 0 ? (shown - Double(control.min)) / span : 0
    }

    /// A ring of 270°, open at the bottom: the track, the value in red (dim
    /// at the keyboard's own), and a pointer.
    private var dial: some View {
        ZStack {
            Circle()
                .trim(from: 0, to: 0.75)
                .stroke(GoKeys.line, style: StrokeStyle(lineWidth: GoKeys.s(4), lineCap: .round))
                .rotationEffect(.degrees(135))
            Circle()
                .trim(from: 0, to: 0.75 * fraction)
                .stroke(control.edited ? GoKeys.accent : GoKeys.dim,
                        style: StrokeStyle(lineWidth: GoKeys.s(4), lineCap: .round))
                .rotationEffect(.degrees(135))
            Capsule()
                .fill(GoKeys.text)
                .frame(width: GoKeys.s(2.5), height: Self.size * 0.3)
                .offset(y: -Self.size * 0.17)
                .rotationEffect(.degrees(-135 + 270 * fraction))
        }
        .padding(GoKeys.s(3))
        .background(Circle().fill(GoKeys.control))
    }

    private var drag: some Gesture {
        DragGesture(minimumDistance: 1)
            .onChanged { gesture in
                if turning == nil { start = Double(control.value) }
                let span = Double(control.max) - Double(control.min)
                let value = (start - gesture.translation.height / Self.travel * span)
                    .clamped(Double(control.min), Double(control.max))
                turning = value
                let now = Date()
                if now.timeIntervalSince(lastSent) >= 0.04 {
                    lastSent = now
                    set(Int16(value.rounded()))
                }
            }
            .onEnded { _ in
                if let turning { set(Int16(turning.rounded())) }
                turning = nil
            }
    }
}

/// A cell's label over its knob or choice: one line, shrunk a little
/// rather than cut short.
struct CellLabel: View {
    let text: String

    var body: some View {
        Text(caps: text).goKeys(.label, color: GoKeys.dim)
            .lineLimit(1)
            .minimumScaleFactor(0.75)
    }
}

/// A setting with choices, as one grid cell: its label, then joined
/// buttons where they fit, or a menu, at the height of a knob's dial so the
/// cells of a row line up.
struct ChoiceCell: View {
    let control: ControlView
    let set: (Int16) -> Void

    var body: some View {
        VStack(spacing: GoKeys.tight) {
            CellLabel(text: control.label)
            if let toggle = control.toggle {
                // Two choices: one pad that switches between them, silver
                // on the second (On), as the keyboard's buttons.
                Button { set(toggle.next) } label: {
                    Text(control.text).minimumScaleFactor(0.8)
                }
                .buttonStyle(EditPadStyle(on: toggle.on))
                .help(control.tooltip("Click to switch."))
                .accessibilityValue(control.text)
                .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
            } else {
                ViewThatFits(in: .horizontal) {
                    ToggleGroup {
                        ForEach(control.choices, id: \.value) { choice in
                            Button(choice.label) { set(choice.value) }
                                .buttonStyle(EditPadStyle(on: choice.value == control.value))
                                .accessibilityAddTraits(choice.value == control.value ? .isSelected : [])
                        }
                    }
                    .fixedSize()
                    .help(control.tooltip("Click to choose."))
                    FlatMenu(title: control.text, label: control.label, help: control.tooltip("Click to choose.")) {
                        ForEach(control.choices, id: \.value) { choice in
                            MenuChoice(title: choice.label, selected: choice.value == control.value) { set(choice.value) }
                        }
                    }
                }
                .frame(maxWidth: .infinity, minHeight: Knob.size, maxHeight: Knob.size)
            }
        }
        .frame(maxHeight: .infinity, alignment: .top)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(control.label)
    }
}

/// Groups of settings, each a card of equal cells: a knob or a choice
/// takes a cell; an envelope's shape takes two, a layer's keys six. Every
/// card is as wide and its cells as wide, so knobs line up down the page.
struct ControlGrid: View {
    let groups: [GroupView]
    /// The keyboard, to draw a layer's keys on, and its octaves.
    var keyboard: KeyAxis?
    var ticks: [NoteTick] = []
    /// The cards' symbol, if any.
    var icon: String?
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            ForEach(rows, id: \.first.title) { row in
                if let second = row.second {
                    // Two small cards side by side where they fit.
                    ViewThatFits(in: .horizontal) {
                        HStack(alignment: .top, spacing: GoKeys.page) {
                            card(row.first)
                            card(second)
                        }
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

    /// The groups in rows: a large one (an envelope, keys, steps, or more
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
        group.controls.count > 5 || !group.envelope.isEmpty || group.keys != nil || !group.steps.isEmpty
    }

    private func card(_ group: GroupView) -> some View {
        Card(title: group.title, icon: icon) {
            // An envelope's shape across the top, its stages under it.
            if !group.envelope.isEmpty {
                EnvelopeShape(points: group.envelope)
                    .frame(height: GoKeys.s(84))
                    .padding([.horizontal, .top], GoKeys.page)
            }
            // A value's line has room under its digits: a little less
            // below, so the card looks even.
            GridLayout(minCell: GoKeys.s(70), gap: GoKeys.page) { cells(group) }
                .padding([.horizontal, .top], GoKeys.page)
                .padding(.bottom, GoKeys.gap)
            if !group.note.isEmpty {
                Text(group.note).goKeys(.detail, color: GoKeys.dim)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, GoKeys.page)
                    .padding(.bottom, GoKeys.page)
            }
        }
        .frame(maxWidth: .infinity, alignment: .topLeading)
    }

    /// A group's keys (first: what its fades fade from), its controls and
    /// its steps, as grid cells.
    @ViewBuilder
    private func cells(_ group: GroupView) -> some View {
        if let keys = group.keys, let keyboard {
            KeyRangeStrip(range: keys, keyboard: keyboard, ticks: ticks, send: send)
                .layoutValue(key: GridSpan.self, value: 6)
        }
        ForEach(group.controls, id: \.setting) { control in
            if control.choices.isEmpty {
                Knob(control: control) { send(control.set($0)) } reset: { send(control.reset) }
            } else {
                // A menu takes two cells, room for its value and label; a
                // two-way pad one.
                ChoiceCell(control: control) { send(control.set($0)) }
                    .layoutValue(key: GridSpan.self, value: control.toggle == nil ? 2 : 1)
            }
        }
        if !group.steps.isEmpty {
            StepBars(steps: group.steps, send: send)
                .layoutValue(key: GridSpan.self, value: 6)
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
        return tip(help.isEmpty ? "\(label)." : "\(label): \(help)", how)
    }

    /// For a setting of two choices (Off / On): whether it's on the second,
    /// and the value a press sets.
    var toggle: (on: Bool, next: Int16)? {
        guard choices.count == 2 else { return nil }
        let on = value == choices[1].value
        return (on, on ? choices[0].value : choices[1].value)
    }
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
    var gap: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        // Asked how wide it could be (no width, or an infinite one): as
        // wide as eight cells, not a column count it can't hold.
        let width = proposal.width.flatMap { $0.isFinite ? $0 : nil } ?? minCell * 8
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
        let lineGap = GoKeys.gap

        // The line each cell starts, packing lines `wrap` columns wide.
        func breaks(_ wrap: Int) -> [Bool] {
            var column = 0
            return spans.map { count in
                let breaking = column > 0 && column + count > wrap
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
