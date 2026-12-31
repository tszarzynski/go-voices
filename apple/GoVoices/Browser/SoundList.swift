import App
import SwiftUI

/// The search field. Edit ▸ Search Sounds (⌘F) focuses it; Escape clears
/// it.
struct SearchField: View {
    let view: ViewModel
    var focused: FocusState<Bool>.Binding
    let send: (Event) -> Void

    var body: some View {
        SearchBox(
            text: Binding(get: { view.query }, set: { send(.search($0)) }),
            prompt: view.searchPrompt,
            focused: focused
        ) {
            // How many are listed: the header's count, now the list has none.
            Text(view.count).goKeys(.readout, color: GoKeys.dim).lineLimit(1).fixedSize()
        }
    }
}

// MARK: - List

/// The list: sounds, or in Presets, the presets.
struct ListColumn: View {
    let view: ViewModel
    let send: (Event) -> Void

    /// Too narrow for more than each row's name: the whole list at once,
    /// never row by row.
    @State private var narrow = false

    var body: some View {
        if let presets = view.presets {
            PresetList(
                presets: presets,
                empty: view.empty,
                keyboard: KeyAxis(first: view.layout.first, last: view.layout.last),
                narrow: narrow,
                send: send
            )
            .narrower(than: GoKeys.presetDetails, $narrow)
        } else {
            PatchList(sections: view.sections, empty: view.empty, current: view.current?.id, narrow: narrow, send: send)
                .equatable()
                .narrower(than: GoKeys.soundDetails, $narrow)
        }
    }
}

/// A heading in the list (a category, a presets' group): small dim
/// capitals, low in a row's height, close to what they head, as the
/// tree's: markers, the rows carry the list.
struct ListHeading: View {
    let title: String

    var body: some View {
        Text(caps: title)
            .goKeys(.label, color: GoKeys.dim)
            // Off the rows that scroll under it while it's held at the top.
            .padding(.bottom, GoKeys.tight)
            .frame(maxWidth: .infinity, minHeight: GoKeys.row, maxHeight: GoKeys.row, alignment: .bottomLeading)
            .padding(.horizontal, GoKeys.page)
            .background(GoKeys.panel)
            .accessibilityAddTraits(.isHeader)
    }
}

/// The presets: tap one to play it; its menu updates, renames or deletes it.
/// What's playing is filled lighter, as the current sound in the list.
struct PresetList: View {
    let presets: [PresetView]
    let empty: String?
    let keyboard: KeyAxis
    /// Whether there's room for its picture and name alone.
    let narrow: Bool
    let send: (Event) -> Void

    /// The preset of the person's being renamed, and its new name.
    @State private var renaming: Uuid?
    @State private var name = ""

    var body: some View {
        Group {
            if let empty {
                Scroller { EmptyMessage(text: empty) }
            } else {
                RowList(lines: lines, id: \.id, pinned: true) { row($0) }
            }
        }
        .renamePresetAlert(renaming: $renaming, name: $name, send: send)
    }

    /// In All Presets, each group under its name, which stays at the top
    /// while its presets scroll under it.
    private var lines: [RowLine<PresetView>] {
        presets.flatMap { preset in
            (preset.heading.isEmpty ? [] : [.heading(preset.heading)]) + [.row(preset)]
        }
    }

    private func row(_ preset: PresetView) -> some View {
        Button { send(.recallPreset(preset.id)) } label: {
            // One line, a row high, as the sounds.
            HStack(spacing: GoKeys.gap) {
                MiniZones(zones: preset.zones, keyboard: keyboard)
                    .frame(width: GoKeys.s(56), height: GoKeys.row - GoKeys.s(12))
                    .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius / 2))
                Text(preset.name)
                    .rowTitle(current: preset.current)
                    .lineLimit(1)
                if !narrow {
                    if preset.draft {
                        DraftMark()
                    }
                    if preset.edited {
                        EditedMark()
                    }
                }
                Spacer(minLength: 0)
                if !narrow {
                    Text(preset.detail)
                        .goKeys(.detail, color: GoKeys.dim)
                        .lineLimit(1)
                        .layoutPriority(-1)
                }
                // However narrow: what tells it from the others.
                if preset.loops {
                    Image(systemName: Symbol.looper)
                        .icon(.inline)
                        .foregroundStyle(GoKeys.dim)
                        .help(Wording.Presets.hasLoops)
                        .accessibilityLabel(Wording.Presets.hasLoops)
                }
            }
            .frame(height: GoKeys.row)
            .listRow(current: preset.current)
            .background(GoKeys.panel)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .selectedTrait(preset.current)
        // Rename — what it holds — Delete; one of the app's is never
        // changed, only reverted (D-76).
        .contextMenu {
            PresetActions(mine: preset.mine, revertible: preset.current && preset.edited, inRow: true, send: send) {
                name = preset.name
                renaming = $0
            }
        }
    }
}

