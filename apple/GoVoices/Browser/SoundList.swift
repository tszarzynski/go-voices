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

    var body: some View {
        if let presets = view.presets {
            PresetList(
                presets: presets,
                empty: view.empty,
                keyboard: KeyAxis(first: view.layout.first, last: view.layout.last),
                send: send
            )
        } else {
            PatchList(sections: view.sections, empty: view.empty, current: view.current?.id, send: send)
                .equatable()
        }
    }
}

/// A heading in the list (a category, a presets' group): small dim
/// capitals, a little apart from the rows above: markers, the rows carry
/// the list. A row high, as the rows are.
struct ListHeading: View {
    let title: String

    var body: some View {
        Text(caps: title)
            .goKeys(.label, color: GoKeys.dim)
            .frame(maxWidth: .infinity, alignment: .bottomLeading)
            .frame(height: GoKeys.row)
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
    let send: (Event) -> Void

    /// The preset of the person's being renamed, and its new name.
    @State private var renaming: UInt32?
    @State private var name = ""

    var body: some View {
        Scroller {
            LazyVStack(spacing: 0) {
                if let empty { EmptyMessage(text: empty) }
                ForEach(presets, id: \.id) { preset in
                    // In All Presets, each group under its name.
                    if !preset.heading.isEmpty {
                        ListHeading(title: preset.heading)
                    }
                    row(preset)
                }
            }
        }
        .renamePresetAlert(renaming: $renaming, name: $name, send: send)
    }

    private func row(_ preset: PresetView) -> some View {
        Button { send(.recallPreset(preset.id)) } label: {
            // One line, a row high, as the sounds.
            HStack(spacing: GoKeys.gap) {
                MiniZones(zones: preset.zones, keyboard: keyboard)
                    .frame(width: GoKeys.s(56), height: GoKeys.row - GoKeys.s(12))
                    .clipShape(RoundedRectangle(cornerRadius: GoKeys.radius / 2))
                Text(preset.name)
                    .goKeys(.row, color: preset.current ? GoKeys.selectedText : GoKeys.text)
                    .fontWeight(preset.current ? .semibold : .regular)
                    .lineLimit(1)
                if preset.draft {
                    DraftMark()
                }
                if preset.edited {
                    EditedMark()
                }
                Spacer(minLength: GoKeys.gap)
                Text(preset.detail)
                    .goKeys(.detail, color: GoKeys.dim)
                    .lineLimit(1)
                    .layoutPriority(-1)
            }
            .frame(height: GoKeys.row)
            .padding(.leading, GoKeys.page)
            .padding(.trailing, PatchRow.scrollBarInset)
            .selectedRim(preset.current)
            .background(GoKeys.panel)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(preset.current ? .isSelected : [])
        // Rename — what it holds — Delete; one of the app's is never
        // changed, only reverted (D-76).
        .contextMenu {
            if let mine = preset.id.mine {
                Button(Wording.Item.rename) {
                    name = preset.name
                    renaming = mine
                }
                Divider()
                Button(Wording.Presets.updateWithWhatsPlaying) { send(.updatePreset(preset.id)) }
            }
            if preset.current && preset.edited {
                Button(Wording.Presets.revertToSaved) { send(.revert) }
            }
            if preset.id.mine != nil {
                Divider()
                Button(Wording.Item.delete, role: .destructive) { send(.deletePreset(preset.id)) }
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
    let send: (Event) -> Void

    static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.sections == rhs.sections && lhs.empty == rhs.empty && lhs.current == rhs.current
    }

    // A lazy stack in a scroll view, like the tree, rather than a `List`:
    // on the Mac a List is a table view, which warned of reentrant layout
    // and crashed while the window was being resized.
    var body: some View {
        ScrollViewReader { proxy in
            Scroller {
                // Each category's heading stays at the top while its sounds
                // scroll under it.
                LazyVStack(spacing: 0, pinnedViews: [.sectionHeaders]) {
                    if let empty { EmptyMessage(text: empty) }
                    // A category can come in several runs, so a title can
                    // repeat: each run by its title and first sound.
                    ForEach(sections, id: \.key) { section in
                        SwiftUI.Section {
                            ForEach(section.rows, id: \.id) { row in
                                PatchRow(row: row, current: row.id == current, send: send)
                                    .id(row.id)
                            }
                        } header: {
                            // Small dim capitals, a little apart from the
                            // sounds above: markers, the sounds carry the
                            // list. Each the same height, as the rows are.
                            if !section.title.isEmpty {
                                ListHeading(title: section.title)
                            }
                        }
                    }
                }
            }
            .onChange(of: current) { old, id in
                guard let id else { return }
                let ease = Animation.easeOut(duration: 0.35)
                let ids = sections.flatMap(\.rows).map(\.id)
                guard let to = ids.firstIndex(of: id) else { return }
                // Every row is the same height, so one scroll lands true.
                if let from = old.flatMap({ ids.firstIndex(of: $0) }), abs(to - from) <= 8 {
                    // Nearby (a step, a click): only as far as shows it and
                    // the row past it, so it's clear of the pinned heading
                    // going up; eased.
                    let past = ids[min(max(to + (to < from ? -1 : 1), 0), ids.count - 1)]
                    withAnimation(ease) { proxy.scrollTo(past) }
                } else {
                    // Far off, or not listed before: straight to a few rows
                    // short of it, then eased the rest of the way, to the
                    // middle.
                    let from = old.flatMap { ids.firstIndex(of: $0) } ?? 0
                    let short = ids[min(max(to + (to > from ? -3 : 3), 0), ids.count - 1)]
                    proxy.scrollTo(short, anchor: .center)
                    DispatchQueue.main.async {
                        withAnimation(ease) { proxy.scrollTo(id, anchor: .center) }
                    }
                }
            }
        }
    }
}

extension SectionView {
    /// Which run of the list it is: by its first sound, which is in no
    /// other run (a category can come in several), never by its title.
    var key: String { "\(rows.first?.id ?? 0)" }
}

/// One sound on one line: tap to send it, star to keep it; its menu starts
/// a new preset with it. The current one is filled lighter.
struct PatchRow: View {
    let row: RowView
    let current: Bool
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Button { send(.select(row.id)) } label: {
                HStack(spacing: GoKeys.gap) {
                    Text(row.name)
                        .goKeys(.row, color: current ? GoKeys.selectedText : GoKeys.text)
                        .fontWeight(current ? .semibold : .regular)
                        .lineLimit(1)
                        // The name first: the tags get what's left.
                        .layoutPriority(1)
                    Spacer(minLength: GoKeys.gap)
                    if !row.tags.isEmpty {
                        // All of them, or the first, or none: never cut short.
                        ViewThatFits(in: .horizontal) {
                            Text(row.tags).goKeys(.detail, color: GoKeys.dim).fixedSize()
                            Text(firstTag).goKeys(.detail, color: GoKeys.dim).fixedSize()
                            Color.clear.frame(width: 0, height: 0)
                        }
                    }
                    if !row.category.isEmpty {
                        Text(row.category).goKeys(.detail, color: GoKeys.dim).lineLimit(1)
                    }
                    Text(row.address).goKeys(.readout, color: GoKeys.dim)
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(current ? .isSelected : [])
            StarButton(on: row.favourite, color: star, target: GoKeys.s(28)) { send(.toggleFavourite(row.id)) }
        }
        .frame(height: GoKeys.row)
        // The trailing inset keeps the star clear of the scroll bar.
        .padding(.leading, GoKeys.page)
        .padding(.trailing, Self.scrollBarInset)
        // The current sound is filled lighter, as the selected place in the tree.
        .selectedRim(current)
        .background(GoKeys.panel)
        // Right-click, or long-press: a clean slate with this sound.
        .contextMenu {
            Button(Wording.Item.moreLikeThis) { send(.open(.like(row.id))) }
            Button(Wording.Presets.newWithThisSound) { send(.newPreset(row.id)) }
        }
    }

    /// The first of its tags, where all won't fit.
    private var firstTag: String {
        row.tags.components(separatedBy: " · ").first ?? row.tags
    }

    /// Room on the right for an overlay scroll bar.
    static var scrollBarInset: CGFloat { GoKeys.s(16) }

    /// The star: amber when starred.
    private var star: Color {
        switch (row.favourite, current) {
        case (true, _): GoKeys.amber
        case (false, true): GoKeys.dim
        case (false, false): GoKeys.faint
        }
    }
}
