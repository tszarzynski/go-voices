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
    }

    var body: some Scene {
        WindowGroup("Go:Voices") {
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
            CommandGroup(replacing: .appInfo) { OpenWindowButton(title: "About Go:Voices", id: "about") }
            CommandGroup(replacing: .help) {
                OpenWindowButton(title: "Go:Voices Help", id: "help")
                    .keyboardShortcut("?", modifiers: .command)
            }
        }
        #endif

        #if os(macOS)
        Window("About Go:Voices", id: "about") {
            AboutView()
                .frame(width: 440, height: 600)
                .preferredColorScheme(.dark)
        }
        .windowResizability(.contentSize)
        .windowStyle(.hiddenTitleBar)

        Window("Go:Voices Help", id: "help") {
            HelpView()
                .frame(minWidth: 480, minHeight: 480)
                .preferredColorScheme(.dark)
        }
        .defaultSize(width: 608, height: 760)
        .windowStyle(.hiddenTitleBar)
        #endif
    }
}

#if os(macOS)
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
