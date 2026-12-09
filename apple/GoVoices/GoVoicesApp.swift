import App
import SwiftUI

@main
struct GoVoicesApp: App {
    @State private var core: Core
    @State private var pairing: Pairing
    /// The Mac's Text Size and Theme.
    @State private var appearance = Appearance.shared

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
        GoKeys.registerFonts()
        #if os(macOS)
        NSScroller.useOverlayScrollers()
        #endif
    }

    var body: some Scene {
        WindowGroup(Wording.appName) {
            BrowserScreen(view: core.view, send: core.update)
                .preferredColorScheme(.dark)
                #if os(iOS)
                .sheet(isPresented: $pairing.isPresented) {
                    PairingSheet { pairing.isPresented = false }
                        .ignoresSafeArea()
                }
                #else
                // Wide enough for the tree, list and Edit panel at the Text
                // Size chosen.
                .frame(minWidth: GoKeys.windowMin, minHeight: 600)
                #endif
        }
        #if os(macOS)
        .defaultSize(width: 1320, height: 880)
        .windowStyle(.hiddenTitleBar)
        .commands {
            // One window, one keyboard: ⌘N starts a new preset instead.
            CommandGroup(replacing: .newItem) {}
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
                OpenWindowButton(title: Wording.Window.looper, id: LooperWindow.id)
                    .keyboardShortcut("l", modifiers: [.command, .shift])
                Divider()
            }
            CommandMenu(Wording.keyboard) {
                // For notes that hang: every channel, at once.
                Button(Wording.Item.stopSound) { core.update(.stopAll) }
                    .keyboardShortcut(".", modifiers: .command)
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
            AboutView()
                .frame(width: 400)
                .fixedSize(horizontal: false, vertical: true)
                .preferredColorScheme(.dark)
                .closeButtonOnly()
        }
        .windowResizability(.contentSize)
        .windowStyle(.hiddenTitleBar)

        Window(Wording.Window.effects, id: EffectsWindow.id) {
            EffectsWindow(view: core.view, send: core.update)
                .preferredColorScheme(.dark)
        }
        .defaultSize(width: 940, height: 760)

        Window("Editor", id: EditorWindow.id) {
            EditorWindow(view: core.view, send: core.update)
                .preferredColorScheme(.dark)
        }
        .defaultSize(width: 1080, height: 780)

        Window(Wording.Window.looper, id: LooperWindow.id) {
            LooperWindow(view: core.view, send: core.update)
                .preferredColorScheme(.dark)
        }
        .defaultSize(width: 1100, height: 620)

        Window(Wording.Window.help, id: "help") {
            HelpView()
                // Opens as wide as its cards and their margins, at the text
                // size in use.
                .frame(minWidth: 480, idealWidth: HelpView.width, minHeight: 480, idealHeight: 760)
                .preferredColorScheme(.dark)
                .closeButtonOnly()
        }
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
