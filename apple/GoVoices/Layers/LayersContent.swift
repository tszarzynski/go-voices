import App
import SwiftUI

/// A sound's layers, in the Layers Editor (or the Layers tab where there's
/// no window): a diagram of how the sound flows, from its layers (pick
/// one, or every playing layer at once) through pitch, filter and amp, with
/// what moves it beneath; and the settings of the part picked in the
/// diagram, one part at a time, in cards by what they do.
struct LayersContent: View {
    /// Read: its status is shown in its place (`SoundStatus`).
    let layers: LayersView
    /// The octaves marked on the keys.
    let ticks: [NoteTick]
    /// A window's: the diagram on a full-width stage under the header,
    /// the settings padded below. Otherwise (the Edit panel's tab), the
    /// stage is a well in the padded panel.
    var fullWidth = false
    let send: (Event) -> Void

    private var keyboard: KeyAxis { KeyAxis(first: layers.first, last: layers.last) }

    var body: some View {
        // The settings as far below the diagram as its sections are
        // apart.
        VStack(alignment: .leading, spacing: fullWidth ? 0 : FlowGrid.gap) {
            FlowDiagram(layers: layers, send: send)
                .stage(inset: !fullWidth)
            // The part shown: the lit block above names it.
            VStack(alignment: .leading, spacing: GoKeys.page) {
                if !layers.note.isEmpty {
                    Text(layers.note).goKeys(.detail, color: GoKeys.dim)
                }
                if let wave = layers.wave {
                    WaveRow(wave: wave, send: send)
                }
                // The mix: every layer's keys and velocities at a
                // glance, as Roland's Tone Mix Table lays them out.
                if layers.section == .mix {
                    Card(title: "Layers' ranges", minHeight: GoKeys.settingsHeight) {
                        LayerRanges(cards: layers.cards, keyboard: keyboard, ticks: ticks,
                                    velocityLayers: layers.velocityLayers, pairs: layers.pairs, part: layers.part, send: send)
                            .padding(GoKeys.page)
                    }
                }
                if layers.section == .modulation {
                    ModulationCard(groups: layers.groups, follows: layers.follows, send: send)
                } else {
                    ControlGrid(groups: layers.groups, send: send)
                }
                // The sound's other routes, each its own card, and a
                // new one while a route is free.
                if layers.section == .modulation {
                    ForEach(layers.routes, id: \.route) { route in
                        RouteCard(route: route, send: send)
                    }
                    if layers.routeFree {
                        Button("Add Route") { send(.addRoute) }
                            .help(tip("Another route of the sound's own: velocity, key position, an LFO, an envelope or a pedal moving what you choose.", "\(Wording.tap) to add one."))
                    }
                }
            }
            // Tied to the lit block.
            .settingsRule()
            .padding(fullWidth ? GoKeys.page : 0)
        }
    }
}
