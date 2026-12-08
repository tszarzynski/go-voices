import App
import SwiftUI
#if os(macOS)
import AppKit
#endif

/// The one dotted outline: on the selected layer card, and on Add part.
struct DottedOutline: View {
    var body: some View {
        RoundedRectangle(cornerRadius: GoKeys.radius)
            .strokeBorder(Dotted.line, style: Dotted.style)
    }
}

extension View {
    /// A panel set into the red body: its corners rounded.
    func panel() -> some View {
        clipShape(RoundedRectangle(cornerRadius: GoKeys.s(12)))
    }
}

/// The mark on what's selected in a list: a lighter fill behind it, its
/// text brighter (as the rows set it).
struct SelectedRim: ViewModifier {
    let on: Bool

    func body(content: Content) -> some View {
        content.background {
            if on {
                RoundedRectangle(cornerRadius: GoKeys.radius)
                    .fill(GoKeys.control)
                    .padding(.horizontal, GoKeys.tight)
            }
        }
    }
}

extension View {
    /// A lighter fill while `on`.
    func selectedRim(_ on: Bool) -> some View { modifier(SelectedRim(on: on)) }
}

/// A pad button, as the keyboard's: small caps on a dotted pad, silver
/// when `on` (selected), wine-red otherwise. `compact` makes it shorter.
struct FlatButtonStyle: ButtonStyle {
    var on = false
    var compact = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, GoKeys.gap)
            .frame(minHeight: GoKeys.s(compact ? 22 : 28))
            .modifier(PadFace(pad: on ? .silver : .wine, pressed: configuration.isPressed))
    }
}

/// The editor's one pad: every pad in the Edit panel (tabs, Reset,
/// switches, choices, Solo, Follows) is this size, as tall as a menu
/// (`EditPad.height`) and at least `EditPad.width` wide, so they line up
/// as one row of keyboard pads. An `icon` pad is square.
struct EditPadStyle: ButtonStyle {
    var on = false
    var icon = false

    static var height: CGFloat { GoKeys.s(30) }
    static var width: CGFloat { GoKeys.s(64) }

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, icon ? 0 : GoKeys.gap)
            .frame(minWidth: icon ? Self.height : Self.width, minHeight: Self.height)
            .modifier(PadFace(pad: on ? .silver : .wine, pressed: configuration.isPressed))
    }
}

/// A pad's face: its caps, its colour and its dotted fill.
struct PadFace: ViewModifier {
    let pad: Pad
    let pressed: Bool

    func body(content: Content) -> some View {
        content
            .goKeysType(.label)
            .tracking(GoKeysText.label.tracking)
            .textCase(.uppercase)
            .foregroundStyle(pad.text)
            .lineLimit(1)
            .background { PadFill(pad: pad).brightness(pressed ? 0.08 : 0) }
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
            .focusEffectDisabled()
    }
}

/// A quiet button, for what's pressed often while playing (scenes,
/// launch quantise) and for switching what's shown (tabs, wiring): a
/// grey well with its words as they are, not in caps; silver when `on`.
/// Pads stay for what changes the sound or the song, or saves it.
struct QuietButtonStyle: ButtonStyle {
    var on = false
    /// Shorter, as a row of scenes.
    var compact = false

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .goKeysType(.button)
            .foregroundStyle(on ? GoKeys.onSilver : GoKeys.text)
            .lineLimit(1)
            .padding(.horizontal, GoKeys.gap)
            .frame(minHeight: compact ? GoKeys.s(24) : EditPadStyle.height)
            .background(
                on ? Pad.silver.base : configuration.isPressed ? GoKeys.controlPressed : GoKeys.control,
                in: RoundedRectangle(cornerRadius: GoKeys.radius)
            )
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
            .focusEffectDisabled()
    }
}

/// A round button drawn on a pad, as printed on a display: an outline in
/// the pad's text colour; `on`, filled with it.
struct OutlineButtonStyle: ButtonStyle {
    let pad: Pad
    var on = false

