import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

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

/// About, with external MIDI's switch.
struct AboutRoot: View {
    let store: ViewStore

    var body: some View {
        AboutView(externalMidi: store.externalMidi, send: store.send)
    }
}

/// The menu bar. Its own body reads nothing of the store; the items whose
/// titles change are views reading only what they need (Undo's and Redo's
/// labels, what's edited), so the menu bar isn't rebuilt after every render. Rebuilt, AppKit put back
/// its own Window items each time the menu opened and the menu jumped.
struct AppCommands: Commands {
    let store: ViewStore
    let field: FieldUndo
    let appearance: Appearance

    var body: some Commands {
        // File: the preset, not documents or windows. ⌘N starts a new
        // preset; the core asks first if there's anything to save.
        CommandGroup(replacing: .newItem) {
            PresetItems(send: store.send)
        }
        CommandGroup(replacing: .undoRedo) {
            UndoButtons(store: store, field: field)
        }
        // Edit: the text fields hold a name or a search, so Find,
        // Spelling, Substitutions, Transformations and Speech make way for
        // the one search there is.
        CommandGroup(replacing: .textEditing) {
            SearchSoundsButton()
        }
        CommandMenu(Wording.MenuBar.part) {
            PartItems(store: store)
            Divider()
            // From any window, as the Devices sheet's Stop: for notes that
            // hang.
            Button(Wording.Item.stopSound) { store.send(.stopAll) }
                .help(Wording.stopAllHint)
        }
        CommandGroup(after: .toolbar) {
            Picker(Wording.MenuBar.textSize, selection: Binding(
                get: { appearance.size },
                set: { store.send(.setTextSize($0)) }
            )) {
                ForEach(TextSize.allCases) { Text($0.label).tag($0) }
            }
            Button(Wording.MenuBar.smaller) { store.send(.setTextSize(.compact)) }
                .keyboardShortcut("-", modifiers: .command)
                .disabled(appearance.size == .compact)
            Button(Wording.MenuBar.bigger) { store.send(.setTextSize(.comfortable)) }
                // ⌘= and ⌘+ alike, as in other Mac apps.
                .keyboardShortcut("=", modifiers: .command)
                .disabled(appearance.size == .comfortable)
            Divider()
            Picker(Wording.MenuBar.theme, selection: Binding(
                get: { appearance.look },
                set: { store.send(.setLook($0)) }
            )) {
                ForEach(Look.allCases) { Text($0.label).tag($0) }
            }
            Divider()
        }
        CommandGroup(before: .windowList) {
            WindowItems(store: store)
            Divider()
        }
        CommandGroup(replacing: .appInfo) { OpenWindowButton(title: Wording.Window.about, id: AboutView.id) }
        CommandGroup(replacing: .help) { HelpItems() }
    }
}

/// File ▸ the preset: ⌘N starts a new one (the core asks first if there's
/// anything to save), ⌘S saves it (the core decides how: an update, or a
/// name asked for first). Only the main window's: its questions show there.
private struct PresetItems: View {
    let send: (Event) -> Void
    @FocusedValue(\.mainWindow) private var main

    var body: some View {
        Group {
            Button(Wording.MenuBar.newPreset) { send(.newPreset(nil)) }
                .keyboardShortcut("n", modifiers: .command)
            Divider()
            Button(Wording.MenuBar.savePreset) { send(.save) }
                .keyboardShortcut("s", modifiers: .command)
            Button(Wording.MenuBar.saveAsNewPreset) { send(.namePreset(true)) }
                .keyboardShortcut("s", modifiers: [.command, .shift])
            Divider()
        }
        .disabled(main == nil)
    }
}

/// Edit ▸ Search Sounds: the main window's search field.
private struct SearchSoundsButton: View {
    @FocusedValue(\.mainWindow) private var main

    var body: some View {
        Button(Wording.MenuBar.searchSounds) { main?.searchSounds() }
            .keyboardShortcut("f", modifiers: .command)
            .disabled(main == nil)
    }
}

/// The Part menu: pick a part (⌘1 to ⌘7), mute one (⌥⌘1 to ⌥⌘7), step the
/// picked part's sound, open its Edit panel (Stop Sound follows, from any
/// window). Reads only the parts' names,
/// sounds, and which is picked or muted. Only the main window's: in an
/// editor they'd end a layer's solo and swap the part it shows.
private struct PartItems: View {
    let store: ViewStore
    @FocusedValue(\.mainWindow) private var main

    var body: some View {
        Group { items }.disabled(main == nil)
    }

    @ViewBuilder private var items: some View {
        ForEach(store.parts) { item in
            Toggle(Wording.MenuBar.part(item.title, sound: item.sound), isOn: Binding(
                get: { item.editing },
                set: { _ in store.send(.editPart(item.part)) }
            ))
            .keyboardShortcut(Self.key(item.part, .command))
        }
        Menu(Wording.Item.mute) {
            ForEach(store.parts) { item in
                Toggle(item.title, isOn: Binding(
                    get: { item.muted },
                    set: { _ in store.send(.mutePart(item.part)) }
                ))
                .keyboardShortcut(Self.key(item.part, [.command, .option]))
            }
        }
        Divider()
        Button(Wording.MenuBar.previousSound) { step(.previous, else: #selector(NSResponder.moveToLeftEndOfLine(_:))) }
            .keyboardShortcut(.leftArrow, modifiers: .command)
        Button(Wording.MenuBar.nextSound) { step(.next, else: #selector(NSResponder.moveToRightEndOfLine(_:))) }
            .keyboardShortcut(.rightArrow, modifiers: .command)
        Divider()
        Button(Wording.MenuBar.editPart) { store.send(.toggleEditor) }
            .keyboardShortcut("e", modifiers: .command)
    }

    /// ⌘1 for the first part; none past the ninth.
    private static func key(_ part: UInt8, _ modifiers: EventModifiers) -> KeyboardShortcut? {
        part < 9 ? KeyboardShortcut(KeyEquivalent(Character("\(part + 1)")), modifiers: modifiers) : nil
    }

    /// Steps the sound, unless text is being typed: the menu takes ⌘← and
    /// ⌘→ before a field sees them, so they go back to it as the line's
    /// ends.
    private func step(_ event: Event, else move: Selector) {
        if let text = NSApp.keyWindow?.firstResponder as? NSText, text.isEditable {
            text.doCommand(by: move)
        } else {
            store.send(event)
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
        OpenWindowButton(title: Wording.Window.looper, id: LooperWindow.id)
            .keyboardShortcut("l", modifiers: [.command, .shift])
    }
}

/// Help ▸ the guide on the web (D-74).
private struct HelpItems: View {
    @Environment(\.openURL) private var openURL

    var body: some View {
        if let guide = URL(string: Wording.guide) {
            Button(Wording.MenuBar.help) { openURL(guide) }
                .keyboardShortcut("?", modifiers: .command)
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
