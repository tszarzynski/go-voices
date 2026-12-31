import SwiftUI

/// A line of a `RowList`: a heading or a row, each a row high.
enum RowLine<Row> {
    case heading(String)
    case row(Row)
}

/// A long list of equal rows (the sounds, the presets). Only the rows in
/// view are drawn, and each view is reused for the row that comes into view
/// as its own leaves: a lazy stack builds every row anew, too slow for a
/// fast scroll, and guesses its length, so the scroll bar jumps. Each view
/// watches only its own line (`Slot`), so a row coming into view redraws
/// that one and not the list, which would be a late frame a row.
struct RowList<Row, ID: Hashable, Content: View>: View {
    let lines: [RowLine<Row>]
    /// What tells a row from the others, wherever it's listed.
    let id: KeyPath<Row, ID>
    /// Whether a heading stays at the top while its rows scroll under it.
    var pinned = false
    /// The row to keep in view: scrolled to as another becomes it, not as
    /// the list changes round it (a search, a star taken off).
    var current: ID?
    /// Whether each row has a view of its own, not a reused one: by default,
    /// while VoiceOver or the keyboard can be on a row, as a reused view
    /// would take them to another row with it. It's twice the work.
    var ownViews: Bool?
    @ViewBuilder let content: (Row) -> Content

    @Environment(\.accessibilityVoiceOverEnabled) private var voiceOver
    @State private var place = Place()
    @State private var position = ScrollPosition()

    private var height: CGFloat { GoKeys.row }

    var body: some View {
        let height = height
        Scroller(fills: true) {
            Color.clear
                .frame(height: CGFloat(lines.count) * height)
                .overlay(alignment: .top) {
                    ZStack(alignment: .top) {
                        if ownViews ?? (voiceOver || Self.keyboardNavigation) {
                            ForEach(shown, id: \.id) { line in
                                LineView(index: line.index, lines: lines, content: content)
                            }
                        } else {
                            ForEach(place.slots) { slot in
                                SlotLine(slot: slot, lines: lines, content: content)
                            }
                        }
                        if pinned {
                            PinnedHeading(place: place, lines: lines)
                                .zIndex(1)
                        }
                    }
                }
                .accessibilityElement(children: .contain)
        }
        .scrollPosition($position)
        .onScrollGeometryChange(for: CGRect.self) { $0.visibleRect } action: { _, seen in
            place.offset = seen.minY
            place.height = seen.height
            place.show(top: max(Int(seen.minY / height), 0), count: Int(seen.height / height) + 2)
        }
        .onChange(of: current) { old, id in
            // Both where they're listed now: the list may have changed too.
            if let to = index(of: id) { show(to, from: index(of: old)) }
        }
    }

    /// Whether Tab goes to buttons too (System Settings ▸ Keyboard).
    private static var keyboardNavigation: Bool {
        #if os(macOS)
        NSApplication.shared.isFullKeyboardAccessEnabled
        #else
        false
        #endif
    }

    private func index(of id: ID?) -> Int? {
        guard let id else { return nil }
        return lines.firstIndex { line in
            if case let .row(row) = line { row[keyPath: self.id] == id } else { false }
        }
    }

    /// The lines drawn, each known by its row, or a heading by the row under
    /// it (a title can repeat).
    private var shown: [(id: LineID<ID>, index: Int)] {
        place.drawn.clamped(to: 0..<lines.count).map { index in
            switch lines[index] {
            case let .row(row): (.row(row[keyPath: id]), index)
            case .heading:
                if index + 1 < lines.count, case let .row(row) = lines[index + 1] {
                    (.heading(row[keyPath: id]), index)
                } else {
                    (.line(index), index)
                }
            }
        }
    }

    /// Scrolls to a line, eased.
    private func show(_ to: Int, from old: Int?) {
        let ease = Animation.easeOut(duration: 0.35)
        if let old, abs(to - old) <= 8 {
            // Nearby (a step, a click): only as far as shows it and the
            // line past it, so it's clear of the pinned heading going up.
            let past = CGFloat(min(max(to + (to < old ? -1 : 1), 0), lines.count - 1)) * height
            let least = past + height - place.height
            let y = min(max(place.offset, least), past)
            if y != place.offset { withAnimation(ease) { position.scrollTo(y: y) } }
        } else {
            // Far off, or not listed before: straight to a few rows short
            // of it, then eased the rest of the way, to the middle.
            position.scrollTo(y: middle(to + (to > old ?? 0 ? -3 : 3)))
            DispatchQueue.main.async {
                withAnimation(ease) { position.scrollTo(y: middle(to)) }
            }
        }
    }

