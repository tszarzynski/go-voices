import App
import SwiftUI

/// The Edit panel, beside the list: the selected part's settings, or its
/// layers. It follows the part selected.
struct EditorPanel: View {
    let editor: EditorView
    /// The wave picker, while it's showing.
    let waves: WavePickerView?
    /// The octaves marked on the keys, as under the lanes.
    let ticks: [NoteTick]
    /// Opens the keyboards sheet, as the Devices button does.
    let connect: () -> Void
    /// The editor window and Effects, while open (from here or the menu
    /// bar): their openers lit.
    var editorWindowOpen = false
    var effectsOpen = false
    let send: (Event) -> Void

    /// A sound's layers or kit are edited in the editor window, beside this
    /// one.
    #if os(macOS)
    static let editorWindow = true
    #else
    static let editorWindow = false
    #endif

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: GoKeys.gap) {
                ToggleGroup {
                    ForEach(editor.tabs, id: \.tab) { tab in
                        Button(tab.tab.label(kit: editor.kit)) { send(.showTab(tab.tab)) }
                            .buttonStyle(QuietButtonStyle(on: tab.selected))
                            .help(tip(tab.tab.help(kit: editor.kit), Wording.Editor.tabHow))
                            .selectedTrait(tab.selected)
                    }
                }
                .fixedSize()
                // What it edits, for VoiceOver: the lit lane shows it. On the tabs alone, so the controls keep their own names.
                .accessibilityElement(children: .contain)
                .accessibilityLabel(editor.title)
                // The tabs' tooltips say what each edits and whether a new
                // sound keeps it; the row is the buttons' room.
                Spacer(minLength: 0)
                CompareButton(compare: editor.compare, send: send)
                // Closed with Edit, on the lit lane.
                let tab = editor.tabs.first(where: \.selected)?.tab ?? .part
                ResetButton(tab.resetLabel(kit: editor.kit), edited: editor.edited,
                            tip: tip(tab.resetHelp, Wording.resetThem)) { send(.resetEditor) }
            }
            .padding(GoKeys.page)
            Scroller(fills: true) {
                Group {
                    if let layers = editor.layers {
                        if let status = layers.status {
                            SoundStatus(status: status, connect: connect)
                        } else {
                            LayersContent(layers: layers, ticks: ticks, send: send)
                        }
                    } else if let kit = editor.drumKit {
                        KitContent(tab: kit, connect: connect, send: send)
                    } else if let changes = editor.changed {
                        // Redrawn only when its rows change: not for each
                        // drum hit while a kit follows the keys.
                        ChangedContent(changes: changes, send: send).equatable()
                    } else {
                        VStack(alignment: .leading, spacing: GoKeys.section) {
                            ControlGrid(groups: editor.groups, send: send)
                            #if os(macOS)
                            // Its layers or kit are edited in their own
                            // window.
                            if !editor.layersLine.isEmpty {
                                WindowCard(title: Wording.Window.layers, icon: Symbol.layers, line: editor.layersLine, open: editorWindowOpen) {
                                    EditorWindowButton(window: Wording.Window.layersEditor)
                                }
                            }
                            if !editor.kitLine.isEmpty {
                                WindowCard(title: Wording.Window.kit, icon: Symbol.kit, line: editor.kitLine, open: editorWindowOpen) {
                                    EditorWindowButton(window: Wording.Window.kitEditor)
                                }
                            }
                            #endif
                            // Its effect and sends are set in Effects.
                            WindowCard(title: Wording.Window.effects, icon: Symbol.effects, line: editor.effects, open: effectsOpen) {
                                EffectsButton(send: send) { Text(Wording.Editor.open(Wording.Window.effects)) }
                            }
                        }
                        .settingsRule()
                    }
                }
                .scrolledPage()
            }
        }
        // Waves are chosen in the editor window, on the Mac.
        .wavePicker(waves, shown: waves != nil && !Self.editorWindow, send: send)
    }
}

