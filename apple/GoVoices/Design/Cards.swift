import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// A sheet's title, with Done (Return) on the right.
struct SheetHeader: View {
    let title: String
    let done: () -> Void

    var body: some View {
        HStack {
            Text(title).goKeys(.title)
            Spacer()
            Button("Done", action: done)
                .buttonStyle(FlatButtonStyle())
                .keyboardShortcut(.defaultAction)
        }
        .padding(GoKeys.page)
    }
}

/// A search field in a dark well: its prompt, a count or clear button on
/// the right, and Esc to clear it. `focused` is the field's focus, for
/// shortcuts that shouldn't fire while typing.
struct SearchBox<Trailing: View>: View {
    @Binding var text: String
    let prompt: String
    var focused: FocusState<Bool>.Binding
    @ViewBuilder var trailing: Trailing

    var body: some View {
        HStack(spacing: GoKeys.tight) {
            Image(systemName: "magnifyingglass")
                .font(.system(size: GoKeys.t(12)))
                .foregroundStyle(GoKeys.dim)
            TextField("", text: $text, prompt: Text(prompt).foregroundStyle(GoKeys.dim))
                .textFieldStyle(.plain)
                .font(GoKeysText.row.font)
                .foregroundStyle(GoKeys.text)
                .autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                .submitLabel(.search)
                #endif
                .focused(focused)
                .onKeyPress(.escape) {
                    guard !text.isEmpty else { return .ignored }
                    text = ""
                    return .handled
                }
            trailing
            if !text.isEmpty {
                Button { text = "" } label: {
                    Image(systemName: "xmark.circle.fill").foregroundStyle(GoKeys.dim)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Clear search")
            }
        }
        .padding(.horizontal, GoKeys.gap)
        .frame(height: GoKeys.row)
        .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
        .overlay {
            RoundedRectangle(cornerRadius: GoKeys.radius)
                .strokeBorder(focused.wrappedValue ? Pad.silver.base : GoKeys.control, lineWidth: 1)
        }
    }
}

/// What an empty list says, centred in it.
struct EmptyMessage: View {
    let text: String

    var body: some View {
        Text(text)
            .goKeys(.row, color: GoKeys.dim)
            .multilineTextAlignment(.center)
            .frame(maxWidth: .infinity, alignment: .center)
            .padding(.vertical, GoKeys.empty)
    }
}

/// What an empty area says while no keyboard is connected: one line, and
/// Connect keyboard, which opens the keyboards sheet.
struct ConnectPrompt: View {
    let text: String
    let connect: () -> Void

    var body: some View {
        VStack(spacing: GoKeys.page) {
            Text(text)
                .goKeys(.row, color: GoKeys.dim)
                .multilineTextAlignment(.center)
            Button(Wording.connect, action: connect)
                .buttonStyle(FlatButtonStyle())
                .help(tip("No keyboard is connected.", "\(Wording.tap) to open the keyboards: connect one or pair it."))
        }
        .frame(maxWidth: .infinity, alignment: .center)
        .padding(.vertical, GoKeys.empty)
    }
}

/// Why a sound or kit isn't shown yet: Connect keyboard where there's no
/// keyboard and `connect` is given, else the reason.
struct SoundStatus: View {
    let status: LayersStatus
    var connect: (() -> Void)?

    var body: some View {
        if status == .notConnected, let connect {
            ConnectPrompt(text: status.message, connect: connect)
        } else {
            EmptyMessage(text: status.message)
        }
    }
}

/// A dark well holding a group of rows, as the layer cards.
struct Well<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 0) { content }
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(GoKeys.background, in: RoundedRectangle(cornerRadius: GoKeys.radius))
    }
}

/// Rows in a well, a hairline between each.
struct Rows<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        Group(subviews: content) { rows in
            ForEach(rows) { row in
                if row.id != rows.first?.id {
                    Rectangle().fill(GoKeys.panel).frame(height: 1)
                }
                row
            }
        }
    }
}

