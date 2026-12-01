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

    @AppStorage(Look.key) private var look = Look.red

    private var keyboard: KeyAxis { KeyAxis(first: layers.first, last: layers.last) }

    var body: some View {
        if let status = layers.status {
            EmptyMessage(text: status.message)
        } else {
            VStack(alignment: .leading, spacing: GoKeys.page) {
                FlowDiagram(layers: layers, send: send)
                // The part shown: the lit block above names it.
                VStack(alignment: .leading, spacing: GoKeys.page) {
                    if !layers.note.isEmpty {
                        Text(layers.note).goKeys(.detail, color: GoKeys.dim)
                    }
                    if let wave = layers.wave {
                        WaveRow(wave: wave, send: send)
                    }
                    ControlGrid(groups: layers.groups, keyboard: keyboard, ticks: ticks, send: send)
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
                // Tied to the lit block: a dotted line of its colour down
                // the settings' edge, as the diagram's lines.
                .padding(.leading, GoKeys.page)
                .overlay(alignment: .leading) {
                    GeometryReader { proxy in
                        Path { path in
                            path.move(to: CGPoint(x: Dotted.width, y: Dotted.width))
                            path.addLine(to: CGPoint(x: Dotted.width, y: proxy.size.height))
                        }
                        .stroke(look.lit.base, style: Dotted.style)
                    }
                    .frame(width: 2 * Dotted.width)
                    .accessibilityHidden(true)
                }
            }
        }
    }
}
