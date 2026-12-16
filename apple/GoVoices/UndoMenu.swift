#if os(macOS)
import App
import AppKit
import SwiftUI

/// The text field being typed in, as macOS has it: while one has the
/// keyboard and typing to undo or redo, Edit ▸ Undo and Redo are its own
/// ("Undo Typing"); once it has none, or another control has the keyboard,
/// they're the app's. Read from AppKit itself (the key window's first
/// responder, the field's undo history), as each changes.
@MainActor @Observable
final class FieldUndo {
    /// What the field's Undo and Redo would do, if it can.
    private(set) var undo: String?
    private(set) var redo: String?

    @ObservationIgnored private var firstResponder: NSKeyValueObservation?
    @ObservationIgnored private var observers: [NSObjectProtocol] = []

    init() {
        let center = NotificationCenter.default
        // Another window in front: its first responder followed instead.
        let windows: [Notification.Name] = [
            NSWindow.didBecomeKeyNotification,
            NSWindow.didResignKeyNotification,
        ]
        // Typing, or its undo or redo: the field's history read again.
        let history: [Notification.Name] = [
            .NSUndoManagerCheckpoint,
            .NSUndoManagerDidCloseUndoGroup,
            .NSUndoManagerDidUndoChange,
            .NSUndoManagerDidRedoChange,
        ]
        observers = windows.map { name in
            center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.watchKeyWindow() }
            }
        } + history.map { name in
            center.addObserver(forName: name, object: nil, queue: .main) { [weak self] _ in
                MainActor.assumeIsolated { self?.refresh() }
            }
        }
    }

    /// The field being typed in, if one is: AppKit's field editor, the
    /// key window's first responder while a text field has the keyboard.
    var manager: UndoManager? {
        (NSApp.keyWindow?.firstResponder as? NSTextView)?.undoManager
    }

    /// Follows the key window's first responder, then reads the field's
    /// undo history again.
    private func watchKeyWindow() {
        firstResponder = NSApp.keyWindow?.observe(\.firstResponder) { [weak self] _, _ in
            MainActor.assumeIsolated { self?.refresh() }
        }
        refresh()
    }

    private func refresh() {
        let manager = manager
        let undo = manager?.canUndo == true ? manager?.undoMenuItemTitle : nil
        let redo = manager?.canRedo == true ? manager?.redoMenuItemTitle : nil
        if undo != self.undo { self.undo = undo }
        if redo != self.redo { self.redo = redo }
    }
}

/// Edit ▸ Undo and Redo: a text field's own while it's typed in and has
/// typing to take back; else the app's, saying what they'd do ("Undo Pick
/// Sound"), greyed out with nothing to undo or redo.
struct UndoButtons: View {
    /// Reads only Undo's and Redo's labels.
    let store: ViewStore
    let field: FieldUndo

    var body: some View {
        Button(field.undo ?? Wording.Item.undo(store.undo)) {
            // As things are now, whatever the title last read.
            if let manager = field.manager, manager.canUndo {
                manager.undo()
            } else {
                store.send(.undo)
            }
        }
        .keyboardShortcut("z", modifiers: .command)
        .disabled(field.undo == nil && store.undo == nil)
        Button(field.redo ?? Wording.Item.redo(store.redo)) {
            if let manager = field.manager, manager.canRedo {
                manager.redo()
            } else {
                store.send(.redo)
            }
        }
        .keyboardShortcut("z", modifiers: [.command, .shift])
        .disabled(field.redo == nil && store.redo == nil)
    }
}
#endif
