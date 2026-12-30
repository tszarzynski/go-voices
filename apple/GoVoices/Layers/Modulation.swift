import App
import SwiftUI

/// One of the sound's other routes, to edit: what drives it, then a
/// column for each of its four targets (what it moves, how far), and a row
/// for each layer: Off, On or Reverse. Laid out as the red pad's card.
struct RouteCard: View {
    let route: RouteView
    let send: (Event) -> Void

    var body: some View {
        Card(title: route.title, minHeight: GoKeys.settingsHeight, padded: true) {
            VStack(alignment: .leading, spacing: GoKeys.page) {
                HStack(spacing: GoKeys.page) {
                    CellLabel(text: Wording.Layers.from)
                        .frame(width: ModulationCard.labels, alignment: .leading)
                    ChoiceCell(control: route.source, labelled: false) { send(route.source.set($0)) }
                        .frame(maxWidth: GoKeys.s(220))
                    Spacer()
                    Button(Wording.Item.remove, role: .destructive) { send(.removeRoute(route.route)) }
                        .buttonStyle(PadButtonStyle())
                        .help(Wording.Layers.removeRouteTip)
                }
                TargetTable(targets: route.targets, send: send)
                if !route.note.isEmpty {
                    Note(route.note)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .contextMenu {
            Button(Wording.Item.remove, role: .destructive) { send(.removeRoute(route.route)) }
        }
    }
}

/// What the red pad moves, as a table across the card: a column for each
/// of its four targets, `Target` and `Amount` named once at the left; then
/// the layers that follow it, by name and wave, as pads to switch. Its note
/// under them. (In small views: a compiler can't type-check it as one.)
struct ModulationCard: View {
    let groups: [GroupView]
    let follows: [FollowView]
    let send: (Event) -> Void

    static var labels: CGFloat { GoKeys.s(80) }

    var body: some View {
        ForEach(groups, id: \.key) { group in
            Card(title: group.title, minHeight: GoKeys.settingsHeight, padded: true) {
                VStack(alignment: .leading, spacing: GoKeys.page) {
                    if !group.controls.isEmpty {
                        TargetTable(pairs: group.controls, send: send)
                    }
                    if !follows.isEmpty {
                        FollowingRow(follows: follows, send: send)
                    }
                    if !group.note.isEmpty {
                        Note(group.note)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
    }
}

/// Targets in a table, a column each: their number, a row of targets,
/// a row of amounts, then (a route's) a row for each layer, whether it
/// follows. The red pad's and a route's alike.
private struct TargetTable: View {
    struct Column: Identifiable {
        let id: Int
        let target: ControlView
        let amount: ControlView
        var layers: [ControlView] = []
    }

    let columns: [Column]
    let send: (Event) -> Void

    /// The red pad's: Target 1, Amount 1, Target 2 … in pairs.
    init(pairs controls: [ControlView], send: @escaping (Event) -> Void) {
        columns = stride(from: 0, to: controls.count - 1, by: 2).map {
            Column(id: $0 / 2 + 1, target: controls[$0], amount: controls[$0 + 1])
        }
        self.send = send
    }

    /// A route's, each with its layers.
    init(targets: [RouteTargetView], send: @escaping (Event) -> Void) {
        columns = targets.enumerated().map {
            Column(id: $0.offset + 1, target: $0.element.target, amount: $0.element.amount, layers: $0.element.layers)
        }
        self.send = send
    }

    var body: some View {
        Grid(alignment: .leading, horizontalSpacing: GoKeys.page, verticalSpacing: GoKeys.gap) {
            GridRow {
                Color.clear.frame(width: ModulationCard.labels, height: 1)
                ForEach(columns) { column in
                    Text("\(column.id)").goKeys(.readout, color: GoKeys.dim)
                        .frame(maxWidth: .infinity)
                }
            }
            GridRow {
                CellLabel(text: Wording.Layers.target)
                ForEach(columns) { column in
                    ChoiceCell(control: column.target, labelled: false) { send(column.target.set($0)) }
                        .inactive(!column.target.active)
                }
            }
            GridRow {
                CellLabel(text: Wording.Layers.amount)
                ForEach(columns) { column in
                    Knob(control: column.amount, labelled: false) { send(column.amount.set($0)) } reset: { send(column.amount.reset) }
                        .inactive(!column.amount.active)
                }
            }
            ForEach(0..<(columns.first?.layers.count ?? 0), id: \.self) { layer in
                GridRow {
                    CellLabel(text: Wording.Layers.layer(layer))
                    ForEach(columns) { column in
                        // Off, On or Reverse: a choice, not one pad that
                        // steps through them.
                        let control = column.layers[layer]
                        ChoiceCell(control: control, labelled: false) { send(control.set($0)) }
                            .inactive(!control.active)
                    }
                }
            }
        }
    }
}

/// The layers that follow the red pad, by name and wave: a pad each to
/// switch, faded while the layer's off.
private struct FollowingRow: View {
    let follows: [FollowView]
    let send: (Event) -> Void

    var body: some View {
        HStack(spacing: GoKeys.page) {
            CellLabel(text: Wording.Layers.following)
                .frame(width: ModulationCard.labels, alignment: .leading)
            ForEach(follows, id: \.layer) { follow in
                pad(follow)
            }
        }
    }

    private func pad(_ follow: FollowView) -> some View {
        let name = follow.plays ? follow.wave : Wording.Layers.notPlaying
        let what = Wording.Layers.followWhat(follow.label, wave: follow.wave)
        let help = Wording.Layers.followTip(what, on: follow.on)
        return Button {
            send(.toggleFollowsModulation(follow.layer))
        } label: {
            Text(Wording.Layers.follow(follow.layer, name))
                .lineLimit(1)
                .minimumScaleFactor(0.8)
                .frame(maxWidth: .infinity)
        }
        .buttonStyle(PadButtonStyle(on: follow.on, choice: true))
        .inactive(!follow.plays)
        .help(help)
        .accessibilityLabel(follow.label)
        .accessibilityValue(Wording.Layers.follows(follow.on))
    }
}
