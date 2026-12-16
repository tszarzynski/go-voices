import App
import SwiftUI

/// All sounds, Favourites and Recent; the presets, all and by group;
/// then each bank, which opens to show
/// its categories, then the tags. Tapping a place lists it; `opened`
/// follows.
struct PlaceTree: View {
    let view: ViewModel
    let send: (Event) -> Void
    let opened: () -> Void

    /// Banks shown open.
    @State private var expanded: Set<Place> = []

    var body: some View {
        Scroller {
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(view.places, id: \.place) { place in
                    TreeRow(place: place, icon: place.place.icon) { open(place) }
                }
                // All of them, then each group: Yours, Sound Presets,
                // Backing Tracks, Demo Songs, Drafts (a build from source).
                heading(Wording.Tree.presets)
                ForEach(view.presetGroups, id: \.place) { group in
                    TreeRow(place: group, icon: group.place.icon) { open(group) }
                }
                heading(Wording.Tree.banks)
                ForEach(view.banks, id: \.bank.place) { node in
                    let bank = node.bank.place
                    let isOpen = expanded.contains(bank)
                    TreeRow(place: node.bank, disclosure: isOpen) {
                        open(node.bank)
                        expanded.insert(bank)
                    } toggle: {
                        if isOpen { expanded.remove(bank) } else { expanded.insert(bank) }
                    }
                    if isOpen {
                        ForEach(node.categories, id: \.place) { category in
                            TreeRow(place: category, depth: 1) { open(category) }
                        }
                    }
                }
                // What sounds are built from: machines, then kinds of wave.
                heading(Wording.Tree.tags)
                ForEach(view.tags, id: \.place) { tag in
                    TreeRow(place: tag, icon: Symbol.tag) { open(tag) }
                }
            }
            .padding(.vertical, GoKeys.page)
        }
        // The bank holding what the list shows stays open.
        .onChange(of: view.banks.map(\.holdsSelection), initial: true) {
            for node in view.banks where node.holdsSelection {
                expanded.insert(node.bank.place)
            }
        }
    }

    /// As the list's category headings: small dim capitals, low in a row's
    /// height, close to what they head.
    private func heading(_ title: String) -> some View {
        Text(caps: title)
            .goKeys(.label, color: GoKeys.dim)
            .frame(height: GoKeys.row, alignment: .bottom)
            .padding(.horizontal, GoKeys.page)
            .accessibilityAddTraits(.isHeader)
    }

    private func open(_ place: PlaceView) {
        send(.open(place.place))
        opened()
    }
}

/// One row of the tree: a disclosure arrow for a bank, or an icon; the
/// name; the count. The place the list shows is filled lighter.
struct TreeRow: View {
    let place: PlaceView
    var icon: String?
    /// For a bank: whether it's open.
    var disclosure: Bool?
    var depth = 0
    let action: () -> Void
    var toggle: (() -> Void)?

    /// A category's indent: its name lines up with its bank's, past the
    /// disclosure arrow.
    private static var indent: CGFloat { GoKeys.s(22) }

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            if let disclosure {
                Button { toggle?() } label: {
                    Image(systemName: Symbol.forward)
                        .icon(.mark)
                        .rotationEffect(.degrees(disclosure ? 90 : 0))
                        .frame(width: GoKeys.s(16), height: GoKeys.target)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .foregroundStyle(GoKeys.dim)
                .accessibilityLabel(disclosure ? "Close \(place.label)" : "Open \(place.label)")
            } else if let icon {
                Image(systemName: icon)
                    .icon(.inline)
                    .frame(width: GoKeys.s(16))
                    .foregroundStyle(place.selected ? GoKeys.selectedText : GoKeys.dim)
            }
            Button(action: action) {
                HStack {
                    Text(place.label)
                        .goKeys(.row, color: place.selected ? GoKeys.selectedText : GoKeys.text)
                        .lineLimit(1)
                    Spacer(minLength: GoKeys.gap)
                    Text(place.count).goKeys(.readout, color: GoKeys.dim)
                }
                .frame(height: GoKeys.row)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityAddTraits(place.selected ? .isSelected : [])
        }
        .padding(.leading, GoKeys.page + CGFloat(depth) * Self.indent)
        .padding(.trailing, PatchRow.scrollBarInset) // clear of the scroll bar
        .selectedRim(place.selected)
    }
}

extension Place {
    /// The tree's icon for the top places.
    var icon: String? {
        switch self {
        case .all: "music.note.list"
        case .favourites: "star"
        case .recent: "clock"
        case .presets: Symbol.presets
        case .group(.yours): Symbol.yourPresets
        case .group(.sounds): Symbol.soundPresets
        case .group(.backing): Symbol.backingTracks
        case .group(.demos): Symbol.demoSongs
        case .group(.drafts): Symbol.drafts
        case .bank, .category, .tag, .like: nil
        }
    }
}

/// Above the list: where it is and how many it holds; on a narrow screen,
/// a way back to the tree.
struct PlaceHeader: View {
    let view: ViewModel
    let back: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            Button(action: back) { Image(systemName: Symbol.back) }.buttonStyle(IconButtonStyle(on: true))
                .accessibilityLabel("Places")
            Text(caps: view.placeTitle).goKeys(.label).lineLimit(1)
            Spacer(minLength: GoKeys.gap)
        }
        .padding(.horizontal, GoKeys.page)
        .frame(minHeight: GoKeys.row)
    }
}