/// The Changed tab: the part's changed settings and its layers', under
/// their headings when there are both, or a line saying there are none.
struct ChangedContent: View, Equatable {
    let changes: ChangesView
    let send: (Event) -> Void

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.changes == rhs.changes
    }

    var body: some View {
        // Headings when more than one list has changes.
        let lists = [changes.part, changes.layers, changes.kit].filter { !$0.isEmpty }.count
        let both = lists > 1
        if lists == 0 {
            Text(Wording.Editor.nothingChanged).goKeys(.detail, color: GoKeys.dim)
                .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            VStack(alignment: .leading, spacing: GoKeys.section) {
                ChangedList(title: both ? Wording.Editor.part : nil, rows: changes.part, send: send)
                ChangedList(title: both ? Wording.Window.layers : nil, rows: changes.layers, send: send)
                ChangedList(title: both ? Wording.Window.kit : nil, rows: changes.kit, send: send)
            }
            .settingsRule()
        }
    }
}

/// Changed settings in a well, under a heading if given: each with its
/// value and a button to put it back.
private struct ChangedList: View {
    let title: String?
    let rows: [ChangedView]
    let send: (Event) -> Void

    var body: some View {
        if let title, !rows.isEmpty {
            Card(title: title) { list }
        } else if !rows.isEmpty {
            Well { list }
        }
    }

    /// Laid out as they scroll into view: a kit's can run to hundreds. A
    /// hairline between each, as `Rows` draws.
    private var list: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            ForEach(Array(rows.enumerated()), id: \.element.change) { index, row in
                if index > 0 {
                    Rectangle().fill(GoKeys.panel).frame(height: GoKeys.hairline)
                }
                ChangedRow(row: row) { send(.resetChange(row.change)) }
            }
        }
    }
}

/// One changed setting: its name, its value, and Reset.
private struct ChangedRow: View {
    let row: ChangedView
    let reset: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Text(row.label).goKeys(.row)
            Spacer(minLength: GoKeys.gap)
            Text(row.text).goKeys(.readout, color: GoKeys.text)
            Button(action: reset) {
                Image(systemName: Symbol.reset)
                    .icon(.control)
            }
            .buttonStyle(PadButtonStyle(size: .square))
            .help(Wording.Editor.changeTip(row.label, text: row.text))
            .accessibilityLabel(Wording.Editor.reset(row.label))
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.tight)
        .frame(minHeight: GoKeys.row)
    }
}

/// Compare, in the Edit panel and the editor windows: held, the part plays
/// `what` as it was made, without the edits.
struct CompareButton: View {
    let compare: CompareView
    /// `the sound`, `the kit`.
    var what = Wording.Editor.compared
    /// Compact in a window's header.
    var size = PadButtonStyle.Size.regular
    let send: (Event) -> Void

    var body: some View {
        Button(Wording.Editor.compare) {}
            .buttonStyle(ComparePadStyle(on: compare.held, size: size) { send(.compare($0)) })
            .help(Wording.Editor.compareTip(what))
            .disabled(!compare.available)
            .inactive(!compare.available)
            .accessibilityLabel(Wording.Editor.compare)
            .accessibilityAction { send(.compare(!compare.held)) }
    }
}

/// A Reset pad: does `action` only while there's something to reset, and
/// is faded, not disabled, otherwise, so its tooltip still says why:
/// `tip` while `edited`, "Nothing changed" when not, unless `help` gives
/// both.
struct ResetButton: View {
    let title: String
    let edited: Bool
    let help: String
    /// Compact in a window's header.
    let size: PadButtonStyle.Size
    let action: () -> Void

    init(_ title: String, edited: Bool, tip: String, size: PadButtonStyle.Size = .regular, action: @escaping () -> Void) {
        self.init(title, edited: edited, help: edited ? tip : Wording.nothingChanged, size: size, action: action)
    }

    init(_ title: String, edited: Bool, help: String, size: PadButtonStyle.Size = .regular, action: @escaping () -> Void) {
        self.title = title
        self.edited = edited
        self.help = help
        self.size = size
        self.action = action
    }

    var body: some View {
        Button(title) { if edited { action() } }
            .buttonStyle(PadButtonStyle(size: size))
            .inactive(!edited)
            .help(help)
    }
}

/// The Compare pad: silver while it's held. Reports each press and
/// release, a cancelled press too, as `isPressed` goes back to false.
struct ComparePadStyle: ButtonStyle {
    let on: Bool
    var size = PadButtonStyle.Size.regular
    let pressed: (Bool) -> Void

    func makeBody(configuration: Configuration) -> some View {
        PadButtonStyle(on: on || configuration.isPressed, size: size).makeBody(configuration: configuration)
            .onChange(of: configuration.isPressed) { _, isPressed in pressed(isPressed) }
    }
}