    private var size: CGFloat { GoKeys.s(40) }

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .foregroundStyle(on ? pad.base : pad.text)
            .frame(width: size, height: size)
            .background {
                Circle().fill(on ? pad.text : .clear)
                Circle().strokeBorder(pad.text, lineWidth: 2)
            }
            .opacity(configuration.isPressed ? 0.7 : 1)
            .contentShape(Circle())
            .focusEffectDisabled()
    }
}

/// A small LED.
struct LedDot: View {
    let color: Color

    private var size: CGFloat { GoKeys.s(7) }

    var body: some View {
        // A light rim so it shows on the wine pads too.
        Circle().fill(color)
            .overlay { Circle().strokeBorder(GoKeys.text.opacity(0.5), lineWidth: 1) }
            .frame(width: size, height: size)
    }
}

/// A value with choices, as a readout in a dark well like the search
/// field, in the knobs' values' type: click it for the menu.
struct FlatMenu<Content: View>: View {
    let title: String
    /// What it sets, for VoiceOver.
    let label: String
    /// Its tooltip, if more than its name.
    var help: String?
    /// A picture of the value, before its name.
    var image: Image?
    @ViewBuilder let content: Content

    var body: some View {
        Menu {
            content
        } label: {
            HStack(spacing: GoKeys.tight) {
                if let image {
                    image.foregroundStyle(GoKeys.text)
                }
                Text(title)
                    .goKeys(.readout, color: GoKeys.text)
                    .lineLimit(1)
                    .minimumScaleFactor(0.8)
                    .truncationMode(.middle)
                Spacer(minLength: 0)
                Image(systemName: "chevron.up.chevron.down")
                    .icon(.mark)
                    .foregroundStyle(GoKeys.dim)
            }
            .padding(.horizontal, GoKeys.gap)
            // Wide enough to read a value whole; as wide as its cell.
            .frame(minWidth: GoKeys.s(120), maxWidth: .infinity, minHeight: EditPadStyle.height)
            .background(GoKeys.inset, in: RoundedRectangle(cornerRadius: GoKeys.radius))
            .overlay { RoundedRectangle(cornerRadius: GoKeys.radius).strokeBorder(GoKeys.control, lineWidth: 1) }
            .contentShape(RoundedRectangle(cornerRadius: GoKeys.radius))
        }
        .menuStyle(.button)
        .menuIndicator(.hidden)
        .buttonStyle(.plain)
        // At least wide enough to read, as wide as its cell; a very long
        // value shrinks, then is cut in the middle.
        .fixedSize(horizontal: false, vertical: true)
        .help(help ?? tip("\(label).", "\(Wording.tap) to choose."))
        .accessibilityLabel(label)
        .accessibilityValue(title)
    }
}

/// A menu item, ticked when it's the one in use: one of a menu's
/// choices.
struct MenuChoice: View {
    let title: String
    let selected: Bool
    let action: () -> Void

    var body: some View {
        Toggle(title, isOn: Binding(get: { selected }, set: { _ in action() }))
    }
}

/// A setting in a menu that's on or off: ticked while on, its name the
/// same either way (Mute, not Mute / Unmute).
struct MenuToggle: View {
    let title: String
    let on: Bool
    let action: () -> Void

    init(_ title: String, on: Bool, action: @escaping () -> Void) {
        self.title = title
        self.on = on
        self.action = action
    }

    var body: some View {
        Toggle(title, isOn: Binding(get: { on }, set: { _ in action() }))
    }
}

/// A star: filled when the sound is starred.
struct StarButton: View {
    let on: Bool
    var color: Color = GoKeys.dim
    /// A larger tap target, for list rows.
    var target: CGFloat?
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Image(systemName: on ? "star.fill" : "star")
                .icon(.inline)
                .foregroundStyle(color)
                .frame(width: target, height: target)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .help(on
            ? tip("In Favourites.", "\(Wording.tap) to take it out.")
            : tip("Not in Favourites.", "\(Wording.tap) to keep it there."))
        .accessibilityLabel("Favourite")
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// An error, on a wine pad, with a button to dismiss it.
struct StatusLine: View {
    let status: String
    let dismiss: () -> Void

