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
        WindowHeader {
            Text(title).goKeys(.title)
        } trailing: {
            Button("Done", action: done)
                .buttonStyle(QuietButtonStyle())
                .keyboardShortcut(.defaultAction)
        }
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
            Image(systemName: Symbol.search)
                .icon(.inline)
                .foregroundStyle(GoKeys.dim)
            TextField("", text: $text, prompt: Text(prompt).foregroundStyle(GoKeys.dim))
                .textFieldStyle(.plain)
                .goKeysType(.row)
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
                    Image(systemName: Symbol.clear).foregroundStyle(GoKeys.dim)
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
                .strokeBorder(focused.wrappedValue ? Pad.silver.base : GoKeys.control, lineWidth: GoKeys.hairline)
        }
    }
}

/// What an empty list says, centred in it.
struct EmptyMessage: View {
    let text: String
    /// While no keyboard is connected: Connect keyboard under it, opening
    /// the keyboards sheet.
    var connect: (() -> Void)?

    var body: some View {
        VStack(spacing: GoKeys.page) {
            Text(text)
                .goKeys(.row, color: GoKeys.dim)
                .multilineTextAlignment(.center)
            if let connect {
                Button(Wording.connect, action: connect)
                    .buttonStyle(QuietButtonStyle())
                    .help(tip("No keyboard is connected.", "\(Wording.tap) to open the keyboards: connect one or pair it."))
            }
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
        EmptyMessage(text: status.message, connect: status == .notConnected ? connect : nil)
    }
}

extension GoKeys {
    /// Every settings card's least height: one line of settings (a
    /// label, a knob, its value), so one card never sits shorter than
    /// another.
    @MainActor static var settingsHeight: CGFloat {
        page + t(15) + tight + Knob.size + tight + t(15) + gap
    }
}

/// A dark well holding a group of rows, as the layer cards. Its fill
/// grows with it: at least `minHeight`; `fills`, as tall as it's given
/// (cards side by side match).
struct Well<Content: View>: View {
    var minHeight: CGFloat?
    var fills = false
    var alignment = Alignment.topLeading
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: 0) { content }
            .frame(maxWidth: .infinity, minHeight: minHeight, maxHeight: fills ? .infinity : nil, alignment: alignment)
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
                    Rectangle().fill(GoKeys.panel).frame(height: GoKeys.hairline)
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
    /// Its well's least height: a settings card's, `GoKeys.settingsHeight`.
    var minHeight: CGFloat?
    /// Where its content sits in a well taller than it: a single line, in
    /// the middle.
    var alignment = Alignment.topLeading
    /// Its content inset by the page margin; not for `Rows`, which run to
    /// the well's edges, or a grid of settings, which spaces its own.
    var padded = false
    @ViewBuilder let content: Content

    var body: some View {
        VStack(alignment: .leading, spacing: GoKeys.gap) {
            Label {
                Text(title).goKeys(.heading)
            } icon: {
                if let icon {
                    Image(systemName: icon)
                        .icon(.control)
                        .foregroundStyle(GoKeys.dim)
                }
            }
            .labelStyle(CardLabelStyle(hasIcon: icon != nil))
            .accessibilityAddTraits(.isHeader)
            Well(minHeight: minHeight, fills: fills, alignment: alignment) {
                content.padding(padded ? GoKeys.page : 0)
            }
        }
        .frame(maxHeight: fills ? .infinity : nil, alignment: .top)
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
                Note(hint)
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
            ? tip("\(Wording.Item.mute): on. \(zone.title) is silent, its level kept.", "\(Wording.tap), or press ⌥⌘\(zone.part + 1), to hear it again.")
            : tip("\(Wording.Item.mute): silences \(zone.title), its level kept.", "\(Wording.tap), or press ⌥⌘\(zone.part + 1)."))
            .accessibilityLabel(Wording.Item.mute)
            .accessibilityAddTraits(zone.muted ? .isSelected : [])
    }

    /// A MIDI-only button's tooltip and VoiceOver label.
    func midiOnly(_ zone: ZoneView) -> some View {
        // Armed or not, a change the keys rule refuses says so, below.
        let settable = zone.midiOnly || zone.canMidiOnly
        return help(zone.armed && settable
            ? tip("\(Wording.Item.midiOnly): \(zone.midiOnly ? "on" : "off"), for after. Its track is armed in the Looper, so the keys play \(zone.title) for now, and MIDI on channel \(zone.part + 1) still does.", "\(Wording.tap) to change it for when the track's disarmed.")
            : zone.offTheKeys && settable
            ? tip("\(Wording.Item.midiOnly): \(zone.midiOnly ? "on" : "off"), for after. A track armed in the Looper has the keys, so they don't play \(zone.title) for now; MIDI on channel \(zone.part + 1) still does.", "\(Wording.tap) to change it for when that track's disarmed.")
            : zone.midiOnly
            ? tip("\(Wording.Item.midiOnly): on. \(zone.title) plays only from MIDI on channel \(zone.part + 1), not the keys.", "\(Wording.tap) to play it from the keys again.")
            : zone.canMidiOnly
                ? tip("\(Wording.Item.midiOnly): plays \(zone.title) only from MIDI on channel \(zone.part + 1), from Live, say, while the keys play the other parts.", "\(Wording.tap) to take it off the keys.")
                : tip("\(Wording.Item.midiOnly): \(zone.title) is the only part the keys play, so it stays on them.", "Put another part on the keys first."))
            .accessibilityLabel(Wording.Item.midiOnly)
            .accessibilityAddTraits(zone.midiOnly ? .isSelected : [])
    }

    /// A solo button's tooltip and VoiceOver label.
    func solo(_ zone: ZoneView) -> some View {
        help(zone.soloed
            ? tip("\(Wording.Item.solo): on. Only \(zone.title) is heard.", "\(Wording.tap) to hear every part again.")
            : tip("\(Wording.Item.solo): hear \(zone.title) alone.", "\(Wording.tap) to silence every other part; \(Wording.tap.lowercased()) again to hear them."))
            .accessibilityLabel(Wording.Item.solo)
            .accessibilityAddTraits(zone.soloed ? .isSelected : [])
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

/// A part named, the one way everywhere: `[1]`, its sound, its category,
/// then `trailing` (a star). `large` for the selected lane and the
/// editors' heading; on one line, smaller, for the other lanes. On a pad,
/// in its colours; on the page, in the page's. `faded`: no sound, the
/// name dim.
struct PartHeading<Trailing: View>: View {
    let part: UInt8
    let sound: String
    let category: String
    var large = false
    var faded = false
    private let text: Color
    private let dim: Color
    @ViewBuilder var trailing: Trailing

    init(
        part: UInt8, sound: String, category: String, large: Bool = false, faded: Bool = false,
        pad: Pad? = nil, @ViewBuilder trailing: () -> Trailing = { EmptyView() }
    ) {
        self.part = part
        self.sound = sound
        self.category = category
        self.large = large
        self.faded = faded
        text = pad?.text ?? GoKeys.text
        dim = pad?.dim ?? GoKeys.dim
        self.trailing = trailing()
    }

    var body: some View {
        HStack(alignment: .firstTextBaseline, spacing: GoKeys.gap) {
            // Never wrapped, however narrow: the sound gives way first.
            Text(Wording.number(Int(part))).goKeys(.readout, color: dim).fixedSize()
            Text(sound)
                .goKeys(large ? .part : .name, color: faded ? dim : text)
                .lineLimit(1)
                .layoutPriority(2)
            if !category.isEmpty {
                Text(category).goKeys(.detail, color: dim).lineLimit(1)
            }
            trailing
        }
    }
}

/// A window's header bar, the same in every window but the main one:
/// what it's about (in the part's large type where it names one), then
/// its actions. On the panel, above the window's stage.
struct WindowHeader<Leading: View, Trailing: View>: View {
    @ViewBuilder let leading: Leading
    @ViewBuilder let trailing: Trailing

    init(@ViewBuilder leading: () -> Leading, @ViewBuilder trailing: () -> Trailing = { EmptyView() }) {
        self.leading = leading()
        self.trailing = trailing()
    }

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            leading
            Spacer(minLength: GoKeys.gap)
            trailing
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .frame(minHeight: GoKeys.s(60))
        // As tall as its content, never more: a control in it that would
        // grow (a choice row) mustn't stretch the bar down the window.
        .fixedSize(horizontal: false, vertical: true)
        .background(GoKeys.panel)
    }
}

