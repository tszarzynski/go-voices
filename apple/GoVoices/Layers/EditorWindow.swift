import App
import SwiftUI

#if os(macOS)
/// The editor window: the part being edited's sound, beside the main window
/// to keep open while you play. It's the Drum Kit Editor for a kit
/// (`KitWindowContent`), the Layers Editor for any other sound
/// (`LayersWindowContent`): each its own view, from its own view model,
/// titled for what it is. The core builds them only while it's open.
struct EditorWindow: View {
    let view: ViewModel
    let send: (Event) -> Void

    static let id = "editor"

    var body: some View {
        Group {
            switch view.editorWindow {
            case .kit(let window):
                KitWindowContent(window: window, waves: view.waves, send: send)
            case .layers(let window):
                LayersWindowContent(window: window, waves: view.waves, ticks: view.layout.ticks, send: send)
            case nil:
                GoKeys.panel
            }
        }
        .frame(minWidth: 820, minHeight: 520)
        .onAppear { send(.showEditorWindow(true)) }
        .onDisappear { send(.showEditorWindow(false)) }
    }
}

/// The Layers Editor: the part and sound, Compare and Reset All Layers;
/// beneath, its layers' diagram and the settings of the part of it picked.
struct LayersWindowContent: View {
    let window: LayersWindowView
    /// The wave picker, while it chooses a layer's wave.
    let waves: WavePickerView?
    /// The octaves marked on the keys.
    let ticks: [NoteTick]
    let send: (Event) -> Void

    var body: some View {
        VStack(spacing: 0) {
            header
            if let status = window.layers.status {
                EmptyMessage(text: status.message)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                ScrollView {
                    LayersContent(layers: window.layers, ticks: ticks, connect: {}, send: send)
                        .padding(GoKeys.page)
                }
            }
        }
        .background(GoKeys.panel)
        .tint(GoKeys.accent)
        .navigationTitle("Layers Editor")
        .sheet(isPresented: Binding(get: { waves.map { !$0.kit } ?? false }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }

    private var header: some View {
        HStack(spacing: GoKeys.gap) {
            PartHeading(part: window.part, sound: window.sound, category: window.category)
            Spacer(minLength: GoKeys.gap)
            Button("Compare") {}
                .buttonStyle(ComparePadStyle(on: window.comparing) { send(.compare($0)) })
                .help(tip("Compare: hear the sound as it was made.", "Hold to hear it without your changes; let go to hear them again."))
                .disabled(!window.compare)
                .inactive(!window.compare)
            Button("Reset All Layers") { send(.resetLayers) }
                .buttonStyle(EditPadStyle())
                .help(tip("Puts every layer back as the sound had it.", "Click to reset them."))
                .disabled(!window.edited)
                .inactive(!window.edited)
        }
        .padding(GoKeys.page)
    }
}

/// In the Part tab, on the Mac: what's changed in the part's layers or
/// kit, and a button opening its editor.
struct EditorWindowCard: View {
    let title: String
    let icon: String
    let line: String
    let open: String
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Card(title: title, icon: icon) {
            CardRow(title: line) {
                Button(open) { openWindow(id: EditorWindow.id) }
                    .buttonStyle(FlatButtonStyle())
                    .help(tip("\(open.dropFirst(5)): a window to keep open beside this one while you play.", "Click, or press ⌘L, to open it."))
            }
        }
    }
}

/// The part an editor window edits, as its lane in the main window names
/// it: `[1]`, the sound, its category.
struct PartHeading: View {
    let part: UInt8
    let sound: String
    let category: String

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
            Text("[\(Int(part) + 1)]").goKeys(.readout, color: GoKeys.dim)
            Text(sound)
                .font(.ui(21, weight: .semibold, relativeTo: .title3))
                .foregroundStyle(GoKeys.text)
                .lineLimit(1)
                .layoutPriority(2)
            if !category.isEmpty {
                Text(category).goKeys(.detail, color: GoKeys.dim).lineLimit(1)
            }
        }
    }
}
#endif
