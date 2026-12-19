import App
import SwiftUI

/// The app's icon, drawn: the keyboard's round button with GO:V on it.
struct AppBadge: View {
    var size: CGFloat = GoKeys.s(96)

    var body: some View {
        ZStack {
            Circle().fill(GoKeys.accent)
            Circle().fill(GoKeys.panel).padding(size * 0.05)
            Text("GO:V")
                .font(.custom(GoKeys.labelFace, fixedSize: size * 0.27).weight(.bold))
                .foregroundStyle(GoKeys.selectedText)
        }
        .frame(width: size, height: size)
        .accessibilityHidden(true)
    }
}

/// Done, on iPhone and iPad, where About is a sheet.
private struct DoneButton: View {
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        #if os(iOS)
        Button(Wording.Item.done) { dismiss() }
            .buttonStyle(QuietButtonStyle())
        #endif
    }
}

// MARK: - About

/// About Go:Voices: what it is, its version, and (opened) whose work it
/// builds on. As tall as what it shows: opening Credits grows it.
struct AboutView: View {
    static let id = "about"

    /// Whether the Looper is switched on.
    let looperOn: Bool
    let send: (Event) -> Void

    private struct Credit: Identifiable {
        let name: String
        let author: String?
        let url: String?
        var id: String { name }
    }

    /// Whose work it builds on, in short: the README has the rest.
    private let credits = [
        Credit(name: "GO:Plus", author: "waldt", url: "https://github.com/waldt/goplus"),
        Credit(name: "GO Tone Bridge", author: "madbadware", url: "https://github.com/madbadware/go-tone-bridge"),
        Credit(name: "Crux", author: "Red Badger", url: "https://github.com/redbadger/crux"),
        Credit(name: "Quicksand, Space Grotesk, JetBrains Mono", author: "SIL Open Font License", url: nil),
    ]

    /// Credits, opened: closed to start with.
    @State private var showingCredits = false

    private var version: String {
        let info = Bundle.main.infoDictionary
        let short = info?["CFBundleShortVersionString"] as? String ?? "–"
        let build = info?["CFBundleVersion"] as? String ?? "–"
        return "\(short) (\(build))"
    }

    var body: some View {
        VStack(spacing: GoKeys.section) {
            VStack(spacing: GoKeys.page) {
                AppBadge(size: GoKeys.s(80))
                VStack(spacing: GoKeys.tight) {
                    Text(Wording.appName).goKeys(.display)
                    Text("Version \(version)").goKeys(.readout, color: GoKeys.dim)
                }
                Text(Wording.tagline)
                    .goKeys(.row, color: GoKeys.text)
                    .multilineTextAlignment(.center)
                    .frame(maxWidth: GoKeys.s(300))
                    .fixedSize(horizontal: false, vertical: true)
            }
            HStack(spacing: GoKeys.gap) {
                Button {
                    withAnimation(.easeOut(duration: 0.15)) { showingCredits.toggle() }
                } label: {
                    Label(Wording.About.credits, systemImage: showingCredits ? Symbol.closes : Symbol.opens)
                }
                .buttonStyle(QuietButtonStyle(on: showingCredits))
                .accessibilityValue(Wording.About.shown(showingCredits))
                if let guide = URL(string: Wording.guide) {
                    Link(destination: guide) {
                        Label(Wording.About.userGuide, systemImage: Symbol.link)
                    }
                    .buttonStyle(QuietButtonStyle())
                    .help(tip("The full guide, with pictures, on the web.", Wording.guide))
                }
                if let source = URL(string: Wording.repository) {
                    Link(destination: source) {
                        Label(Wording.About.source, systemImage: Symbol.link)
                    }
                    .buttonStyle(QuietButtonStyle())
                    .help(Wording.repository)
                }
            }
            .fixedSize()
            experimental
            if showingCredits {
                Well {
                    Rows {
                        ForEach(credits) { row($0) }
                        row(Credit(name: "Full acknowledgements", author: "in the README", url: Wording.repository))
                    }
                }
                .transition(.opacity)
            }
            Text("Roland, GO:KEYS, GO:PIANO and JUNO-DS are trademarks of Roland Corporation. Go:Voices isn't affiliated with or endorsed by Roland.")
                .goKeys(.detail, color: GoKeys.dim)
                .multilineTextAlignment(.center)
                .fixedSize(horizontal: false, vertical: true)
        }
        .padding(.horizontal, GoKeys.section)
        // Clear of the window's buttons, in its hidden title bar.
        .padding(.top, GoKeys.s(36))
        .padding(.bottom, GoKeys.section)
        .frame(maxWidth: .infinity)
        .overlay(alignment: .topTrailing) { DoneButton().padding(GoKeys.page) }
        .goKeysWindow()
    }

    /// What's still being tried, off until switched on: the Looper.
    private var experimental: some View {
        let on = looperOn
        return VStack(alignment: .leading, spacing: GoKeys.tight) {
            CellLabel(text: Wording.About.experimental)
            Well {
                Rows {
                    CardRow(title: Wording.Window.looper, hint: Self.looperHint) {
                        SwitchPad(name: Wording.Window.looper, on: on) { send(.switchLooper(!on)) }
                    }
                }
            }
        }
        .help(tip(
            "\(Wording.Window.looper): \(on ? "on" : "off"). Still being tried: it may change, or go.",
            "\(Wording.tap) to switch it \(on ? "off" : "on")."
        ))
    }

    private static let looperHint: String = {
        let what = "Records loops of what you play, from the keys or a P-6 on USB."
        #if os(macOS)
        return what + " In the Window menu (⇧⌘L)."
        #else
        return what
        #endif
    }()

    @ViewBuilder
    private func row(_ credit: Credit) -> some View {
        let content = HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
            VStack(alignment: .leading, spacing: GoKeys.tight) {
                Text(credit.name).goKeys(.name)
                if let author = credit.author {
                    Text(author).goKeys(.detail, color: GoKeys.dim)
                }
            }
            Spacer(minLength: 0)
            if credit.url != nil {
                Image(systemName: Symbol.link)
                    .icon(.mark)
                    .foregroundStyle(GoKeys.dim)
            }
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .contentShape(Rectangle())

        if let url = credit.url, let link = URL(string: url) {
            Link(destination: link) { content }
                .buttonStyle(.plain)
                .help(url)
        } else {
            content
        }
    }
}
