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
                EffectsButton(send: send) {
                    HeaderLabel(title: Wording.Window.effects, symbol: Symbol.effects)
                }
                    // Lit while its window's open, from here or the menu bar.
                    .buttonStyle(QuietButtonStyle(on: view.effectsSheet != nil, compact: true))
                    .fixedSize()
                    .help(Wording.Presets.effectsTip)
                #if os(macOS)
                // Only while it's switched on, in About.
                if view.looper.on {
                    LooperButton(open: view.looper.open)
                }
                #endif
                KeyboardButton(connection: view.connection, looper: view.looper.on, open: openDevices)
            }
            ZoneMap(layout: view.layout, editorOpen: view.editor != nil, send: send)
        }
        .padding(GoKeys.page)
    }
}

/// A header button's face: its symbol and its word, as close as Devices' LED
/// and word (`tight`, not a `Label`'s own gap).
private struct HeaderLabel: View {
    let title: String
    let symbol: String

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            Image(systemName: symbol).accessibilityHidden(true)
            Text(title)
        }
    }
}

#if os(macOS)
/// Opens the Looper's window: lit while it's open. The core asks for it to
/// be opened too, as a preset with loops is picked; the main window keeps
/// the keyboard then, for ↑ and ↓ to go on down the list.
private struct LooperButton: View {
    let open: Bool

    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Button { openWindow(id: LooperWindow.id) } label: {
            HeaderLabel(title: Wording.Window.looper, symbol: Symbol.looper)
        }
        .buttonStyle(QuietButtonStyle(on: open, compact: true))
        .fixedSize()
        .help(Wording.Presets.looperTip)
        .onChange(of: open) { _, open in
            // Opened by hand (here, the menu), it's there already.
            guard open, !LooperWindow.isShown else { return }
            KeepKey.keep { openWindow(id: LooperWindow.id) }
        }
    }
}
#endif

/// What can be done to a preset, in the bar's menu and a row's right-click
/// menu: rename it (yours only: one of the app's is never renamed, D-76),
/// revert it once changed, and in a row, update or delete yours.
struct PresetActions: View {
    let mine: Uuid?
    let revertible: Bool
    var inRow = false
    let send: (Event) -> Void
    /// Asks for the new name of yours.
    let rename: (Uuid) -> Void

    var body: some View {
        if let mine {
            Button(Wording.Item.rename) { rename(mine) }
            if inRow {
                Divider()
                Button(Wording.Presets.updateWithWhatsPlaying) { send(.updatePreset(mine)) }
            }
        }
        if revertible {
            Button(Wording.Presets.revertToSaved) { send(.revert) }
        }
        if inRow, let mine {
            Divider()
            Button(Wording.Item.delete, role: .destructive) { send(.deletePreset(mine)) }
        }
    }
}

/// The preset: its name, opening a menu to start a new one, save it as a
/// new preset, rename it or revert it; Save beside it once it's changed.
struct ArrangementBar: View {
    let view: ViewModel
    let send: (Event) -> Void

