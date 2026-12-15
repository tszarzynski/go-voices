import App
import SwiftUI

// Each scene's root and the menu bar: the only views that read the store,
// each only the fields it shows, passing values down (D-63). A render then
// redraws a window, or rebuilds a menu, only when what it shows changed.

/// The main window: the browser shows most of the model, so it reads it
/// all.
struct MainWindow: View {
    let store: ViewStore

    var body: some View {
        BrowserScreen(view: store.view, send: store.send)
    }
}

#if os(macOS)
/// The Layers or Drum Kit Editor window.
struct EditorRoot: View {
    let store: ViewStore

    var body: some View {
        EditorWindow(window: store.editorWindow, waves: store.waves, ticks: store.layout.ticks, send: store.send)
    }
}

/// The Effects window.
struct EffectsRoot: View {
    let store: ViewStore

    var body: some View {
        EffectsWindow(effects: store.effectsSheet, send: store.send)
    }
}

/// The Looper window.
struct LooperRoot: View {
    let store: ViewStore

    var body: some View {
        LooperWindow(looper: store.looper, zones: store.layout.zones, send: store.send)
    }
}

/// Help: its Looper topic only while the Looper is on.
struct HelpRoot: View {
    let store: ViewStore

    var body: some View {
        HelpView(looper: store.looperOn)
    }
}

/// About, with the Looper's switch.
struct AboutRoot: View {
    let store: ViewStore

    var body: some View {
        AboutView(looperOn: store.looperOn, send: store.send)
    }
}

/// The menu bar. Its own body reads nothing of the store; the items whose
/// titles or presence change are views reading only what they need
/// (Undo's and Redo's labels, what's edited, whether the Looper is on), so
/// the menu bar isn't rebuilt after every render. Rebuilt, AppKit put back
/// its own Window items each time the menu opened and the menu jumped.
struct AppCommands: Commands {
    let store: ViewStore
    let field: FieldUndo
    @Bindable var appearance: Appearance

    var body: some Commands {
        // One window, one keyboard: ⌘N starts a new preset instead.
        CommandGroup(replacing: .newItem) {}
        CommandGroup(replacing: .undoRedo) {
            UndoButtons(store: store, field: field)
        }
        CommandGroup(after: .toolbar) {
            Picker("Text Size", selection: $appearance.size) {
                ForEach(TextSize.allCases) { Text($0.label).tag($0) }
            }
            Button("Smaller") { appearance.size = .compact }
                .keyboardShortcut("-", modifiers: .command)
                .disabled(appearance.size == .compact)
            Button("Bigger") { appearance.size = .comfortable }
                // ⌘= and ⌘+ alike, as in other Mac apps.
                .keyboardShortcut("=", modifiers: .command)
                .disabled(appearance.size == .comfortable)
            Divider()
            Picker("Theme", selection: $appearance.look) {
                ForEach(Look.allCases) { Text($0.label).tag($0) }
            }
            Divider()
        }
        CommandGroup(before: .windowList) {
            WindowItems(store: store)
            Divider()
        }
        CommandGroup(replacing: .appInfo) { OpenWindowButton(title: "About Go:Voices", id: "about") }
        CommandGroup(replacing: .help) {
            OpenWindowButton(title: Wording.Window.help, id: "help")
                .keyboardShortcut("?", modifiers: .command)
        }
    }
}

/// Window ▸ the app's own windows.
private struct WindowItems: View {
    let store: ViewStore

    var body: some View {
        // The part being edited's: a kit's, or a sound's layers.
        OpenWindowButton(title: store.editingKit ? Wording.Window.kitEditor : Wording.Window.layersEditor, id: EditorWindow.id)
            .keyboardShortcut("l", modifiers: .command)
        OpenWindowButton(title: Wording.Window.effects, id: EffectsWindow.id)
        // Only while it's switched on, in About.
        if store.looperOn {
            OpenWindowButton(title: Wording.Window.looper, id: LooperWindow.id)
                .keyboardShortcut("l", modifiers: [.command, .shift])
        }
    }
}

/// A menu item opening one of the app's other windows.
struct OpenWindowButton: View {
    let title: String
    let id: String
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Button(title) { openWindow(id: id) }
    }
}
#endif
