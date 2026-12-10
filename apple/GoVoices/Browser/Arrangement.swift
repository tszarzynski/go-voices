import App
import SwiftUI

/// The parts across the keys, under the preset they make and the keyboard
/// they play on.
struct Arrangement: View {
    let view: ViewModel
    let send: (Event) -> Void
    let openDevices: () -> Void

    var body: some View {
        // The preset's row a little apart from the strips, so it reads as
        // their title, not one of them.
        VStack(alignment: .leading, spacing: GoKeys.page + GoKeys.tight) {
            HStack(spacing: GoKeys.gap) {
                ArrangementBar(view: view, send: send)
                EffectsButton(send: send) { Label(Wording.Window.effects, systemImage: Symbol.effects) }
                    // Lit while its window's open, from here or the menu bar.
                    .buttonStyle(QuietButtonStyle(on: view.effectsSheet != nil, compact: true))
                    .fixedSize()
                    .help(tip("Every effect, and how each part's sound flows through them.", "\(Wording.tap) to see and set them."))
                KeyboardButton(connection: view.connection, looper: view.looper.on, open: openDevices)
            }
            ZoneMap(layout: view.layout, current: view.current, editorOpen: view.editor != nil, send: send)
        }
        .padding(GoKeys.page)
    }
}

/// The preset: its name, opening a menu to start a new one, save it as a
/// new preset, rename it or revert it; Save beside it once it's changed.
struct ArrangementBar: View {
    let view: ViewModel
    let send: (Event) -> Void

    @State private var renaming: UInt32?
    @State private var name = ""

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Menu {
                // A clean slate; the core asks first if there's anything to save.
                Button(Wording.Item.new) { send(.newPreset(nil)) }
                Divider()
                Button("Save as New Preset…") { send(.namePreset(true)) }
                if let loaded = view.loaded {
                    Button(Wording.Item.rename) {
                        name = loaded.name
                        renaming = loaded.id
                    }
                    if loaded.edited {
                        Button("Revert to Saved") { send(.revert) }
                    }
                }
                if view.layout.zones.count > 1 {
                    Divider()
                    // Every part but the selected one gone; it plays on
                    // every key.
                    Button("Back to One Sound") { send(.startLayout(.one)) }
                }
            } label: {
                HStack(spacing: GoKeys.tight) {
                    Image(systemName: Symbol.presets).icon(.inline)
                    Text(view.loaded?.name ?? "Not saved")
                        .goKeys(.title, color: view.loaded == nil ? GoKeys.dim : GoKeys.text)
                        .lineLimit(1)
                    if view.loaded?.edited == true {
                        EditedMark()
                    }
                    Image(systemName: Symbol.opens).icon(.mark)
                        .foregroundStyle(GoKeys.dim)
                }
                .contentShape(Rectangle())
            }
            .menuStyle(.button)
            .buttonStyle(.plain)
            .menuIndicator(.hidden)
            .fixedSize()
            .help(tip("The preset playing.", "\(Wording.tap) to start a new one, save it as a new one, rename it, or go back to one sound."))
            .accessibilityLabel("Preset: \(view.loaded?.name ?? "not saved")")
            if let loaded = view.loaded, loaded.edited {
                Button(Wording.Item.save) { send(.save) }
                    .buttonStyle(PadButtonStyle(size: .compact))
                    .help(tip("\(loaded.name) is changed.", "\(Wording.tap), or press ⌘S, to update it with what's playing."))
                    .accessibilityHint("Updates \(loaded.name)")
            }
            Spacer(minLength: 0)
        }
        // The shortcuts, kept out of the menu, where they'd only work while
        // it's open: ⌘N starts a new one, ⌘S saves (the core decides how),
        // ⌘⇧S always a new one.
        .background {
            Group {
                Button(Wording.Item.new) { send(.newPreset(nil)) }
                    .keyboardShortcut("n", modifiers: .command)
                Button(Wording.Item.save) { send(.save) }
                    .keyboardShortcut("s", modifiers: .command)
                Button("Save as New Preset") { send(.namePreset(true)) }
                    .keyboardShortcut("s", modifiers: [.command, .shift])
            }
            .hiddenShortcut()
        }
        // A new preset's name, while the core asks for one: its sounds'
        // names to start from.
        .nameAlert(
            "Save as New Preset",
            item: Binding(get: { view.naming ? true : nil }, set: { if $0 == nil { send(.namePreset(false)) } }),
            name: $name,
            action: Wording.Item.save
        ) { _, name in send(.savePreset(name: name)) }
        // Before a new preset or another one recalled, while what's playing
        // has unsaved changes. Each button answers; Escape is Cancel.
        .alert(unsavedTitle, isPresented: Binding(get: { view.unsaved }, set: { _ in })) {
            Button(Wording.Item.save) { send(.unsaved(.save)) }
            Button("Don't Save", role: .destructive) { send(.unsaved(.discard)) }
            Button(Wording.Item.cancel, role: .cancel) { send(.unsaved(.cancel)) }
        } message: {
            Text("Your changes will be lost if you don't save them.")
        }
        .onChange(of: view.naming) { _, naming in
            if naming { name = view.presetName }
        }
        .renamePresetAlert(renaming: $renaming, name: $name, send: send)
    }

    /// The question about unsaved changes: to the preset loaded, or to a
    /// setup never saved.
    private var unsavedTitle: String {
        if let loaded = view.loaded {
            "Save changes to “\(loaded.name)”?"
        } else {
            "Save this setup as a preset?"
        }
    }
}

