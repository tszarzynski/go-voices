import App
import SwiftUI

/// The selected layer's wave: step through waves with ‹ ›, or choose one
/// from the list.
struct WaveRow: View {
    let wave: WaveView
    var title = Wording.Layers.waveform
    /// The next wave (true) or the one before.
    var step: (Bool) -> Event = { .stepWave($0) }
    /// Opens the picker.
    var choose: Event = .searchWaves("")
    var fills = false
    let send: (Event) -> Void

    var body: some View {
        Card(title: title, fills: fills, minHeight: GoKeys.settingsHeight, alignment: .leading, padded: true) {
            WaveStepper(name: wave.name, detail: wave.detail) { send(step($0)) } choose: { send(choose) }
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}

/// The one way to pick a wave, for a layer and a drum key: ‹ › to step
/// through the list, its name and number, and Choose… for the whole list.
/// Faded while `on` is false: the wave's switched off.
struct WaveStepper: View {
    let name: String
    let detail: String
    var on = true
    /// The next wave (true) or the one before.
    let step: (Bool) -> Void
    let choose: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            ToggleGroup {
                Button { step(false) } label: { Image(systemName: Symbol.back) }
                    .buttonStyle(PadButtonStyle(size: .square))
                    .help(Wording.Layers.previousWaveTip)
                    .accessibilityLabel(Wording.Layers.previousWave)
                Button { step(true) } label: { Image(systemName: Symbol.forward) }
                    .buttonStyle(PadButtonStyle(size: .square))
                    .help(Wording.Layers.nextWaveTip)
                    .accessibilityLabel(Wording.Layers.nextWave)
            }
            .fixedSize()
            .inactive(!on)
            VStack(alignment: .leading, spacing: 0) {
                Text(name).goKeys(.row).lineLimit(1)
                Text(detail).goKeys(.readout, color: GoKeys.dim).lineLimit(1)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .inactive(!on)
            Button(Wording.Layers.choose, action: choose)
                .buttonStyle(PadButtonStyle())
                .help(Wording.Layers.chooseTip)
                .fixedSize()
        }
    }
}

/// Every wave a layer can have: search, and tap one to hear it on the
/// selected layer; the list stays open to try others.
extension View {
    /// The wave picker as a sheet over this view, while `shown`: the Edit
    /// panel's, or an editor window's. Closing it ends the choosing.
    func wavePicker(_ waves: WavePickerView?, shown: Bool, send: @escaping (Event) -> Void) -> some View {
        sheet(isPresented: Binding(get: { shown }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }
}

struct WavePicker: View {
    let picker: WavePickerView
    let send: (Event) -> Void

    /// What's typed: the core's search, so showing it sends nothing.
    @State private var query: String
    @FocusState private var focused: Bool

    init(picker: WavePickerView, send: @escaping (Event) -> Void) {
        self.picker = picker
        self.send = send
        _query = State(initialValue: picker.query)
    }

    var body: some View {
        VStack(spacing: 0) {
            // As the keyboard sheet and the sound list's search field.
            SheetHeader(title: Wording.Layers.waves) { send(.searchWaves(nil)) }
            SearchBox(text: $query, prompt: picker.prompt, focused: $focused) {}
                .onChange(of: query) { _, query in send(.searchWaves(query)) }
                .padding([.horizontal, .bottom], GoKeys.page)
            ScrollViewReader { proxy in
                Scroller {
                    LazyVStack(spacing: 0) {
                        if let empty = picker.empty { EmptyMessage(text: empty) }
                        // As the sound list: a row high, the one in use
                        // outlined.
                        // By wave: picking one changes only which is current.
                        ForEach(picker.rows, id: \.wave) { row in
                            Button { send(.setWave(group: row.group, number: row.number)) } label: {
                                HStack {
                                    Text(row.name)
                                        .rowTitle(current: row.current)
                                    Spacer(minLength: GoKeys.gap)
                                    Text(row.detail).goKeys(.readout, color: GoKeys.dim)
                                }
                                .frame(height: GoKeys.row)
                                .padding(.horizontal, GoKeys.page)
                                .selectedRim(row.current)
                                .contentShape(Rectangle())
                            }
                            .buttonStyle(.plain)
                            .id(row.wave)
                            .selectedTrait(row.current)
                        }
                    }
                    .padding(.bottom, GoKeys.page)
                }
                .onAppear {
                    if let current = picker.rows.first(where: \.current) { proxy.scrollTo(current.wave, anchor: .center) }
                }
            }
        }
        .goKeysWindow()
        #if os(macOS)
        .frame(minWidth: WindowSize.wavePicker, minHeight: WindowSize.minHeight)
        #endif
    }
}

extension WaveRowView {
    /// Which wave: its group and number.
    var wave: [UInt16] { [group, number] }
}