    /// Where to scroll for a line to be in the middle, or as near as the
    /// list's ends let it.
    private func middle(_ index: Int) -> CGFloat {
        let most = max(CGFloat(lines.count) * height - place.height, 0)
        return min(max((CGFloat(index) + 0.5) * height - place.height / 2, 0), most)
    }
}

private enum LineID<ID: Hashable>: Hashable {
    case row(ID)
    case heading(ID)
    case line(Int)
}

private extension RowLine {
    var isHeading: Bool {
        if case .heading = self { true } else { false }
    }
}

/// One reused view of a list, and the line it draws.
@MainActor @Observable
private final class Slot: Identifiable {
    var line: Int

    init(line: Int) { self.line = line }
}

/// What a list shows: its slots, and where it's scrolled to.
@MainActor @Observable
private final class Place {
    /// Changed only with the list's height, never as it scrolls.
    private(set) var slots: [Slot] = []
    /// The lines the slots have.
    private(set) var drawn = 0..<0
    /// The line at the top.
    private(set) var top = 0
    /// For the next scroll to a line: nothing's drawn from these.
    @ObservationIgnored var offset: CGFloat = 0
    @ObservationIgnored var height: CGFloat = 0

    /// Rows drawn past each end, ready before they're in view.
    private static let spare = 3

    /// Gives the slots whose line has gone out of view the ones coming in.
    func show(top: Int, count: Int) {
        let first = max(top - Self.spare, 0)
        let needed = count + Self.spare * 2
        // The views there are stay, more or fewer of them.
        if slots.count > needed { slots.removeLast(slots.count - needed) }
        if slots.count < needed { slots += (slots.count..<needed).map { Slot(line: first + $0) } }
        for (index, slot) in slots.enumerated() {
            let line = first + (index - first % needed + needed) % needed
            if slot.line != line { slot.line = line }
        }
        if self.top != top { self.top = top }
        let drawn = first..<(first + needed)
        if self.drawn != drawn { self.drawn = drawn }
    }
}

/// The line a slot has now.
private struct SlotLine<Row, Content: View>: View {
    let slot: Slot
    let lines: [RowLine<Row>]
    let content: (Row) -> Content

    var body: some View {
        LineView(index: slot.line, lines: lines, content: content)
    }
}

/// A line, in its place in the list.
private struct LineView<Row, Content: View>: View {
    let index: Int
    let lines: [RowLine<Row>]
    let content: (Row) -> Content

    var body: some View {
        Group {
            if index < lines.count {
                switch lines[index] {
                case let .heading(title): ListHeading(title: title)
                case let .row(row): content(row)
                }
            }
        }
        .frame(height: GoKeys.row)
        .offset(y: CGFloat(index) * GoKeys.row)
        // Read in the list's order, whichever view it's drawn with.
        .accessibilitySortPriority(-Double(index))
    }
}

/// The heading of the rows at the top, over them: held there until the next
/// heading pushes it up.
private struct PinnedHeading<Row>: View {
    let place: Place
    let lines: [RowLine<Row>]

    var body: some View {
        if let index = lines.prefix(place.top + 1).lastIndex(where: \.isHeading), case let .heading(title) = lines[index] {
            let next = lines[(index + 1)...].firstIndex(where: \.isHeading) ?? lines.count
            HeldHeading(title: title, room: CGFloat(next - index - 1) * GoKeys.row)
                .equatable()
                .offset(y: CGFloat(index) * GoKeys.row)
                // Read in its own place in the list while that's drawn, and
                // here once it's scrolled away.
                .accessibilityHidden(place.drawn.contains(index))
                .accessibilitySortPriority(-Double(index))
        }
    }
}

private struct HeldHeading: View, Equatable {
    let title: String
    /// How far down it can go before the next heading.
    let room: CGFloat

    var body: some View {
        let room = room
        ListHeading(title: title)
            .frame(height: GoKeys.row)
            .visualEffect { view, proxy in
                view.offset(y: min(max(-proxy.frame(in: .scrollView).minY, 0), room))
            }
    }
}
