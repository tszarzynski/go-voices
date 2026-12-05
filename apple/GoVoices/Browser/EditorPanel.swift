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
    /// Opens the keyboards sheet, as the keyboard button does.
    let connect: () -> Void
    let send: (Event) -> Void

    /// A kit is edited in its own window, beside this one.
    #if os(macOS)
    static let kitWindow = true
    #else
    static let kitWindow = false
    #endif

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: GoKeys.gap) {
                ToggleGroup {
                    ForEach(editor.tabs, id: \.tab) { tab in
                        Button(tab.tab.label(kit: editor.kit)) { send(.showTab(tab.tab)) }
                            .buttonStyle(EditPadStyle(on: tab.selected))
                            .help(tip(tab.tab.help(kit: editor.kit), "Click to show it."))
                            .accessibilityAddTraits(tab.selected ? .isSelected : [])
                    }
                }
                .fixedSize()
                // What it edits, for VoiceOver: the lit lane shows it. On the tabs alone, so the controls keep their own names.
                .accessibilityElement(children: .contain)
                .accessibilityLabel(editor.title)
                // The tabs' tooltips say what each edits and whether a new
                // sound keeps it; the row is the buttons' room.
                Spacer(minLength: 0)
                // Held: the sound as it was made, without the edits.
                Button("Compare") {}
                    .buttonStyle(ComparePadStyle(on: editor.comparing) { send(.compare($0)) })
                    .help(tip("Compare: hear the sound as it was made.", "Hold to hear it without your changes; let go to hear them again."))
                    .disabled(!editor.compare)
                    .inactive(!editor.compare)
                    .accessibilityLabel("Compare")
                    .accessibilityAction { send(.compare(!editor.comparing)) }
                // Closed with Edit, on the lit lane.
                let tab = editor.tabs.first(where: \.selected)?.tab ?? .part
                Button(tab.resetLabel(kit: editor.kit)) { send(.resetEditor) }
                .help(tip(tab.resetHelp, "Click to reset them."))
                .accessibilityLabel(tab.resetLabel(kit: editor.kit))
                .buttonStyle(EditPadStyle())
                .disabled(!editor.edited)
                .inactive(!editor.edited)
            }
            .padding(GoKeys.page)
            .background(GoKeys.panel)
            ScrollView {
                Group {
                    if let layers = editor.layers {
                        LayersContent(layers: layers, ticks: ticks, connect: connect, send: send)
                    } else if let changes = editor.changed {
                        ChangedContent(changes: changes, send: send)
                    } else {
                        VStack(alignment: .leading, spacing: GoKeys.section) {
                            ControlGrid(groups: editor.groups, send: send)
                            // Its effect and sends are set in Effects.
                            Card(title: "Effects", icon: "wand.and.rays") {
                                CardRow(title: editor.effects) {
                                    EffectsButton(send: send) { Text("Open Effects") }
                                        .buttonStyle(FlatButtonStyle())
                                }
                            }
                        }
                        .settingsRule()
                    }
                }
                .padding(GoKeys.page)
            }
        }
        .background(GoKeys.panel)
        // A kit key's wave is chosen in the Kit window, on the Mac.
        .sheet(isPresented: Binding(get: { waves.map { !$0.kit || !Self.kitWindow } ?? false }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }
}

/// The Changed tab: the part's changed settings and its layers', under
/// their headings when there are both, or a line saying there are none.
struct ChangedContent: View {
    let changes: ChangesView
    let send: (Event) -> Void

    var body: some View {
        // Headings when more than one list has changes.
        let lists = [changes.part, changes.layers, changes.kit].filter { !$0.isEmpty }.count
        let both = lists > 1
        if lists == 0 {
            Text("Nothing changed from the sound.").goKeys(.detail, color: GoKeys.dim)
                .frame(maxWidth: .infinity, alignment: .leading)
        } else {
            VStack(alignment: .leading, spacing: GoKeys.section) {
                ChangedList(title: both ? "Part" : nil, rows: changes.part, send: send)
                ChangedList(title: both ? "Layers" : nil, rows: changes.layers, send: send)
                ChangedList(title: both ? "Drum Kit" : nil, rows: changes.kit, send: send)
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

    private var list: some View {
        Rows {
            ForEach(rows, id: \.change) { row in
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
                Image(systemName: "arrow.uturn.backward")
                    .font(.system(size: GoKeys.t(11), weight: .bold))
            }
            .buttonStyle(EditPadStyle(icon: true))
            .help(tip("\(row.label): \(row.text).", "\(Wording.tap) to put it back."))
            .accessibilityLabel("Reset \(row.label)")
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.tight)
        .frame(minHeight: GoKeys.row)
    }
}

/// The Compare pad: silver while it's held. Reports each press and
/// release, a cancelled press too, as `isPressed` goes back to false.
struct ComparePadStyle: ButtonStyle {
    let on: Bool
    let pressed: (Bool) -> Void

    func makeBody(configuration: Configuration) -> some View {
        EditPadStyle(on: on || configuration.isPressed).makeBody(configuration: configuration)
            .onChange(of: configuration.isPressed) { _, isPressed in pressed(isPressed) }
    }
}