/// The sounds listed. Drawn again only when what it shows changes, not on
/// every redraw of the screen (a knob turning, a lane dragged).
struct PatchList: View, @MainActor Equatable {
    let sections: [SectionView]
    let empty: String?
    /// The sound picked for the part selected.
    let current: UInt32?
    /// Whether there's room for the names and stars alone.
    let narrow: Bool
    let send: (Event) -> Void

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.sections == rhs.sections && lhs.empty == rhs.empty && lhs.current == rhs.current && lhs.narrow == rhs.narrow
    }

    // Not a `List`: on the Mac that's a table view, which warned of
    // reentrant layout and crashed while the window was being resized.
    var body: some View {
        if let empty {
            Scroller { EmptyMessage(text: empty) }
        } else {
            // Each category's heading stays at the top while its sounds
            // scroll under it.
            RowList(lines: lines, id: \.id, pinned: true, current: current) { row in
                PatchRow(row: row, current: row.id == current, narrow: narrow, send: send)
                    .equatable()
            }
        }
    }

    private var lines: [RowLine<RowView>] {
        sections.flatMap { section in
            (section.title.isEmpty ? [] : [.heading(section.title)]) + section.rows.map(RowLine.row)
        }
    }
}

/// One sound on one line: tap to send it, star to keep it; its menu starts
/// a new preset with it. The current one is filled lighter.
struct PatchRow: View, @MainActor Equatable {
    let row: RowView
    let current: Bool
    /// Whether to show its name and star alone.
    let narrow: Bool
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Button { send(.select(row.id)) } label: {
                HStack(spacing: GoKeys.gap) {
                    Text(row.name)
                        .rowTitle(current: current)
                        .lineLimit(1)
                        // The name first: the tags get what's left.
                        .layoutPriority(1)
                    Spacer(minLength: 0)
                    if !narrow { details }
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .selectedTrait(current)
            StarButton(on: row.favourite, color: star, target: GoKeys.s(28)) { send(.toggleFavourite(row.id)) }
        }
        .frame(height: GoKeys.row)
        // The trailing inset keeps the star clear of the scroll bar; the
        // current sound is filled lighter, as the selected place in the tree.
        .listRow(current: current)
        .background(GoKeys.panel)
        // Right-click, or long-press: a clean slate with this sound.
        .contextMenu {
            Button(Wording.Item.moreLikeThis) { send(.open(.like(row.id))) }
            Button(Wording.Presets.newWithThisSound) { send(.newPreset(row.id)) }
        }
    }

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.row == rhs.row && lhs.current == rhs.current && lhs.narrow == rhs.narrow
    }

    /// What's beside its name when there's room: its tags, its category (in
    /// a list not by category) and its number, whole on its one line.
    @ViewBuilder private var details: some View {
        if !row.tags.isEmpty {
            // All of them, or the first, or none: never cut short.
            ViewThatFits(in: .horizontal) {
                Text(row.tags).goKeys(.detail, color: GoKeys.dim).fixedSize()
                Text(row.firstTag).goKeys(.detail, color: GoKeys.dim).fixedSize()
                Color.clear.frame(width: 0, height: 0)
            }
        }
        if !row.category.isEmpty {
            Text(row.category).goKeys(.detail, color: GoKeys.dim).lineLimit(1)
        }
        Text(row.address).goKeys(.readout, color: GoKeys.dim).fixedSize()
    }

    /// The star: amber when starred.
    private var star: Color {
        switch (row.favourite, current) {
        case (true, _): GoKeys.amber
        case (false, true): GoKeys.dim
        case (false, false): GoKeys.faint
        }
    }
}
