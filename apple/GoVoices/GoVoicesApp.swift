import App
import SwiftUI

@main
struct GoVoicesApp: App {
    @State private var core: Core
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
        _core = State(initialValue: core)
        _pairing = State(initialValue: pairing)
        #if os(macOS)
        // Changes are written a moment after they're made: what waits is
        // written now, before the app goes. On the main thread, at once.
        NotificationCenter.default.addObserver(
            forName: NSApplication.willTerminateNotification, object: nil, queue: nil
        ) { _ in
            MainActor.assumeIsolated { core.update(.saveNow) }
        }
        #endif
        GoKeys.registerFonts()
    }

    /// A drag on a control ended: Undo takes back each drag on its own.
    private var dragEnded: DragEnded { DragEnded { [core] in core.update(.dragEnded) } }

    var body: some Scene {
        WindowGroup(Wording.appName) {
            BrowserScreen(view: core.view, send: core.update)
                .environment(\.dragEnded, dragEnded)
                // Changes are written a moment after they're made: what
                // waits is written now, as the app goes to the background
                // (where iOS may end it without a word).
                .onChange(of: phase) { _, phase in
                    if phase != .active { core.update(.saveNow) }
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
            // One window, one keyboard: ⌘N starts a new preset instead.
            CommandGroup(replacing: .newItem) {}
            CommandGroup(replacing: .undoRedo) {
                UndoButtons(view: core.view, field: field, send: core.update)
            }
            CommandGroup(after: .toolbar) {
                Picker("Text Size", selection: $appearance.size) {
                    ForEach(TextSize.allCases) { Text($0.label).tag($0) }
                }
                Button("Smaller") { appearance.size = .compact }
                    .keyboardShortcut("-", modifiers: .command)
                    .disabled(appearance.size == .compact)
                Button("Bigger") { appearance.size = .comfortable }
                    // ⌘= and ⌘+ alike, as in other Mac apps.
                    .keyboardShortcut("=", modifiers: .command)
                    .disabled(appearance.size == .comfortable)
                Divider()
                Picker("Theme", selection: $appearance.look) {
                    ForEach(Look.allCases) { Text($0.label).tag($0) }
                }
                Divider()
            }
            CommandGroup(before: .windowList) {
                // The part being edited's: a kit's, or a sound's layers.
                OpenWindowButton(title: core.view.editingKit ? Wording.Window.kitEditor : Wording.Window.layersEditor, id: EditorWindow.id)
                    .keyboardShortcut("l", modifiers: .command)
                OpenWindowButton(title: Wording.Window.effects, id: EffectsWindow.id)
                // Only while it's switched on, in About.
                if core.view.looper.on {
                    OpenWindowButton(title: Wording.Window.looper, id: LooperWindow.id)
                        .keyboardShortcut("l", modifiers: [.command, .shift])
                }
                Divider()
            }
            CommandGroup(replacing: .appInfo) { OpenWindowButton(title: "About Go:Voices", id: "about") }
            CommandGroup(replacing: .help) {
                OpenWindowButton(title: Wording.Window.help, id: "help")
                    .keyboardShortcut("?", modifiers: .command)
            }
        }
        #endif

        #if os(macOS)
        Window("About Go:Voices", id: "about") {
            AboutView(view: core.view, send: core.update)
                .frame(width: WindowSize.about)
                .fixedSize(horizontal: false, vertical: true)
                .closeButtonOnly()
        }
        .windowResizability(.contentSize)
        .windowStyle(.hiddenTitleBar)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.effects, id: EffectsWindow.id) {
            EffectsWindow(view: core.view, send: core.update)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.effects)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window("Editor", id: EditorWindow.id) {
            EditorWindow(view: core.view, send: core.update)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.editor)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.looper, id: LooperWindow.id) {
            LooperWindow(view: core.view, send: core.update)
                .environment(\.dragEnded, dragEnded)
        }
        .defaultSize(WindowSize.looper)
        // Opened from its own menu item only, not a second one SwiftUI adds.
        .commandsRemoved()

        Window(Wording.Window.help, id: "help") {
            HelpView(looper: core.view.looper.on)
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

/// A menu item opening one of the app's other windows.
private struct OpenWindowButton: View {
    let title: String
    let id: String
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Button(title) { openWindow(id: id) }
    }
}
#endif
