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

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: GoKeys.gap) {
                ToggleGroup {
                    ForEach(editor.tabs, id: \.tab) { tab in
                        Button(tab.tab.label) { send(.showTab(tab.tab)) }
                            .buttonStyle(EditPadStyle(on: tab.selected))
                            .help(tip(tab.tab.help, "Click to show it."))
                            .accessibilityAddTraits(tab.selected ? .isSelected : [])
                    }
                }
                .fixedSize()
                // What it edits, for VoiceOver: the lit lane shows it. On the tabs alone, so the controls keep their own names.
                .accessibilityElement(children: .contain)
                .accessibilityLabel(editor.title)
                // What the tab changes, and whether a new sound keeps it:
                // beside the tabs, giving the settings the line.
                Text(editor.scope).goKeys(.detail, color: GoKeys.dim)
                    .lineLimit(1)
                    .truncationMode(.middle)
                    .help(editor.scope)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .layoutPriority(-1)
                // Closed with Edit, on the lit lane.
                Button("Reset") { send(.resetEditor) }
                .help(tip("Puts this tab's settings back as they were.", "Click to reset them."))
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
                    } else {
                        VStack(alignment: .leading, spacing: GoKeys.section) {
                            if !editor.changed.isEmpty {
                                ChangedCard(rows: editor.changed, send: send)
                            }
                            ControlGrid(groups: editor.groups, send: send)
                        }
                        .settingsRule()
                    }
                }
                .padding(GoKeys.page)
            }
        }
        .background(GoKeys.panel)
        .sheet(isPresented: Binding(get: { waves != nil }, set: { if !$0 { send(.searchWaves(nil)) } })) {
            if let waves { WavePicker(picker: waves, send: send) }
        }
    }
}

/// The part's changed settings, over its cards while there are any: each
/// with its value and a button to put it back.
struct ChangedCard: View {
    let rows: [ChangedView]
    let send: (Event) -> Void

    var body: some View {
        Card(title: "Changed") {
            Rows {
                ForEach(rows, id: \.setting) { row in
                    ChangedRow(row: row) { send(row.setting.reset) }
                }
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
