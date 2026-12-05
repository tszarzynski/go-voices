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
            VStack(alignment: .leading, spacing: GoKeys.section) {
                Text(kit.title).goKeys(.heading)
                ForEach(kit.waves, id: \.wave) { wave in
                    KeyWave(wave: wave, send: send)
                }
                ControlGrid(groups: kit.groups, send: send)
            }
            .settingsRule()
        }
    }
}

/// A wave of the key shown: which it is, stepped or chosen from the list,
/// beside its level, tune and pan. Faded while it's off.
private struct KeyWave: View {
    let wave: KeyWaveView
    let send: (Event) -> Void

    private var title: String {
        wave.edited ? "\(wave.title) · edited" : wave.title
    }

    private var row: some View {
        WaveRow(
            wave: WaveView(name: wave.name, detail: wave.detail),
            title: title,
            step: { [wave] forward in .stepKeyWave(wave: wave.wave, forward: forward) },
            choose: .chooseKeyWave(wave.wave),
            fills: true,
            send: send
        )
        .inactive(!wave.on)
        .contextMenu {
            Button("Reset \(wave.title)'s Wave") {
                send(.resetKeyControl(wave: wave.wave, control: .wave))
            }
            .disabled(!wave.edited)
        }
    }

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(alignment: .top, spacing: GoKeys.page) {
                row
                ControlGrid(groups: [wave.group], send: send)
            }
            .fixedSize(horizontal: false, vertical: true)
            VStack(alignment: .leading, spacing: GoKeys.section) {
                row
                ControlGrid(groups: [wave.group], send: send)
            }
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
