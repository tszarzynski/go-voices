#if os(macOS)
import App
import SwiftUI

/// Edit ▸ Undo and Redo: the app's, always, saying what they'd do ("Undo
/// Pick Sound"); greyed out with nothing to undo or redo.
struct UndoButtons: View {
    let view: ViewModel
    let send: (Event) -> Void

    var body: some View {
        Button(Wording.Item.undo(view.undo)) { send(.undo) }
            .keyboardShortcut("z", modifiers: .command)
            .disabled(view.undo == nil)
        Button(Wording.Item.redo(view.redo)) { send(.redo) }
            .keyboardShortcut("z", modifiers: [.command, .shift])
            .disabled(view.redo == nil)
    }
}
#endif
