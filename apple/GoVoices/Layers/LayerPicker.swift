import App
import SwiftUI

/// A layer's pad in the picker: its number and wave across the top, the
/// whole width for the wave's name; beneath, a light that switches it on or
/// off and headphones to play it alone. Its keys are in Mix. Silver, lit when picked, as the part
/// lanes. Click it to show the layer; its menu copies, pastes and resets
/// it.
struct LayerTab: View {
    let card: LayerCardView
    /// The layer copied, to paste onto this one.
    let paste: PasteView?
    let send: (Event) -> Void

    /// Lit when it's the layer shown; with every layer at once, only All
    /// is.
    private var pad: Pad { Pad.picked(card.chosen) }
    /// Not heard (off, or another layer soloed): faded, as a muted or
    /// unsoloed part lane.
    private var fade: Double { card.heard ? 1 : GoKeys.off }
    /// On, or soloed: a solo plays it even switched off, until it ends.
    private var lit: Bool { card.on || card.soloed }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            name.opacity(fade)
            HStack(spacing: GoKeys.tight) {
                power
                solo.opacity(fade)
            }
        }
        // Not heard, faded as a muted lane; all but its switch, to switch
        // it on.
        .blockSurface(pad, fade: fade)
        // The core leaves All for the layer picked.
        .onTapGesture { send(.selectLayer(card.layer)) }
        .help(Wording.Layers.cardTip(card.label))
        .contextMenu { menu }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(card.chosen ? [.isButton, .isSelected] : .isButton)
        .accessibilityValue(card.on ? "\(card.wave), \(card.detail)" : Wording.off)
        // Activating it picks it, as a click does.
        .accessibilityAction { send(.selectLayer(card.layer)) }
        .accessibilityAction(named: Wording.Layers.switchAction(card.on)) { send(.toggleLayer(card.layer)) }
    }

    /// As a part lane: its number, then its wave.
    private var name: some View {
        HStack(alignment: .firstTextBaseline, spacing: GoKeys.tight) {
            Text(Wording.number(Int(card.layer))).goKeys(.readout, color: pad.dim)
            Text(lit ? card.wave : Wording.off)
                .font(BlockType.summary)
                .foregroundStyle(pad.text)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
        }
    }

    private var power: some View {
        Button { send(.toggleLayer(card.layer)) } label: { Image(systemName: Symbol.power) }
            .buttonStyle(IconButtonStyle(pad: pad, on: lit))
            .help(powerHelp)
            .accessibilityLabel(Wording.Layers.on(card.label))
            .accessibilityAddTraits(card.on ? .isSelected : [])
    }

    private var solo: some View {
        Button {
            send(.soloLayer(card.soloed ? nil : card.layer))
        } label: { Image(systemName: Symbol.solo) }
            .buttonStyle(IconButtonStyle(pad: pad, on: card.soloed))
            .help(soloHelp)
            .accessibilityLabel(Wording.Layers.soloLabel(card.label, soloed: card.soloed))
    }

    @ViewBuilder
    private var menu: some View {
        MenuToggle(Wording.Item.on, on: card.on) { send(.toggleLayer(card.layer)) }
        Divider()
        Button(Wording.Layers.copy(card.label)) { send(.copyLayer(card.layer)) }
        Button(paste.map { "\(Wording.Item.paste) \($0.label)" } ?? Wording.Item.paste) { send(.pasteLayer(card.layer)) }
            .disabled(paste == nil)
        Divider()
        Button(Wording.Item.reset) { send(.resetLayer(card.layer)) }
            .disabled(!card.edited)
    }

    private var powerHelp: String { Wording.Layers.powerTip(card.label, on: card.on, soloed: card.soloed) }

    private var soloHelp: String { Wording.Layers.soloTip(card.label, soloed: card.soloed) }
}

/// The picker's last pad: every playing layer at once, a knob moving each
/// by the same amount.
struct AllTab: View {
    let on: Bool
    let send: (Event) -> Void

    var body: some View {
        let pad = Pad.picked(on)
        Button { send(.editAllLayers(!on)) } label: {
            // As a layer's pad: the name where the wave is, a line beneath.
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                Text(Wording.Layers.all).font(BlockType.summary).foregroundStyle(pad.text)
                    .lineLimit(1)
                Text(Wording.Layers.everyLayer).goKeys(.readout, color: pad.dim)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
            // As tall as the layers' pads beside it.
            .blockSurface(pad)
        }
        .buttonStyle(.plain)
        .help(Wording.Layers.allTip(on))
        .accessibilityLabel(Wording.Layers.allLayers)
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
