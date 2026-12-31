import App
import SwiftUI

/// The one screen: the title bar; the arrangement, a lane per part across
/// the keys; then the browser picking sounds (and presets) for the selected
/// part (the tree beside the list; on a narrow screen, one at
/// a time), with the Edit panel beside it while it's open (a sheet on a
/// narrow screen).
/// Everything it shows comes from the core's view model; taps become events.
struct BrowserScreen: View {
    let view: ViewModel
    let send: (Event) -> Void

    /// iPhone: the keyboard sheet waits for the Edit sheet to close, as
    /// one sheet can't open over another from the same screen.
    @State private var devicesAfterEditor = false
    /// iPhone and narrow iPad: the Edit panel is a sheet.
    @State private var editorIsSheet = false
    /// Narrow screens: the list is showing, rather than the tree.
    @State private var showingList = false
    /// The search field has the keyboard: ↑ and ↓ reach the list through
    /// its own key handling then, and ⌘← and ⌘→ move its cursor.
    @FocusState private var searching: Bool
    /// What the menu bar does in this window.
    @State private var commands = MainWindowCommands()
    /// iPhone and iPad: the screen's width, for its layout.
    @State private var width: CGFloat = 0

    /// Below this width (iPhone, narrow iPad), the tree and the list take
    /// turns.
    private static let splitWidth: CGFloat = 620
    /// From this width (iPad), the Edit panel sits beside the list.
    private static let inspectorWidth: CGFloat = 900

    /// The tree beside the list, and the Edit panel beside them while
    /// open. The Mac always uses it (its window is
    /// kept wide enough): swapping layouts while resizing tears the list's
    /// table view down mid-layout, which AppKit flags as reentrant and can
    /// crash.
    private func split(inspector: Bool) -> some View {
        SplitLayout(tree: GoKeys.tree, listMin: GoKeys.listMin, editorMin: GoKeys.editorMin, gap: GoKeys.frame) {
            PlaceTree(view: view, send: send) {}
                .panel()
            VStack(spacing: 0) {
                TargetBar(view: view, searching: $searching, send: send)
                ListColumn(view: view, send: send)
            }
            .panel()
            if inspector, let editor = view.editor {
                EditorPanel(editor: editor, waves: view.waves, ticks: view.layout.ticks, connect: openDevices, editorWindowOpen: view.editorWindow != nil, effectsOpen: view.effectsSheet != nil, send: send)
                    .panel()
            }
        }
    }

    var body: some View {
        // Panels set into the keyboard's red body, as its black panel is (or
        // into a dark one).
        VStack(spacing: GoKeys.frame) {
            Arrangement(view: view, send: send, openDevices: openDevices)
                .panel()
                #if os(iOS)
                // On the arrangement, not beside the keyboard sheet's: one
                // view's two sheets can clash. (The Mac's Effects is a
                // window.)
                .sheet(isPresented: Binding(
                    get: { view.effectsSheet != nil },
                    set: { if !$0, view.effectsSheet != nil { send(.showEffects(false)) } }
                )) {
                    if let effects = view.effectsSheet {
                        EffectsSheet(effects: effects, send: send) { send(.showEffects(false)) }
                    }
                }
                #endif
            #if os(macOS)
            split(inspector: true)
            #else
            let inspector = width >= Self.inspectorWidth
            Group {
                if width >= Self.splitWidth {
                    split(inspector: inspector)
                } else {
                    VStack(spacing: 0) {
                        TargetBar(view: view, searching: $searching, send: send)
                        if showingList {
                            PlaceHeader(view: view) { showingList = false }
                            ListColumn(view: view, send: send)
                        } else {
                            PlaceTree(view: view, send: send) { showingList = true }
                        }
                    }
                    .panel()
                }
            }
            .onChange(of: inspector, initial: true) { _, inspector in editorIsSheet = !inspector }
            .sheet(isPresented: Binding(
                get: { !inspector && view.editor != nil },
                // Closed by the person, not by the window growing past the
                // width where the panel sits beside the list.
                set: { if !$0, view.editor != nil, !inspector { send(.toggleEditor) } }
            ), onDismiss: {
                if devicesAfterEditor {
                    devicesAfterEditor = false
                    send(.showKeyboard(true))
                }
            }) {
                if let editor = view.editor {
                    EditorPanel(editor: editor, waves: view.waves, ticks: view.layout.ticks, connect: openDevices, editorWindowOpen: view.editorWindow != nil, effectsOpen: view.effectsSheet != nil, send: send)
                        .presentationDetents([.medium, .large])
                        .presentationBackgroundInteraction(.enabled(upThrough: .medium))
                }
            }
            #endif
        }
        #if os(iOS)
        .measuredWidth($width)
        #endif
        .padding(GoKeys.frame)
        // Under the Mac's hidden title bar too: the traffic lights sit on
        // the frame.
        .goKeysWindow(on: GoKeys.look.frame)
        // The menu bar's preset, search and part items, while this window
        // is in front with no sheet or name asked for over it. The same
        // object each render, so the menus aren't rebuilt (invariant 33).
        .focusedSceneValue(\.mainWindow, view.keyboard == nil && !view.naming && !view.unsaved ? commands : nil)
        .onAppear {
            let searching = $searching
            commands.searchSounds = { searching.wrappedValue = true }
        }
        .onChange(of: view.query) { _, query in
            // Typing on the tree shows what it finds.
            if !query.isEmpty { showingList = true }
        }
        .sheet(isPresented: Binding(
            get: { view.keyboard != nil },
            set: { if !$0, view.keyboard != nil { send(.showKeyboard(false)) } }
        )) {
            DevicesSheet(view: view, send: send) { send(.showKeyboard(false)) }
        }
    }

