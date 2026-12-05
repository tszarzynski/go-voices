import App
import SwiftUI

#if os(macOS)
/// The Kit window: the part being edited's drum kit, beside the main
/// window to keep open while you play. The core builds its view only while
/// it's open.
struct KitWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "kit"

    var body: some View {
        Group {
            if let window = view.kitWindow {
                KitWindowContent(window: window, waves: view.waves, send: send)
            } else {
                GoKeys.panel
            }
        }
        .frame(minWidth: 820, minHeight: 520)
        .onAppear { send(.showKitWindow(true)) }
        .onDisappear { send(.showKitWindow(false)) }
    }
}

private struct KitWindowContent: View {
    let window: KitWindowView
    /// The wave picker, while it chooses a key's wave.
    let waves: WavePickerView?
    let send: (Event) -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            if let kit = window.kit {
                KitEditor(kit: kit, send: send)
            } else {
                EmptyMessage(text: message)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .background(GoKeys.panel)
        .tint(GoKeys.accent)
        .sheet(isPresented: Binding(get: { waves?.kit ?? false }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }

    private var message: String {
        if let status = window.status { return status.message }
        return "\(window.title) isn't a drum kit. Pick a kit for this part to edit its drums here."
    }

    /// The part and kit, then Compare and Reset Kit, as the Edit panel's.
    private var header: some View {
        HStack(spacing: GoKeys.gap) {
            Text(window.title).goKeys(.title).lineLimit(1)
            Spacer(minLength: GoKeys.gap)
            Button("Compare") {}
                .buttonStyle(ComparePadStyle(on: window.comparing) { send(.compare($0)) })
                .help(tip("Compare: hear the kit as it was made.", "Hold to hear it without your changes; let go to hear them again."))
                .disabled(!window.compare)
                .inactive(!window.compare)
            Button("Reset Kit") { send(.resetKit) }
                .buttonStyle(EditPadStyle())
                .help(tip("Puts every key back as the kit had it.", "Click to reset them."))
                .disabled(!window.edited)
                .inactive(!window.edited)
        }
        .padding(GoKeys.page)
    }
}
#endif

/// A kit: its pads down the left, the key shown's waves and settings
/// beside them, each scrolling on its own.
struct KitEditor: View {
    let kit: KitView
    let send: (Event) -> Void

    var body: some View {
        HStack(alignment: .top, spacing: 0) {
            ScrollView {
                KeyPads(pads: kit.pads, whole: kit.whole, columns: 3, send: send)
                    .padding(GoKeys.page)
            }
            .frame(width: GoKeys.s(380))
            ScrollView {
                KeySettings(kit: kit, send: send)
                    .padding(GoKeys.page)
            }
            .frame(maxWidth: .infinity)
        }
    }
}

/// The key shown: its name and Reset, a line for each wave, then its own
/// settings in cards.
struct KeySettings: View {
    let kit: KitView
    let send: (Event) -> Void

    private var shown: KeyPadView? { kit.pads.first(where: \.selected) }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.section) {
            HStack {
                Text(kit.title).goKeys(.title)
                Spacer(minLength: GoKeys.gap)
                if let shown {
                    Button("Reset \(shown.note)") { send(.resetKey(shown.key)) }
                        .buttonStyle(EditPadStyle())
                        .help(tip("Puts this key back as the kit had it.", "Click to reset it."))
                        .disabled(!shown.edited)
                        .inactive(!shown.edited)
                }
            }
            if !kit.waves.isEmpty {
                Card(title: "Waves") {
                    VStack(alignment: .leading, spacing: GoKeys.page) {
                        ForEach(kit.waves, id: \.wave) { wave in
                            WaveLine(wave: wave, send: send)
                        }
                    }
                    .padding(GoKeys.page)
                }
            }
            ControlGrid(groups: kit.groups, send: send)
        }
    }
}

/// One of a key's waves in a line: on or off, the wave stepped or chosen,
/// then its level, tune and pan. Faded while it's off.
private struct WaveLine: View {
    let wave: KeyWaveView
    let send: (Event) -> Void

    /// Its switch, then its knobs.
    private var power: ControlView? { wave.group.controls.first }
    private var knobs: ArraySlice<ControlView> { wave.group.controls.dropFirst() }

    var body: some View {
        HStack(alignment: .center, spacing: GoKeys.page) {
            Text("\(wave.wave + 1)").goKeys(.readout, color: GoKeys.dim)
            if let power {
                ChoiceCell(control: power, labelled: false) { send(power.set($0)) }
                    .fixedSize()
            }
            HStack(spacing: GoKeys.gap) {
                ToggleGroup {
                    Button { send(.stepKeyWave(wave: wave.wave, forward: false)) } label: { Image(systemName: "chevron.left") }
                        .buttonStyle(EditPadStyle(icon: true))
                        .help(tip("The wave before, in the list.", "Click to use it."))
                        .accessibilityLabel("Previous wave")
                    Button { send(.stepKeyWave(wave: wave.wave, forward: true)) } label: { Image(systemName: "chevron.right") }
                        .buttonStyle(EditPadStyle(icon: true))
                        .help(tip("The next wave, in the list.", "Click to use it."))
                        .accessibilityLabel("Next wave")
                }
                .fixedSize()
                VStack(alignment: .leading, spacing: 0) {
                    Text(wave.edited ? "\(wave.name) · edited" : wave.name).goKeys(.row).lineLimit(1)
                    Text(wave.detail).goKeys(.readout, color: GoKeys.dim).lineLimit(1)
                }
                .frame(minWidth: GoKeys.s(140), maxWidth: .infinity, alignment: .leading)
                Button("Choose…") { send(.chooseKeyWave(wave.wave)) }
                    .buttonStyle(EditPadStyle())
                    .help(tip("Every wave the keyboard has.", "Click to search them by name and choose one."))
            }
            .inactive(!wave.on)
            .contextMenu {
                Button("Reset Wave \(wave.wave + 1)") {
                    send(.resetKeyControl(wave: wave.wave, control: .wave))
                }
                .disabled(!wave.edited)
            }
            ForEach(Array(knobs), id: \.setting) { control in
                Knob(control: control) { send(control.set($0)) } reset: { send(control.reset) }
                    .frame(width: GoKeys.s(56))
                    .inactive(!wave.on)
            }
        }
        .accessibilityElement(children: .contain)
        .accessibilityLabel("Wave \(wave.wave + 1)")
    }
}

/// The kit's keys with a drum, as pads in rows: each its note and drum,
/// silver, lit when shown. Click one to show it; right-click to put it
/// back as the kit had it.
struct KeyPads: View {
    let pads: [KeyPadView]
    /// The whole kit is back: else more pads are still coming.
    let whole: Bool
    /// As many to a row; else as many as fit.
    var columns: Int?
    let send: (Event) -> Void

    private var grid: [GridItem] {
        if let columns {
            return Array(repeating: GridItem(.flexible(), spacing: GoKeys.tight), count: columns)
        }
        return [GridItem(.adaptive(minimum: GoKeys.s(104)), spacing: GoKeys.tight)]
    }

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            LazyVGrid(columns: grid, alignment: .leading, spacing: GoKeys.tight) {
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
        .help(tip("\(pad.note): \(pad.name).", "Click to show it, or hit it on the keyboard. Right-click to reset it."))
        .contextMenu {
            Button("Reset \(pad.note)") { send(.resetKey(pad.key)) }
                .disabled(!pad.edited)
        }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(pad.selected ? [.isButton, .isSelected] : .isButton)
        .accessibilityAction { send(.selectKey(pad.key)) }
    }
}