extension View {
    /// The stage: what a window's settings are picked from (a kit's keys,
    /// the effects' flow, a sound's layers, the looper's tracks), on the
    /// darker background. Full width under a window's header; `inset`,
    /// a rounded well, where it sits inside a padded panel.
    /// Room all round, a section's, so the diagram on it breathes.
    func stage(inset: Bool = false) -> some View {
        padding(inset ? GoKeys.page : GoKeys.section)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(GoKeys.background, in: RoundedRectangle(cornerRadius: inset ? GoKeys.radius : 0))
    }
}

/// In the Edit panel, what's set in its own window (Layers, Drum Kit,
/// Effects): its line of what's there, and `opener`, a Quiet button that
/// opens it.
struct WindowCard<Opener: View>: View {
    let title: String
    let icon: String
    let line: String
    /// Its window open: the opener lit, as a tab picked.
    var open = false
    @ViewBuilder let opener: Opener

    var body: some View {
        Card(title: title, icon: icon) {
            CardRow(title: line) {
                opener.buttonStyle(QuietButtonStyle(on: open))
            }
        }
    }
}

/// Every window's size, in one place. The tool windows (Effects, Editor,
/// Looper) share their widths and heights, least and opening; Help its
/// heights, its widths its cards'.
enum WindowSize {
    /// A tool window's least width and the width it opens at.
    struct Tool {
        var minWidth = WindowSize.minWidth
        var width = WindowSize.width
        var height = WindowSize.height
    }

    /// Every tool window's least width: the looper's, its names, eight
    /// clips and buttons.
    static let minWidth: CGFloat = 980
    /// The width a tool window opens at.
    static let width: CGFloat = 1100
    /// Every tool window's and sheet's least height.
    static let minHeight: CGFloat = 520
    /// The height a tool window opens at.
    static let height: CGFloat = 780

    /// The main window: its least width is the tree, list and Edit
    /// panel's (`GoKeys.windowMin`), at the text size chosen.
    static let mainMinHeight: CGFloat = 600
    static let main = CGSize(width: 1320, height: 880)

    static let effects = Tool()
    static let editor = Tool()
    /// It opens short: its tracks are a fixed seven rows.
    static let looper = Tool(height: 620)
    /// Opens as wide as its cards and their margins (`HelpView.width`).
    static let helpMinWidth: CGFloat = 480

    /// The fixed-width windows and sheets: About, Devices, a wave's picker.
    static let about: CGFloat = 400
    static let devices: CGFloat = 520
    static let wavePicker: CGFloat = 420
}

extension View {
    /// A tool window's least size, and the size it'd like.
    func toolWindow(_ size: WindowSize.Tool) -> some View {
        frame(minWidth: size.minWidth, idealWidth: size.width, minHeight: WindowSize.minHeight, idealHeight: size.height)
    }
}

#if os(macOS)
extension Scene {
    /// The size a tool window opens at.
    func defaultSize(_ size: WindowSize.Tool) -> some Scene {
        defaultSize(width: size.width, height: size.height)
    }
}
#endif
