import App
import SwiftUI

/// The Kit tab, for a part playing a drum kit. On the Mac, the kit is
/// edited in the Drum Kit Editor: the tab names the kit, says what's changed,
/// and opens it. Elsewhere, the kit is edited here.
struct KitContent: View {
    let kit: KitView
    let send: (Event) -> Void
    #if os(macOS)
    @Environment(\.openWindow) private var openWindow
    #endif

    private var edited: Int { kit.pads.filter(\.edited).count }

    var body: some View {
        #if os(macOS)
        VStack(alignment: .leading, spacing: GoKeys.section) {
            Card(title: kit.name.isEmpty ? "Drum Kit" : kit.name, icon: "square.grid.3x3") {
                CardRow(title: summary) {
                    Button("Open Drum Kit Editor") { openWindow(id: EditorWindow.id) }
                        .buttonStyle(FlatButtonStyle())
                }
            }
        }
        .settingsRule()
        #else
        VStack(alignment: .leading, spacing: FlowGrid.gap) {
            KeyPads(pads: kit.pads, whole: kit.whole, copied: kit.copied, send: send)
            KeySettings(kit: kit, send: send).settingsRule()
        }
        #endif
    }

    private var summary: String {
        let drums = "\(kit.pads.filter(\.drum).count) drums"
        switch edited {
        case 0: return "\(drums), as the kit has them."
        case 1: return "\(drums), 1 changed."
        default: return "\(drums), \(edited) changed."
        }
    }
}
