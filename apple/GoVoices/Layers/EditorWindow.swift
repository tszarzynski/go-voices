import App
import SwiftUI

#if os(macOS)
/// The editor window: the part being edited's sound, beside the main window
/// to keep open while you play. It's the Drum Kit Editor for a kit
/// (`KitWindowContent`), the Layers Editor for any other sound
/// (`LayersWindowContent`): each its own view, from its own view model,
/// titled for what it is. The core builds them only while it's open.
struct EditorWindow: View {
    let window: EditorWindowView?
    /// The wave picker, while it chooses a layer's or a key's wave.
    let waves: WavePickerView?
    /// The octaves marked on the keys.
    let ticks: [NoteTick]
    let send: (Event) -> Void

    static let id = "editor"

    var body: some View {
        Group {
            switch window {
            case .kit(let window):
                KitWindowContent(window: window, waves: waves, send: send)
            case .layers(let window):
                LayersWindowContent(window: window, waves: waves, ticks: ticks, send: send)
            case nil:
                Color.clear
            }
        }
        .goKeysWindow()
        .toolWindow(WindowSize.editor)
        .onAppear { send(.showEditorWindow(true)) }
        .onDisappear { send(.showEditorWindow(false)) }
    }
}

/// The Layers Editor: the part and sound, Compare and Reset Layers;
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
                SoundStatus(status: status)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            } else {
                Scroller {
                    LayersContent(layers: window.layers, ticks: ticks, fullWidth: true, send: send)
                }
            }
        }
        .navigationTitle(Wording.Window.layersEditor)
        .wavePicker(waves, shown: waves.map { !$0.kit } ?? false, send: send)
    }

    private var header: some View {
        EditorWindowHeader(name: window.name) {
            CompareButton(compare: window.compare, send: send)
            Button(Tab.layers.resetLabel(kit: false)) { if window.edited { send(.resetLayers) } }
                .buttonStyle(PadButtonStyle())
                .inactive(!window.edited)
                .help(window.edited ? tip("Puts every layer back as the sound had it.", Wording.resetThem) : Wording.nothingChanged)
        }
    }
}

/// Opens the editor window, from the Edit panel's Part tab: `title`,
/// "Open Layers Editor" or "Open Drum Kit Editor".
struct EditorWindowButton: View {
    let title: String
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Button(title) { openWindow(id: EditorWindow.id) }
            .help(tip("\(title.dropFirst(5)): a window to keep open beside this one while you play.", "\(Wording.tap), or press ⌘L, to open it."))
    }
}

/// An editor window's header: the part as its lane in the main window
/// names it, then the window's buttons.
struct EditorWindowHeader<Buttons: View>: View {
    let name: PartName
    @ViewBuilder let buttons: Buttons

    var body: some View {
        WindowHeader {
            PartHeading(part: name.part, sound: Wording.sound(name.sound), category: name.category, large: true)
        } trailing: {
            buttons
        }
    }
}

#endif
