import App
import SwiftUI

/// The Drum Kit tab, where there's no Drum Kit Editor window (not on the
/// Mac): the part's kit as pads, and the key shown's settings; or why it
/// isn't shown yet.
struct KitContent: View {
    let tab: KitTabView
    /// Opens the keyboards sheet, while there's no keyboard to read from.
    let connect: () -> Void
    let send: (Event) -> Void

    var body: some View {
        if let status = tab.status {
            SoundStatus(status: status, connect: connect)
        } else if let kit = tab.kit {
            VStack(alignment: .leading, spacing: FlowGrid.gap) {
                KeyPads(pads: kit.pads, copied: kit.copied, whole: kit.whole, send: send)
                KeySettings(kit: kit, send: send).settingsRule()
            }
        }
    }
}