    /// Opens the keyboard sheet; on iPhone, once the Edit sheet has closed.
    private func openDevices() {
        if editorIsSheet, view.editor != nil {
            devicesAfterEditor = true
            send(.toggleEditor)
        } else {
            send(.showKeyboard(true))
        }
    }
}

/// The tree, the list and, while it's open, the Edit panel, side by side.
/// The tree at a fixed width; the Edit panel three fifths of the window,
/// room for the Layers tab's diagram and the cards, but never narrower than
/// its tab row (the window's minimum keeps that in view); the list what
/// they leave.
/// The sizes are values, so another Text Size lays them out at once: a
/// `containerRelativeFrame` works its width out again only when the window
/// is resized.
private struct SplitLayout: SwiftUI.Layout {
    let tree: CGFloat
    let listMin: CGFloat
    let editorMin: CGFloat
    let gap: CGFloat

    private func widths(_ width: CGFloat, count: Int) -> [CGFloat] {
        guard count > 2 else { return [tree, max(width - tree - gap, listMin)] }
        // Of the window: this and the frame either side.
        let share = (width + 2 * gap) * 3 / 5
        let editor = max(min(share, width - tree - listMin - 2 * gap), editorMin)
        return [tree, max(width - tree - editor - 2 * gap, listMin), editor]
    }

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let least = tree + gap + listMin + (subviews.count > 2 ? gap + editorMin : 0)
        let size = proposal.replacingUnspecifiedDimensions(by: CGSize(width: least, height: 0))
        return CGSize(width: max(size.width, least), height: size.height)
    }

    func placeSubviews(in bounds: CGRect, proposal _: ProposedViewSize, subviews: Subviews, cache _: inout ()) {
        var x = bounds.minX
        for (subview, width) in zip(subviews, widths(bounds.width, count: subviews.count)) {
            subview.place(at: CGPoint(x: x, y: bounds.minY), proposal: ProposedViewSize(width: width, height: bounds.height))
            x += width + gap
        }
    }
}

// MARK: - Devices button

/// Which keyboard sounds go to, with its LED; opens the Devices sheet.
struct KeyboardButton: View {
    let connection: ConnectionView
    /// Whether a MIDI device may lead the Looper: the P-6's card is there too.
    var externalMidi = false
    let open: () -> Void

    var body: some View {
        Button(action: open) {
            HStack(spacing: GoKeys.tight) {
                LedDot(color: connection.state.led)
                Text(Wording.devices)
            }
        }
        .buttonStyle(QuietButtonStyle(compact: true))
        .help(Wording.devicesTip(connection.label, externalMidi: externalMidi))
        .accessibilityLabel(Wording.devices)
        .accessibilityValue(connection.label)
    }
}

extension DeviceState {
    /// The LED colour for a connection.
    var led: Color {
        switch self {
        case .connected: GoKeys.green
        case .connecting: GoKeys.amber
        case .disconnected: GoKeys.red
        }
    }
}

/// The main window, for the menu bar: its File, Edit ▸ Search Sounds and
/// Part items act only while it's in front (D-70). The same object for the
/// window's life, compared by identity, so publishing it again after a
/// render changes nothing.
@MainActor
final class MainWindowCommands: Equatable {
    /// Puts the keyboard in the search field.
    var searchSounds: () -> Void = {}

    nonisolated static func == (lhs: MainWindowCommands, rhs: MainWindowCommands) -> Bool {
        lhs === rhs
    }
}

extension FocusedValues {
    /// The main window, in front with nothing over it.
    @Entry var mainWindow: MainWindowCommands?
}