extension View {
    /// The one naming dialog, for presets, scenes and clips: a title, a
    /// name field, the action and Cancel. Shown while `item` holds what's
    /// named; `done` gets it and the name typed.
    func nameAlert<Item>(
        _ title: String,
        item: Binding<Item?>,
        name: Binding<String>,
        action: String = "Rename",
        placeholder: String = "Name",
        message: String? = nil,
        done: @escaping (Item, String) -> Void
    ) -> some View {
        alert(title, isPresented: Binding(get: { item.wrappedValue != nil }, set: { if !$0 { item.wrappedValue = nil } })) {
            TextField(placeholder, text: name)
            Button(action) {
                if let named = item.wrappedValue { done(named, name.wrappedValue) }
                item.wrappedValue = nil
            }
            .keyboardShortcut(.defaultAction)
            Button(Wording.Item.cancel, role: .cancel) { item.wrappedValue = nil }
        } message: {
            if let message { Text(message) }
        }
    }

    /// Rename Preset, while `renaming` holds a preset's id.
    func renamePresetAlert(renaming: Binding<UInt32?>, name: Binding<String>, send: @escaping (Event) -> Void) -> some View {
        nameAlert("Rename Preset", item: renaming, name: name) { id, name in
            send(.renamePreset(id: id, name: name))
        }
    }
}

// MARK: - Target

/// Over the list: an error, if there is one, and the search. With no
/// buttons: ↑ and ↓ (or ⌘← and ⌘→) step the selected part's sound, ⌘1 to
/// ⌘7 select a part.
struct TargetBar: View {
    let view: ViewModel
    /// The search field has the keyboard: ⌘← and ⌘→ are its, then.
    var searching: FocusState<Bool>.Binding
    let send: (Event) -> Void
    /// A knob has the keyboard: ↑ and ↓ are its, then.
    @FocusedValue(\.knob) private var knob

    var body: some View {
        VStack(spacing: GoKeys.page) {
            if let status = view.status {
                StatusLine(status: status.message) { send(.dismissStatus) }
            }
            bar
        }
        .padding(GoKeys.page)
    }

    private var bar: some View {
        SearchField(view: view, focused: searching, send: send)
            // In the field too: it has one line, so ↑ and ↓ are free.
            .onKeyPress(.upArrow) {
                send(.previous)
                return .handled
            }
            .onKeyPress(.downArrow) {
                send(.next)
                return .handled
            }
            .background {
                // ↑ and ↓, or ⌘← and ⌘→, step the selected part's sound
                // through the list; ⌘1 to ⌘7 pick a part, ⌥⌘1 to ⌥⌘7 mute
                // or unmute it. No buttons.
                ZStack {
                    step(.previous, key: .upArrow, modifiers: [])
                    step(.next, key: .downArrow, modifiers: [])
                    step(.previous, key: .leftArrow, modifiers: .command)
                    step(.next, key: .rightArrow, modifiers: .command)
                    // ⌘1 to ⌘7 select that part, searching or not.
                    ForEach(view.layout.zones, id: \.part) { zone in
                        Button(zone.title) { send(.editPart(zone.part)) }
                            .keyboardShortcut(KeyEquivalent(Character("\(zone.part + 1)")), modifiers: .command)
                            .hiddenShortcut()
                        Button(zone.muted ? "Unmute \(zone.title)" : "Mute \(zone.title)") {
                            send(.mutePart(zone.part))
                        }
                        .keyboardShortcut(KeyEquivalent(Character("\(zone.part + 1)")), modifiers: [.command, .option])
                        .hiddenShortcut()
                    }
                }
            }
    }

    /// Off while searching: the keys move the field's cursor then.
    private func step(_ event: Event, key: KeyEquivalent, modifiers: EventModifiers) -> some View {
        Button(event == .next ? "Next sound" : "Previous sound") { send(event) }
            .keyboardShortcut(searching.wrappedValue || (knob == true && modifiers.isEmpty)
                ? nil : KeyboardShortcut(key, modifiers: modifiers))
            .hiddenShortcut()
    }
}
