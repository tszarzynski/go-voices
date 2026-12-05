import App
import SwiftUI

/// The Layers tab for a drum kit: a pad for each key with a drum, the one
/// shown lit (or picked by hitting it on the keyboard), and beneath, that
/// key's settings in cards: its sound, amp, filter, pitch envelope, how
/// hits behave, its sends and each wave that plays.
struct KitContent: View {
    let kit: KitView
    let send: (Event) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: FlowGrid.gap) {
            KeyPads(pads: kit.pads, whole: kit.whole, send: send)
            VStack(alignment: .leading, spacing: GoKeys.page) {
                Text(kit.title).goKeys(.heading)
                ControlGrid(groups: kit.groups, send: send)
            }
            .settingsRule()
        }
    }
}

/// The kit's keys with a drum, as pads in rows: each its note and drum,
/// silver, lit when shown. Click one to show it; right-click to put it
/// back as the kit had it.
private struct KeyPads: View {
    let pads: [KeyPadView]
    /// The whole kit is back: else more pads are still coming.
    let whole: Bool
    let send: (Event) -> Void

    private var columns: [GridItem] {
        [GridItem(.adaptive(minimum: GoKeys.s(104)), spacing: GoKeys.tight)]
    }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            LazyVGrid(columns: columns, alignment: .leading, spacing: GoKeys.tight) {
                ForEach(pads, id: \.key) { pad in
                    KeyPad(pad: pad, send: send)
                }
            }
            if !whole {
                Text("Reading the rest of the kit…").goKeys(.detail, color: GoKeys.dim)
            }
        }
    }
}

private struct KeyPad: View {
    let pad: KeyPadView
    let send: (Event) -> Void

    private var finish: Pad { Pad.picked(pad.selected) }

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(pad.edited ? "\(pad.note) · edited" : pad.note).goKeys(.readout, color: finish.dim)
            Text(pad.name)
                .goKeys(.row, color: finish.text)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
        }
        .padding(GoKeys.gap)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(finish.base, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .contentShape(Rectangle())
        .onTapGesture { send(.selectKey(pad.key)) }
        .help(tip("\(pad.note): \(pad.name).", "Click to show it below, or hit it on the keyboard. Right-click to reset it."))
        .contextMenu {
            Button("Reset \(pad.note)") { send(.resetKey(pad.key)) }
                .disabled(!pad.edited)
        }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(pad.selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { send(.selectKey(pad.key)) }
    }
}