    var body: some View {
        HStack(spacing: GoKeys.gap) {
            Image(systemName: Symbol.warning)
                .icon(.inline)
                .foregroundStyle(Pad.wine.dim)
            Text(status).goKeys(.row, color: Pad.wine.text)
                .fixedSize(horizontal: false, vertical: true)
            Spacer(minLength: GoKeys.tight)
            Button(action: dismiss) {
                Image(systemName: Symbol.close)
                    .icon(.mark)
                    .foregroundStyle(Pad.wine.dim)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Dismiss")
        }
        .padding(.horizontal, GoKeys.page)
        .padding(.vertical, GoKeys.gap)
        .frame(minHeight: GoKeys.row)
        .background { PadFill(pad: .wine) }
    }
}

/// Pads side by side, a little apart, as one control: as the keyboard's
/// row of pads.
struct ToggleGroup<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        HStack(spacing: GoKeys.joined) { content }
    }
}

extension View {
    /// A button there only for its keyboard shortcut: not drawn, not hit
    /// and not read out.
    func hiddenShortcut() -> some View {
        opacity(0).allowsHitTesting(false).accessibilityHidden(true)
    }
}

/// The one icon face: a bare symbol on a lane-high target, lit while on,
/// dim off. On a pad (a lane, a card), in its colours; on the page, in
/// the page's. `tint` overrides both: the accent of an armed track.
struct PadIcon: View {
    let symbol: String
    let on: Bool
    private let lit: Color
    private let unlit: Color
    var tint: Color?
    /// Its tap target's height: a lane's, where it's in one.
    var height = GoKeys.s(24)

    init(symbol: String, pad: Pad, on: Bool, tint: Color? = nil, height: CGFloat = GoKeys.s(24)) {
        self.symbol = symbol
        self.on = on
        lit = pad.text
        unlit = pad.dim
        self.tint = tint
        self.height = height
    }

    /// On the page, not a pad.
    init(symbol: String, on: Bool = false) {
        self.symbol = symbol
        self.on = on
        lit = GoKeys.text
        unlit = GoKeys.dim
    }

    var body: some View {
        Image(systemName: symbol)
            .icon(.control)
            .foregroundStyle(tint ?? (on ? lit : unlit))
            .frame(width: GoKeys.s(24), height: height)
            .contentShape(Rectangle())
    }
}

/// A bare icon button: a `PadIcon` that's pressed. A lane's Mute, Solo,
/// Arm, Record and Stop; a card's power; Back; Timing.
struct IconButton: View {
    let face: PadIcon
    let action: () -> Void

    var body: some View {
        Button(action: action) { face }
            .buttonStyle(.plain)
            .focusEffectDisabled()
    }
}

/// A round icon button: the selected lane's Mute, Solo, MIDI Only, and
/// the looper's Arm, Record, Capture, Overdub, Stop. An outline on the
/// pad; filled while `on`.
struct RoundIconButton: View {
    let symbol: String
    let pad: Pad
    let on: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) { Image(systemName: symbol).icon(.round) }
            .buttonStyle(OutlineButtonStyle(pad: pad, on: on))
    }
}

/// A Reset pad over a whole panel or window: what it puts back said in
/// its tooltip. With nothing to put back it fades and does nothing, its
/// tooltip still saying why (`unchanged`).
struct ResetButton: View {
    let title: String
    /// What it puts back: "Puts every layer back as the sound had it."
    let what: String
    var active = true
    /// The tooltip while there's nothing to reset.
    var unchanged = "Nothing's changed yet."
    let action: () -> Void

    var body: some View {
        Button(title) { if active { action() } }
            .buttonStyle(EditPadStyle())
            .fixedSize()
            .inactive(!active)
            .help(active ? tip(what, "\(Wording.tap) to reset them.") : unchanged)
            .accessibilityLabel(title)
    }
}
