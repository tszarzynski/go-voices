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
        VStack(alignment: .leading, spacing: 2) {
            name.opacity(fade)
            HStack(spacing: GoKeys.tight) {
                power
                solo.opacity(fade)
            }
        }
        .padding(GoKeys.gap)
        .frame(maxWidth: .infinity, minHeight: PickerType.height, alignment: .leading)
        // Not heard, faded as a muted lane; all but its switch, to switch
        // it on.
        .background(pad.base.opacity(fade), in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .contentShape(Rectangle())
        // The core leaves All for the layer picked.
        .onTapGesture { send(.selectLayer(card.layer)) }
        .help(tip(
            "\(card.label): its own wave, pitch, filter, amp, LFOs and keys.",
            "\(Wording.tap) to show it below. \(Wording.menuFirst) to copy, paste or reset it."
        ))
        .contextMenu { menu }
        .accessibilityElement(children: .contain)
        .accessibilityAddTraits(card.chosen ? [.isButton, .isSelected] : .isButton)
        .accessibilityValue(card.on ? "\(card.wave), \(card.detail)" : Wording.off)
        // Activating it picks it, as a click does.
        .accessibilityAction { send(.selectLayer(card.layer)) }
        .accessibilityAction(named: card.on ? "Switch off" : "Switch on") { send(.toggleLayer(card.layer)) }
    }

    /// As a part lane: its number, then its wave.
    private var name: some View {
        HStack(alignment: .firstTextBaseline, spacing: GoKeys.tight) {
            Text("[\(card.layer + 1)]").goKeys(.readout, color: pad.dim)
            Text(lit ? card.wave : Wording.off)
                .font(PickerType.wave)
                .foregroundStyle(pad.text)
                .lineLimit(1)
                .minimumScaleFactor(0.7)
        }
    }


    private var power: some View {
        Button { send(.toggleLayer(card.layer)) } label: { Image(systemName: Symbol.power) }
.buttonStyle(IconButtonStyle(pad: pad, on: lit))
        .help(powerHelp)
        .accessibilityLabel("\(card.label) on")
        .accessibilityAddTraits(card.on ? .isSelected : [])
    }

    private var solo: some View {
        Button {
            send(.soloLayer(card.soloed ? nil : card.layer))
        } label: { Image(systemName: Symbol.solo) }
.buttonStyle(IconButtonStyle(pad: pad, on: card.soloed))
        .help(soloHelp)
        .accessibilityLabel(card.soloed ? "Stop playing \(card.label) alone" : "Play \(card.label) alone")
    }

    @ViewBuilder
    private var menu: some View {
        MenuToggle(Wording.Item.on, on: card.on) { send(.toggleLayer(card.layer)) }
        Divider()
        Button("Copy \(card.label)") { send(.copyLayer(card.layer)) }
        Button(paste.map { "\(Wording.Item.paste) \($0.label)" } ?? Wording.Item.paste) { send(.pasteLayer(card.layer)) }
            .disabled(paste == nil)
        Divider()
        Button(Wording.Item.reset) { send(.resetLayer(card.layer)) }
            .disabled(!card.edited)
    }

    private var powerHelp: String {
        if card.soloed && !card.on {
            return tip("\(card.label) is off, but plays while soloed.", "\(Wording.tap) to switch it on.")
        }
        return card.on
            ? tip("\(card.label) is on: it sounds.", "\(Wording.tap) to switch it off.")
            : tip("\(card.label) is off: it's silent.", "\(Wording.tap) to switch it on.")
    }

    private var soloHelp: String {
        card.soloed
            ? tip("\(card.label) plays alone.", "\(Wording.tap) to play every layer again.")
            : tip("Solo: hear \(card.label) alone, without changing the sound.", "\(Wording.tap) to play it alone.")
    }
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
            VStack(alignment: .leading, spacing: 2) {
                Text("All").font(PickerType.wave).foregroundStyle(pad.text)
                    .lineLimit(1)
                Text("every layer").goKeys(.readout, color: pad.dim)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
            }
            .padding(GoKeys.gap)
            .frame(maxWidth: .infinity, minHeight: PickerType.height, alignment: .leading)
            .background(pad.base, in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(tip(
            "Every playing layer at once: a knob moves each by the same amount, a choice sets each alike; a setting that differs says varies.",
            on ? "\(Wording.tap) a layer to edit it alone." : "\(Wording.tap) to edit them all."
        ))
        .accessibilityLabel("All layers")
        .accessibilityAddTraits(on ? [.isButton, .isSelected] : .isButton)
    }
}