/// A group in a sheet: its heading, with a small icon, over a well of
/// rows. Help and the keyboard sheet are made of these.
struct Card<Content: View>: View {
    let title: String
    var icon: String?
    /// Its well as tall as the card is given, for cards side by side to
    /// match.
    var fills = false
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.gap) {
            Label {
                Text(title).goKeys(.heading)
            } icon: {
                if let icon {
                    Image(systemName: icon)
                        .font(.system(size: GoKeys.t(12), weight: .semibold))
                        .foregroundStyle(GoKeys.dim)
                }
            }
            .labelStyle(CardLabelStyle(hasIcon: icon != nil))
            .accessibilityAddTraits(.isHeader)
            Well { content }
                .frame(maxHeight: fills ? .infinity : nil, alignment: .top)
        }
    }
}

/// One setting in a card: its name on the left and its control on the
/// right, with a short hint under them.
struct CardRow<Control: View>: View {
    let title: String
    var hint: String?
    @ViewBuilder let control: Control

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.tight) {
            HStack(spacing: GoKeys.gap) {
                Text(title).goKeys(.row)
                Spacer(minLength: GoKeys.gap)
                control
            }
            if let hint {
                Text(hint).goKeys(.detail, color: GoKeys.dim)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .frame(minHeight: GoKeys.row)
    }
}

/// A card's heading: with its icon if it has one, else the title alone,
/// flush with the card.
struct CardLabelStyle: LabelStyle {
    let hasIcon: Bool

    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: GoKeys.gap) {
            if hasIcon { configuration.icon }
            configuration.title
        }
    }
}

extension View {
    /// A mute button's tooltip and VoiceOver label.
    func mute(_ zone: ZoneView) -> some View {
        help(zone.muted
            ? tip("\(zone.title) is muted: silent, its level kept.", "Click, or press ⌥⌘\(zone.part + 1), to hear it again.")
            : tip("Mute \(zone.title): silent, its level kept.", "Click, or press ⌥⌘\(zone.part + 1), to mute it."))
            .accessibilityLabel(zone.muted ? "Unmute" : "Mute")
    }

    /// A MIDI-only button's tooltip and VoiceOver label.
    func midiOnly(_ zone: ZoneView) -> some View {
        help(zone.midiOnly
            ? tip("\(zone.title) plays only from MIDI on channel \(zone.part + 1), not the keys.", "Click to play it from the keys again.")
            : zone.canMidiOnly
                ? tip("Play \(zone.title) only from MIDI on channel \(zone.part + 1): from Live, say, while the keys play the other parts.", "Click to take it off the keys.")
                : tip("\(zone.title) is the only part the keys play, so it stays on them.", "Put another part on the keys first."))
            .accessibilityLabel(zone.midiOnly ? "Play from the keys" : "Play from MIDI only")
    }

    /// A solo button's tooltip and VoiceOver label.
    func solo(_ zone: ZoneView) -> some View {
        help(zone.soloed
            ? tip("\(zone.title) alone: every other part is silent.", "Click to hear every part again.")
            : tip("Hear \(zone.title) alone.", "Click to silence every other part; click again to hear them."))
            .accessibilityLabel(zone.soloed ? "Unsolo" : "Solo")
    }
}

/// A dotted line down the settings' edge, as the Layers diagram's lines:
/// every tab's settings, the same.
struct SettingsRule: ViewModifier {
    func body(content: Content) -> some View {
        content
            .padding(.leading, GoKeys.page)
            .overlay(alignment: .leading) {
                GeometryReader { proxy in
                    Path { path in
                        path.move(to: CGPoint(x: Dotted.width, y: Dotted.width))
                        path.addLine(to: CGPoint(x: Dotted.width, y: proxy.size.height))
                    }
                    .stroke(Dotted.line, style: Dotted.style)
                }
                .frame(width: 2 * Dotted.width)
                .accessibilityHidden(true)
            }
    }
}

extension View {
    /// The settings' dotted edge (`SettingsRule`).
    func settingsRule() -> some View { modifier(SettingsRule()) }
}
