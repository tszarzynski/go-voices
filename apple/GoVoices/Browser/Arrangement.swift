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
                KeyboardButton(connection: view.connection, open: openDevices)
            }
            ZoneMap(layout: view.layout, current: view.current, editorOpen: view.editor != nil, send: send)
        }
        .padding(GoKeys.page)
        .background(GoKeys.panel)
    }
}

/// The preset: its name, opening a menu to save it as a new preset or
/// rename it; Save beside it once it's changed.
struct ArrangementBar: View {
    let view: ViewModel
    let send: (Event) -> Void

    @State private var saving = false
    @State private var renaming: UInt32?
    @State private var name = ""

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Menu {
                Button("Save as New Preset…", action: saveNew)
                if let loaded = view.loaded {
                    Button("Rename…") {
                        name = loaded.name
                        renaming = loaded.id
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
                    Image(systemName: "square.stack").font(.system(size: GoKeys.t(12)))
                    Text(view.loaded?.name ?? "Not saved")
                        .font(GoKeysText.title.font)
                        .foregroundStyle(view.loaded == nil ? GoKeys.dim : GoKeys.text)
                        .lineLimit(1)
                    if view.loaded?.edited == true {
                        Text(caps: "Edited").goKeys(.label, color: GoKeys.accent)
                    }
                    Image(systemName: "chevron.down").font(.system(size: GoKeys.t(9), weight: .bold))
                        .foregroundStyle(GoKeys.dim)
                }
                .contentShape(Rectangle())
            }
            .menuStyle(.button)
            .buttonStyle(.plain)
            .menuIndicator(.hidden)
            .fixedSize()
            .help(tip("The preset playing.", "Click to save it as a new one, rename it, or go back to one sound."))
            .accessibilityLabel("Preset: \(view.loaded?.name ?? "not saved")")
            if let loaded = view.loaded, loaded.edited {
                Button("Save") { send(.updatePreset(loaded.id)) }
                    .buttonStyle(FlatButtonStyle(compact: true))
                    .help(tip("\(loaded.name) is changed.", "Click, or press ⌘S, to update it with what's playing."))
                    .accessibilityHint("Updates \(loaded.name)")
            }
            Spacer(minLength: 0)
        }
        // The shortcuts, kept out of the menu, where they'd only work while
        // it's open: ⌘S saves the preset loaded (or a new one if none is),
        // ⌘⇧S always a new one.
        .background {
            Group {
                Button("Save") {
                    if let loaded = view.loaded {
                        if loaded.edited { send(.updatePreset(loaded.id)) }
                    } else {
                        saveNew()
                    }
                }
                .keyboardShortcut("s", modifiers: .command)
                Button("Save as New Preset", action: saveNew)
                    .keyboardShortcut("s", modifiers: [.command, .shift])
            }
            .hidden()
            .accessibilityHidden(true)
        }
        .alert("Save new preset", isPresented: $saving) {
            TextField("Name", text: $name)
            Button("Save") { send(.savePreset(name: name)) }
            Button("Cancel", role: .cancel) {}
        }
        .renamePresetAlert(renaming: $renaming, name: $name, send: send)
    }

    private func saveNew() {
        name = view.presetName
        saving = true
    }
}

extension View {
    /// The one Rename preset alert: while `renaming` holds a preset's id,
    /// asks for its new `name`.
    func renamePresetAlert(renaming: Binding<UInt32?>, name: Binding<String>, send: @escaping (Event) -> Void) -> some View {
        alert("Rename preset", isPresented: Binding(get: { renaming.wrappedValue != nil }, set: { if !$0 { renaming.wrappedValue = nil } })) {
            TextField("Name", text: name)
            Button("Rename") {
                if let id = renaming.wrappedValue { send(.renamePreset(id: id, name: name.wrappedValue)) }
            }
            Button("Cancel", role: .cancel) {}
        }
    }
}

// MARK: - Target

/// Over the list: an error, if there is one, and the search. With no
/// buttons: ↑ and ↓ (or ⌘← and ⌘→) step the selected part's sound, ⌘1 to
/// ⌘4 select a part.
struct TargetBar: View {
    let view: ViewModel
    /// The search field has the keyboard: ⌘← and ⌘→ are its, then.
    var searching: FocusState<Bool>.Binding
    let send: (Event) -> Void

    var body: some View {
        VStack(spacing: GoKeys.page) {
            if let status = view.status {
                StatusLine(status: status.message) { send(.dismissStatus) }
            }
            bar
        }
        .padding(GoKeys.page)
        .background(GoKeys.panel)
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
                // through the list; ⌘1 to ⌘4 pick a part, ⌥⌘1 to ⌥⌘4 mute
                // or unmute it. No buttons.
                ZStack {
                    step(.previous, key: .upArrow, modifiers: [])
                    step(.next, key: .downArrow, modifiers: [])
                    step(.previous, key: .leftArrow, modifiers: .command)
                    step(.next, key: .rightArrow, modifiers: .command)
                    // ⌘1 to ⌘4 select that part, searching or not.
                    ForEach(view.layout.zones, id: \.part) { zone in
                        Button(zone.title) { send(.editPart(zone.part)) }
                            .keyboardShortcut(KeyEquivalent(Character("\(zone.part + 1)")), modifiers: .command)
                            .opacity(0)
                            .allowsHitTesting(false)
                            .accessibilityHidden(true)
                        Button(zone.muted ? "Unmute \(zone.title)" : "Mute \(zone.title)") {
                            send(.mutePart(zone.part))
                        }
                        .keyboardShortcut(KeyEquivalent(Character("\(zone.part + 1)")), modifiers: [.command, .option])
                        .opacity(0)
                        .allowsHitTesting(false)
                        .accessibilityHidden(true)
                    }
                }
            }
    }

    /// Off while searching: the keys move the field's cursor then.
    private func step(_ event: Event, key: KeyEquivalent, modifiers: EventModifiers) -> some View {
        Button(event == .next ? "Next sound" : "Previous sound") { send(event) }
            .keyboardShortcut(searching.wrappedValue ? nil : KeyboardShortcut(key, modifiers: modifiers))
            .opacity(0)
            .allowsHitTesting(false)
            .accessibilityHidden(true)
    }
}

// MARK: - Edit panel
