#if os(macOS)
import App
import AppKit
import SwiftUI

/// Whether text is being typed in a field: from the first change till it
/// ends. While it is, ⌘Z and ⇧⌘Z are the field's own.
@MainActor @Observable
final class Typing {
    private(set) var active = false

    init() {
        let center = NotificationCenter.default
        center.addObserver(forName: NSControl.textDidBeginEditingNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.active = true }
        }
        center.addObserver(forName: NSControl.textDidEndEditingNotification, object: nil, queue: .main) { [weak self] _ in
            MainActor.assumeIsolated { self?.active = false }
        }
    }

    /// The field being typed in: its own undo.
    var undoManager: UndoManager? {
        guard active, let text = NSApp.keyWindow?.firstResponder as? NSTextView else { return nil }
        return text.undoManager
    }
}

/// Edit ▸ Undo and Redo: the app's, saying what they'd do ("Undo Pick
/// Sound"); the field's own while text is typed.
struct UndoButtons: View {
    let view: ViewModel
    let typing: Typing
    let send: (Event) -> Void

    var body: some View {
        Button(typing.active ? Wording.Item.undo : Wording.Item.undo(view.undo)) {
            if let text = typing.undoManager {
                text.undo()
            } else {
                send(.undo)
            }
        }
        .keyboardShortcut("z", modifiers: .command)
        .disabled(!typing.active && view.undo == nil)
        Button(typing.active ? Wording.Item.redo : Wording.Item.redo(view.redo)) {
            if let text = typing.undoManager {
                text.redo()
            } else {
                send(.redo)
            }
        }
        .keyboardShortcut("z", modifiers: [.command, .shift])
        .disabled(!typing.active && view.redo == nil)
    }
}
#endif
