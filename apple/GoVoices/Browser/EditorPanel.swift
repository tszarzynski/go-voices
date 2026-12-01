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
                .opacity(editor.edited ? 1 : GoKeys.disabled)
            }
            .padding(GoKeys.page)
            .background(GoKeys.panel)
            ScrollView {
                Group {
                    if let layers = editor.layers {
                        LayersContent(layers: layers, ticks: ticks, send: send)
                    } else if let sound = editor.sound {
                        SoundContent(sound: sound, send: send).settingsRule()
                    } else {
                        ControlGrid(groups: editor.groups, send: send).settingsRule()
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

extension SectionView {
    /// Which run of the list it is: a category can come in several runs,
    /// so its title and first sound.
    var key: String { "\(title)·\(rows.first?.id ?? 0)" }
}
