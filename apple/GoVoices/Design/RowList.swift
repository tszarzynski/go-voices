import SwiftUI

/// A line of a `RowList`: a heading or a row, each a row high.
enum RowLine<Row> {
    case heading(String)
    case row(Row)
}

/// A long list of equal rows (the sounds, the presets). Only the rows in
/// view are drawn, and each view is reused for the row that comes into view
/// as its own leaves: a lazy stack builds every row anew, too slow for a
/// fast scroll, and guesses its length, so the scroll bar jumps.
struct RowList<Row, Content: View>: View {
    let lines: [RowLine<Row>]
    /// Whether a heading stays at the top while its rows scroll under it.
    var pinned = false
    /// The line to keep in view: scrolled to as it changes.
    var current: Int?
    @ViewBuilder let content: (Row) -> Content

    /// The lines in view.
    private struct Span: Equatable {
        var top = 0
        var count = 40
    }

    /// Where it's scrolled to, for the next scroll: nothing's drawn from
    /// it, so it redraws nothing.
    private final class Place {
        var offset: CGFloat = 0
        var height: CGFloat = 0
    }

    /// Rows drawn past each end, ready before they're in view.
    private static var spare: Int { 3 }

    @State private var span = Span()
    @State private var place = Place()
    @State private var position = ScrollPosition()

    private var height: CGFloat { GoKeys.row }

    var body: some View {
        let stuck = pinned ? heading(at: span.top) : nil
        Scroller {
            ZStack(alignment: .topLeading) {
                Color.clear.frame(height: CGFloat(lines.count) * height)
                let first = max(span.top - Self.spare, 0)
                let slots = span.count + Self.spare * 2
                ForEach(0..<slots, id: \.self) { slot in
                    // The line in view whose turn this view is.
                    let index = first + (slot - first % slots + slots) % slots
                    if index < lines.count, index != stuck {
                        line(index).at(index, height: height)
                    }
                }
                if let stuck {
                    // Held at the top until the next heading pushes it up.
                    let last = CGFloat((nextHeading(after: stuck) ?? lines.count) - stuck - 1) * height
                    line(stuck)
                        .visualEffect { view, proxy in
                            view.offset(y: min(max(-proxy.frame(in: .scrollView).minY, 0), last))
                        }
                        .at(stuck, height: height)
                        .zIndex(1)
                }
            }
            .accessibilityElement(children: .contain)
        }
        .scrollPosition($position)
        .onScrollGeometryChange(for: CGRect.self) { $0.visibleRect } action: { _, seen in
            place.offset = seen.minY
            place.height = seen.height
            let now = Span(top: max(Int(seen.minY / height), 0), count: Int(seen.height / height) + 2)
            if now != span { span = now }
        }
        .onChange(of: current) { old, line in
            if let line { show(line, from: old) }
        }
    }

    @ViewBuilder private func line(_ index: Int) -> some View {
        switch lines[index] {
        case let .heading(title): ListHeading(title: title)
        case let .row(row): content(row)
        }
    }

    /// The heading a line is under, if any.
    private func heading(at index: Int) -> Int? {
        lines.prefix(index + 1).lastIndex(where: \.isHeading)
    }

    private func nextHeading(after index: Int) -> Int? {
        lines[(index + 1)...].firstIndex(where: \.isHeading)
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

private extension RowLine {
    var isHeading: Bool {
        if case .heading = self { true } else { false }
    }
}

private extension View {
    /// Puts a line in its place in the list, read in that order by
    /// VoiceOver whichever view it's drawn with.
    func at(_ index: Int, height: CGFloat) -> some View {
        frame(height: height)
            .offset(y: CGFloat(index) * height)
            .accessibilitySortPriority(-Double(index))
    }
}