    @State private var renaming: Uuid?
    @State private var name = ""

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Menu {
                // A clean slate; the core asks first if there's anything to save.
                Button(Wording.Item.new) { send(.newPreset(nil)) }
                Divider()
                Button(Wording.MenuBar.saveAsNewPreset) { send(.namePreset(true)) }
                if let loaded = view.loaded {
                    PresetActions(mine: loaded.mine, revertible: loaded.edited, send: send) {
                        name = loaded.name
                        renaming = $0
                    }
                }
            } label: {
                HStack(spacing: GoKeys.tight) {
                    Image(systemName: Symbol.presets).icon(.inline)
                    Text(view.loaded?.name ?? Wording.Presets.notSaved)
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
            .help(Wording.Presets.presetTip)
            .accessibilityLabel(Wording.Presets.presetLabel(view.loaded?.name))
            if let loaded = view.loaded, loaded.edited {
                // Yours is updated; one of the app's is saved as a new one (D-76).
                let yours = loaded.mine != nil
                Button(Wording.Item.save) { send(.save) }
                    .buttonStyle(PadButtonStyle(size: .compact))
                    .help(yours ? Wording.Presets.updateTip(loaded.name) : Wording.Presets.saveAsNewTip(loaded.name))
                    .accessibilityHint(yours ? Wording.Presets.updates(loaded.name) : Wording.Presets.savesAsNew)
            }
            Spacer(minLength: 0)
        }
        // A new preset's name, while the core asks for one: its sounds'
        // names to start from.
        .nameAlert(
            Wording.Presets.saveAsNew,
            item: Binding(get: { view.naming ? true : nil }, set: { if $0 == nil { send(.namePreset(false)) } }),
            name: $name,
            action: Wording.Item.save
        ) { _, name in send(.savePreset(name: name)) }
        // Before a new preset or another one recalled, while what's playing
        // has unsaved changes. Each button answers; Escape is Cancel.
        .alert(unsavedTitle, isPresented: Binding(get: { view.unsaved }, set: { _ in })) {
            Button(Wording.Item.save) { send(.unsaved(.save)) }
            Button(Wording.Presets.dontSave, role: .destructive) { send(.unsaved(.discard)) }
            Button(Wording.Item.cancel, role: .cancel) { send(.unsaved(.cancel)) }
        } message: {
            Text(Wording.Presets.unsavedMessage)
        }
        .onChange(of: view.naming) { _, naming in
            if naming { name = view.presetName }
        }
        .renamePresetAlert(renaming: $renaming, name: $name, send: send)
    }

    /// The question about unsaved changes: to your preset loaded, or to
    /// save them as a new one.
    private var unsavedTitle: String {
        Wording.Presets.unsavedTitle(view.loaded.flatMap { $0.mine == nil ? nil : $0.name })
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
        action: String = Wording.Presets.rename,
        placeholder: String = Wording.Presets.name,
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

    /// Rename Preset, while `renaming` holds one of the person's presets.
    func renamePresetAlert(renaming: Binding<Uuid?>, name: Binding<String>, send: @escaping (Event) -> Void) -> some View {
        nameAlert(Wording.Presets.renamePreset, item: renaming, name: name) { id, name in
            send(.renamePreset(id: id, name: name))
        }
    }
}


// MARK: - Target

/// Over the list: an error, if there is one, and the search. With no
/// buttons: ↑ and ↓ step the selected part's sound (the Part menu has the
/// rest).
struct TargetBar: View {
    let view: ViewModel
    /// The search field has the keyboard: ↑ and ↓ reach the list through
    /// the field's own key handling, then.
    var searching: FocusState<Bool>.Binding
    let send: (Event) -> Void
    /// A knob has the keyboard: ↑ and ↓ are its, then.
    @FocusedValue(\.knob) private var knob

    var body: some View {
        VStack(spacing: GoKeys.page) {
            switch view.kept {
            case .byNewerBuild: StatusLine(status: Wording.keptByNewer)
            case .putAside: StatusLine(status: Wording.keptPutAside)
            case .saved: EmptyView()
            }
            if let status = view.status {
                StatusLine(status: status.message) { send(.dismissStatus) }
            }
            if let notice = view.notice {
                NoticeLine(notice: notice, undo: { send(.undo) }, dismiss: { send(.dismissNotice) })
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
                // ↑ and ↓ step the selected part's sound through the list,
                // unless a knob has them. ⌘← and ⌘→, the parts' ⌘1 to ⌘7 and
                // ⌥⌘1 to ⌥⌘7 are the Part menu's.
                ZStack {
                    step(.previous, key: .upArrow)
                    step(.next, key: .downArrow)
                }
            }
    }

    /// Off while searching or on a knob: the keys are theirs then.
    private func step(_ event: Event, key: KeyEquivalent) -> some View {
        Button(event == .next ? Wording.MenuBar.nextSound : Wording.MenuBar.previousSound) { send(event) }
            .keyboardShortcut(searching.wrappedValue || knob == true ? nil : KeyboardShortcut(key, modifiers: []))
            .hiddenShortcut()
    }
}
