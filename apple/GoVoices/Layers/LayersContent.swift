import App
import SwiftUI

/// The Layers tab: a diagram of how the sound flows, from its layers (pick
/// one, or every playing layer at once) through pitch, filter and amp, with
/// what moves it beneath; and the settings of the part picked in the
/// diagram, one part at a time, in cards by what they do.
struct LayersContent: View {
    let layers: LayersView
    /// The octaves marked on the keys.
    let ticks: [NoteTick]
    let send: (Event) -> Void

    private var keyboard: KeyAxis { KeyAxis(first: layers.first, last: layers.last) }

    var body: some View {
        if let status = layers.status {
            EmptyMessage(text: status.message)
        } else {
            // The settings as far below the diagram as its sections are
            // apart.
            VStack(alignment: .leading, spacing: FlowGrid.gap) {
                FlowDiagram(layers: layers, send: send)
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
                        Card(title: "Layers' ranges") {
                            LayerRanges(cards: layers.cards, keyboard: keyboard, ticks: ticks,
                                        velocityLayers: layers.velocityLayers, pairs: layers.pairs, send: send)
                                .padding(GoKeys.page)
                        }
                    }
                    ControlGrid(groups: layers.groups, send: send)
                    if !layers.follows.isEmpty {
                        Card(title: "Layers following") {
                            VStack(alignment: .leading, spacing: GoKeys.gap) {
                                ForEach(layers.follows, id: \.layer) { follow in
                                    FollowRow(follow: follow, send: send)
                                }
                            }
                            .padding(GoKeys.page)
                        }
                    }
                }
                // Tied to the lit block.
                .settingsRule()
            }
        }
    }
}
