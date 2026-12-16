import App
import SwiftUI

@main
struct GoVoicesApp: App {
    /// The core's view model, field by field: each window and menu reads
    /// only its own (D-63).
    @State private var store: ViewStore
    @State private var pairing: Pairing
    /// The Mac's Text Size and Theme.
    @State private var appearance = Appearance.shared
    /// Whether the app is in front: leaving, what waits to be saved is.
    @Environment(\.scenePhase) private var phase
    #if os(macOS)
    /// A text field typed in: ⌘Z is its own while it has typing to undo.
    @State private var field = FieldUndo()
    #endif

    init() {
        let pairing = Pairing()
        let core = Core(handler: MidiShell(pairing: pairing))
        #if os(macOS)
        core.update(.start(platform: .mac))
        #else
        core.update(.start(platform: .ios))
        #endif
        let store = ViewStore(core: core)
        _store = State(initialValue: store)
        _pairing = State(initialValue: pairing)
        #if os(macOS)
        // One main window: no tabs, so View and Window lose Show Tab Bar,
        // Show All Tabs and Merge All Windows.
        NSWindow.allowsAutomaticWindowTabbing = false
        // Changes are written a moment after they're made: what waits is
        // written now, before the app goes. On the main thread, at once.
        NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: nil
        ) { _ in
            MainActor.assumeIsolated { store.send(.saveNow) }
        }
        #endif
        GoKeys.registerFonts()
    }

    /// A drag on a control ended: Undo takes back each drag on its own.
    private var dragEnded: DragEnded { DragEnded { [store] in store.send(.dragEnded) } }

    /// Reads nothing of the store: each scene's root and the menus do,
    /// so a render redraws only what shows what changed.
    var body: some Scene {
        WindowGroup(Wording.appName) {
            MainWindow(store: store)
                .environment(\.dragEnded, dragEnded)
                // Changes are written a moment after they're made: what
                // waits is written now, as the app goes to the background
                // (where iOS may end it without a word).
                .onChange(of: phase) { _, phase in
                    if phase != .active { store.send(.saveNow) }
                }
                #if os(iOS)
                .sheet(isPresented: $pairing.isPresented) {
                    PairingSheet { pairing.isPresented = false }
                        .ignoresSafeArea()
                }
                #else
                // Wide enough for the tree, list and Edit panel at the Text
                // Size chosen.
                .frame(minWidth: GoKeys.windowMin, minHeight: WindowSize.mainMinHeight)
                #endif
        }
        #if os(macOS)
        .defaultSize(WindowSize.main)
        .windowStyle(.hiddenTitleBar)
        .commands {
            AppCommands(store: store, field: field, appearance: appearance)
        }
        #endif

        #if os(macOS)
        Window("About Go:Voices", id: "about") {
            AboutRoot(store: store)
                .frame(width: WindowSize.about)
                .fixedSize(horizontal: false, vertical: true)
                .closeButtonOnly()
        }
        .windowResizability(.contentSize)
        .windowStyle(.hiddenTitleBar)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.effects, id: EffectsWindow.id) {
            EffectsRoot(store: store)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.effects)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window("Editor", id: EditorWindow.id) {
            EditorRoot(store: store)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.editor)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.looper, id: LooperWindow.id) {
            LooperRoot(store: store)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.looper)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.help, id: "help") {
            HelpRoot(store: store)
                // Opens as wide as its cards and their margins, at the text
                // size in use.
                .toolWindow(WindowSize.Tool(minWidth: WindowSize.helpMinWidth, width: HelpView.width))
                .closeButtonOnly()
        }
        .commandsRemoved()
        #endif
    }
}

#if os(macOS)
extension View {
    /// Its window's minimise and zoom buttons greyed out, close alone
    /// working, as for a panel (Help, About). Its edges still resize it.
    func closeButtonOnly() -> some View {
        background(WindowButtons())
    }
}

/// Reaches the window it's in, once it's there, to turn off its minimise
/// and zoom buttons.
private struct WindowButtons: NSViewRepresentable {
    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        DispatchQueue.main.async {
            guard let window = view.window else { return }
            window.standardWindowButton(.miniaturizeButton)?.isEnabled = false
            window.standardWindowButton(.zoomButton)?.isEnabled = false
            // Not into full screen either, which the zoom button would offer.
            window.collectionBehavior.insert(.fullScreenNone)
        }
        return view
    }

    func updateNSView(_ nsView: NSView, context: Context) {}
}

#endif
